//! 保存の手順（ADR 0025 の決定 1）。

use std::fs::File;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use nene_ledger_application::file_stamp::FileStamp;
use nene_ledger_application::replace_failure::ReplaceFailure;
use nene_ledger_application::replacing::Replacing;
use nene_ledger_application::save_target::SaveTarget;
use nene_ledger_application::source_bytes::SourceBytes;
use nene_ledger_core::plan_sink::PlanSink;
use nene_ledger_core::save_plan::SavePlan;
use nene_ledger_core::save_step::SaveStep;
use nene_ledger_core::text_encoding::TextEncoding;

use crate::encoding::first_unrepresentable_checked;
use crate::file_sink::FileSink;
use crate::save_failure::SaveFailure;
use crate::stamping::{stamp_of, stamp_of_metadata};
use crate::temporary_file::create_beside;

/// 保存の計画 `plan`（書き換えた文字列は原本の文字コード `encoding` で書く）を、`target` と同じフォルダの一時ファイルに書き、同期してから `replacing` で置き換える。
/// 保存先がまだ無い（[`SaveTarget::Absent`]・名前を付けて保存）なら、置き換えずに一時ファイルの名前を変えて作る（`save_absent`）。
///
/// - 原本の印が、開く前に取った印（[`SaveTarget::Existing`]・[`stamp_of`]）と違えば、書かない。書き終えて置き換える直前にも確かめる
/// - Windows では、書く前に置き換えられるか（ほかのアプリのロック）を確かめる
/// - `target` がシンボリックリンクなら、行き先のファイルを保存する（リンクを実体で置き換えない）
/// - 書き換えた文字列は、書き始める前に全部を `encoding` で符号化する。表せない字があれば何も書かない
/// - 書いている途中で失敗したら一時ファイルを消す。🔴 原本には、置き換えの瞬間まで触れない（ADR 0005）
/// - 置き換えに失敗したら、一時ファイルを残して知らせる（[`SaveFailure::Replace`]）
///
/// # Errors
///
/// [`SaveFailure`] のとおり。成功時は同期済みの保存出力の印を返す。
pub fn save<S, R>(
    target: &Path,
    (plan, encoding, expected): (&SavePlan, TextEncoding, SaveTarget),
    source: &mut S,
    replacing: &R,
) -> Result<FileStamp, SaveFailure>
where
    S: SourceBytes<Failure = ErrorKind>,
    R: Replacing<Location = Path>,
{
    encodable(plan, encoding, &|| false)?;
    save_streamed(
        target,
        (encoding, expected),
        (source, replacing),
        |sink: &mut dyn PlanSink| {
            plan.replay(sink);
            Ok(())
        },
    )
}

/// [`save`] と同じ手順で、計画を記憶に持たずに書く（GitHub Issue #130）。`produce` が計画の歩を書き先へ順に渡し、
/// 書き先が一時ファイルに直に書く。`produce` が失敗すれば（`SaveFailure::Plan`）書いた一時ファイルを消す。
/// 表せない字は書きながら見つける（呼ぶ側が書き換えた値を先に [`first_unrepresentable_checked`] で確かめておけば、書く前に止められる）。
///
/// # Errors
///
/// [`SaveFailure`] のとおり。成功時は同期済みの保存出力の印を返す。
pub fn save_streamed<S, R, P>(
    target: &Path,
    (encoding, expected): (TextEncoding, SaveTarget),
    (source, replacing): (&mut S, &R),
    produce: P,
) -> Result<FileStamp, SaveFailure>
where
    S: SourceBytes<Failure = ErrorKind>,
    R: Replacing<Location = Path>,
    P: FnOnce(&mut dyn PlanSink) -> Result<(), SaveFailure>,
{
    save_streamed_checked(
        target,
        (encoding, expected),
        (source, replacing),
        (produce, &|| false),
    )
}

