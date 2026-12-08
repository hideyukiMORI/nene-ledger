//! 元の行の編集中に見せる、再分割後の行数とセル数。

use crate::record_text::record_cells;
use alloc::format;
use alloc::string::String;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::language::Language;
use nene_ledger_core::table_record_word::TableRecordWord;
use nene_ledger_core::table_word::TableWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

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

    /// 言語 `language` での 1 行（「この行は 3 セル（見出し 3 セル）」「2 行に分割 · 2〜3 セル」）。
    pub(crate) fn text(self, language: Language) -> String {
        let fill = |word, arguments: &[&str]| {
            wording::fill(language, Word::Table(TableWord::Record(word)), arguments)
        };
        let (least, most) = (format!("{}", self.least), format!("{}", self.most));
        let cells = if self.least == self.most {
            least
        } else {
            fill(TableRecordWord::CellRange, &[&least, &most])
        };
        let shape = if self.rows == 1 {
            fill(TableRecordWord::PreviewOne, &[&cells])
        } else {
            let rows = format!("{}", self.rows);
            fill(TableRecordWord::PreviewSplit, &[&rows, &cells])
        };
        match self.expected {
            Some(count) => {
                let count = format!("{count}");
                fill(TableRecordWord::PreviewExpected, &[&shape, &count])
            }
            None => shape,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preview_is_said_in_the_display_language() {
        let one = RecordPreview::new("a,b,c", Dialect::rfc4180(), Some(3));
        assert_eq!(
            one.text(Language::Japanese),
            "この行は 3 セル（見出し 3 セル）"
        );
        assert_eq!(
            one.text(Language::English),
            "Cells in this row: 3 (header: 3)"
        );
        let split = RecordPreview::new("a,b\nc,d,e", Dialect::rfc4180(), None);
        assert_eq!(split.text(Language::Japanese), "2 行に分割 · 2〜3 セル");
        assert_eq!(split.text(Language::Korean), "2행으로 나뉨 · 셀 2~3개");
    }
}
