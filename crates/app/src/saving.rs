//! 原本 ＋ セルの書き換えを保存する（ADR 0024・0025）。scan（原本を読む）と store（書いて置き換える）を、
//! application のポートで結ぶ。🔴 判断は持たない（計画は application、手順は store）。

use std::ops::ControlFlow;
use std::path::Path;

use nene_ledger_application::added_row_shape::AddedRowShape;
use nene_ledger_application::export_notice::ExportNotice;
use nene_ledger_application::file_stamp::FileStamp;
use nene_ledger_application::replace_failure::ReplaceFailure;
use nene_ledger_application::save_plan_failure::SavePlanFailure;
use nene_ledger_application::save_planning::{save_plan, write_plan};
use nene_ledger_application::save_problem::SaveProblem;
use nene_ledger_application::save_target::SaveTarget;
use nene_ledger_application::source_bytes::SourceBytes;
use nene_ledger_application::table_changes::TableChanges;
use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::column_order::ColumnOrder;
use nene_ledger_core::desktop_word::DesktopWord;
use nene_ledger_core::failure_save_word::FailureSaveWord;
use nene_ledger_core::language::Language;
use nene_ledger_core::line_ending::LineEnding;
use nene_ledger_core::plan_sink::PlanSink;
use nene_ledger_core::row_order::RowOrder;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;
use nene_ledger_scan::block_size::BlockSize;
use nene_ledger_scan::index_outcome::IndexOutcome;
use nene_ledger_scan::indexing::build_index;
use nene_ledger_scan::scan_failure::ScanFailure;
use nene_ledger_scan::source::Source;
use nene_ledger_scan::sparse_index::SparseIndex;
use nene_ledger_store::encoding::{encoded, first_unrepresentable_checked};
use nene_ledger_store::save_failure::SaveFailure;
use nene_ledger_store::save_job::SaveJob;
use nene_ledger_store::saving::{discard, save};
use nene_ledger_store::stamping::stamp_of;

use crate::failure_text;
use crate::open_failure::OpenFailure;
use crate::opening::guess_format;
use crate::reader::Reader;
use crate::scan_bytes::ScanBytes;
use crate::scan_lookup::ScanLookup;
use crate::write_destination::WriteDestination;

/// 保存できなかった理由。
#[derive(Debug)]
pub(crate) enum SavingFailure {
    /// 原本を開けない・読めない。
    Open(OpenFailure),
    /// 保存の計画を作れない（書き換えた行が無い・長すぎる・その方言で書けない値）。
    Plan(SavePlanFailure<ScanFailure>),
    /// 書けない・置き換えられない。
    Save(SaveFailure),
    /// 原本のファイルが無い新しい表（ADR 0028）。
    Untitled,
}

impl From<OpenFailure> for SavingFailure {
    fn from(failure: OpenFailure) -> Self {
        Self::Open(failure)
    }
}

/// `path` を判別した読み方で開き、セルの書き換え `edits` を重ねて保存する。
///
/// 書き換えが無ければ、原本の全体を写して置き換える（`--resave`・KEEP-02 の実測）。置き換えに失敗したら、
/// 途中で止まった（`Interrupted`）とき以外は一時ファイルを消す（再試行を尋ねる画面はまだ無い）。
pub(crate) fn save_edited(path: &Path, edits: &CellEdits) -> Result<(), SavingFailure> {
    let rows = RowOrder::whole();
    // 🔴 印は開く前に取る。開いた後で変わっていれば、保存の前に違いが分かる（FILE-01）。
    let opened = stamp_of(path).map_err(|kind| SavingFailure::Save(SaveFailure::Target(kind)))?;
    let source = Source::open(path).map_err(OpenFailure::from)?;
    let format = guess_format(&source)?.format();
    let index = if edits.is_empty() {
        SparseIndex::empty()
    } else {
        finished_index(&source, format)?
    };
    let mut lookup = ScanLookup::new(&source, &index, format);
    // 端末からの保存は行を足し消ししないので、足した行の書き方は使わない。
    let columns = ColumnOrder::whole();
    let changes = TableChanges::new(
        (&rows, &columns),
        edits,
        AddedRowShape::new(1, LineEnding::CrLf),
    );
    let plan = save_plan(changes, &mut lookup, source.len(), format.dialect())
        .map_err(SavingFailure::Plan)?;
    let mut bytes = ScanBytes::new(source.try_clone().map_err(OpenFailure::from)?);
    let saved = save_with_os(path, (&plan, format, opened), &mut bytes);
    if let Err(SaveFailure::Replace { failure, temporary }) = &saved
        && *failure != ReplaceFailure::Interrupted
    {
        discard(temporary);
    }
    saved.map_err(SavingFailure::Save)
}

/// 窓の保存（Ctrl+S・ADR 0026 の決定 6）を始める。文字コード検査・計画・書込みと置換は裏の仕事。
/// 比べる印は、読み手が開く前に取ったもの（開いた後の外からの変更を見つける・FILE-01）。
pub(crate) fn start_saving(
    changes: TableChanges<'_>,
    reader: &Reader,
    roundtrip_confirmed: bool,
) -> Result<SaveJob, SavingFailure> {
    let Some(path) = reader.path() else {
        return Err(SavingFailure::Untitled);
    };
    let opened = source_unchanged(reader)?.ok_or(SavingFailure::Untitled)?;
    // 保存先が原本なので、原本の変化は保存先の印で store が見つける。
    let bytes = ScanBytes::new(reader.source_copy().map_err(OpenFailure::from)?);
    spawn_saving(
        changes,
        reader,
        (path, SaveTarget::Existing(opened), roundtrip_confirmed),
        bytes,
    )
}

/// 名前を付けて保存（ADR 0028 の決定 5）を始める。保存先 `target` が既にあれば、今の印と比べてから置き換える
/// （上書きは呼ぶ側が確かめてある：Windows は OS の画面、X11 はパレットの欄）。無ければ作る。元のファイルは変えない。
pub(crate) fn start_saving_as(
    changes: TableChanges<'_>,
    reader: &Reader,
    destination: &WriteDestination,
) -> Result<SaveJob, SavingFailure> {
    let target = destination.path();
    let expected = destination.expected();
    if source_unchanged(reader).is_err() && crate::file_locations::same_file(reader.path(), target)
    {
        return Err(SavingFailure::Save(SaveFailure::ChangedOutside));
    }
    let bytes = retained_bytes(reader)?;
    spawn_saving(
        changes,
        reader,
        (target, expected, destination.roundtrip_confirmed()),
        bytes,
    )
}

/// 開いたままの原本が変わっていなければ、その口と保存完了直前のガードを返す。
fn retained_bytes(reader: &Reader) -> Result<ScanBytes, SavingFailure> {
    let source = reader.source_copy().map_err(OpenFailure::from)?;
    let Some(opened) = reader.opened() else {
        return if reader.path().is_none() {
            Ok(ScanBytes::new(source))
        } else {
            Err(SavingFailure::Save(SaveFailure::ChangedOutside))
        };
    };
    let mut bytes = ScanBytes::retained(source, opened);
    if !bytes.unchanged() {
        return Err(SavingFailure::Save(SaveFailure::ChangedOutside));
    }
    Ok(bytes)
}

/// 外部変更後でも、開いたままの古い原本から別名保存を始められるか。
pub(crate) fn can_rescue(reader: &Reader) -> bool {
    reader.path().is_some() && retained_bytes(reader).is_ok()
}

/// 原本のファイルが、開く前に取った印のままか。原本の無い新しい表は `None`。計画は原本の今の中身を読むので、
/// 外から変わっていれば計画より先に止める（行が無いと言うより正しい理由）。書く前と置き換えの直前にも store が確かめる
/// （ADR 0025）。
pub(crate) fn source_unchanged(reader: &Reader) -> Result<Option<FileStamp>, SavingFailure> {
    let Some(path) = reader.path() else {
        return Ok(None);
    };
    let opened = reader
        .opened()
        .ok_or(SavingFailure::Save(SaveFailure::Target(
            std::io::ErrorKind::NotFound,
        )))?;
    if stamp_of(path).ok() != Some(opened) {
        return Err(SavingFailure::Save(SaveFailure::ChangedOutside));
    }
    Ok(Some(opened))
}

