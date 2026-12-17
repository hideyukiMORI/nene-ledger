//! まだ無い 2 つのファイル（と、頼まれたときは 3 つ目の実行の記録）を、全部を書き終えてから順に作る
//! （ADR 0053 の決定 6〜8・ADR 0054 の決定 1）。
//!
//! 1 つのファイルを作る手順（[`crate::saving`] の名前を付けて保存）と同じ確かめを、一時ファイルに当てる。
//! 2 つの一時ファイルを書いて同期し、記録があれば、2 つが実際に書いたバイト列の大きさと SHA-256 から記録を作って
//! 3 つ目の一時ファイルに書いて同期する。原本が変わっていないこと・やめていないこと・全部の保存先が無いことを
//! 確かめてから、1 つ目、2 つ目、記録の順に名前を変える。後のファイルがあれば、前のファイルもできている。

use std::fs::File;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use nene_ledger_application::replacing::Replacing;
use nene_ledger_application::source_bytes::SourceBytes;
use nene_ledger_core::plan_sink::PlanSink;
use nene_ledger_core::text_encoding::TextEncoding;

use crate::file_sink::FileSink;
use crate::pair_failure::PairFailure;
use crate::save_failure::SaveFailure;
use crate::saving::{discard, enough_space, source_unchanged, still_absent, sync_folder};
use crate::temporary_file::create_beside;

/// 名前を変える手（試験では途中を失敗させる）。
type Rename<'a> = &'a dyn Fn(&Path, &Path) -> std::io::Result<()>;

/// 書いたファイルの大きさ（バイト）と SHA-256（小文字の 16 進）。
pub type Written = (u64, String);

/// 書き先が文字列だけを書くときの原本（原本の区間を写さない）。
struct TextOnly;

impl SourceBytes for TextOnly {
    type Failure = ErrorKind;

    fn read_at(&mut self, _offset: u64, _buffer: &mut [u8]) -> Result<usize, ErrorKind> {
        Err(ErrorKind::InvalidInput)
    }
}

/// まだ無い 2 つのファイル `targets`（名前を付ける順）を、それぞれ文字コード `encodings` で作る。`produce` が 2 つの
/// 書き先へ文字列を渡す。`record` があれば、`trailer` が 2 つのファイルの実際の大きさと SHA-256（`targets` の順）から
/// 記録の全文を作り、UTF-8 で 3 つ目のファイルとして最後に作る（記録が無ければ `trailer` は呼ばず、何も測らない）。
/// `source` は、名前を付ける直前に原本が変わっていないかと、空きの見積もり（原本の大きさ・全部のファイルは同じ
/// ボリュームに置く）に使う。
///
/// - 書く前と名前を変える直前に、どれかの保存先があれば書かない（[`PairFailure::Exists`]）
/// - 名前を付ける前の失敗と取り消し（書いている途中の容量不足も）では、全部の一時ファイルを消し、何も残さない
/// - 1 つ目に名前を付けた後に失敗したら、名前を付けたファイルを消さずに知らせる（[`PairFailure::Incomplete`]）
///
/// 🔴 確かめてから名前を変えるまでの間に、ほかのアプリが同じ名前で作れば上書きする（ADR 0025 の判断 6・ADR 0053 の残る限界）。
///
/// # Errors
///
/// [`PairFailure`] のとおり。
pub fn save_pair<S, R, P, T>(
    (targets, record): ([&Path; 2], Option<&Path>),
    encodings: [TextEncoding; 2],
    (source, replacing): (&mut S, &R),
    (produce, trailer, stopped): (P, T, &dyn Fn() -> bool),
) -> Result<(), PairFailure>
where
    S: SourceBytes<Failure = ErrorKind>,
    R: Replacing<Location = Path>,
    P: FnOnce([&mut dyn PlanSink; 2]) -> Result<(), SaveFailure>,
    T: FnOnce([Written; 2]) -> Result<String, SaveFailure>,
{
    save_pair_with(
        (targets, record),
        encodings,
        (source, replacing, &crate::saving::name_created),
        (produce, trailer, stopped),
    )
}

