//! まだ無い 2 つのファイルを、両方を書き終えてから順に作る（ADR 0053 の決定 6〜8）。
//!
//! 1 つのファイルを作る手順（[`crate::saving`] の名前を付けて保存）と同じ確かめを、2 つの一時ファイルに当てる。
//! 両方の一時ファイルを書いて同期し、原本が変わっていないことと両方の保存先が無いことを確かめてから、1 つ目、2 つ目の
//! 順に名前を変える。2 つ目のファイルがあれば、1 つ目のファイルもできている。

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

/// 名前を変える手（試験では 2 つ目を失敗させる）。
type Rename<'a> = &'a dyn Fn(&Path, &Path) -> std::io::Result<()>;

/// 書き先が文字列だけを書くときの原本（原本の区間を写さない）。
struct TextOnly;

impl SourceBytes for TextOnly {
    type Failure = ErrorKind;

    fn read_at(&mut self, _offset: u64, _buffer: &mut [u8]) -> Result<usize, ErrorKind> {
        Err(ErrorKind::InvalidInput)
    }
}

/// まだ無い 2 つのファイル `targets`（名前を付ける順）を、それぞれ文字コード `encodings` で作る。`produce` が 2 つの
/// 書き先へ文字列を渡す。`source` は、名前を付ける直前に原本が変わっていないかと、空きの見積もり（原本の大きさ・
/// 2 つのファイルは同じボリュームに置く）に使う。
///
/// - 書く前と名前を変える直前に、どちらかの保存先があれば書かない（[`PairFailure::Exists`]）
/// - 名前を付ける前の失敗と取り消し（書いている途中の容量不足も）では、2 つの一時ファイルを消し、何も残さない
/// - 1 つ目に名前を付けた後に 2 つ目で失敗したら、1 つ目を消さずに知らせる（[`PairFailure::Incomplete`]）
///
/// 🔴 確かめてから名前を変えるまでの間に、ほかのアプリが同じ名前で作れば上書きする（ADR 0025 の判断 6・ADR 0053 の残る限界）。
///
/// # Errors
///
/// [`PairFailure`] のとおり。
pub fn save_pair<S, R, P>(
    targets: [&Path; 2],
    encodings: [TextEncoding; 2],
    (source, replacing): (&mut S, &R),
    (produce, stopped): (P, &dyn Fn() -> bool),
) -> Result<(), PairFailure>
where
    S: SourceBytes<Failure = ErrorKind>,
    R: Replacing<Location = Path>,
    P: FnOnce([&mut dyn PlanSink; 2]) -> Result<(), SaveFailure>,
{
    save_pair_with(
        targets,
        encodings,
        (source, replacing, &crate::saving::name_created),
        (produce, stopped),
    )
}

/// まだ無いファイルのうち、既にあるものの道筋（書く前に知らせるため）。調べられなければ `None`。
#[must_use]
pub fn existing(targets: [&Path; 2]) -> Option<PathBuf> {
    targets
        .into_iter()
        .find(|target| std::fs::symlink_metadata(target).is_ok())
        .map(Path::to_path_buf)
}

