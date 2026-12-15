//! 見出しの列要約。行の種類と空欄を区別し、選べる行には矢印を付ける。
use crate::column_summary::ColumnSummary;
use crate::status_line::group_digits;
use alloc::{format, string::String, vec::Vec};
use nene_ledger_core::language::Language;

use crate::column_menu::message;
use nene_ledger_core::column_menu_word::ColumnMenuWord as MenuWord;

pub(crate) fn label(language: Language) -> &'static str {
    message(language, MenuWord::Summary)
}

pub(crate) fn rows(language: Language, stats: &ColumnSummary, visible: bool) -> Vec<String> {
    let shown = message(language, MenuWord::Visible);
    let all = message(language, MenuWord::All);
    let duplicates = message(language, MenuWord::DuplicateRows);
    let blank = message(language, MenuWord::BlankRows);
    let missing = message(language, MenuWord::Missing);
    let distinct = message(language, MenuWord::Distinct);
    let repeated = message(language, MenuWord::Repeated);
    let length = message(language, MenuWord::Length);
    let limit = message(language, MenuWord::SummaryLimit);
    let scope = if visible { shown } else { all };
    let heading = format!("↔  {scope}    {}", group_digits(stats.rows));
    if let Some(numbers) = stats.numeric {
        return numeric_rows(language, stats, numbers, heading);
    }
    let action = |label: &str, n: u64| {
        let mark = if n == 0 { "" } else { "   ›" };
        format!("{label}    {}{mark}", group_digits(n))
    };
    let mut items = alloc::vec![
        heading,
        stats
            .frequencies
            .map_or_else(|| format!("⚠  {limit}"), |(_, _, n)| action(duplicates, n)),
        action(blank, stats.blank),
        format!("{missing}    {}", group_digits(stats.missing)),
        format!("{}   ›", message(language, MenuWord::AsNumbers)),
    ];
    if let Some((kinds, groups, _)) = stats.frequencies {
        items.push(format!("{distinct}    {kinds}"));
        items.push(format!("{repeated}    {groups}"));
    }
    let range = stats
        .lengths
        .map_or_else(|| String::from("—"), |(a, b)| format!("{a} – {b}"));
    items.push(format!("{length}    {range}"));
    items
}

fn numeric_rows(
    language: Language,
    stats: &ColumnSummary,
    numbers: crate::selection_stats::SelectionStats,
    heading: String,
) -> Vec<String> {
    use crate::status_line::decimal_status;
    use nene_ledger_core::{
        notice_totals_word::NoticeTotalsWord as Totals, notice_word::NoticeWord, word::Word,
        wording,
    };
    let total =
        |key, args: &[&str]| wording::fill(language, Word::Notice(NoticeWord::Totals(key)), args);
    let mut items = alloc::vec![
        heading,
        format!("‹   {}", label(language)),
        total(Totals::NotNumbers, &[&group_digits(numbers.not_numbers())]),
        format!(
            "{} {} · {} {}",
            message(language, MenuWord::BlankRows),
            group_digits(stats.blank),
            message(language, MenuWord::Missing),
            group_digits(stats.missing)
        ),
        total(Totals::Numbers, &[&group_digits(numbers.numbers())]),
    ];
    let Some((low, high)) = numbers.extremes() else {
        items.push(total(Totals::NoNumbers, &[]));
        return items;
    };
    let value = |v: Option<nene_ledger_core::decimal::Decimal>| {
        v.map_or_else(|| total(Totals::Overflow, &[]), decimal_status)
    };
    items.push(format!(
        "{}  {}",
        message(language, MenuWord::Minimum),
        decimal_status(low)
    ));
    items.push(format!(
        "{}  {}",
        message(language, MenuWord::Maximum),
        decimal_status(high)
    ));
    items.push(total(Totals::Sum, &[&value(numbers.sum())]));
    items.push(total(Totals::Average, &[&value(numbers.average())]));
    if numbers.rewritten() > 0 {
        items.push(total(
            Totals::Rewritten,
            &[&group_digits(numbers.rewritten())],
        ));
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row_query::RowQuery;
    fn numeric(values: &[Option<&str>]) -> Vec<String> {
        let mut query = RowQuery::numbers(1);
        for value in values {
            assert!(query.push(0, &[value.map(String::from)]));
        }
        let result = query.finish();
        let stats = result.column_summary().unwrap();
        assert_eq!(stats.frequencies, None);
        rows(Language::Japanese, stats, true)
    }
    #[test]
    fn column_summary_numbers_separate_zero_missing_and_unreadable() {
        let items = numeric(&[
            Some("001"),
            Some("３"),
            Some("-4"),
            Some("bad"),
            None,
            Some(""),
        ]);
        for text in [
            "数でない 1",
            "空欄 1 · 欠落 1",
            "数値 3",
            "合計 0",
            "平均 0",
            "最小  -4",
            "最大  3",
            "表記を読み替えた 1",
        ] {
            assert!(items.iter().any(|item| item == text), "{text} {items:?}");
        }
        let empty = numeric(&[None, Some("a")]);
        assert!(empty.iter().any(|item| item == "数値なし"));
        assert!(!empty.iter().any(|item| item.starts_with("合計")));
    }
    #[test]
    fn column_summary_numbers_overflow_keeps_extremes() {
        let items = numeric(&[Some("1e-38"), Some("2")]);
        for text in ["合計 桁あふれ", "平均 桁あふれ", "最大  2"] {
            assert!(items.iter().any(|item| item == text), "{items:?}");
        }
    }
}
