//! 元の行を直し始めたときに 1 度だけ読む、前後の原本の行とファイルの行番号（GitHub Issue #1446）。

use alloc::format;
use alloc::string::String;
use nene_ledger_core::language::Language;
use nene_ledger_core::structure_problem::StructureProblem;
use nene_ledger_core::table_record_word::TableRecordWord;
use nene_ledger_core::table_word::TableWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::cell_display::single_line;
use crate::context_line::ContextLine;
use crate::record_notice::RecordNotice;
use crate::status_line::group_digits;
use crate::structure_wording::problem_name;

/// 隣の原本の行の原文（終端の改行を除いて復号した字）か、読めなかった理由。
pub type Neighbour = Result<String, RecordNotice>;

/// 直している原本の行 `record` の前後の行（最初・最後の行なら `None`）と、その行が始まり終わるファイルの物理的な行の
/// 番号（1 始まり・数えなかったら `None`）。読むのは開くときの 1 回で、打つたびには読み直さない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordContext {
    record: u64,
    previous: Option<Neighbour>,
    next: Option<Neighbour>,
    lines: Option<(u64, u64)>,
}

impl RecordContext {
    /// 原本の行 `record` の前後の行 `previous`・`next` と、物理的な行の始まりと終わり `lines`。
    #[must_use]
    pub fn new(
        record: u64,
        (previous, next): (Option<Neighbour>, Option<Neighbour>),
        lines: Option<(u64, u64)>,
    ) -> Self {
        Self {
            record,
            previous,
            next,
            lines,
        }
    }

    /// 直している原本の行の番号（0 始まり）。
    #[must_use]
    pub fn record(&self) -> u64 {
        self.record
    }

    /// 直している原本の行が始まり終わるファイルの物理的な行の番号（1 始まり・数えなかったら `None`）。
    #[must_use]
    pub fn lines(&self) -> Option<(u64, u64)> {
        self.lines
    }

    /// 原本に次の行があるか（ファイルの終わりまで続く行と最後の行には無い）。
    pub(crate) fn has_next(&self) -> bool {
        self.next.is_some()
    }

    /// 見出しに添えるファイルの物理的な行の始まりと終わり。行の番号と同じ 1 行なら `None`（言わない）。
    pub(crate) fn file_lines(&self) -> Option<(u64, u64)> {
        self.lines
            .filter(|&(start, end)| start != self.record.saturating_add(1) || end != start)
    }

    /// 言語 `language` での、前後の行 `line` の 1 行（行の番号と、改行とタブを印にした原文）。行が無いか、読めず短い
    /// 知らせも無ければ `None`（直す操作は止めない）。
    pub(crate) fn neighbour_line(&self, language: Language, line: ContextLine) -> Option<String> {
        let (neighbour, word, number) = match line {
            ContextLine::Previous => (
                self.previous.as_ref()?,
                TableRecordWord::PreviousRow,
                self.record,
            ),
            ContextLine::Next => (
                self.next.as_ref()?,
                TableRecordWord::NextRow,
                self.record.saturating_add(2),
            ),
            ContextLine::Effect => return None,
        };
        let fill = |record_word, arguments: &[&str]| {
            wording::fill(
                language,
                Word::Table(TableWord::Record(record_word)),
                arguments,
            )
        };
        let text = match neighbour {
            Ok(text) => single_line(text),
            Err(RecordNotice::Cut) => fill(TableRecordWord::CutUnknown, &[]),
            Err(RecordNotice::Malformed) => {
                String::from(problem_name(language, StructureProblem::InvalidEncoding))
            }
            Err(
                RecordNotice::NoSource
                | RecordNotice::NeedsSave
                | RecordNotice::Unread
                | RecordNotice::Applied(_),
            ) => return None,
        };
        let label = fill(word, &[&group_digits(number)]);
        Some(format!("{label}　{text}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context(record: u64, previous: Option<Neighbour>, next: Option<Neighbour>) -> RecordContext {
        RecordContext::new(record, (previous, next), None)
    }

    #[test]
    fn raw_record_context_neighbours_at_first_middle_and_last_record() {
        let first = context(0, None, Some(Ok(String::from("a,b"))));
        assert_eq!(
            first.neighbour_line(Language::Japanese, ContextLine::Previous),
            None
        );
        assert_eq!(
            first.neighbour_line(Language::Japanese, ContextLine::Next),
            Some(String::from("次の行（2 行目）　a,b"))
        );
        let middle = context(
            1_199,
            Some(Ok(String::from("x"))),
            Some(Ok(String::from("y"))),
        );
        assert_eq!(
            middle.neighbour_line(Language::English, ContextLine::Previous),
            Some(String::from("Previous row (1,199)　x"))
        );
        assert_eq!(
            middle.neighbour_line(Language::English, ContextLine::Next),
            Some(String::from("Next row (1,201)　y"))
        );
        assert!(middle.has_next());
        let last = context(5, Some(Ok(String::from("x"))), None);
        assert_eq!(
            last.neighbour_line(Language::Japanese, ContextLine::Next),
            None
        );
        assert!(!last.has_next());
    }

    #[test]
    fn raw_record_context_marks_line_breaks_and_tabs_of_a_neighbour() {
        let quoted = context(2, Some(Ok(String::from("\"x\r\ny\"\tz"))), None);
        assert_eq!(
            quoted.neighbour_line(Language::Japanese, ContextLine::Previous),
            Some(String::from("前の行（2 行目）　\"x¶y\"→z"))
        );
    }

    #[test]
    fn raw_record_context_cut_or_unreadable_neighbours_say_so_or_are_left_out() {
        let broken = context(
            3,
            Some(Err(RecordNotice::Cut)),
            Some(Err(RecordNotice::Malformed)),
        );
        assert_eq!(
            broken.neighbour_line(Language::Japanese, ContextLine::Previous),
            Some(String::from(
                "前の行（3 行目）　1 MiB で切り詰め（行は 1 MiB を超える）"
            ))
        );
        assert!(
            broken
                .neighbour_line(Language::Japanese, ContextLine::Next)
                .is_some_and(|line| line.starts_with("次の行（5 行目）　"))
        );
        let unread = context(3, Some(Err(RecordNotice::Unread)), None);
        assert_eq!(
            unread.neighbour_line(Language::Japanese, ContextLine::Previous),
            None
        );
    }

    #[test]
    fn raw_record_context_file_lines_are_said_only_when_they_differ() {
        let same = RecordContext::new(4, (None, None), Some((5, 5)));
        assert_eq!(same.file_lines(), None);
        let shifted = RecordContext::new(4, (None, None), Some((7, 7)));
        assert_eq!(shifted.file_lines(), Some((7, 7)));
        let spanning = RecordContext::new(4, (None, None), Some((5, 6)));
        assert_eq!(spanning.file_lines(), Some((5, 6)));
        let uncounted = RecordContext::new(4, (None, None), None);
        assert_eq!(uncounted.file_lines(), None);
    }
}
