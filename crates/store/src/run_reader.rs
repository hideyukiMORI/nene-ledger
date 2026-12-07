//! 連 1 本を一時ファイルから読む（ADR 0041 の決定 2・8・10）。

use std::fs::File;
use std::io::{BufReader, ErrorKind, Read};
use std::path::Path;

use nene_ledger_core::run_entry::RunEntry;

use crate::run_file_failure::RunFileFailure;

/// 鍵の長さを書いた頭のバイト数（core の 1 件の形）。
const HEAD_BYTES: usize = 4;
/// 行の位置のバイト数（core の 1 件の形）。
const TAIL_BYTES: usize = 8;

/// 連 1 本を 1 件ずつ読む口。1 件の形は core の [`RunEntry::read`]。
///
/// 壊れた一時ファイルを、並んだ連として読み違えない: 1 件の途中で終わっていれば [`RunFileFailure::Truncated`]、
/// 前の 1 件より前に来る 1 件があれば [`RunFileFailure::OutOfOrder`]。失敗を 1 度出したら終わる。
/// 頭に書かれた長さがファイルの残りより大きければ、その分の記憶を確保せずに失敗にする。
#[derive(Debug)]
pub struct RunReader {
    input: BufReader<File>,
    /// まだ読んでいないバイト数（開いたときのファイルの大きさから引いていく）。
    left: u64,
    record: Vec<u8>,
    /// 前に出した 1 件の鍵と行の位置（順の検査に使う。鍵の入れ物は使い回す）。
    last: Option<(Vec<u8>, u64)>,
    done: bool,
}

fn io(error: &std::io::Error) -> RunFileFailure {
    if error.kind() == ErrorKind::UnexpectedEof {
        RunFileFailure::Truncated
    } else {
        RunFileFailure::Io(error.kind())
    }
}

impl RunReader {
    /// `path` の連を開く。
    ///
    /// # Errors
    ///
    /// 開けない・大きさを読めないとき [`RunFileFailure::Io`]。
    pub fn open(path: &Path) -> Result<Self, RunFileFailure> {
        let file = File::open(path).map_err(|error| io(&error))?;
        let left = file.metadata().map_err(|error| io(&error))?.len();
        Ok(Self {
            input: BufReader::new(file),
            left,
            record: Vec::new(),
            last: None,
            done: false,
        })
    }

    /// 次の 1 件のバイト列を `record` に読む。読んだバイト数を残りから引く。
    fn fill(&mut self) -> Result<(), RunFileFailure> {
        let mut head = [0_u8; HEAD_BYTES];
        self.input
            .read_exact(&mut head)
            .map_err(|error| io(&error))?;
        let body = usize::try_from(u32::from_be_bytes(head))
            .ok()
            .and_then(|length| length.checked_add(TAIL_BYTES))
            .ok_or(RunFileFailure::Truncated)?;
        let whole = body
            .checked_add(HEAD_BYTES)
            .ok_or(RunFileFailure::Truncated)?;
        let needed = u64::try_from(whole).ok().ok_or(RunFileFailure::Truncated)?;
        self.left = self
            .left
            .checked_sub(needed)
            .ok_or(RunFileFailure::Truncated)?;
        self.record.clear();
        self.record.extend_from_slice(&head);
        self.record.resize(whole, 0_u8);
        let rest = self.record.get_mut(HEAD_BYTES..).unwrap_or(&mut []);
        self.input.read_exact(rest).map_err(|error| io(&error))
    }

    /// 次の 1 件を読み、前の 1 件より後に来ることを確かめる。
    fn read(&mut self) -> Result<RunEntry, RunFileFailure> {
        self.fill()?;
        let (entry, _) = RunEntry::read(&self.record).ok_or(RunFileFailure::Truncated)?;
        let ordered = self.last.as_ref().is_none_or(|(key, position)| {
            (key.as_slice(), *position) < (entry.key.as_slice(), entry.position)
        });
        if !ordered {
            return Err(RunFileFailure::OutOfOrder);
        }
        let (key, position) = self.last.get_or_insert_with(|| (Vec::new(), 0_u64));
        key.clear();
        key.extend_from_slice(&entry.key);
        *position = entry.position;
        Ok(entry)
    }
}