/// [`save_pair`] の手順。名前を変える手 `rename` を受け取る。
fn save_pair_with<S, R, P>(
    targets: [&Path; 2],
    encodings: [TextEncoding; 2],
    (source, replacing, rename): (&mut S, &R, Rename<'_>),
    (produce, stopped): (P, &dyn Fn() -> bool),
) -> Result<(), PairFailure>
where
    S: SourceBytes<Failure = ErrorKind>,
    R: Replacing<Location = Path>,
    P: FnOnce([&mut dyn PlanSink; 2]) -> Result<(), SaveFailure>,
{
    let created = [resolved(targets[0])?, resolved(targets[1])?];
    both_absent(&created, targets)?;
    let folder = created[0].parent();
    enough_space(replacing, folder, source.size()).map_err(PairFailure::Before)?;
    let temporaries = write_both(&created, encodings, (produce, stopped))?;
    let checked = source_unchanged(source)
        .and_then(|()| {
            if stopped() {
                Err(SaveFailure::Cancelled)
            } else {
                Ok(())
            }
        })
        .map_err(PairFailure::Before)
        .and_then(|()| both_absent(&created, targets));
    if let Err(failure) = checked {
        for temporary in &temporaries {
            discard(temporary);
        }
        return Err(failure);
    }
    name_both(temporaries, (&created, targets), rename)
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

/// 両方の保存先がまだ無いか（リンクも数える）。知らせるのは、解いた道筋ではなく渡された `targets`
/// （Windows の解いた道筋は `\\?\` で始まり、人に見せる形ではない）。
fn both_absent(created: &[PathBuf; 2], targets: [&Path; 2]) -> Result<(), PairFailure> {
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

/// 2 つの一時ファイルを作り、`produce` の渡す文字列を書いて同期する。失敗したら両方を消す。
fn write_both<P>(
    created: &[PathBuf; 2],
    [first_encoding, second_encoding]: [TextEncoding; 2],
    (produce, stopped): (P, &dyn Fn() -> bool),
) -> Result<[PathBuf; 2], PairFailure>
where
    P: FnOnce([&mut dyn PlanSink; 2]) -> Result<(), SaveFailure>,
{
    let write_failure = |kind| PairFailure::Before(SaveFailure::Write(kind));
    let (first_file, first) = create_beside(&created[0]).map_err(write_failure)?;
    let (second_file, second) = create_beside(&created[1]).map_err(|kind| {
        discard(&first);
        write_failure(kind)
    })?;
    let written = write_files(
        [first_file, second_file],
        [first_encoding, second_encoding],
        (produce, stopped),
    );
    if let Err(failure) = written {
        discard(&first);
        discard(&second);
        return Err(PairFailure::Before(failure));
    }
    Ok([first, second])
}

/// 2 つの書き先に書き、同期する。書き先の失敗（容量不足など）を、計画を作る側の結果より先に返す。
fn write_files<P>(
    [first_file, second_file]: [File; 2],
    [first_encoding, second_encoding]: [TextEncoding; 2],
    (produce, stopped): (P, &dyn Fn() -> bool),
) -> Result<(), SaveFailure>
where
    P: FnOnce([&mut dyn PlanSink; 2]) -> Result<(), SaveFailure>,
{
    let (mut first_source, mut second_source) = (TextOnly, TextOnly);
    let mut first = FileSink::new(first_file, first_encoding, &mut first_source, stopped);
    let mut second = FileSink::new(second_file, second_encoding, &mut second_source, stopped);
    let planned = produce([&mut first, &mut second]);
    let first_done = first.finish(Ok(()));
    let second_done = second.finish(Ok(()));
    first_done.and(second_done).and(planned)
}

/// 1 つ目、2 つ目の順に名前を変える。1 つ目の前の失敗では両方を消し、1 つ目の後の失敗では 1 つ目を残して知らせる。
fn name_both(
    [first, second]: [PathBuf; 2],
    (created, targets): (&[PathBuf; 2], [&Path; 2]),
    rename: Rename<'_>,
) -> Result<(), PairFailure> {
    if let Err(error) = rename(&first, &created[0]) {
        discard(&first);
        discard(&second);
        return Err(PairFailure::Before(SaveFailure::Write(error.kind())));
    }
    let named = rename(&second, &created[1]);
    for folder in created.iter().filter_map(|target| target.parent()) {
        sync_folder(folder);
    }
    if named.is_err() {
        discard(&second);
        return Err(PairFailure::Incomplete {
            created: targets[0].to_path_buf(),
            missing: targets[1].to_path_buf(),
        });
    }
    Ok(())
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
            [&review, &ok],
            [TextEncoding::Utf8WithBom, TextEncoding::ShiftJis],
            (&mut original, &Space(space), rename),
            (produce, stopped),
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
            assert_eq!(existing([&paths[0], &paths[1]]), Some(paths[index].clone()));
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
                created: review.clone(),
                missing: ok.clone()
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
}