/// 同期と原本の再検査が済んだ後、置き換えを始める直前にも中止を確認する。
pub(crate) fn save_streamed_checked<S, R, P>(
    target: &Path,
    (encoding, expected): (TextEncoding, SaveTarget),
    (source, replacing): (&mut S, &R),
    (produce, stopped): (P, &dyn Fn() -> bool),
) -> Result<FileStamp, SaveFailure>
where
    S: SourceBytes<Failure = ErrorKind>,
    R: Replacing<Location = Path>,
    P: FnOnce(&mut dyn PlanSink) -> Result<(), SaveFailure>,
{
    let opened = match expected {
        SaveTarget::Existing(opened) => opened,
        SaveTarget::Absent => {
            return save_absent(target, encoding, (source, replacing), (produce, stopped));
        }
    };
    let target =
        std::fs::canonicalize(target).map_err(|error| SaveFailure::Target(error.kind()))?;
    let metadata = checked_target(&target, opened, replacing)?;
    // Unix では、開いているほかのプロセスがあっても `rename` で置き換えられる（確かめることは無い）。
    #[cfg(windows)]
    crate::lock_probe::probe(&target).map_err(SaveFailure::Blocked)?;
    // 一時ファイルに全体を書くので、書く量（原本の大きさ）と同じだけの空きが要る（SAVE-02）。既にあるファイルへ名前を
    // 付けて保存するときは、保存先の大きさではなく原本の大きさで見積もる（GitHub Issue #526）。
    enough_space(
        replacing,
        target.parent(),
        source.size().or(Some(metadata.len())),
    )?;
    let (file, temporary) = create_beside(&target).map_err(SaveFailure::Write)?;
    if let Err(failure) = write_streamed(file, encoding, source, (produce, stopped))
        .and_then(|()| source_unchanged(source))
    {
        discard(&temporary);
        return Err(failure);
    }
    let written = written_stamp(&temporary)?;
    keep_permissions(&temporary, &metadata);
    check_before_replace(&temporary, (&target, expected), replacing, stopped)?;
    replace_with(replacing, temporary, &target, opened)?;
    Ok(written)
}

/// まだ無い `target` に、計画 `plan` を書いて作る（名前を付けて保存・ADR 0028 の決定 5）。
///
/// 同じフォルダの一時ファイルに書いて同期し、`target` がまだ無いことを確かめてから名前を変える（Linux は `rename`、
/// Windows は std の `MoveFileExW`）。`ReplaceFileW` は置き換え先が無いと使えないので、ここでは置き換えのポートを使わない。
/// 書く前か名前を変える直前に `target` ができていれば、書かない（[`SaveFailure::ChangedOutside`]）。
/// 🔴 確かめてから名前を変えるまでの間に、ほかのアプリが同じ名前で作れば、それを上書きする（依存を足さずに
/// 「無ければ作る」を原子的にする手が std に無い・ADR 0025 の判断 6 の `rustix` と一緒に決める）。
///
/// # Errors
///
/// [`SaveFailure`] のとおり。
fn save_absent<S, R, P>(
    target: &Path,
    encoding: TextEncoding,
    (source, replacing): (&mut S, &R),
    (produce, stopped): (P, &dyn Fn() -> bool),
) -> Result<FileStamp, SaveFailure>
where
    S: SourceBytes<Failure = ErrorKind>,
    R: Replacing<Location = Path>,
    P: FnOnce(&mut dyn PlanSink) -> Result<(), SaveFailure>,
{
    let name = target
        .file_name()
        .ok_or(SaveFailure::Target(ErrorKind::InvalidInput))?;
    let folder = match target.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        Some(_) | None => Path::new("."),
    };
    let folder =
        std::fs::canonicalize(folder).map_err(|error| SaveFailure::Target(error.kind()))?;
    let created = folder.join(name);
    still_absent(&created)?;
    enough_space(replacing, Some(&folder), source.size())?;
    let (file, temporary) = create_beside(&created).map_err(SaveFailure::Write)?;
    if let Err(failure) = write_streamed(file, encoding, source, (produce, stopped))
        .and_then(|()| source_unchanged(source))
    {
        discard(&temporary);
        return Err(failure);
    }
    let written = written_stamp(&temporary)?;
    check_before_replace(
        &temporary,
        (&created, SaveTarget::Absent),
        replacing,
        stopped,
    )?;
    name_created(&temporary, &created).map_err(|_error| SaveFailure::Replace {
        failure: ReplaceFailure::Other,
        temporary,
    })?;
    sync_folder(&folder);
    Ok(written)
}

