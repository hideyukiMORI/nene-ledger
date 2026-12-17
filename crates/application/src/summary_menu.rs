//! 見出しの列要約。行の種類と空欄を区別し、選べる行には矢印を付ける。
use crate::column_summary::ColumnSummary;
use crate::status_line::group_digits;
use alloc::{format, string::String, vec::Vec};
use nene_ledger_core::language::Language;

use crate::column_menu::message;
use nene_ledger_core::column_menu_word::ColumnMenuWord as MenuWord;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Text,
    Numbers,
    Dates,
    Sort,
}

pub(crate) fn label(language: Language) -> &'static str {
    message(language, MenuWord::Summary)
}

pub(crate) fn rows(language: Language, stats: &ColumnSummary, visible: bool) -> Vec<String> {
    if let Some((numbers, dates)) = stats.readable {
        return sort_rows(language, stats, numbers, dates);
    }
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
    if let Some(dates) = stats.dates {
        return date_rows(language, stats, dates, heading);
    }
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
        let singles = u64::try_from(kinds.saturating_sub(groups)).unwrap_or(u64::MAX);
        items.push(action(message(language, MenuWord::Singletons), singles));
        items.push(format!("{distinct}    {kinds}"));
        items.push(format!("{repeated}    {groups}"));
    } else if let Some(estimate) = stats.estimated_kinds {
        let label = message(language, MenuWord::EstimatedDistinct);
        items.push(format!("{label}    {}", group_digits(estimate)));
    }
    let range = stats
        .lengths
        .map_or_else(|| String::from("—"), |(a, b)| format!("{a} – {b}"));
    items.push(format!("{length}    {range}"));
    items
}

/// 範囲・重複・空欄・欠落・数・一度だけ・種類・重複種類・長さ・分母の後。
pub(crate) const TOP_START: usize = 10;

pub(crate) fn append_top(
    language: Language,
    stats: &ColumnSummary,
    ranked: &[(String, u64)],
    items: &mut Vec<String>,
) {
    let nonempty = stats.nonempty();
    if ranked.is_empty() || nonempty == 0 {
        return;
    }
    items.push(format!(
        "{}  {}",
        message(language, MenuWord::Top),
        group_digits(nonempty)
    ));
    for (value, count) in ranked {
        let share = percentage(*count, nonempty);
        let text = visible_text(value);
        items.push(format!("{}  {share}   ›  {text}", group_digits(*count)));
    }
}

fn sort_rows(language: Language, stats: &ColumnSummary, numbers: u64, dates: u64) -> Vec<String> {
    let total = stats.nonempty();
    let word = |key| message(language, key);
    let mut items = Vec::new();
    for (key, count) in [
        (MenuWord::Text, total),
        (MenuWord::Number, numbers),
        (MenuWord::Date, dates),
    ] {
        let name = word(key);
        let share = percentage(count, total);
        for arrow in ["↑", "↓"] {
            items.push(format!("{arrow}   {name}    {share}"));
        }
    }
    items.push(format!(
        "{}  {}",
        word(MenuWord::Visible),
        group_digits(stats.rows)
    ));
    items.push(format!(
        "{}  {}",
        word(MenuWord::Nonempty),
        group_digits(total)
    ));
    items.push(String::from(word(MenuWord::UnreadableLast)));
    items
}

fn percentage(count: u64, total: u64) -> String {
    if total == 0 {
        return String::from("—");
    }
    let amount = u128::from(count) * 1000 + u128::from(total / 2);
    let tenths = amount / u128::from(total);
    if tenths == 0 && count > 0 {
        String::from("<0.1%")
    } else if tenths == 1000 && count < total {
        String::from(">99.9%")
    } else {
        format!("{}.{}%", tenths / 10, tenths % 10)
    }
}

pub(crate) fn visible_text(value: &str) -> String {
    // 実際の改行と、記号「↵」そのものを含む値も見分けられるようにする。
    if value.trim() != value || value.contains(['"', '\\']) || value.chars().any(char::is_control) {
        format!("\"{}\"", value.escape_debug())
    } else {
        String::from(value)
    }
}

fn totals_label(
    language: Language,
    key: nene_ledger_core::notice_totals_word::NoticeTotalsWord,
    args: &[&str],
) -> String {
    use nene_ledger_core::{notice_word::NoticeWord, word::Word, wording};
    wording::fill(language, Word::Notice(NoticeWord::Totals(key)), args)
}