/// まだ無いファイルのうち、既にある最初のものの道筋（書く前に知らせるため）。調べられなければ `None`。
#[must_use]
pub fn existing(targets: &[&Path]) -> Option<PathBuf> {
    targets
        .iter()
        .find(|target| std::fs::symlink_metadata(target).is_ok())
        .map(|target| target.to_path_buf())
}

/// [`save_pair`] の手順。名前を変える手 `rename` を受け取る。
fn save_pair_with<S, R, P, T>(
    (targets, record): ([&Path; 2], Option<&Path>),
    encodings: [TextEncoding; 2],
    (source, replacing, rename): (&mut S, &R, Rename<'_>),
    (produce, trailer, stopped): (P, T, &dyn Fn() -> bool),
) -> Result<(), PairFailure>
where
    S: SourceBytes<Failure = ErrorKind>,
    R: Replacing<Location = Path>,
    P: FnOnce([&mut dyn PlanSink; 2]) -> Result<(), SaveFailure>,
    T: FnOnce([Written; 2]) -> Result<String, SaveFailure>,
{
    let named: Vec<&Path> = targets.into_iter().chain(record).collect();
    let created = named
        .iter()
        .map(|target| resolved(target))
        .collect::<Result<Vec<PathBuf>, PairFailure>>()?;
    all_absent(&created, &named)?;
    let folder = created.first().and_then(|target| target.parent());
    enough_space(replacing, folder, source.size()).map_err(PairFailure::Before)?;
    let (pair, written) = write_both(&created, encodings, (produce, stopped), record.is_some())?;
    let mut temporaries = pair.to_vec();
    if let Some(written) = written {
        let text = trailer(written);
        let record_file = created
            .get(2)
            .ok_or(PairFailure::Before(SaveFailure::Target(
                ErrorKind::InvalidInput,
            )))
            .and_then(|target| write_record(target, text, stopped));
        match record_file {
            Ok(temporary) => temporaries.push(temporary),
            Err(failure) => {
                for temporary in &temporaries {
                    discard(temporary);
                }
                return Err(failure);
            }
        }
    }
    let checked = ready_to_name(source, stopped).and_then(|()| all_absent(&created, &named));
    if let Err(failure) = checked {
        for temporary in &temporaries {
            discard(temporary);
        }
        return Err(failure);
    }
    name_all(&temporaries, (&created, &named), rename)
}

/// 名前を付ける直前の確かめ：原本が変わっていない・やめていない。
fn ready_to_name<S: SourceBytes<Failure = ErrorKind>>(
    source: &mut S,
    stopped: &dyn Fn() -> bool,
) -> Result<(), PairFailure> {
    source_unchanged(source)
        .and_then(|()| {
            if stopped() {
                Err(SaveFailure::Cancelled)
            } else {
                Ok(())
            }
        })
        .map_err(PairFailure::Before)
}

/// 保存先 `target` の、フォルダを解いた道筋。
fn resolved(target: &Path) -> Result<PathBuf, PairFailure> {
    let name = target
        .file_name()
        .ok_or(PairFailure::Before(SaveFailure::Target(
            ErrorKind::InvalidInput,
        )))?;
    let folder = match target.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        Some(_) | None => Path::new("."),
    };
    let folder = std::fs::canonicalize(folder)
        .map_err(|error| PairFailure::Before(SaveFailure::Target(error.kind())))?;
    Ok(folder.join(name))
}

/// 全部の保存先がまだ無いか（リンクも数える）。知らせるのは、解いた道筋ではなく渡された `targets`
/// （Windows の解いた道筋は `\\?\` で始まり、人に見せる形ではない）。
fn all_absent(created: &[PathBuf], targets: &[&Path]) -> Result<(), PairFailure> {
    for (resolved_target, target) in created.iter().zip(targets) {
        match still_absent(resolved_target) {
            Ok(()) => {}
            Err(SaveFailure::ChangedOutside) => {
                return Err(PairFailure::Exists(target.to_path_buf()));
            }
            Err(failure) => return Err(PairFailure::Before(failure)),
        }
    }
    Ok(())
}