/// 書き終えた一時ファイル `temporary` に、まだ無いファイルの名前 `created` を付ける（新しく作る保存の最後の一歩。
/// 別名保存と、検査の結果の2つのファイルの書き出し（ADR 0053）が使う）。
pub(crate) fn name_created(temporary: &Path, created: &Path) -> std::io::Result<()> {
    std::fs::rename(temporary, created)
}

/// 別名保存の原本を調べている間にも保存先は変わり得る。保存先の確認を最後に行う。
fn check_before_replace<R: Replacing<Location = Path>>(
    temporary: &Path,
    (target, expected): (&Path, SaveTarget),
    replacing: &R,
    stopped: &dyn Fn() -> bool,
) -> Result<(), SaveFailure> {
    let checked = match expected {
        SaveTarget::Existing(opened) => checked_target(target, opened, replacing).map(drop),
        SaveTarget::Absent => still_absent(target),
    };
    checked
        .and_then(|()| {
            if stopped() {
                Err(SaveFailure::Cancelled)
            } else {
                Ok(())
            }
        })
        .inspect_err(|_failure| discard(temporary))
}

/// 置き換える直前の出力の印。後でパスから取ると、外部置換後の印を採用する恐れがある。
fn written_stamp(temporary: &Path) -> Result<FileStamp, SaveFailure> {
    stamp_of(temporary).map_err(|failure| {
        discard(temporary);
        SaveFailure::Write(failure)
    })
}

/// 書き始める前に、フォルダ `folder` のボリュームの空きが、書く量の見積もり `needed` に足りるか（SAVE-02・ADR 0025 の
/// 決定 2）。見積もりは原本の大きさ（書き換えの増分は入れない。足りなくなれば、書いている途中で一時ファイルを消して
/// 止まる）。空きか見積もりが分からなければ確かめない。
pub(crate) fn enough_space<R: Replacing<Location = Path>>(
    replacing: &R,
    folder: Option<&Path>,
    needed: Option<u64>,
) -> Result<(), SaveFailure> {
    let (Some(folder), Some(needed)) = (folder, needed) else {
        return Ok(());
    };
    match replacing.free_space(folder) {
        Some(free) if free < needed => Err(SaveFailure::NoSpace { needed, free }),
        Some(_) | None => Ok(()),
    }
}

/// 原本が読み始めたときのままか（名前を付けて保存で、原本が保存先と別のとき・GitHub Issue #126）。
pub(crate) fn source_unchanged<S: SourceBytes<Failure = ErrorKind>>(
    source: &mut S,
) -> Result<(), SaveFailure> {
    if source.unchanged() {
        Ok(())
    } else {
        Err(SaveFailure::ChangedOutside)
    }
}

/// `target` がまだ無いか（リンクも数える）。
pub(crate) fn still_absent(target: &Path) -> Result<(), SaveFailure> {
    match std::fs::symlink_metadata(target) {
        Ok(_) => Err(SaveFailure::ChangedOutside),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(SaveFailure::Target(error.kind())),
    }
}

/// 名前の変更を記憶装置に届ける（Unix）。失敗しても、名前の変更そのものは済んでいるので知らせない。
#[cfg(unix)]
pub(crate) fn sync_folder(folder: &Path) {
    if let Ok(handle) = File::open(folder) {
        drop(handle.sync_all());
    }
}

/// Unix の外ではフォルダを開いて同期できない（`MoveFileExW` は書き込みを待つ）。
#[cfg(not(unix))]
pub(crate) fn sync_folder(_folder: &Path) {}

/// 置き換えに失敗して残った一時ファイルで、もう一度置き換える（「再試行」を選んだとき）。
///
/// # Errors
///
/// 置き換えの失敗（一時ファイルは残る）。
pub fn retry_replace<R: Replacing<Location = Path>>(
    replacing: &R,
    temporary: PathBuf,
    target: &Path,
) -> Result<(), SaveFailure> {
    let checked = std::fs::metadata(target)
        .map_err(|_metadata_error| ReplaceFailure::Other)
        .and_then(|metadata| {
            check_links(&metadata, target, replacing)?;
            Ok(stamp_of_metadata(&metadata))
        });
    match checked {
        Ok(opened) => replace_with(replacing, temporary, target, opened),
        Err(failure) => Err(SaveFailure::Replace { failure, temporary }),
    }
}