/// 裏で、計画を作りながら `target` へ書く仕事を始める（`expected` は保存先の書く前の様子）。計画は記憶に持たず、
/// 一時ファイルに直に書く（GitHub Issue #130・列を足し消しした巨大な表でも記憶が増えず、画面も止まらない）。
/// 差分（行と列の並び・セルの書き換え）と索引は写して裏へ渡す。表せない字は、書く前に書き換えた値で確かめる（SAVE-04）。
pub(crate) fn spawn_saving(
    changes: TableChanges<'_>,
    reader: &Reader,
    (target, expected, confirmed): (&Path, SaveTarget, bool),
    bytes: ScanBytes,
) -> Result<SaveJob, SavingFailure> {
    let format = reader.format();
    let (rows, columns, mut edits, shape) = (
        changes.order().clone(),
        changes.columns().clone(),
        changes.edits().clone(),
        changes.shape(),
    );
    let (source, index, length) = (
        reader.source_copy().map_err(OpenFailure::from)?,
        reader.index_copy(),
        reader.source_length(),
    );
    let prepare = move |checking_stopped: &dyn Fn() -> bool| {
        let inspected = TableChanges::new((&rows, &columns), &edits, shape);
        inspect_saving(
            inspected,
            (&source, &index, format),
            confirmed,
            checking_stopped,
        )?;
        Ok(move |sink: &mut dyn PlanSink, stopped: &dyn Fn() -> bool| {
            let mut lookup =
                ScanLookup::stoppable(&source, (&index, format), stopped).for_order(&rows, false);
            crate::prepared_edits::prepare(
                &mut edits,
                &mut lookup,
                (&rows, &columns),
                (format, shape, stopped),
            )?;
            let protected = crate::prepared_edits::protect_prefix(
                &mut edits,
                &mut lookup,
                (&rows, &columns),
                format,
            )?;
            let owned = TableChanges::new((&rows, &columns), &edits, shape);
            write_plan(owned, &mut lookup, (length, format.dialect()), sink)
                .map_err(|failure| SaveFailure::Unplannable(format!("{failure:?}")))?;
            if let Some((row, column)) = protected {
                edits.clear(row, column);
            }
            Ok(edits)
        })
    };
    #[cfg(windows)]
    let replacing = nene_ledger_adapters_windows::file_replacing::FileReplacing;
    #[cfg(not(windows))]
    let replacing = nene_ledger_store::rename_replacing::RenameReplacing;
    SaveJob::spawn_prepared(
        target.to_path_buf(),
        (format.encoding(), expected),
        (bytes, replacing, prepare),
        reader.wakeup(),
    )
    .map_err(SavingFailure::Save)
}

/// 列規則のある表では原本の書き換えも含め、問題一覧と同じ値を検査する。
fn inspect_saving(
    changes: TableChanges<'_>,
    (source, index, format): (&Source, &SparseIndex, TextFormat),
    confirmed: bool,
    stopped: &dyn Fn() -> bool,
) -> Result<(), SaveFailure> {
    use nene_ledger_core::shift_jis_roundtrip::first_risk_in_checked;
    let encoding = format.encoding();
    if changes.edits().transformed_columns().next().is_none() {
        return inspect_edits(&changes, encoding, (confirmed, stopped));
    }
    if stopped() {
        return Err(SaveFailure::Cancelled);
    }
    if !matches!(
        encoding,
        TextEncoding::JisShift
            | TextEncoding::ShiftJis
            | TextEncoding::EucJp
            | TextEncoding::Windows1252
    ) {
        return Ok(());
    }
    let mut lookup =
        ScanLookup::stoppable(source, (index, format), stopped).for_order(changes.order(), false);
    let mut found = nene_ledger_application::export_findings::ExportFindings::none();
    let invalid = std::cell::Cell::new(None);
    let status = nene_ledger_application::save_planning::visit_written(
        changes,
        (&mut lookup, format.dialect()),
        &|| stopped() || invalid.get().is_some(),
        |row, column, text| {
            if let ControlFlow::Continue(Some(ch)) =
                first_unrepresentable_checked(text, encoding, stopped)
            {
                invalid.set(Some(ch));
            } else if !confirmed
                && let ControlFlow::Continue(Some(_)) =
                    first_risk_in_checked(text, encoding, stopped)
            {
                found.add_roundtrip(row, column);
            }
        },
    );
    if let Some(ch) = invalid.get() {
        return Err(SaveFailure::Unrepresentable(ch.to_string()));
    }
    if stopped() {
        return Err(SaveFailure::Cancelled);
    }
    status.map_err(|failure| SaveFailure::Unplannable(format!("{failure:?}")))?;
    if let Some((row, column)) = found.roundtrip_first() {
        return Err(SaveFailure::RoundtripCells {
            count: found.roundtrip_count(),
            row,
            column,
        });
    }
    Ok(())
}

/// 書き換えた値が、すべて文字コード `encoding` で表せるか（書く前に止める・ADR 0025・SAVE-04）。写す区間は原本の
/// バイト列のままで、区切りと引用符と改行は ASCII なので、確かめるのは書き換えた値だけでよい。
/// 消した行と列（行と列の並びに無い）の書き換えは書かないので見ない（Undo のために差分には残っている・レビューで見つけた）。
fn representable(
    changes: &TableChanges<'_>,
    encoding: TextEncoding,
    stopped: &dyn Fn() -> bool,
) -> Result<(), SaveFailure> {
    for item in changes.edits_in_table_checked(stopped) {
        let value = match item {
            ControlFlow::Continue((_, _, value)) => value,
            ControlFlow::Break(()) => return Err(SaveFailure::Cancelled),
        };
        if let CellValue::Text(text) = value {
            match first_unrepresentable_checked(text, encoding, stopped) {
                ControlFlow::Break(()) => return Err(SaveFailure::Cancelled),
                ControlFlow::Continue(Some(character)) => {
                    return Err(SaveFailure::Unrepresentable(character.to_string()));
                }
                ControlFlow::Continue(None) => {}
            }
        }
    }
    Ok(())
}

/// 表せない値を先に拒み、明示確認のない往復注意を背景の書込み開始前に返す。
fn inspect_edits(
    changes: &TableChanges<'_>,
    encoding: TextEncoding,
    (confirmed, stopped): (bool, &dyn Fn() -> bool),
) -> Result<(), SaveFailure> {
    representable(changes, encoding, stopped)?;
    if !confirmed {
        let ControlFlow::Continue(found) = changes.roundtrip_findings_checked(encoding, stopped)
        else {
            return Err(SaveFailure::Cancelled);
        };
        if let Some((row, column)) = found.roundtrip_first() {
            return Err(SaveFailure::RoundtripCells {
                count: found.roundtrip_count(),
                row,
                column,
            });
        }
    }
    if stopped() {
        return Err(SaveFailure::Cancelled);
    }
    Ok(())
}

/// 書き出す先の初めの名前：`元の名前-書き出し.<拡張子>`（ADR 0036 の決定 2）。新しい表は `無題-書き出し.<拡張子>`。
fn export_name(current: Option<&Path>, extension: &str, language: Language) -> String {
    let stem = current.and_then(Path::file_stem).map_or_else(
        || String::from(desktop(language, DesktopWord::Untitled)),
        |stem| stem.to_string_lossy().into_owned(),
    );
    let suffix = desktop(language, DesktopWord::ExportSuffix);
    format!("{stem}-{suffix}.{extension}")
}

/// OS の画面に渡す語とまだファイルの無い表の名前を、言語 `language` の文言の表から引く。
fn desktop(language: Language, word: DesktopWord) -> &'static str {
    wording::text(language, Word::Desktop(word))
}