/// 2 つの一時ファイルを作り、`produce` の渡す文字列を書いて同期する。`measured` なら、書いたバイト列の大きさと
/// SHA-256 も返す。失敗したら両方を消す。
fn write_both<P>(
    created: &[PathBuf],
    encodings: [TextEncoding; 2],
    (produce, stopped): (P, &dyn Fn() -> bool),
    measured: bool,
) -> Result<([PathBuf; 2], Option<[Written; 2]>), PairFailure>
where
    P: FnOnce([&mut dyn PlanSink; 2]) -> Result<(), SaveFailure>,
{
    let write_failure = |kind| PairFailure::Before(SaveFailure::Write(kind));
    let [Some(first_target), Some(second_target)] = [created.first(), created.get(1)] else {
        return Err(write_failure(ErrorKind::InvalidInput));
    };
    let (first_file, first) = create_beside(first_target).map_err(write_failure)?;
    let (second_file, second) = create_beside(second_target).map_err(|kind| {
        discard(&first);
        write_failure(kind)
    })?;
    let written = write_files(
        [first_file, second_file],
        encodings,
        (produce, stopped),
        measured,
    );
    match written {
        Ok(written) => Ok(([first, second], written)),
        Err(failure) => {
            discard(&first);
            discard(&second);
            Err(PairFailure::Before(failure))
        }
    }
}

/// 2 つの書き先に書き、同期する。書き先の失敗（容量不足など）を、計画を作る側の結果より先に返す。
fn write_files<P>(
    [first_file, second_file]: [File; 2],
    [first_encoding, second_encoding]: [TextEncoding; 2],
    (produce, stopped): (P, &dyn Fn() -> bool),
    measured: bool,
) -> Result<Option<[Written; 2]>, SaveFailure>
where
    P: FnOnce([&mut dyn PlanSink; 2]) -> Result<(), SaveFailure>,
{
    let (mut first_source, mut second_source) = (TextOnly, TextOnly);
    let sink = if measured {
        FileSink::measured
    } else {
        FileSink::new
    };
    let mut first = sink(first_file, first_encoding, &mut first_source, stopped);
    let mut second = sink(second_file, second_encoding, &mut second_source, stopped);
    let planned = produce([&mut first, &mut second]);
    let first_done = first.finish_measured(Ok(()));
    let second_done = second.finish_measured(Ok(()));
    let (first_written, second_written) = (first_done?, second_done?);
    planned?;
    Ok(first_written.zip(second_written).map(<[Written; 2]>::from))
}

/// 記録の全文 `text` を、保存先 `target` の隣の一時ファイルに UTF-8 で書いて同期する。失敗したら一時ファイルを消す。
fn write_record(
    target: &Path,
    text: Result<String, SaveFailure>,
    stopped: &dyn Fn() -> bool,
) -> Result<PathBuf, PairFailure> {
    let text = text.map_err(PairFailure::Before)?;
    let (file, temporary) =
        create_beside(target).map_err(|kind| PairFailure::Before(SaveFailure::Write(kind)))?;
    let mut source = TextOnly;
    let mut sink = FileSink::new(file, TextEncoding::Utf8WithBom, &mut source, stopped);
    sink.text(&text);
    if let Err(failure) = sink.finish(Ok(())) {
        discard(&temporary);
        return Err(PairFailure::Before(failure));
    }
    Ok(temporary)
}