fn date_rows(
    language: Language,
    stats: &ColumnSummary,
    dates: crate::date_summary::DateSummary,
    heading: String,
) -> Vec<String> {
    let word = |key| message(language, key);
    let total = stats.nonempty();
    let failed = total.saturating_sub(dates.count);
    let marker = |count| if count > 0 { "   ›" } else { "" };
    let mut items = alloc::vec![
        heading,
        format!("‹   {}", label(language)),
        format!(
            "{}  {}{}",
            word(MenuWord::InvalidDates),
            group_digits(failed),
            marker(failed)
        ),
        format!(
            "{} {} · {} {}",
            word(MenuWord::BlankRows),
            group_digits(stats.blank),
            word(MenuWord::Missing),
            group_digits(stats.missing)
        ),
        format!(
            "{}  {} / {}  {}{}",
            word(MenuWord::Date),
            group_digits(dates.count),
            group_digits(total),
            percentage(dates.count, total),
            marker(dates.count)
        ),
    ];
    if let Some((first, last)) = dates.range {
        for (key, instant) in [(MenuWord::Minimum, first), (MenuWord::Maximum, last)] {
            let (y, m, d) = instant.date();
            let (hour, min, sec) = instant.time();
            items.push(format!(
                "{}  {y:04}-{m:02}-{d:02} {hour:02}:{min:02}:{sec:02}",
                word(key)
            ));
        }
    }
    items
}

fn numeric_rows(
    language: Language,
    stats: &ColumnSummary,
    numbers: crate::selection_stats::SelectionStats,
    heading: String,
) -> Vec<String> {
    use nene_ledger_core::notice_totals_word::NoticeTotalsWord as Totals;
    let total = |key, args: &[&str]| totals_label(language, key, args);
    let marker = |n| if n > 0 { "   ›" } else { "" };
    let read = numbers.numbers();
    let failed = numbers.not_numbers();
    let items = alloc::vec![
        heading,
        format!("‹   {}", label(language)),
        format!(
            "{}{}",
            total(Totals::NotNumbers, &[&group_digits(failed)]),
            marker(failed)
        ),
        format!(
            "{} {} · {} {}",
            message(language, MenuWord::BlankRows),
            group_digits(stats.blank),
            message(language, MenuWord::Missing),
            group_digits(stats.missing)
        ),
        format!(
            "{} / {}  {}{}",
            total(Totals::Numbers, &[&group_digits(read)]),
            group_digits(numbers.cells()),
            percentage(read, numbers.cells()),
            marker(read)
        ),
    ];
    numeric_details(language, items, stats, numbers)
}

fn numeric_details(
    language: Language,
    mut items: Vec<String>,
    stats: &ColumnSummary,
    numbers: crate::selection_stats::SelectionStats,
) -> Vec<String> {
    use crate::status_line::decimal_status;
    use nene_ledger_core::notice_totals_word::NoticeTotalsWord as Totals;
    let total = |key, args: &[&str]| totals_label(language, key, args);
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
    if numbers.mixes_currencies() {
        items.push(total(Totals::MixedCurrencies, &[]));
    }
    items.push(total(Totals::Sum, &[&value(numbers.sum())]));
    items.push(total(Totals::Average, &[&value(numbers.average())]));
    if let Some([lower, middle, upper]) = stats.quartiles {
        items.push(total(Totals::Median, &[&value(middle)]));
        items.push(total(Totals::Quartile, &["1", &value(lower)]));
        items.push(total(Totals::Quartile, &["3", &value(upper)]));
    } else {
        if let Some([lower, middle, upper]) = stats.estimated_quartiles {
            let label = total(Totals::Estimate, &[]);
            let approx = |line: String| format!("{label} · {line}");
            items.push(approx(total(Totals::Median, &[&decimal_status(middle)])));
            items.push(approx(total(
                Totals::Quartile,
                &["1", &decimal_status(lower)],
            )));
            items.push(approx(total(
                Totals::Quartile,
                &["3", &decimal_status(upper)],
            )));
        }
        let limit = u64::try_from(crate::quartile_values::LIMIT).unwrap_or(u64::MAX);
        items.push(total(Totals::QuartileLimit, &[&group_digits(limit)]));
    }
    if numbers.rewritten() > 0 {
        items.push(total(
            Totals::Rewritten,
            &[&group_digits(numbers.rewritten())],
        ));
    }
    if stats.quartiles.is_some() {
        histogram_rows(language, &mut items, stats, (low, high));
    }
    items
}

