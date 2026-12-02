//! 元の行の編集中に見せる、再分割後の行数とセル数。

use crate::record_text::record_cells;
use alloc::format;
use alloc::string::String;
use nene_ledger_core::dialect::Dialect;

/// 最少と最大のセル数を持ち、複数行の一部だけ合う状態を「合う」としない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RecordPreview {
    rows: usize,
    least: usize,
    most: usize,
    expected: Option<usize>,
}

impl RecordPreview {
    pub(crate) fn new(text: &str, dialect: Dialect, expected: Option<usize>) -> Self {
        let rows = record_cells(text, dialect);
        let least = rows.iter().map(alloc::vec::Vec::len).min().unwrap_or(0);
        let most = rows.iter().map(alloc::vec::Vec::len).max().unwrap_or(0);
        Self {
            rows: rows.len(),
            least,
            most,
            expected,
        }
    }

    pub(crate) fn differs(self) -> bool {
        self.expected
            .is_some_and(|expected| self.least != expected || self.most != expected)
    }

    pub(crate) fn text(self) -> String {
        let cells = if self.least == self.most {
            format!("{} セル", self.least)
        } else {
            format!("{}〜{} セル", self.least, self.most)
        };
        let rows = if self.rows == 1 {
            String::from("この行は")
        } else {
            format!("{} 行に分割 · ", self.rows)
        };
        let expected = self
            .expected
            .map_or_else(String::new, |count| format!("（見出し {count} セル）"));
        format!("{rows}{cells}{expected}")
    }
}