/// 新しい表を保存するときの、初めのファイルの名前（`無題.csv`）。
fn untitled_file(language: Language) -> String {
    format!("{}.csv", desktop(language, DesktopWord::Untitled))
}

/// 書き出す先を選ぶ画面の初め（Windows）：今のファイルのフォルダと、書き出しの名前。
#[cfg(windows)]
pub(crate) fn suggested_export_target<'path>(
    current: Option<&'path Path>,
    extension: &str,
    language: Language,
) -> (Option<&'path Path>, String) {
    (
        current.and_then(Path::parent),
        export_name(current, extension, language),
    )
}

/// 書き出す先を打つ欄の初め（X11）：今のファイルのフォルダの絶対の道筋と、書き出しの名前。
#[cfg(not(windows))]
pub(crate) fn suggested_export_entry(
    current: Option<&Path>,
    extension: &str,
    language: Language,
) -> String {
    nene_ledger_store::locating::folder_of(current)
        .join(export_name(current, extension, language))
        .to_string_lossy()
        .into_owned()
}

/// 書き出せなかった理由の知らせと、表せない字のある最初のセル（表の行の位置・列の位置）。`encoding` は選んだ文字コード。
pub(crate) fn export_notice_of(
    failure: &SavingFailure,
    encoding: TextEncoding,
) -> (ExportNotice, Option<(u64, usize)>) {
    if let SavingFailure::Save(SaveFailure::UnrepresentableCells { count, row, column }) = failure {
        let notice = ExportNotice::Unrepresentable {
            encoding,
            cells: *count,
        };
        return (notice, Some((*row, *column)));
    }
    if matches!(failure, SavingFailure::Save(SaveFailure::SameAsSource)) {
        return (ExportNotice::SameFile, None);
    }
    (ExportNotice::Failed(problem_of(failure, encoding)), None)
}

/// 名前を付けて保存の画面の初め（Windows）：今のファイルのフォルダと名前。新しい表はフォルダ無しと `無題.csv`。
#[cfg(windows)]
pub(crate) fn suggested_target(
    current: Option<&Path>,
    language: Language,
) -> (Option<&Path>, String) {
    let folder = current.and_then(Path::parent);
    let name = current.and_then(Path::file_name).map_or_else(
        || untitled_file(language),
        |name| name.to_string_lossy().into_owned(),
    );
    (folder, name)
}

/// 名前を付けて保存の欄の初め（X11）：今のファイルのフォルダの絶対の道筋と区切り。新しい表は今の作業のフォルダ。
#[cfg(not(windows))]
pub(crate) fn suggested_entry(current: Option<&Path>, language: Language) -> String {
    let folder = nene_ledger_store::locating::folder_of(current);
    let mut entry = folder.to_string_lossy().into_owned();
    if !entry.ends_with(std::path::MAIN_SEPARATOR) {
        entry.push(std::path::MAIN_SEPARATOR);
    }
    if current.is_none() {
        entry.push_str(&untitled_file(language));
    }
    entry
}

/// 保存できなかった理由のうち、状態の行で示すもの。
pub(crate) fn problem_of(failure: &SavingFailure, encoding: TextEncoding) -> SaveProblem {
    match failure {
        SavingFailure::Open(_)
        | SavingFailure::Plan(_)
        | SavingFailure::Save(SaveFailure::Unplannable(_)) => SaveProblem::Unplannable,
        SavingFailure::Untitled => SaveProblem::Untitled,
        SavingFailure::Save(
            SaveFailure::ChangedOutside
            | SaveFailure::SourceShrank
            | SaveFailure::Replace {
                failure: ReplaceFailure::ChangedOutside,
                ..
            },
        ) => SaveProblem::ChangedOutside,
        SavingFailure::Save(
            SaveFailure::Blocked(ReplaceFailure::Interrupted)
            | SaveFailure::Replace {
                failure: ReplaceFailure::Interrupted,
                ..
            },
        ) => SaveProblem::Interrupted,
        SavingFailure::Save(SaveFailure::HardLinked(_) | SaveFailure::Replace {
            failure: ReplaceFailure::HardLinked(_), ..
        }) => SaveProblem::HardLinked,
        SavingFailure::Save(SaveFailure::Blocked(_) | SaveFailure::Replace { .. }) => {
            SaveProblem::Locked
        }
        SavingFailure::Save(SaveFailure::Unrepresentable(text)) => {
            nene_ledger_store::encoding::first_unrepresentable(text, encoding)
                .map_or(SaveProblem::Other, SaveProblem::Unrepresentable)
        }
        SavingFailure::Save(SaveFailure::NoSpace { needed, free }) => SaveProblem::NoSpace {
            needed: *needed,
            free: *free,
        },
        SavingFailure::Save(SaveFailure::Cancelled) => SaveProblem::Cancelled,
        SavingFailure::Save(
            SaveFailure::Target(_)
            | SaveFailure::Write(_)
            | SaveFailure::Read(_)
            | SaveFailure::Spawn(_)
            | SaveFailure::Panicked
            // 書き出しだけの失敗。知らせは `export_notice_of` が先に分ける（ここへは来ない）。
            | SaveFailure::UnrepresentableCells { .. }
            | SaveFailure::RoundtripCells { .. }
            | SaveFailure::SameAsSource,
        ) => SaveProblem::Other,
    }
}

/// 保存できなかった理由の文（端末とメッセージの窓に出す）。言語 `language` の文言の表から引く（ADR 0011）。
pub(crate) fn describe(failure: &SavingFailure, language: Language) -> String {
    let (word, arguments) = described(failure);
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    failure_text::save(language, word, &arguments)
}

/// 保存できなかった理由の語と、型紙の穴に入れる中身。
fn described(failure: &SavingFailure) -> (FailureSaveWord, Vec<String>) {
    match failure {
        SavingFailure::Open(OpenFailure::Scan(scan)) => {
            (FailureSaveWord::SourceUnreadable, vec![format!("{scan:?}")])
        }
        SavingFailure::Open(OpenFailure::Write(error)) => {
            (FailureSaveWord::WriteFailed, vec![error.to_string()])
        }
        SavingFailure::Plan(plan) => (FailureSaveWord::PlanFailed, vec![format!("{plan:?}")]),
        SavingFailure::Untitled => (FailureSaveWord::NoFileYet, Vec::new()),
        SavingFailure::Save(save) => described_save(save),
    }
}

/// 保存の手順の失敗の語と、型紙の穴に入れる中身。
fn described_save(failure: &SaveFailure) -> (FailureSaveWord, Vec<String>) {
    match failure {
        SaveFailure::Unplannable(plan) => (FailureSaveWord::PlanFailed, vec![plan.clone()]),
        SaveFailure::Unrepresentable(text) => {
            (FailureSaveWord::Unrepresentable, vec![text.clone()])
        }
        SaveFailure::Replace {
            failure: ReplaceFailure::Interrupted,
            temporary,
        } => (
            FailureSaveWord::ReplaceInterrupted,
            vec![temporary.display().to_string()],
        ),
        SaveFailure::Replace {
            failure: ReplaceFailure::ChangedOutside,
            ..
        }
        | SaveFailure::ChangedOutside => (FailureSaveWord::ChangedOutside, Vec::new()),
        SaveFailure::Replace { failure, .. } => {
            (FailureSaveWord::ReplaceFailed, vec![format!("{failure:?}")])
        }
        SaveFailure::Blocked(_) => (FailureSaveWord::Blocked, Vec::new()),
        SaveFailure::Cancelled => (FailureSaveWord::Cancelled, Vec::new()),
        SaveFailure::NoSpace { needed, free } => (
            FailureSaveWord::NoSpace,
            vec![needed.to_string(), free.to_string()],
        ),
        SaveFailure::UnrepresentableCells { count, row, column } => (
            FailureSaveWord::UnrepresentableCells,
            vec![
                count.to_string(),
                row.saturating_add(1).to_string(),
                column.saturating_add(1).to_string(),
            ],
        ),
        SaveFailure::SameAsSource => (FailureSaveWord::SameAsSource, Vec::new()),
        SaveFailure::RoundtripCells { .. }
        | SaveFailure::Target(_)
        | SaveFailure::HardLinked(_)
        | SaveFailure::Write(_)
        | SaveFailure::Read(_)
        | SaveFailure::SourceShrank
        | SaveFailure::Spawn(_)
        | SaveFailure::Panicked => (FailureSaveWord::Other, vec![format!("{failure:?}")]),
    }
}

