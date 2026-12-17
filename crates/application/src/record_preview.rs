//! 元の行の編集中に見せる、再分割後の行数とセル数と引用符の誤り。

use crate::record_text::{quote_problem, record_cells};
use crate::structure_wording::problem_name;
use alloc::format;
use alloc::string::String;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::language::Language;
use nene_ledger_core::structure_problem::StructureProblem;
use nene_ledger_core::table_record_word::TableRecordWord;
use nene_ledger_core::table_word::TableWord;
use nene_ledger_core::unclosed_quote::UnclosedQuote;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 最少と最大のセル数を持ち、複数行の一部だけ合う状態を「合う」としない。引用符の誤りは問題の一覧と同じ規則で持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RecordPreview {
    rows: usize,
    least: usize,
    most: usize,
    expected: Option<usize>,
    quote: Option<StructureProblem>,
    unclosed: UnclosedQuote,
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
            quote: quote_problem(text, dialect),
            unclosed: dialect.unclosed_quote(),
        }
    }

    /// セルの数が見出しと違うか、引用符に誤りがあれば注意の色で見せる。
    pub(crate) fn warns(self) -> bool {
        self.quote.is_some()
            || self
                .expected
                .is_some_and(|expected| self.least != expected || self.most != expected)
    }

    /// 言語 `language` での引用符の誤りの名前（問題の一覧と同じ語）と、閉じない引用符なら確定して保存したときの
    /// 動き（`raw_record_preview_` の試験で確かめたとおり・GitHub Issue #1443）。誤りが無ければ `None`。原本に次の行が
    /// 無い（`has_next` でない）ときは、次の行について何も言わない（GitHub Issue #1446）。
    pub(crate) fn quote_text(
        self,
        language: Language,
        has_next: bool,
    ) -> Option<(&'static str, Option<String>)> {
        let problem = self.quote?;
        let effect_word = match problem {
            StructureProblem::UnclosedQuote => Some(match (self.unclosed, has_next) {
                (UnclosedQuote::ToEnd, true) => TableRecordWord::ClosedOnSave,
                (UnclosedQuote::ToEnd, false) => TableRecordWord::ClosedOnSaveLast,
                (UnclosedQuote::Literal, true) => TableRecordWord::KeptAsText,
                (UnclosedQuote::Literal, false) => TableRecordWord::KeptAsTextLast,
            }),
            StructureProblem::Columns
            | StructureProblem::InvalidEncoding
            | StructureProblem::TrailingQuote => None,
        };
        let effect = effect_word
            .map(|word| wording::fill(language, Word::Table(TableWord::Record(word)), &[]));
        Some((problem_name(language, problem), effect))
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

    #[test]
    fn raw_record_preview_says_an_unclosed_quote_and_how_it_is_saved() {
        let closed = RecordPreview::new("a,\"b\nc", Dialect::rfc4180(), Some(2));
        assert!(closed.warns());
        assert_eq!(
            closed.quote_text(Language::Japanese, true),
            Some((
                "引用符が閉じていない",
                Some(String::from("保存時に末尾で閉じる（次の行は変わらない）"))
            ))
        );
        assert_eq!(
            closed.quote_text(Language::English, true),
            Some((
                "Unclosed quote",
                Some(String::from(
                    "Closed at the end on save; the next row stays the same"
                ))
            ))
        );
        let literal = Dialect::rfc4180().with_unclosed_quote(UnclosedQuote::Literal);
        let kept = RecordPreview::new("\"a,b", literal, Some(2));
        assert_eq!(
            kept.quote_text(Language::Japanese, true),
            Some((
                "引用符が閉じていない",
                Some(String::from("引用符は文字のまま保存（次の行は変わらない）"))
            ))
        );
        assert_eq!(
            closed.quote_text(Language::Japanese, false),
            Some((
                "引用符が閉じていない",
                Some(String::from("保存時に末尾で閉じる"))
            ))
        );
    }

    #[test]
    fn raw_record_preview_says_text_after_a_closing_quote() {
        let preview = RecordPreview::new("\"a\"b,c", Dialect::rfc4180(), Some(2));
        assert!(preview.warns());
        assert_eq!(
            preview.quote_text(Language::Japanese, true),
            Some(("閉じた引用符の後ろに文字がある", None))
        );
        assert_eq!(
            preview.quote_text(Language::English, true),
            Some(("Text after a closing quote", None))
        );
    }

    #[test]
    fn raw_record_preview_clean_edit_shows_no_warning() {
        let preview = RecordPreview::new("\"a,\"\"x\"\"\",b", Dialect::rfc4180(), Some(2));
        assert!(!preview.warns());
        assert_eq!(preview.quote_text(Language::Japanese, true), None);
        assert!(RecordPreview::new("a", Dialect::rfc4180(), Some(2)).warns());
    }
}