/// 並べた順に名前を変える。1 つ目の前の失敗では全部を消し、それより後の失敗では名前を付けたファイルを残して、
/// できたファイルとできなかったファイルを知らせる。
fn name_all(
    temporaries: &[PathBuf],
    (created, targets): (&[PathBuf], &[&Path]),
    rename: Rename<'_>,
) -> Result<(), PairFailure> {
    let mut done = 0_usize;
    let mut failed = None;
    for (temporary, target) in temporaries.iter().zip(created) {
        if let Err(error) = rename(temporary, target) {
            failed = Some(error.kind());
            break;
        }
        done = done.saturating_add(1);
    }
    let left = temporaries.get(done..).unwrap_or_default();
    for temporary in left {
        discard(temporary);
    }
    if done > 0 {
        for folder in created.iter().filter_map(|target| target.parent()) {
            sync_folder(folder);
        }
    }
    let Some(kind) = failed else {
        return Ok(());
    };
    if done == 0 {
        return Err(PairFailure::Before(SaveFailure::Write(kind)));
    }
    let shown = |paths: &[&Path]| paths.iter().map(|path| path.to_path_buf()).collect();
    Err(PairFailure::Incomplete {
        created: shown(targets.get(..done).unwrap_or_default()),
        missing: shown(targets.get(done..).unwrap_or_default()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_application::replace_failure::ReplaceFailure;

    /// 試験ごとに別のフォルダ。
    fn folder(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("nene-ledger-pair-{}-{name}", std::process::id()));
        drop(std::fs::remove_dir_all(&path));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    /// 大きさと変化を決めた原本。
    struct Original {
        size: u64,
        unchanged: bool,
    }

    impl SourceBytes for Original {
        type Failure = ErrorKind;

        fn read_at(&mut self, _offset: u64, _buffer: &mut [u8]) -> Result<usize, ErrorKind> {
            Err(ErrorKind::InvalidInput)
        }

        fn unchanged(&mut self) -> bool {
            self.unchanged
        }

        fn size(&self) -> Option<u64> {
            Some(self.size)
        }
    }

    /// 空きを決めた置き換え（置き換えは使わない）。
    struct Space(Option<u64>);

    impl Replacing for Space {
        type Location = Path;

        fn replace(&self, _: &Path, _: &Path) -> Result<(), ReplaceFailure> {
            Err(ReplaceFailure::Other)
        }

        fn free_space(&self, _folder: &Path) -> Option<u64> {
            self.0
        }
    }

    fn names(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    fn targets(folder: &Path) -> [PathBuf; 2] {
        [folder.join("a.review.csv"), folder.join("a.ok.csv")]
    }

    fn write_texts(sinks: [&mut dyn PlanSink; 2]) {
        let [review, ok] = sinks;
        review.text("review\r\n");
        ok.text("表,ok\n");
    }

    fn texts() -> impl FnOnce([&mut dyn PlanSink; 2]) -> Result<(), SaveFailure> {
        |sinks| {
            write_texts(sinks);
            Ok(())
        }
    }

    fn run<P>(
        folder: &Path,
        (unchanged, space): (bool, Option<u64>),
        produce: P,
        (stopped, rename): (&dyn Fn() -> bool, Rename<'_>),
    ) -> Result<(), PairFailure>
    where
        P: FnOnce([&mut dyn PlanSink; 2]) -> Result<(), SaveFailure>,
    {
        let [review, ok] = targets(folder);
        let mut original = Original {
            size: 16,
            unchanged,
        };
        save_pair_with(
            ([&review, &ok], None),
            [TextEncoding::Utf8WithBom, TextEncoding::ShiftJis],
            (&mut original, &Space(space), rename),
            // 記録を頼まなければ呼ばれない（呼ばれれば失敗として表れる）。
            (
                produce,
                |_: [Written; 2]| Err(SaveFailure::Panicked),
                stopped,
            ),
        )
    }

    fn renamed(from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::rename(from, to)
    }

    #[test]
    fn both_files_are_created_in_their_encodings() {
        let folder = folder("both");
        run(&folder, (true, None), texts(), (&|| false, &renamed)).unwrap();
        let [review, ok] = targets(&folder);
        assert_eq!(std::fs::read(review).unwrap(), b"review\r\n");
        assert_eq!(std::fs::read(ok).unwrap(), b"\x95\x5c,ok\n");
        assert_eq!(names(&folder), ["a.ok.csv", "a.review.csv"]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn an_existing_destination_leaves_everything_untouched() {
        for index in [0_usize, 1] {
            let folder = folder(&format!("exists-{index}"));
            let paths = targets(&folder);
            std::fs::write(&paths[index], b"keep").unwrap();
            let result = run(&folder, (true, None), texts(), (&|| false, &renamed));
            assert_eq!(result, Err(PairFailure::Exists(paths[index].clone())));
            assert_eq!(std::fs::read(&paths[index]).unwrap(), b"keep");
            assert!(!paths[1 - index].exists());
            assert_eq!(names(&folder).len(), 1);
            assert_eq!(
                existing(&[&paths[0], &paths[1]]),
                Some(paths[index].clone())
            );
            std::fs::remove_dir_all(folder).unwrap();
        }
    }

    #[test]
    fn a_destination_made_while_writing_is_not_overwritten() {
        let folder = folder("raced");
        let [_, ok] = targets(&folder);
        let result = run(
            &folder,
            (true, None),
            |sinks| {
                std::fs::write(&ok, b"other app").unwrap();
                write_texts(sinks);
                Ok(())
            },
            (&|| false, &renamed),
        );
        assert_eq!(result, Err(PairFailure::Exists(ok.clone())));
        assert_eq!(std::fs::read(&ok).unwrap(), b"other app");
        assert_eq!(names(&folder), ["a.ok.csv"]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn cancel_change_space_and_write_failures_leave_nothing() {
        let cases: [(&str, bool, Option<u64>, bool, SaveFailure); 4] = [
            ("cancel", true, None, true, SaveFailure::Cancelled),
            ("changed", false, None, false, SaveFailure::ChangedOutside),
            (
                "full",
                true,
                Some(4),
                false,
                SaveFailure::NoSpace {
                    needed: 16,
                    free: 4,
                },
            ),
            (
                "refused",
                true,
                None,
                false,
                SaveFailure::Unplannable(String::new()),
            ),
        ];
        for (name, unchanged, space, cancel, expected) in cases {
            let path = folder(name);
            let planned = if name == "refused" {
                Err(SaveFailure::Unplannable(String::new()))
            } else {
                Ok(())
            };
            let result = run(
                &path,
                (unchanged, space),
                |sinks: [&mut dyn PlanSink; 2]| {
                    write_texts(sinks);
                    planned
                },
                (&|| cancel, &renamed),
            );
            assert_eq!(result, Err(PairFailure::Before(expected)), "{name}");
            assert!(names(&path).is_empty(), "{name}");
            std::fs::remove_dir_all(path).unwrap();
        }
        // 2 つ目の書き先（Shift_JIS）で表せない字は、書いている途中の失敗。
        let path = folder("unwritable");
        let unwritable = run(
            &path,
            (true, None),
            |[review, ok]: [&mut dyn PlanSink; 2]| {
                review.text("review\r\n");
                ok.text("😀");
                Ok(())
            },
            (&|| false, &renamed),
        );
        assert_eq!(
            unwritable,
            Err(PairFailure::Before(SaveFailure::Unrepresentable(
                String::from("😀")
            )))
        );
        assert!(names(&path).is_empty());
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn a_failed_second_name_keeps_the_first_and_reports_incomplete() {
        let folder = folder("second");
        let [review, ok] = targets(&folder);
        let second_fails = |from: &Path, to: &Path| {
            if to.ends_with("a.ok.csv") {
                Err(std::io::Error::from(ErrorKind::PermissionDenied))
            } else {
                std::fs::rename(from, to)
            }
        };
        let result = run(&folder, (true, None), texts(), (&|| false, &second_fails));
        assert_eq!(
            result,
            Err(PairFailure::Incomplete {
                created: vec![review.clone()],
                missing: vec![ok.clone()]
            })
        );
        assert_eq!(std::fs::read(&review).unwrap(), b"review\r\n");
        assert!(!ok.exists());
        assert_eq!(names(&folder), ["a.review.csv"]);
        let first_fails = |_: &Path, _: &Path| Err(std::io::Error::from(ErrorKind::StorageFull));
        std::fs::remove_file(&review).unwrap();
        let first_result = run(&folder, (true, None), texts(), (&|| false, &first_fails));
        assert_eq!(
            first_result,
            Err(PairFailure::Before(SaveFailure::Write(
                ErrorKind::StorageFull
            )))
        );
        assert!(names(&folder).is_empty());
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// 記録を付けて書く。`trailer` は 2 つのファイルの実際の大きさと SHA-256 を受け取る。
    fn run_recorded<T>(
        folder: &Path,
        trailer: T,
        (stopped, rename): (&dyn Fn() -> bool, Rename<'_>),
    ) -> Result<(), PairFailure>
    where
        T: FnOnce([Written; 2]) -> Result<String, SaveFailure>,
    {
        let [review, ok] = targets(folder);
        let record = folder.join("a.run.csv");
        let mut original = Original {
            size: 16,
            unchanged: true,
        };
        save_pair_with(
            ([&review, &ok], Some(&record)),
            [TextEncoding::Utf8WithBom, TextEncoding::ShiftJis],
            (&mut original, &Space(None), rename),
            (texts(), trailer, stopped),
        )
    }

    fn digest(bytes: &[u8]) -> String {
        let mut digest = nene_ledger_core::sha256::Sha256::empty();
        digest.feed(bytes);
        digest.finish()
    }

    fn recorded(written: [Written; 2]) -> String {
        let [(review_bytes, review_sha), (ok_bytes, ok_sha)] = written;
        format!("\u{FEFF}{review_bytes},{review_sha}\r\n{ok_bytes},{ok_sha}\r\n")
    }

    /// 名前が `name` のファイルへの名前の変更だけを失敗させる。
    fn failing_at(name: &str) -> impl Fn(&Path, &Path) -> std::io::Result<()> + '_ {
        move |from, to| {
            if to.ends_with(name) {
                return Err(std::io::Error::from(ErrorKind::PermissionDenied));
            }
            std::fs::rename(from, to)
        }
    }

    #[test]
    fn the_record_is_written_last_from_the_bytes_actually_written() {
        let folder = folder("record");
        run_recorded(
            &folder,
            |written| Ok(recorded(written)),
            (&|| false, &renamed),
        )
        .unwrap();
        let [review, ok] = targets(&folder);
        let (review_bytes, ok_bytes) = (std::fs::read(review).unwrap(), std::fs::read(ok).unwrap());
        // 正常な行は Shift_JIS で符号化した後のバイト列（文字列の長さではない）。
        assert_eq!(ok_bytes, b"\x95\x5c,ok\n");
        let expected = format!(
            "\u{FEFF}{},{}\r\n{},{}\r\n",
            review_bytes.len(),
            digest(&review_bytes),
            ok_bytes.len(),
            digest(&ok_bytes)
        );
        assert_eq!(
            std::fs::read(folder.join("a.run.csv")).unwrap(),
            expected.as_bytes()
        );
        assert_eq!(names(&folder), ["a.ok.csv", "a.review.csv", "a.run.csv"]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn an_existing_record_blocks_every_file() {
        let folder = folder("record-exists");
        let record = folder.join("a.run.csv");
        std::fs::write(&record, b"keep").unwrap();
        let result = run_recorded(
            &folder,
            |written| Ok(recorded(written)),
            (&|| false, &renamed),
        );
        assert_eq!(result, Err(PairFailure::Exists(record.clone())));
        assert_eq!(std::fs::read(&record).unwrap(), b"keep");
        assert_eq!(names(&folder), ["a.run.csv"]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_failed_record_or_a_cancel_while_writing_it_leaves_nothing() {
        let folder = folder("record-failed");
        let refused = run_recorded(
            &folder,
            |_| Err(SaveFailure::Unplannable(String::new())),
            (&|| false, &renamed),
        );
        assert_eq!(
            refused,
            Err(PairFailure::Before(SaveFailure::Unplannable(String::new())))
        );
        assert!(names(&folder).is_empty());
        let cancelled = std::cell::Cell::new(false);
        let result = run_recorded(
            &folder,
            |written| {
                cancelled.set(true);
                Ok(recorded(written))
            },
            (&|| cancelled.get(), &renamed),
        );
        assert_eq!(result, Err(PairFailure::Before(SaveFailure::Cancelled)));
        assert!(names(&folder).is_empty());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_failure_at_each_naming_keeps_what_was_named_and_lists_the_rest() {
        let all = ["a.review.csv", "a.ok.csv", "a.run.csv"];
        for failing in 0..all.len() {
            let folder = folder(&format!("record-name-{failing}"));
            let fails = failing_at(all[failing]);
            let result = run_recorded(
                &folder,
                |written| Ok(recorded(written)),
                (&|| false, &fails),
            );
            let paths: Vec<PathBuf> = all.iter().map(|name| folder.join(name)).collect();
            let expected = if failing == 0 {
                PairFailure::Before(SaveFailure::Write(ErrorKind::PermissionDenied))
            } else {
                PairFailure::Incomplete {
                    created: paths[..failing].to_vec(),
                    missing: paths[failing..].to_vec(),
                }
            };
            assert_eq!(result, Err(expected), "{failing}");
            let mut left: Vec<String> = all[..failing]
                .iter()
                .map(|name| String::from(*name))
                .collect();
            left.sort();
            assert_eq!(names(&folder), left, "{failing}");
            std::fs::remove_dir_all(folder).unwrap();
        }
    }
}