/// 索引を作り終える（中止を求めない）。
fn finished_index(source: &Source, format: TextFormat) -> Result<SparseIndex, OpenFailure> {
    let outcome = build_index(source, format, BlockSize::MEBIBYTE, |_| {
        ControlFlow::Continue(())
    })?;
    Ok(match outcome {
        IndexOutcome::Finished(index) => index,
        // 中止を求めないので来ないが、来ても目印の無い索引で先頭から切り進めれば同じ結果になる。
        IndexOutcome::Cancelled => SparseIndex::empty(),
    })
}

/// OS の置き換え（Linux は `rename`・Windows は `ReplaceFileW`・施主の判断 1）で保存する。
fn save_with_os(
    path: &Path,
    (plan, format, opened): (
        &nene_ledger_core::save_plan::SavePlan,
        TextFormat,
        FileStamp,
    ),
    bytes: &mut ScanBytes,
) -> Result<(), SaveFailure> {
    #[cfg(windows)]
    let replacing = nene_ledger_adapters_windows::file_replacing::FileReplacing;
    #[cfg(not(windows))]
    let replacing = nene_ledger_store::rename_replacing::RenameReplacing;
    save(
        path,
        (plan, format.encoding(), SaveTarget::Existing(opened)),
        bytes,
        &replacing,
    )
    .map(|_stamp| ())
}

