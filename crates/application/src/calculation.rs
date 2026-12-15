//! 選んだ範囲の集計から1個の値を取り出す（ADR 0022、STAT-09）。
use crate::selection_stats::SelectionStats;
use crate::status_line::group_digits;
use alloc::{format, string::String, vec::Vec};
use nene_ledger_core::{
    language::Language, notice_totals_word::NoticeTotalsWord, notice_word::NoticeWord, word::Word,
    wording,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Calculation {
    Sum,
    Average,
    Count,
    CountA,
    CountBlank,
    Min,
    Max,
}

pub(crate) fn label(language: Language, key: NoticeTotalsWord, args: &[&str]) -> String {
    wording::fill(language, Word::Notice(NoticeWord::Totals(key)), args)
}

impl Calculation {
    const ALL: [Self; 7] = [
        Self::Sum,
        Self::Average,
        Self::Count,
        Self::CountA,
        Self::CountBlank,
        Self::Min,
        Self::Max,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Sum => "SUM",
            Self::Average => "AVERAGE",
            Self::Count => "COUNT",
            Self::CountA => "COUNTA",
            Self::CountBlank => "COUNTBLANK",
            Self::Min => "MIN",
            Self::Max => "MAX",
        }
    }

    fn value(self, stats: SelectionStats) -> Option<String> {
        match self {
            Self::Sum if stats.numbers() == 0 => None,
            Self::Sum => Some(stats.sum()?.to_plain()),
            Self::Average => Some(stats.average()?.to_plain()),
            Self::Count => Some(format!("{}", stats.numbers())),
            Self::CountA => Some(format!("{}", stats.cells())),
            Self::CountBlank => Some(format!("{}", stats.empties())),
            Self::Min => Some(stats.extremes()?.0.to_plain()),
            Self::Max => Some(stats.extremes()?.1.to_plain()),
        }
    }

    pub(crate) fn copy(stats: SelectionStats, index: usize) -> Option<String> {
        Self::ALL.get(index)?.value(stats)
    }

    pub(crate) fn lines(language: Language, stats: SelectionStats, scope: &str) -> Vec<String> {
        let missing = if stats.numbers() == 0 {
            NoticeTotalsWord::NoNumbers
        } else {
            NoticeTotalsWord::Overflow
        };
        let mut lines: Vec<_> = Self::ALL
            .iter()
            .map(|function| {
                let name = function.name();
                match function.value(stats) {
                    Some(value) => format!("{name}   {value}"),
                    None => format!("{name}   —  {}", label(language, missing, &[])),
                }
            })
            .collect();
        let count = |key, value| label(language, key, &[&group_digits(value)]);
        lines.push(format!(
            "{scope} · {}",
            count(NoticeTotalsWord::NotNumbers, stats.not_numbers())
        ));
        if stats.ragged_rows() > 0 {
            lines.push(count(NoticeTotalsWord::RaggedRows, stats.ragged_rows()));
        }
        if stats.rewritten() > 0 {
            lines.push(count(NoticeTotalsWord::Rewritten, stats.rewritten()));
        }
        lines.push(String::from("↑ ↓    Ctrl+C    Esc"));
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculation_counts_distinguish_missing_blank_and_non_numeric() {
        let mut stats = SelectionStats::empty();
        let cells = [Some("1.5"), Some("2"), Some("=5"), Some(""), None];
        stats.add_cells(|i| cells[i], core::slice::from_ref(&(0..=4)));
        for (index, expected) in ["3.5", "1.75", "2", "3", "1", "1.5", "2"]
            .into_iter()
            .enumerate()
        {
            assert_eq!(Calculation::copy(stats, index).as_deref(), Some(expected));
        }
        assert_eq!(Calculation::copy(stats, 7), None);
        assert_eq!(stats.not_numbers(), 1);
    }

    #[test]
    fn calculation_never_copies_a_missing_or_overflowed_sum() {
        let mut stats = SelectionStats::empty();
        stats.add("=");
        assert_eq!(Calculation::copy(stats, 0), None);
        assert_eq!(Calculation::copy(stats, 2).as_deref(), Some("0"));
        stats.add("2");
        stats.add("1e-38");
        assert_eq!(Calculation::copy(stats, 0), None);
        assert_eq!(Calculation::copy(stats, 1), None);
        assert_eq!(Calculation::copy(stats, 6).as_deref(), Some("2"));
    }
}