fn histogram_rows(
    language: Language,
    items: &mut Vec<String>,
    stats: &ColumnSummary,
    (low, high): (
        nene_ledger_core::decimal::Decimal,
        nene_ledger_core::decimal::Decimal,
    ),
) {
    use nene_ledger_core::notice_totals_word::NoticeTotalsWord as Totals;
    let heading = totals_label(language, Totals::Histogram, &[]);
    if low.total_cmp(high).is_eq() {
        items.push(heading);
        items.push(format!("= {}", low.trimmed().to_plain()));
        return;
    }
    let Some([a, b, c]) = crate::quartile_values::boundaries((low, high)) else {
        items.push(format!(
            "{heading} · {}",
            totals_label(language, Totals::Overflow, &[])
        ));
        return;
    };
    if stats.histogram.is_none() {
        return;
    }
    items.push(heading);
    for (left, right, end) in [(low, a, ")"), (a, b, ")"), (b, c, ")"), (c, high, "]")] {
        items.push(format!(
            "[{}, {}{end}",
            left.trimmed().to_plain(),
            right.trimmed().to_plain()
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn column_summary_ranked_labels_distinguish_controls_and_literal_characters() {
        assert_ne!(visible_text("x\ny"), visible_text("x↵y"));
        assert_ne!(visible_text("x\ny"), visible_text("x\\ny"));
        assert_ne!(visible_text(" x "), visible_text("\" x \""));
        assert_eq!(visible_text("001"), "001");
    }
    #[test]
    fn column_summary_ranked_values_exclude_missing_and_blank_and_keep_ties_stable() {
        let mut query = RowQuery::summary(1);
        for value in ["z", "x", "a", "1", "001", "001", "v", "w", ""] {
            assert!(query.push(0, &[Some(String::from(value))]));
        }
        assert!(query.push(1, &[]));
        let values = query.finish().into_values().unwrap();
        let stats = values.summary.as_ref().unwrap();
        let mut items = rows(Language::English, stats, true);
        append_top(Language::English, stats, &values.ranked, &mut items);
        assert_eq!(items[5], "Values appearing once    6   ›");
        assert_eq!(items.len(), TOP_START + 5);
        assert_eq!(items[TOP_START - 1], "Top 5 · Non-empty cells  8");
        assert_eq!(items[TOP_START], "2  25.0%   ›  001");
        assert_eq!(items[TOP_START + 1], "1  12.5%   ›  1");
        assert!(items.last().unwrap().ends_with("  w"));
    }

    #[test]
    fn column_summary_estimate_is_labelled_and_cannot_filter() {
        let mut scan = RowQuery::summary(1);
        let large = "A".repeat(4097);
        for value in ["A", "A", "", large.as_str()] {
            assert!(scan.push(0, &[Some(String::from(value))]));
        }
        let result = scan.finish();
        let stats = result.column_summary().unwrap();
        let items = rows(Language::Japanese, stats, false);
        assert_eq!(items[5], "種類（概算）    2");
        assert!(items[1].contains("重複"));
        let mut values = result.into_values().unwrap();
        assert!(values.frequency_command(1, |n| n > 1).is_none());
        assert!(values.frequency_command(1, |n| n == 1).is_none());
    }

    #[test]
    fn column_summary_ranked_extreme_shares_do_not_hide_exceptions() {
        let stats = ColumnSummary {
            rows: u64::MAX,
            ..ColumnSummary::empty()
        };
        let mut items = Vec::new();
        append_top(
            Language::English,
            &stats,
            &[(String::from("a"), u64::MAX - 1), (String::from("b"), 1)],
            &mut items,
        );
        assert!(items[1].contains(">99.9%"));
        assert!(items[2].contains("<0.1%"));
    }
    use crate::row_query::RowQuery;
    #[test]
    fn column_summary_quartiles_over_limit_mark_every_estimate() {
        let mut query = RowQuery::numbers(1);
        let cell = [Some(String::from("3"))];
        for _ in 0..=crate::quartile_values::LIMIT {
            assert!(query.push(0, &cell));
        }
        let result = query.finish();
        let stats = result.column_summary().unwrap();
        assert_eq!(stats.quartiles, None);
        assert_eq!(stats.histogram, None);
        let items = rows(Language::English, stats, true);
        assert_eq!(
            items
                .iter()
                .filter(|line| line.starts_with("Estimate · ") && line.ends_with('3'))
                .count(),
            3
        );
        assert!(items.last().unwrap().contains("1,048,576"));
    }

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
            "数でない 1   ›",
            "空欄 1 · 欠落 1",
            "数値 3 / 4  75.0%   ›",
            "合計 0",
            "平均 0",
            "最小  -4",
            "最大  3",
            "表記を読み替えた 1",
        ] {
            assert!(items.iter().any(|item| item == text), "{text} {items:?}");
        }
        assert_eq!(numeric(&[None, Some("")])[4], "数値 0 / 0  —");
        assert_eq!(numeric(&[Some("1")])[4], "数値 1 / 1  100.0%   ›");
        let empty = numeric(&[None, Some("a")]);
        assert_eq!(empty[4], "数値 0 / 1  0.0%");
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
