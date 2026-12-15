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

pub(crate) fn rows(language: Language, stats: ColumnSummary, visible: bool) -> Vec<String> {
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
    let action = |label: &str, n: u64| {
        let mark = if n == 0 { "" } else { "   ›" };
        format!("{label}    {}{mark}", group_digits(n))
    };
    let mut items = alloc::vec![
        format!("↔  {scope}    {}", group_digits(stats.rows)),
        stats
            .frequencies
            .map_or_else(|| format!("⚠  {limit}"), |(_, _, n)| action(duplicates, n)),
        action(blank, stats.blank),
        format!("{missing}    {}", group_digits(stats.missing)),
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
