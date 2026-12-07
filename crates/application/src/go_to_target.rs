//! 飛ぶ先の行と列。

use alloc::format;
use alloc::string::String;

use nene_ledger_core::language::Language;
use nene_ledger_core::status_word::StatusWord;
use nene_ledger_core::table_word::TableWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::status_line::group_digits;

/// 飛ぶ先。ファイルの中のレコードの番号（0 始まり・見出しの行を含む）と、元の列の番号（0 始まり・無ければ今の列）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GoToTarget {
    record: u64,
    column: Option<usize>,
}

impl GoToTarget {
    /// 打った文字列 `text` を読む。`1200` は 1,200 行目、`1200,3` は 1,200 行目の 3 列目（どちらも 1 始まり・前後の空白は無視）。
    /// 読めなければ `None`。
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (row, column) = match text.trim().split_once(',') {
            Some((row, column)) => (row, Some(column)),
            None => (text.trim(), None),
        };
        let number = |part: &str| -> Option<u64> {
            let part = part.trim();
            if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            part.parse::<u64>().ok()?.checked_sub(1)
        };
        let record = number(row)?;
        let column = match column {
            Some(part) => Some(usize::try_from(number(part)?).ok()?),
            None => None,
        };
        Some(Self { record, column })
    }

    /// レコード `record`（0 始まり）へ、今の列のまま飛ぶ先。
    #[must_use]
    pub const fn at_record(record: u64) -> Self {
        Self {
            record,
            column: None,
        }
    }

    /// レコード `record`（0 始まり）の、元の列 `column`（0 始まり）へ飛ぶ先。
    #[must_use]
    pub const fn at_cell(record: u64, column: usize) -> Self {
        Self {
            record,
            column: Some(column),
        }
    }

    /// レコードの番号（0 始まり）。
    #[must_use]
    pub fn record(self) -> u64 {
        self.record
    }

    /// 元の列の番号（0 始まり）。
    #[must_use]
    pub fn column(self) -> Option<usize> {
        self.column
    }

    /// 飛ぶ先の文言（日本語・「1,200 行目 · 3 列目」）。パレットの案内の文を文言の表へ移したら、呼ぶ側を
    /// [`Self::describe_in`] に替えてこの関数を消す（GitHub Issue #794）。
    #[must_use]
    pub fn describe(self) -> String {
        self.describe_in(Language::Japanese)
    }

    /// 飛ぶ先の、言語 `language` での文言。
    #[must_use]
    pub fn describe_in(self, language: Language) -> String {
        let row = group_digits(self.record.saturating_add(1));
        match self.column {
            Some(column) => {
                let column = format!("{}", column.saturating_add(1));
                wording::fill(language, Word::Status(StatusWord::Cursor), &[&row, &column])
            }
            None => wording::fill(language, Word::Table(TableWord::RowNumber), &[&row]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_and_columns_are_read_from_one_based_numbers() {
        let target = GoToTarget::parse(" 1200 ").unwrap();
        assert_eq!((target.record(), target.column()), (1_199, None));
        assert_eq!(target.describe(), "1,200 行目");
        assert_eq!(target.describe_in(Language::English), "Row 1,200");
        let cell = GoToTarget::parse("1200, 3").unwrap();
        assert_eq!((cell.record(), cell.column()), (1_199, Some(2)));
        assert_eq!(cell.describe(), "1,200 行目 · 3 列目");
        assert_eq!(
            cell.describe_in(Language::TraditionalChinese),
            "第 1,200 列 · 第 3 欄"
        );
        for bad in ["", "0", "abc", "12,", ",3", "1,0", "-5", "1.5", "1,2,3"] {
            assert_eq!(GoToTarget::parse(bad), None, "{bad}");
        }
    }
}