impl Iterator for RunReader {
    type Item = Result<RunEntry, RunFileFailure>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done || self.left == 0_u64 {
            return None;
        }
        let read = self.read();
        self.done = read.is_err();
        Some(read)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use nene_ledger_core::run_merge::RunMerge;

    use super::*;
    use crate::run_writer::RunWriter;

    /// 試験ごとの一時フォルダ（プロセスの番号と名前で分ける）。
    fn folder(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("nene-ledger-run-{name}-{}", std::process::id()));
        drop(fs::remove_dir_all(&path));
        assert!(fs::create_dir_all(&path).is_ok());
        path
    }

    fn entry(key: &[u8], position: u64) -> RunEntry {
        RunEntry {
            key: key.to_vec(),
            position,
        }
    }

    /// 並んだ `entries` を `path` に書く。書いたバイト数。
    fn write(path: &Path, entries: &[RunEntry]) -> Result<u64, RunFileFailure> {
        let mut writer = RunWriter::create(path)?;
        for one in entries {
            writer.push(one.clone())?;
        }
        writer.finish()
    }

    fn read(path: &Path) -> Vec<Result<RunEntry, RunFileFailure>> {
        RunReader::open(path).map_or_else(|failure| vec![Err(failure)], Iterator::collect)
    }

    #[test]
    fn a_written_run_reads_back_the_same() {
        let base = folder("roundtrip");
        let entries = [
            entry(b"", 3_u64),
            entry(&[0_u8, 255_u8, 0_u8], 1_u64),
            entry(&vec![7_u8; 70_000], u64::MAX),
            entry(b"a", 0_u64),
            entry(b"a", 7_u64),
        ];
        let path = base.join("run-0");
        // 1 件は鍵 ＋ 12 バイト。
        assert_eq!(write(&path, &entries), Ok(70_065_u64));
        assert_eq!(
            fs::metadata(&path).map(|data| data.len()).ok(),
            Some(70_065_u64)
        );
        let back: Vec<Result<RunEntry, RunFileFailure>> = entries.iter().cloned().map(Ok).collect();
        assert_eq!(read(&path), back);
        // 空の連も読める。
        let empty = base.join("run-empty");
        assert_eq!(write(&empty, &[]), Ok(0_u64));
        assert_eq!(read(&empty), []);
        assert!(fs::remove_dir_all(&base).is_ok());
    }

    #[test]
    fn the_writer_refuses_an_existing_file_and_entries_out_of_order() {
        let base = folder("refuse");
        let path = base.join("run-0");
        assert_eq!(write(&path, &[entry(b"a", 0_u64)]), Ok(13_u64));
        assert_eq!(
            write(&path, &[entry(b"b", 1_u64)]),
            Err(RunFileFailure::Io(ErrorKind::AlreadyExists))
        );
        // 前より小さい鍵・同じ鍵で前より小さい行の位置・まったく同じ 1 件は、どれも書かない。
        for second in [entry(b"a", 5_u64), entry(b"b", 4_u64), entry(b"b", 5_u64)] {
            let other = base.join(format!("run-{}", second.position));
            drop(fs::remove_file(&other));
            assert_eq!(
                write(&other, &[entry(b"b", 5_u64), second]),
                Err(RunFileFailure::OutOfOrder)
            );
        }
        assert!(fs::remove_dir_all(&base).is_ok());
    }

    #[test]
    fn a_file_cut_anywhere_is_never_read_as_a_whole_run() {
        let base = folder("cut");
        let entries = [
            entry(b"ab", 1_u64),
            entry(b"abc", 2_u64),
            entry(b"b", 3_u64),
        ];
        let path = base.join("run-0");
        assert_eq!(write(&path, &entries), Ok(42_u64));
        let bytes = fs::read(&path).unwrap_or_default();
        // 1 件の終わり（14・29・42 バイト目）で切れたファイルは、そこまでの連として読める。それ以外は最後が失敗。
        let ends = [0_usize, 14_usize, 29_usize, 42_usize];
        for cut in 0..=bytes.len() {
            let part = base.join("part");
            assert!(fs::write(&part, bytes.get(..cut).unwrap_or(&[])).is_ok());
            let got = read(&part);
            let whole = ends
                .iter()
                .filter(|end| **end <= cut)
                .count()
                .saturating_sub(1);
            let good: Vec<Result<RunEntry, RunFileFailure>> =
                entries.iter().take(whole).cloned().map(Ok).collect();
            if ends.contains(&cut) {
                assert_eq!(got, good, "{cut}");
            } else {
                let mut expected = good;
                expected.push(Err(RunFileFailure::Truncated));
                assert_eq!(got, expected, "{cut}");
            }
        }
        assert!(fs::remove_dir_all(&base).is_ok());
    }

    #[test]
    fn a_damaged_file_fails_instead_of_feeding_the_merge() {
        let base = folder("damaged");
        // 順が崩れている（2 件目が 1 件目より前）。
        let mut bytes = Vec::new();
        assert!(entry(b"b", 0_u64).write(&mut bytes));
        assert!(entry(b"a", 1_u64).write(&mut bytes));
        assert!(entry(b"c", 2_u64).write(&mut bytes));
        let unordered = base.join("unordered");
        assert!(fs::write(&unordered, &bytes).is_ok());
        assert_eq!(
            read(&unordered),
            [Ok(entry(b"b", 0_u64)), Err(RunFileFailure::OutOfOrder)]
        );
        // 頭の長さがでたらめ（4 GiB 近く）。その分を確保せずに失敗にする。
        let huge = base.join("huge");
        assert!(fs::write(&huge, [255_u8, 255_u8, 255_u8, 255_u8, 1_u8, 2_u8]).is_ok());
        assert_eq!(read(&huge), [Err(RunFileFailure::Truncated)]);
        // 無いファイル。
        assert_eq!(
            read(&base.join("missing")),
            [Err(RunFileFailure::Io(ErrorKind::NotFound))]
        );
        assert!(fs::remove_dir_all(&base).is_ok());
    }

    /// 種を固定した xorshift（テストは乱数の名前に頼らない・ARC-007）。
    fn scramble(state: &mut u64) -> u64 {
        *state ^= *state << 13_u32;
        *state ^= *state >> 7_u32;
        *state ^= *state << 17_u32;
        *state
    }

    #[test]
    fn runs_written_to_files_merge_to_the_whole_order() {
        let base = folder("merge");
        let mut state = 0x2026_1207_u64;
        let all: Vec<RunEntry> = (0_u64..2_000_u64)
            .map(|position| {
                let word = scramble(&mut state);
                let length = usize::try_from(word % 5_u64).unwrap_or(0_usize);
                RunEntry {
                    key: word
                        .to_be_bytes()
                        .iter()
                        .take(length)
                        .map(|byte| byte % 3_u8)
                        .collect(),
                    position,
                }
            })
            .collect();
        let mut sorted = all.clone();
        sorted.sort();
        for runs in [1_usize, 3_usize, 16_usize] {
            let parts: Vec<Vec<RunEntry>> = (0..runs)
                .map(|number| all.iter().skip(number).step_by(runs).cloned().collect())
                .collect();
            let mut readers = Vec::new();
            for (mut part, number) in parts.into_iter().zip(0_usize..) {
                part.sort();
                let path = base.join(format!("run-{runs}-{number}"));
                assert!(write(&path, &part).is_ok());
                readers.extend(RunReader::open(&path));
            }
            assert_eq!(readers.len(), runs);
            let merged: Result<Vec<RunEntry>, RunFileFailure> =
                RunMerge::new(readers).and_then(Iterator::collect);
            assert_eq!(merged, Ok(sorted.clone()), "{runs}");
        }
        assert!(fs::remove_dir_all(&base).is_ok());
    }
}
