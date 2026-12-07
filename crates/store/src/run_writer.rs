//! 連 1 本を一時ファイルに書く（ADR 0041 の決定 2・10）。

use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::Path;

use nene_ledger_core::run_entry::RunEntry;

use crate::run_file_failure::RunFileFailure;

/// 連 1 本を書く口。1 件の形は core の [`RunEntry::write`]。
///
/// 並んでいない 1 件は書かずに失敗にする（読む側と併合は、連が並んでいることを当てにする）。
/// 一時ファイルは落ちたら捨てるものなので、ディスクへの同期はしない。
#[derive(Debug)]
pub struct RunWriter {
    out: BufWriter<File>,
    /// 1 件を書く形にするための使い回しの入れ物。
    record: Vec<u8>,
    last: Option<RunEntry>,
    bytes: u64,
}

impl RunWriter {
    /// `path` に新しい連のファイルを作る。既にあれば失敗（ほかの連を上書きしない）。
    ///
    /// # Errors
    ///
    /// ファイルを作れないとき [`RunFileFailure::Io`]。
    pub fn create(path: &Path) -> Result<Self, RunFileFailure> {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|error| RunFileFailure::Io(error.kind()))?;
        Ok(Self {
            out: BufWriter::new(file),
            record: Vec::new(),
            last: None,
            bytes: 0_u64,
        })
    }

    /// 1 件 `entry` を書く。前に書いた 1 件より前に来るものは書かない。
    ///
    /// # Errors
    ///
    /// 並んでいなければ [`RunFileFailure::OutOfOrder`]、鍵が長すぎれば [`RunFileFailure::KeyTooLong`]、
    /// 書けなければ [`RunFileFailure::Io`]。
    pub fn push(&mut self, entry: RunEntry) -> Result<(), RunFileFailure> {
        if self.last.as_ref().is_some_and(|last| *last >= entry) {
            return Err(RunFileFailure::OutOfOrder);
        }
        self.record.clear();
        if !entry.write(&mut self.record) {
            return Err(RunFileFailure::KeyTooLong);
        }
        self.out
            .write_all(&self.record)
            .map_err(|error| RunFileFailure::Io(error.kind()))?;
        let written = u64::try_from(self.record.len()).unwrap_or(u64::MAX);
        self.bytes = self.bytes.saturating_add(written);
        self.last = Some(entry);
        Ok(())
    }

    /// 書き終える。書いたバイト数を返す。
    ///
    /// # Errors
    ///
    /// 溜めていた分を書けないとき [`RunFileFailure::Io`]。
    pub fn finish(mut self) -> Result<u64, RunFileFailure> {
        self.out
            .flush()
            .map_err(|error| RunFileFailure::Io(error.kind()))?;
        Ok(self.bytes)
    }
}
