//! 選んだ範囲の集計から1個の値を取り出す（ADR 0022、STAT-09）。
use crate::selection_stats::SelectionStats;
use crate::status_line::group_digits;
use alloc::{format, string::String, vec::Vec};
use nene_ledger_core::{
    language::Language, notice_totals_word::NoticeTotalsWord, notice_word::NoticeWord, word::Word,
    wording,
};
use nene_ledger_core::{ratio::Ratio, round_mode::RoundMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Calculation {
    Sum,
    Average,
    Count,
    CountA,
    CountBlank,
    Min,
    Max,
    Median,
    Distinct,
    Rounded {
        average: bool,
        places: i128,
        mode: RoundMode,
    },
}

pub(crate) fn label(language: Language, key: NoticeTotalsWord, args: &[&str]) -> String {
    wording::fill(language, Word::Notice(NoticeWord::Totals(key)), args)
}

/// 丸めの桁 `word`（-38〜10・負なら整数部の桁）。`:calc` と `:check-split` の `round` で同じ範囲を使う。
pub(crate) fn places(word: &str) -> Option<i128> {
    let places = word.parse::<i128>().ok()?;
    (-38..=i128::from(nene_ledger_core::ratio::WRITTEN_SCALE))
        .contains(&places)
        .then_some(places)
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

    fn choices(input: &str) -> Option<Vec<Self>> {
        if input.trim_end() == ":calc more" {
            return Some(alloc::vec![Self::Median, Self::Distinct]);
        }
        let mut args = input.split_ascii_whitespace();
        (args.next()? == ":calc").then_some(())?;
        let Some(source) = args.next() else {
            return Some(Self::ALL.to_vec());
        };
        let average = match source {
            "sum" => false,
            "average" => true,
            _ => return None,
        };
        let places = places(args.next()?)?;
        args.next().is_none().then_some(())?;
        Some(
            [RoundMode::Half, RoundMode::Down, RoundMode::Up]
                .map(|mode| Self::Rounded {
                    average,
                    places,
                    mode,
                })
                .to_vec(),
        )
    }

    fn name(self) -> &'static str {
        match self {
            Self::Sum => "SUM",
            Self::Average => "AVERAGE",
            Self::Count => "COUNT",
            Self::CountA => "COUNTA",
            Self::CountBlank => "COUNTBLANK",
            Self::Min => "MIN",
            Self::Max => "MAX",
            Self::Median => "MEDIAN",
            Self::Distinct => "COUNTUNIQUE",
            Self::Rounded { mode, .. } => match mode {
                RoundMode::Half => "ROUND",
                RoundMode::Down => "ROUNDDOWN",
                RoundMode::Up => "ROUNDUP",
            },
        }
    }

    fn rounded(
        stats: SelectionStats,
        average: bool,
        places: i128,
        mode: RoundMode,
    ) -> Option<String> {
        let sum = Ratio::from_decimal(stats.sum()?)?;
        let exact = if average {
            sum.checked_div(Ratio::new(i128::from(stats.numbers()), 1)?)?
        } else {
            sum
        };
        exact.rounded(places, mode)?.to_plain()
    }

    fn value(self, stats: SelectionStats) -> Option<String> {
        match self {
            Self::Sum | Self::Rounded { .. } if stats.numbers() == 0 => None,
            Self::Rounded {
                average,
                places,
                mode,
            } => Self::rounded(stats, average, places, mode),
            Self::Sum => Some(stats.sum()?.to_plain()),
            Self::Average => Some(stats.average()?.to_plain()),
            Self::Count => Some(format!("{}", stats.numbers())),
            Self::CountA => Some(format!("{}", stats.cells())),
            Self::CountBlank => Some(format!("{}", stats.empties())),
            Self::Min => Some(stats.extremes()?.0.to_plain()),
            Self::Max => Some(stats.extremes()?.1.to_plain()),
            Self::Median => Some(stats.details()?.0?.to_plain()),
            Self::Distinct => Some(format!("{}", stats.details()?.1?)),
        }
    }

    pub(crate) fn copy(input: &str, stats: SelectionStats, index: usize) -> Option<String> {
        Self::choices(input)?.get(index)?.value(stats)
    }

    pub(crate) fn lines(
        input: &str,
        language: Language,
        stats: SelectionStats,
        scope: &str,
    ) -> Vec<String> {
        if input.trim_end() == ":calc more" && stats.details().is_none() {
            return alloc::vec![String::from("MEDIAN  ·  COUNTUNIQUE   ↵")];
        }
        let Some(choices) = Self::choices(input) else {
            return alloc::vec![String::from(
                ":calc more   ·   :calc sum 2   ·   :calc average -1   ·   -38…10"
            )];
        };
        let missing = if stats.numbers() == 0 {
            NoticeTotalsWord::NoNumbers
        } else {
            NoticeTotalsWord::Overflow
        };
        let mut lines: Vec<_> = choices
            .iter()
            .map(|function| {
                let name = function.name();
                match function.value(stats) {
                    Some(value) => format!("{name}   {value}"),
                    None if *function == Self::Distinct
                        || (*function == Self::Median
                            && stats.numbers()
                                > u64::try_from(crate::quartile_values::LIMIT)
                                    .unwrap_or(u64::MAX)) =>
                    {
                        format!(
                            "{name}   —  {}",
                            label(language, NoticeTotalsWord::DetailLimit, &[])
                        )
                    }
                    None => format!("{name}   —  {}", label(language, missing, &[])),
                }
            })
            .collect();
        let count = |key, value| label(language, key, &[&group_digits(value)]);
        lines.push(format!(
            "{scope} · {}",
            count(NoticeTotalsWord::NotNumbers, stats.not_numbers())
        ));
        if stats.mixes_currencies() {
            lines.push(label(language, NoticeTotalsWord::MixedCurrencies, &[]));
        }
        if stats.ragged_rows() > 0 {
            lines.push(count(NoticeTotalsWord::RaggedRows, stats.ragged_rows()));
        }
        if stats.rewritten() > 0 {
            lines.push(count(NoticeTotalsWord::Rewritten, stats.rewritten()));
        }
        lines.push(String::from("↑ ↓    Ctrl+C    Esc"));
        if input == ":calc" {
            lines.push(String::from(
                ":calc more  ↵   ·   :calc sum 2   ·   :calc average 2",
            ));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculation_rounds_before_display_precision_and_preserves_sign() {
        let mut stats = SelectionStats::empty();
        stats.add("-1.2349999");
        stats.add("-1.2349999");
        stats.add("x");
        assert_eq!(stats.average().unwrap().to_plain(), "-1.235");
        for (input, expected) in [
            (":calc average 2", ["-1.23", "-1.23", "-1.24"]),
            (":calc sum 2", ["-2.47", "-2.46", "-2.47"]),
            (":calc sum -1", ["0", "0", "-10"]),
            (
                ":calc average 10",
                ["-1.2349999", "-1.2349999", "-1.2349999"],
            ),
        ] {
            for (index, value) in expected.into_iter().enumerate() {
                assert_eq!(
                    Calculation::copy(input, stats, index).as_deref(),
                    Some(value)
                );
            }
        }
        for input in [
            ":calc min 0",
            ":calc average",
            ":calc sum 11",
            ":calc sum -39",
            ":calc sum 1 x",
        ] {
            assert_eq!(Calculation::copy(input, stats, 0), None);
        }
        assert_eq!(
            Calculation::copy(":calc average 0", SelectionStats::empty(), 0),
            None
        );
    }

    #[test]
    fn calculation_counts_distinguish_missing_blank_and_non_numeric() {
        let mut stats = SelectionStats::empty();
        let cells = [Some("1.5"), Some("2"), Some("=5"), Some(""), None];
        stats.add_cells(|i| cells[i], core::slice::from_ref(&(0..=4)));
        for (index, expected) in ["3.5", "1.75", "2", "3", "1", "1.5", "2"]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                Calculation::copy(":calc", stats, index).as_deref(),
                Some(expected)
            );
        }
        assert_eq!(Calculation::copy(":calc", stats, 7), None);
        assert_eq!(stats.not_numbers(), 1);
    }

    #[test]
    fn calculation_never_copies_a_missing_or_overflowed_sum() {
        let mut stats = SelectionStats::empty();
        stats.add("=");
        assert_eq!(Calculation::copy(":calc", stats, 0), None);
        assert_eq!(Calculation::copy(":calc", stats, 2).as_deref(), Some("0"));
        stats.add("2");
        stats.add("1e-38");
        assert_eq!(Calculation::copy(":calc", stats, 0), None);
        assert_eq!(Calculation::copy(":calc", stats, 1), None);
        assert_eq!(Calculation::copy(":calc", stats, 6).as_deref(), Some("2"));
    }
}