/// 編集値を、正典の符号化と表示用復号で読み戻した文字へ写し、変化したかを返す（引用の前に使う）。
/// Unicodeは値を保つ。削除済み行などの書かれていない符号化不能値は触らない。
pub(crate) fn normalize_saved_value(value: &mut String, encoding: TextEncoding) -> bool {
    match encoding {
        TextEncoding::Utf8
        | TextEncoding::Utf8WithBom
        | TextEncoding::Utf16Le
        | TextEncoding::Utf16LeWithBom
        | TextEncoding::Utf16Be
        | TextEncoding::Utf16BeWithBom => return false,
        TextEncoding::JisShift
        | TextEncoding::ShiftJis
        | TextEncoding::EucJp
        | TextEncoding::Windows1252 => {}
    }
    let Some(bytes) = encoded(value, encoding) else {
        return false;
    };
    let decoded = nene_ledger_scan::decoding::decode(encoding, &bytes);
    let changed = decoded.text() != value;
    if changed {
        value.clear();
        value.push_str(decoded.text());
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_core::cell_value::CellValue;
    use nene_ledger_core::column_id::ColumnId;
    use nene_ledger_core::row_id::RowId;
    use std::path::PathBuf;

    fn fixture(name: &str, contents: &[u8]) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("nene-ledger-app-saving-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join(name);
        std::fs::write(&path, contents).unwrap();
        path
    }

    fn text(value: &str) -> CellValue {
        CellValue::Text(String::from(value))
    }

    /// 書き出す先の初めの名前は `元の名前-書き出し.<拡張子>`。新しい表は `無題-書き出し`（ADR 0036 の決定 2）。
    #[test]
    fn a_save_failure_is_described_in_the_display_language() {
        // 失敗の文は文言の表から引く（ADR 0011）。開発者向けの中身は末尾の括弧に入り、数は型紙の穴に入る。
        let space = SavingFailure::Save(SaveFailure::NoSpace {
            needed: 1_517_794,
            free: 577_536,
        });
        assert_eq!(
            describe(&space, Language::Japanese),
            "保存先の空きが足りないので、保存しませんでした（必要 1517794 バイト・空き 577536 バイト）。ファイルは元のままです"
        );
        let english = describe(&space, Language::English);
        assert!(
            english.contains("needed 1517794 bytes") && english.contains("free 577536 bytes"),
            "{english}"
        );
        let cells = SavingFailure::Save(SaveFailure::UnrepresentableCells {
            count: 3,
            row: 4,
            column: 1,
        });
        assert!(describe(&cells, Language::English).ends_with("(first: row 5, column 2)"));
        let plan = SavingFailure::Save(SaveFailure::Unplannable(String::from("MissingRecord")));
        for language in Language::ALL {
            let shown = describe(&plan, language);
            assert!(shown.contains("MissingRecord"), "{language:?} {shown}");
            assert!(!shown.contains('{'), "{language:?} {shown}");
        }
        // 日本語でない画面に、日本語の文が出ない。
        let untitled = describe(&SavingFailure::Untitled, Language::Spanish);
        assert!(!untitled.contains("ファイル"), "{untitled}");
    }

    #[test]
    fn the_export_name_keeps_the_stem_and_takes_the_chosen_extension() {
        assert_eq!(
            export_name(
                Some(Path::new("/srv/data/売上.2026.csv")),
                "tsv",
                Language::Japanese
            ),
            "売上.2026-書き出し.tsv"
        );
        assert_eq!(
            export_name(None, "csv", Language::Japanese),
            "無題-書き出し.csv"
        );
        assert_eq!(
            export_name(None, "csv", Language::English),
            "Untitled-export.csv"
        );
    }

    /// 書き出しだけの失敗は、書き出しの知らせに分ける。表せない字のあるセルは、数と最初の所を渡す。
    #[test]
    fn export_failures_become_export_notices() {
        let cells = SavingFailure::Save(SaveFailure::UnrepresentableCells {
            count: 3,
            row: 7,
            column: 2,
        });
        assert_eq!(
            export_notice_of(&cells, TextEncoding::EucJp),
            (
                ExportNotice::Unrepresentable {
                    encoding: TextEncoding::EucJp,
                    cells: 3
                },
                Some((7, 2))
            )
        );
        let same = SavingFailure::Save(SaveFailure::SameAsSource);
        assert_eq!(
            export_notice_of(&same, TextEncoding::Utf8),
            (ExportNotice::SameFile, None)
        );
        let cancelled = SavingFailure::Save(SaveFailure::Cancelled);
        assert_eq!(
            export_notice_of(&cancelled, TextEncoding::Utf8),
            (ExportNotice::Failed(SaveProblem::Cancelled), None)
        );
    }

    struct RescueWakeup;
    impl nene_ledger_application::wakeup::Wakeup for RescueWakeup {
        fn wake(&self) {}
    }

    fn rescue_reader(name: &str) -> (std::path::PathBuf, Reader) {
        let folder =
            std::env::temp_dir().join(format!("nene-ledger-rescue-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join(format!("{name}.csv"));
        std::fs::write(&path, b"id,name\r\n1,\"old\"\r\n2,keep\r\n").unwrap();
        let path = std::fs::canonicalize(path).unwrap();
        open_fixture(path, TextEncoding::Utf8)
    }

    fn open_fixture(path: PathBuf, encoding: TextEncoding) -> (PathBuf, Reader) {
        let reader = Reader::new(
            (
                Source::open(&path).unwrap(),
                Some(path.clone()),
                Some(stamp_of(&path).unwrap()),
            ),
            TextFormat::new(encoding, nene_ledger_core::dialect::Dialect::rfc4180()),
            std::sync::Arc::new(RescueWakeup),
        );
        (path, reader)
    }

    #[test]
    fn unsafe_leading_feff_does_not_replace_the_original() {
        use nene_ledger_core::delimiter::Delimiter;
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::quoting::Quoting;
        for (quoting, tail) in [
            (Quoting::Plain, b'x'),
            (Quoting::Backslash, b'x'),
            (Quoting::Doubled, 0xff),
        ] {
            let mut input = b"id\n\xef\xbb\xbf".to_vec();
            input.push(tail);
            let path = fixture(&format!("unsafe-{quoting:?}.csv"), &input);
            let path = std::fs::canonicalize(path).unwrap();
            let dialect = Dialect::new(Delimiter::new(b',').unwrap(), quoting, b'"').unwrap();
            let reader = Reader::new(
                (
                    Source::open(&path).unwrap(),
                    Some(path.clone()),
                    Some(stamp_of(&path).unwrap()),
                ),
                TextFormat::new(TextEncoding::Utf8, dialect),
                std::sync::Arc::new(RescueWakeup),
            );
            let mut rows = RowOrder::whole();
            rows.remove(0, 1);
            let columns = ColumnOrder::whole();
            let edits = CellEdits::empty();
            let changes = TableChanges::new(
                (&rows, &columns),
                &edits,
                AddedRowShape::new(1, LineEnding::Lf),
            );
            let result = start_saving(changes, &reader, false).unwrap().wait();
            assert!(matches!(result, Err(SaveFailure::Unplannable(_))));
            assert_eq!(std::fs::read(path).unwrap(), input);
        }
    }

    fn moved_feff(encoding: TextEncoding, remove_column: bool) {
        let bytes = |text: &str| encoded(text, encoding).unwrap();
        let (mut rows, mut columns) = (RowOrder::whole(), ColumnOrder::whole());
        let (input, expected) = if remove_column {
            columns.remove(0, 1);
            ("x,\u{feff}東京,z\r\n1,2,3", "\"\u{feff}東京\",z\r\n2,3")
        } else {
            rows.remove(0, 1);
            ("x,y\r\n\u{feff}東京,z\r\n1,2", "\"\u{feff}東京\",z\r\n1,2")
        };
        let path = fixture(
            &format!("moved-{encoding:?}-{remove_column}.csv"),
            &bytes(input),
        );
        let (saved_path, reader) = open_fixture(std::fs::canonicalize(path).unwrap(), encoding);
        let edits = CellEdits::empty();
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::CrLf),
        );
        let result = start_saving(changes, &reader, false)
            .unwrap()
            .wait()
            .unwrap();
        assert!(result.into_parts().1.is_empty());
        assert_eq!(std::fs::read(saved_path).unwrap(), bytes(expected));
    }

    #[test]
    fn moving_feff_to_the_front_by_removing_a_row() {
        for encoding in [
            TextEncoding::Utf8,
            TextEncoding::Utf16Le,
            TextEncoding::Utf16Be,
        ] {
            moved_feff(encoding, false);
        }
    }

    #[test]
    fn moving_feff_to_the_front_by_removing_a_column() {
        for encoding in [
            TextEncoding::Utf8,
            TextEncoding::Utf16Le,
            TextEncoding::Utf16Be,
        ] {
            moved_feff(encoding, true);
        }
    }

    fn save_utf16_rows(encoding: TextEncoding, remove_column: bool) {
        let bytes = |value: &str| {
            let mut out = encoding.bom().to_vec();
            out.extend(nene_ledger_store::encoding::encoded(value, encoding).unwrap());
            out
        };
        let input = bytes("id,note,tail\r\n1,\"東\n京\",😀\n2,大阪,z\r3,京都,last");
        let path = fixture(&format!("wide-{encoding:?}-{remove_column}.csv"), &input);
        let (saved_path, reader) = open_fixture(std::fs::canonicalize(path).unwrap(), encoding);
        let mut columns = ColumnOrder::whole();
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), ColumnId::Source(0), text("一"));
        let (width, expected) = if remove_column {
            columns.remove(1, 1);
            (2, "id,tail\r\n一,😀\n2,z\r3,last")
        } else {
            edits.set(RowId::Source(2), ColumnId::Source(2), CellValue::Absent);
            (3, "id,note,tail\r\n一,\"東\n京\",😀\n2,大阪\r3,京都,last")
        };
        let rows = RowOrder::whole();
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(width, LineEnding::CrLf),
        );
        start_saving(changes, &reader, false)
            .unwrap()
            .wait()
            .unwrap();
        assert_eq!(
            std::fs::read(&saved_path).unwrap(),
            bytes(expected),
            "{encoding:?}"
        );
        drop(reader);
        std::fs::remove_file(saved_path).unwrap();
    }

    #[test]
    fn utf16_column_removal_keeps_mixed_terminators_le() {
        for encoding in [TextEncoding::Utf16Le, TextEncoding::Utf16LeWithBom] {
            save_utf16_rows(encoding, true);
        }
    }

    #[test]
    fn utf16_column_removal_keeps_mixed_terminators_be() {
        for encoding in [TextEncoding::Utf16Be, TextEncoding::Utf16BeWithBom] {
            save_utf16_rows(encoding, true);
        }
    }

    #[test]
    fn utf16_edit_and_trim_keep_mixed_terminators() {
        for encoding in [
            TextEncoding::Utf16Le,
            TextEncoding::Utf16LeWithBom,
            TextEncoding::Utf16Be,
            TextEncoding::Utf16BeWithBom,
        ] {
            save_utf16_rows(encoding, false);
        }
    }

    #[test]
    fn saving_long_rows_after_column_removal_keeps_every_prefix() {
        use std::fmt::Write as _;
        use std::io::Write;

        let path = fixture("long-rows.csv", b"id,note,tail\r\n");
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        let payload = "x".repeat(65_536);
        let mut expected = String::from("id,tail\r\n");
        for id in 1_i32..=129_i32 {
            let ending = if id == 129_i32 { "" } else { "\r\n" };
            write!(file, "{id},\"{payload}\n続き\",末尾{id}{ending}").unwrap();
            write!(expected, "{id},末尾{id}{ending}").unwrap();
        }
        drop(file);
        let (saved_path, reader) =
            open_fixture(std::fs::canonicalize(path).unwrap(), TextEncoding::Utf8);
        let mut columns = ColumnOrder::whole();
        columns.remove(1, 1);
        let rows = RowOrder::whole();
        let edits = CellEdits::empty();
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::CrLf),
        );
        start_saving(changes, &reader, false)
            .unwrap()
            .wait()
            .unwrap();
        assert_eq!(std::fs::read(&saved_path).unwrap(), expected.as_bytes());
        drop(reader);
        std::fs::remove_file(saved_path).unwrap();
    }

    #[test]
    fn saving_after_deleting_an_edited_added_column_keeps_visible_edits() {
        let (path, reader) = rescue_reader("removed-column");
        let mut columns = ColumnOrder::whole();
        let added = columns.insert(1, 1)[0];
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), added, text("😀"));
        edits.set(RowId::Source(2), ColumnId::Source(1), text("new"));
        columns.remove(1, 1);
        let rows = RowOrder::whole();
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::CrLf),
        );
        assert!(representable(&changes, TextEncoding::ShiftJis, &|| false).is_ok());
        start_saving(changes, &reader, false)
            .unwrap()
            .wait()
            .unwrap();
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"id,name\r\n1,\"old\"\r\n2,new\r\n"
        );
        drop(reader);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_batch_of_added_rows_saves_in_order_after_a_gap_and_move() {
        use std::fmt::Write;

        let (path, reader) = rescue_reader("added-batch");
        let mut rows = RowOrder::whole();
        let added = rows.insert(1, 4096);
        let mut edits = CellEdits::empty();
        for (index, row) in added.into_iter().enumerate() {
            edits.set(row, ColumnId::Source(0), text(&index.to_string()));
            edits.set(row, ColumnId::Source(1), text("値,列"));
        }
        rows.remove(2049, 1);
        let first = rows.remove(1, 1);
        rows.restore(4095, first);
        let columns = ColumnOrder::whole();
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::CrLf),
        );
        start_saving(changes, &reader, false)
            .unwrap()
            .wait()
            .unwrap();
        let mut expected = String::from("id,name\r\n");
        for number in (1..2048_usize).chain(2049..4096).chain([0]) {
            write!(expected, "{number},\"値,列\"\r\n").unwrap();
        }
        expected.push_str("1,\"old\"\r\n2,keep\r\n");
        assert_eq!(std::fs::read(&path).unwrap(), expected.as_bytes());
        drop(reader);
        std::fs::remove_file(path).unwrap();
    }

    fn replace_for_rescue(path: &Path) {
        use nene_ledger_application::replacing::Replacing;
        let replacement = path.with_extension("replacement");
        std::fs::write(&replacement, b"id,name\n9,external\n").unwrap();
        #[cfg(windows)]
        let replacing = nene_ledger_adapters_windows::file_replacing::FileReplacing;
        #[cfg(not(windows))]
        let replacing = nene_ledger_store::rename_replacing::RenameReplacing;
        replacing.replace(&replacement, path).unwrap();
    }

    fn rescue_job(reader: &Reader, target: &Path) -> Result<SaveJob, SavingFailure> {
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(1),
            ColumnId::Source(1),
            CellValue::Text(String::from("EDIT")),
        );
        let rows = RowOrder::whole();
        let columns = ColumnOrder::whole();
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::CrLf),
        );
        start_saving_as(
            changes,
            reader,
            &WriteDestination::new(target).map_err(SavingFailure::Save)?,
        )
    }

    #[test]
    fn rescue_after_replacement_reads_the_retained_source_and_keeps_the_new_original() {
        let (path, reader) = rescue_reader("replaced");
        let target = path.with_extension("rescued");
        drop(std::fs::remove_file(&target));
        replace_for_rescue(&path);
        assert!(can_rescue(&reader));
        rescue_job(&reader, &target).unwrap().wait().unwrap();
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"id,name\r\n1,\"EDIT\"\r\n2,keep\r\n"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"id,name\n9,external\n");
        assert!(matches!(
            rescue_job(&reader, &path),
            Err(SavingFailure::Save(SaveFailure::ChangedOutside))
        ));
        drop(reader);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn rescue_after_removal_uses_a_different_name_only() {
        let (path, reader) = rescue_reader("removed");
        let target = path.with_extension("rescued");
        drop(std::fs::remove_file(&target));
        std::fs::remove_file(&path).unwrap();
        assert!(can_rescue(&reader));
        assert!(matches!(
            rescue_job(&reader, &path),
            Err(SavingFailure::Save(SaveFailure::ChangedOutside))
        ));
        assert!(!path.exists());
        #[cfg(windows)]
        assert!(matches!(
            rescue_job(&reader, &path.with_file_name("REMOVED.CSV")),
            Err(SavingFailure::Save(SaveFailure::ChangedOutside))
        ));
        rescue_job(&reader, &target).unwrap().wait().unwrap();
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"id,name\r\n1,\"EDIT\"\r\n2,keep\r\n"
        );
        drop(reader);
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn rescue_refuses_an_original_rewritten_in_place() {
        let (path, reader) = rescue_reader("rewritten");
        let target = path.with_extension("rescued");
        drop(std::fs::remove_file(&target));
        std::fs::write(&path, b"lost original\n").unwrap();
        assert!(!can_rescue(&reader));
        assert!(matches!(
            rescue_job(&reader, &target),
            Err(SavingFailure::Save(SaveFailure::ChangedOutside))
        ));
        assert!(!target.exists());
        assert_eq!(std::fs::read(&path).unwrap(), b"lost original\n");
        drop(reader);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn rescue_refuses_a_change_during_writing_before_creating_the_target() {
        let (path, reader) = rescue_reader("during-write");
        let target = path.with_extension("rescued");
        drop(std::fs::remove_file(&target));
        let mut bytes = retained_bytes(&reader).unwrap();
        #[cfg(windows)]
        let replacing = nene_ledger_adapters_windows::file_replacing::FileReplacing;
        #[cfg(not(windows))]
        let replacing = nene_ledger_store::rename_replacing::RenameReplacing;
        let result = nene_ledger_store::saving::save_streamed(
            &target,
            (TextEncoding::Utf8, SaveTarget::Absent),
            (&mut bytes, &replacing),
            |sink| {
                sink.copy(0, reader.source_length());
                std::fs::write(&path, b"changed while saving\n").unwrap();
                Ok(())
            },
        );
        assert!(matches!(result, Err(SaveFailure::ChangedOutside)));
        assert!(!target.exists());
        drop(bytes);
        drop(reader);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn retry_after_external_change_reports_the_same_problem_as_initial_save() {
        let retry = SavingFailure::Save(SaveFailure::Replace {
            failure: ReplaceFailure::ChangedOutside,
            temporary: PathBuf::from("out.tmp"),
        });
        let initial = SavingFailure::Save(SaveFailure::ChangedOutside);
        assert_eq!(
            problem_of(&retry, TextEncoding::Utf8),
            SaveProblem::ChangedOutside
        );
        for language in Language::ALL {
            assert_eq!(describe(&retry, language), describe(&initial, language));
        }
    }

    #[test]
    fn hard_link_before_retry_preserves_the_temporary_file() {
        let path = fixture("linked-retry.csv", b"old");
        let temporary = fixture("linked-retry.tmp", b"new");
        let alias = path.with_extension("alias");
        std::fs::hard_link(&path, &alias).unwrap();
        #[cfg(windows)]
        let replacing = nene_ledger_adapters_windows::file_replacing::FileReplacing;
        #[cfg(not(windows))]
        let replacing = nene_ledger_store::rename_replacing::RenameReplacing;
        let failure =
            nene_ledger_store::saving::retry_replace(&replacing, temporary.clone(), &path)
                .unwrap_err();
        assert_eq!(
            failure,
            SaveFailure::Replace {
                failure: ReplaceFailure::HardLinked(2),
                temporary: temporary.clone()
            }
        );
        assert_eq!(
            problem_of(&SavingFailure::Save(failure), TextEncoding::Utf8),
            SaveProblem::HardLinked
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
        assert_eq!(std::fs::read(&alias).unwrap(), b"old");
        assert_eq!(std::fs::read(&temporary).unwrap(), b"new");
        std::fs::remove_file(alias).unwrap();
        nene_ledger_store::saving::retry_replace(&replacing, temporary, &path).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"new");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn hard_link_before_writing_preserves_both_names() {
        let original = b"id,name\r\n1,Tokyo\r\n";
        let path = fixture("linked-before.csv", original);
        let link = path.with_extension("alias");
        std::fs::hard_link(&path, &link).unwrap();
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), ColumnId::Source(1), text("Kyoto"));
        let result = save_edited(&path, &edits);
        assert!(matches!(
            result,
            Err(SavingFailure::Save(SaveFailure::HardLinked(2)))
        ));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert_eq!(std::fs::read(&link).unwrap(), original);
        std::fs::remove_file(link).unwrap();
        save_edited(&path, &edits).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"id,name\r\n1,Kyoto\r\n");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn hard_link_added_while_writing_preserves_both_names() {
        let original = b"a,b\r\n";
        let path = fixture("linked-during.csv", original);
        let link = path.with_extension("alias");
        let expected = SaveTarget::Existing(nene_ledger_store::stamping::stamp_of(&path).unwrap());
        let mut bytes = ScanBytes::new(nene_ledger_scan::source::Source::open(&path).unwrap());
        #[cfg(windows)]
        let replacing = nene_ledger_adapters_windows::file_replacing::FileReplacing;
        #[cfg(not(windows))]
        let replacing = nene_ledger_store::rename_replacing::RenameReplacing;
        let result = nene_ledger_store::saving::save_streamed(
            &path,
            (TextEncoding::Utf8, expected),
            (&mut bytes, &replacing),
            |sink| {
                sink.text("new");
                std::fs::hard_link(&path, &link)
                    .map_err(|error| SaveFailure::Write(error.kind()))?;
                Ok(())
            },
        );
        assert_eq!(result, Err(SaveFailure::HardLinked(2)));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert_eq!(std::fs::read(&link).unwrap(), original);
        drop(bytes);
        std::fs::remove_file(link).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn resaving_without_edits_keeps_every_byte() {
        let original = b"\xEF\xBB\xBFid,name\r\n0012,\"Sato, Taro\"\r\n0013,1-2\r\n".to_vec();
        let path = fixture("resave.csv", &original);
        save_edited(&path, &CellEdits::empty()).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), original);
    }

    #[test]
    fn one_rewritten_cell_changes_only_that_cell() {
        let original = b"\xEF\xBB\xBFid,name\r\n0012,\"Sato, Taro\"\r\n0013,1-2\r\n".to_vec();
        let path = fixture("edit.csv", &original);
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(2), ColumnId::Source(1), text("2026-11-05"));
        edits.set(RowId::Source(1), ColumnId::Source(1), text("Suzuki"));
        save_edited(&path, &edits).unwrap();
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"\xEF\xBB\xBFid,name\r\n0012,\"Suzuki\"\r\n0013,2026-11-05\r\n"
        );
    }

    /// 1 つのセルだけを直した保存は、ほかのバイトを変えない：BOM・末尾の区切り・引用符つきの空（`""`）と無しの空・
    /// 前後の空白・列の足りない行・引用の中の `""`・日付や先頭の 0 に見える値・最後の行の改行の無さ（KEEP-03・04・05・07・
    /// GitHub Issue #500）。合成ルートの保存の経路（判別 → 索引 → 計画 → 一時ファイル → 置き換え）を通すので、Windows の
    /// 上（`make test-windows`）では Windows の置き換えで確かめる。
    #[test]
    fn an_edited_cell_keeps_every_other_byte_of_a_tricky_file() {
        let original = b"\xEF\xBB\xBFa,b,c,\r\n 7 ,\"\",x,\r\n\" q \",,z,\r\n1,2\r\n0012,\"say \"\"hi\"\"\",2026-01-02,"
            .to_vec();
        let path = fixture("tricky.csv", &original);
        save_edited(&path, &CellEdits::empty()).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), original);
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), ColumnId::Source(2), text("Y"));
        save_edited(&path, &edits).unwrap();
        let expected = b"\xEF\xBB\xBFa,b,c,\r\n 7 ,\"\",Y,\r\n\" q \",,z,\r\n1,2\r\n0012,\"say \"\"hi\"\"\",2026-01-02,"
            .to_vec();
        assert_eq!(std::fs::read(&path).unwrap(), expected);
    }

    #[test]
    fn saving_leading_feff_keeps_the_value_without_adding_a_bom() {
        let path = fixture("leading-feff.csv", b"id,name\n1,A\n");
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(0), ColumnId::Source(0), text("\u{feff}番号"));
        edits.set(RowId::Source(1), ColumnId::Source(0), text("\u{feff}1"));
        save_edited(&path, &edits).unwrap();
        let expected = "\"\u{feff}番号\",name\n\u{feff}1,A\n";
        assert_eq!(std::fs::read(&path).unwrap(), expected.as_bytes());
        save_edited(&path, &CellEdits::empty()).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), expected.as_bytes());
    }

    #[test]
    fn transform_source_uses_shift_jis_and_keeps_unedited_bytes() {
        use nene_ledger_core::{
            column_transform::ColumnTransform, header_rows::HeaderRows, transform::Transform,
        };
        let path = fixture(
            "transform-sjis.csv",
            b"id,\x96\xbc\x91\x4f\r\n1,\x8d\xb2\x93\xa1abc\r\n",
        );
        let mut edits = CellEdits::empty();
        edits.push_transform(ColumnTransform {
            column: ColumnId::Source(1),
            header: Some(HeaderRows::single(0)),
            rule: Transform::Upper,
        });
        save_edited(&path, &edits).unwrap();
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"id,\x96\xbc\x91\x4f\r\n1,\x8d\xb2\x93\xa1ABC\r\n"
        );
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_shift_jis_file_is_saved_in_shift_jis() {
        // 「名前」「佐藤」（CP932）。
        let original = b"id,\x96\xbc\x91\x4f\r\n1,\x8d\xb2\x93\xa1\r\n".to_vec();
        let path = fixture("sjis.csv", &original);
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), ColumnId::Source(1), text("鈴木"));
        save_edited(&path, &edits).unwrap();
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"id,\x96\xbc\x91\x4f\r\n1,\x97\xe9\x96\xd8\r\n"
        );
        let mut emoji = CellEdits::empty();
        emoji.set(RowId::Source(1), ColumnId::Source(1), text("😀"));
        let refused = save_edited(&path, &emoji);
        assert!(matches!(
            refused,
            Err(SavingFailure::Save(SaveFailure::Unrepresentable(_)))
        ));
    }

    /// 新しい表（BOM だけの原本 ＋ 足した 1 行と 3 列）の保存の中身は、BOM 付きの UTF-8・CRLF・カンマで、
    /// 必要なときだけ引用する（ADR 0028 の決定 3・強制の 1 つ目）。
    #[test]
    fn a_blank_table_is_planned_as_utf8_with_a_bom_crlf_and_commas() {
        use nene_ledger_core::save_step::SaveStep;
        let summary = crate::opening::blank_summary();
        let format = summary.format();
        let source = crate::opening::blank_source();
        let mut rows = RowOrder::whole();
        let added_rows = rows.insert(0, 2);
        let mut columns = ColumnOrder::whole();
        let added = columns.insert(0, 3);
        let mut edits = CellEdits::empty();
        edits.set(added_rows[0], added[0], text("名前"));
        edits.set(added_rows[0], added[2], text("a,b"));
        edits.set(added_rows[1], added[1], text("0012"));
        let ending = summary
            .line_endings()
            .dominant()
            .unwrap_or(LineEnding::CrLf);
        let changes = TableChanges::new((&rows, &columns), &edits, AddedRowShape::new(3, ending));
        let index = SparseIndex::empty();
        let mut lookup = ScanLookup::new(&source, &index, format);
        let plan = save_plan(changes, &mut lookup, source.len(), format.dialect()).unwrap();
        let mut written = Vec::new();
        for step in plan.steps() {
            match step {
                SaveStep::Copy { offset, length } => {
                    let size = BlockSize::new(usize::try_from(*length).unwrap()).unwrap();
                    written.extend(source.read_block(*offset, size).unwrap());
                }
                SaveStep::Text(text) => written.extend_from_slice(text.as_bytes()),
            }
        }
        assert_eq!(written, "\u{FEFF}名前,,\"a,b\"\r\n,0012,\r\n".as_bytes());
    }

    /// 消した行の書き換えは書かないので、その文字コードで表せない字があっても保存を止めない（レビューで見つけた）。
    #[test]
    fn a_removed_row_with_an_unrepresentable_value_does_not_block_the_save() {
        let mut rows = RowOrder::whole();
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), ColumnId::Source(0), text("😀"));
        let columns = ColumnOrder::whole();
        let shape = AddedRowShape::new(1, LineEnding::CrLf);
        let blocked = TableChanges::new((&rows, &columns), &edits, shape);
        assert!(matches!(
            representable(&blocked, TextEncoding::ShiftJis, &|| false),
            Err(SaveFailure::Unrepresentable(_))
        ));
        let _gone = rows.remove(1, 1);
        let removed = TableChanges::new((&rows, &columns), &edits, shape);
        assert!(representable(&removed, TextEncoding::ShiftJis, &|| false).is_ok());
    }
    #[test]
    fn save_roundtrip_refuses_unencodable_uppercase_from_original() {
        use nene_ledger_core::{
            column_transform::ColumnTransform, dialect::Dialect, transform::Transform,
        };
        let source = Source::from_bytes(b"id,unit\n1,\xb5\n");
        let format = TextFormat::new(TextEncoding::Windows1252, Dialect::rfc4180());
        let index = finished_index(&source, format).unwrap();
        let rows = RowOrder::whole();
        let columns = ColumnOrder::whole();
        let mut edits = CellEdits::empty();
        edits.push_transform(ColumnTransform {
            column: ColumnId::Source(1),
            header: None,
            rule: Transform::Upper,
        });
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::Lf),
        );
        assert!(
            matches!(inspect_saving(changes,(&source,&index,format),true,&||false),Err(SaveFailure::Unrepresentable(ch)) if ch=="Μ")
        );
    }

    #[test]
    fn save_roundtrip_inspects_after_case_conversion() {
        use nene_ledger_core::{
            column_transform::ColumnTransform, dialect::Dialect, transform::Transform,
        };
        let source = Source::from_bytes(b"head\nabc\n");
        let format = TextFormat::new(TextEncoding::ShiftJis, Dialect::rfc4180());
        let index = finished_index(&source, format).unwrap();
        let rows = RowOrder::whole();
        let columns = ColumnOrder::whole();
        let column = ColumnId::Source(0);
        let mut edits = CellEdits::empty();
        edits.push_transform(ColumnTransform {
            column,
            header: None,
            rule: Transform::Upper,
        });
        let check = |current: &CellEdits, confirmed| {
            inspect_saving(
                TableChanges::new(
                    (&rows, &columns),
                    current,
                    AddedRowShape::new(1, LineEnding::Lf),
                ),
                (&source, &index, format),
                confirmed,
                &|| false,
            )
        };
        edits.set(RowId::Source(1), column, text("ß"));
        assert!(check(&edits, false).is_ok());
        edits.set(RowId::Source(1), column, text("a¥"));
        assert!(matches!(
            check(&edits, false),
            Err(SaveFailure::RoundtripCells {
                count: 1,
                row: 1,
                column: 0
            })
        ));
        assert!(check(&edits, true).is_ok());
        edits.set(RowId::Source(1), column, text("😀"));
        assert!(matches!(
            check(&edits, true),
            Err(SaveFailure::Unrepresentable(_))
        ));
    }

    #[test]
    fn save_roundtrip_counts_current_edited_cells_and_checks_unrepresentable_first() {
        let mut rows = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        let mut edits = CellEdits::empty();
        for (row, column, value) in [(0, 0, "¥¥"), (1, 0, "～"), (1, 1, "‾"), (2, 0, "safe")] {
            edits.set(RowId::Source(row), ColumnId::Source(column), text(value));
        }
        let added = rows.insert(2, 1)[0];
        edits.set(added, ColumnId::Source(0), text("¥"));
        edits.set(RowId::Source(2), ColumnId::Source(1), CellValue::Absent);
        let shape = AddedRowShape::new(2, LineEnding::CrLf);
        let check = |current_rows: &RowOrder, current_columns: &ColumnOrder, count| {
            let changes = TableChanges::new((current_rows, current_columns), &edits, shape);
            assert_eq!(
                changes
                    .roundtrip_findings(TextEncoding::ShiftJis)
                    .roundtrip_count(),
                count
            );
            assert!(inspect_edits(&changes, TextEncoding::Utf8, (false, &|| false)).is_ok());
            assert!(inspect_edits(&changes, TextEncoding::ShiftJis, (true, &|| false)).is_ok());
            assert!(
                matches!(inspect_edits(&changes, TextEncoding::ShiftJis, (false, &|| false)),
                Err(SaveFailure::RoundtripCells { count: found, .. }) if found == count)
            );
        };
        check(&rows, &columns, 4);
        columns.remove(1, 1);
        check(&rows, &columns, 3);
        rows.remove(1, 1);
        check(&rows, &columns, 2);
        edits.set(RowId::Source(0), ColumnId::Source(0), text("¥😀"));
        let changes = TableChanges::new((&rows, &columns), &edits, shape);
        for confirmed in [false, true] {
            assert!(matches!(
                inspect_edits(&changes, TextEncoding::ShiftJis, (confirmed, &|| false)),
                Err(SaveFailure::Unrepresentable(_))
            ));
        }
    }
    #[test]
    fn euc_jp_save_roundtrip_counts_edits_and_checks_unrepresentable_first() {
        let mut rows = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        let mut edits = CellEdits::empty();
        for (row, column, value) in [(0, 0, "¥¥"), (1, 0, "−"), (1, 1, "‾"), (2, 0, "safe")] {
            edits.set(RowId::Source(row), ColumnId::Source(column), text(value));
        }
        let added = rows.insert(2, 1)[0];
        edits.set(added, ColumnId::Source(0), text("¥"));
        edits.set(RowId::Source(2), ColumnId::Source(1), CellValue::Absent);
        let shape = AddedRowShape::new(2, LineEnding::CrLf);
        let check = |current_rows: &RowOrder, current_columns: &ColumnOrder, count| {
            let changes = TableChanges::new((current_rows, current_columns), &edits, shape);
            assert_eq!(
                changes
                    .roundtrip_findings(TextEncoding::EucJp)
                    .roundtrip_count(),
                count
            );
            assert!(inspect_edits(&changes, TextEncoding::Utf8, (false, &|| false)).is_ok());
            assert!(inspect_edits(&changes, TextEncoding::EucJp, (true, &|| false)).is_ok());
            assert!(
                matches!(inspect_edits(&changes, TextEncoding::EucJp, (false, &|| false)),
                Err(SaveFailure::RoundtripCells { count: found, .. }) if found == count)
            );
        };
        check(&rows, &columns, 4);
        columns.remove(1, 1);
        check(&rows, &columns, 3);
        rows.remove(1, 1);
        check(&rows, &columns, 2);
        edits.set(RowId::Source(0), ColumnId::Source(0), text("¥😀"));
        let changes = TableChanges::new((&rows, &columns), &edits, shape);
        for confirmed in [false, true] {
            assert!(matches!(
                inspect_edits(&changes, TextEncoding::EucJp, (confirmed, &|| false)),
                Err(SaveFailure::Unrepresentable(_))
            ));
        }
    }
    #[test]
    fn background_checks_stop_while_skipping_deleted_edits() {
        let mut rows = RowOrder::whole();
        rows.remove(0, 1);
        let columns = ColumnOrder::whole();
        let mut edits = CellEdits::empty();
        for column in 0..3000 {
            edits.set(RowId::Source(0), ColumnId::Source(column), text("x"));
        }
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(1, LineEnding::Lf),
        );
        let calls = core::cell::Cell::new(0_usize);
        let stopped = || {
            calls.set(calls.get() + 1);
            calls.get() == 2
        };
        assert_eq!(
            inspect_edits(&changes, TextEncoding::ShiftJis, (false, &stopped)),
            Err(SaveFailure::Cancelled)
        );
        assert_eq!(calls.get(), 2);
        let risk_calls = core::cell::Cell::new(0_usize);
        let risk_stopped = || {
            risk_calls.set(risk_calls.get() + 1);
            risk_calls.get() == 3
        };
        assert_eq!(
            changes.roundtrip_findings_checked(TextEncoding::ShiftJis, &risk_stopped),
            ControlFlow::Break(())
        );
        assert_eq!(risk_calls.get(), 3);
    }

    #[test]
    fn background_checks_stop_inside_values_and_report_only_the_problem_character() {
        let rows = RowOrder::whole();
        let columns = ColumnOrder::whole();
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(0),
            ColumnId::Source(0),
            text(&format!("{}😀", "漢".repeat(32 * 1024))),
        );
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(1, LineEnding::Lf),
        );
        let calls = core::cell::Cell::new(0_u32);
        let stopped = || {
            calls.set(calls.get() + 1);
            calls.get() >= 4
        };
        assert_eq!(
            inspect_edits(&changes, TextEncoding::ShiftJis, (false, &stopped)),
            Err(SaveFailure::Cancelled)
        );
        assert_eq!(calls.get(), 4);
        assert_eq!(
            inspect_edits(&changes, TextEncoding::ShiftJis, (false, &|| false)),
            Err(SaveFailure::Unrepresentable(String::from("😀")))
        );
        let risk_calls = core::cell::Cell::new(0_u32);
        let risk_stopped = || {
            risk_calls.set(risk_calls.get() + 1);
            risk_calls.get() >= 4
        };
        assert_eq!(
            changes.roundtrip_findings_checked(TextEncoding::ShiftJis, &risk_stopped),
            ControlFlow::Break(())
        );
        assert_eq!(risk_calls.get(), 4);
    }
}