/// 置き換えに失敗して残った一時ファイルを消す（「やめる」を選んだとき）。消せなくても知らせない。
pub fn discard(temporary: &Path) {
    drop(std::fs::remove_file(temporary));
}

fn replace_with<R: Replacing<Location = Path>>(
    replacing: &R,
    temporary: PathBuf,
    target: &Path,
    opened: FileStamp,
) -> Result<(), SaveFailure> {
    replacing
        .replace_with_retry_check(&temporary, target, &|| stamp_of(target) == Ok(opened))
        .map_err(|failure: ReplaceFailure| SaveFailure::Replace { failure, temporary })
}

/// 原本が、開く前に取った印 `opened` のままか（書く前と置き換えの直前に確かめる・FILE-01）。
fn checked_target<R: Replacing<Location = Path>>(
    target: &Path,
    opened: FileStamp,
    replacing: &R,
) -> Result<std::fs::Metadata, SaveFailure> {
    let metadata = std::fs::metadata(target).map_err(|error| SaveFailure::Target(error.kind()))?;
    if stamp_of_metadata(&metadata) != opened {
        return Err(SaveFailure::ChangedOutside);
    }
    check_links(&metadata, target, replacing).map_err(link_failure)?;
    Ok(metadata)
}

/// リンクを追加しても大きさや更新日時は変わらない。書き始めと置き換え・再試行の直前に数える。
fn check_links<R: Replacing<Location = Path>>(
    metadata: &std::fs::Metadata,
    target: &Path,
    replacing: &R,
) -> Result<(), ReplaceFailure> {
    #[cfg(unix)]
    nene_ledger_application::replacing::check_link_count(std::os::unix::fs::MetadataExt::nlink(
        metadata,
    ))?;
    #[cfg(not(unix))]
    let _: &std::fs::Metadata = metadata;
    replacing.check_links(target)
}

fn link_failure(failure: ReplaceFailure) -> SaveFailure {
    if let ReplaceFailure::HardLinked(links) = failure {
        return SaveFailure::HardLinked(links);
    }
    SaveFailure::Blocked(failure)
}

/// 計画の文字列が、すべて文字コード `encoding` で表せるか（書き始める前に止める・SAVE-04）。
pub(crate) fn encodable(
    plan: &SavePlan,
    encoding: TextEncoding,
    stopped: &dyn Fn() -> bool,
) -> Result<(), SaveFailure> {
    use core::ops::ControlFlow;
    for step in plan.steps() {
        match step {
            SaveStep::Copy { .. } if stopped() => return Err(SaveFailure::Cancelled),
            SaveStep::Copy { .. } => {}
            SaveStep::Text(text) => match first_unrepresentable_checked(text, encoding, stopped) {
                ControlFlow::Break(()) => return Err(SaveFailure::Cancelled),
                ControlFlow::Continue(Some(_)) => {
                    return Err(SaveFailure::Unrepresentable(text.clone()));
                }
                ControlFlow::Continue(None) => {}
            },
        }
    }
    Ok(())
}

/// `produce` の渡す歩を一時ファイル `file` に書き、同期する。
fn write_streamed<S, P>(
    file: File,
    encoding: TextEncoding,
    source: &mut S,
    (produce, stopped): (P, &dyn Fn() -> bool),
) -> Result<(), SaveFailure>
where
    S: SourceBytes<Failure = ErrorKind>,
    P: FnOnce(&mut dyn PlanSink) -> Result<(), SaveFailure>,
{
    let mut sink = FileSink::new(file, encoding, source, stopped);
    let planned = produce(&mut sink);
    sink.finish(planned)
}

/// 原本の権限（Unix の mode）を一時ファイルに写す。写せなくても保存は続ける（所有者が違うときなど）。
#[cfg(unix)]
fn keep_permissions(temporary: &Path, metadata: &std::fs::Metadata) {
    drop(std::fs::set_permissions(temporary, metadata.permissions()));
}

/// Windows では、ACL と属性は `ReplaceFileW` が引き継ぐ（ADR 0025 の決定 5）。
#[cfg(not(unix))]
fn keep_permissions(_temporary: &Path, _metadata: &std::fs::Metadata) {}
