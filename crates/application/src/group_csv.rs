//! グループ集計の書き出し `名前.group.csv`（ADR 0055 の決定 2 の 7）。RFC 4180・CRLF。1 行に「組 × 集計の列 × 単位」を
//! 書く縦長の形で、`sum` の節が無ければ 1 つの組を 1 行にして件数だけを書く。自前の列は英小文字の決まった見出し、
//! 組の列はその列の名前を見出しにする。式に見える値も、ほかの書き出しと同じく、そのまま書く。

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::group_key::GroupKey;
use nene_ledger_core::group_part::GroupPart;
use nene_ledger_core::line_ending::LineEnding;
use nene_ledger_core::plan_sink::PlanSink;
use nene_ledger_core::quote_policy::QuotePolicy;
use nene_ledger_core::row_export::exported_row_checked;

use crate::column_totals::ColumnTotals;
use crate::group_entry::GroupEntry;
use crate::group_page::GroupScope;
use crate::group_tally::GroupTally;
use crate::sum_tally::SumTally;
use crate::unit_key::UnitKey;

/// 集計の列の見出し（`sum` の節があるときだけ）。
const SUM_HEADINGS: [&str; 11] = [
    "sum_column",
    "unit",
    "rule",
    "used",
    "zero",
    "blank",
    "blank_zero",
    "unmeasured",
    "not_number",
    "total",
    "average",
];

/// 書く本文の行の数（見出しを除く）。
#[must_use]
pub fn row_count(tally: &GroupTally) -> u64 {
    let rows: usize = if tally.command().sums().is_empty() {
        tally.groups().len()
    } else {
        tally
            .groups()
            .iter()
            .flat_map(GroupEntry::sums)
            .map(|totals| totals.groups().len())
            .sum()
    };
    u64::try_from(rows).unwrap_or(u64::MAX)
}

/// 先頭の BOM と全部の行を書き先 `sink` に渡す。やめたか書けない値があれば `false`。
pub fn write(
    tally: &GroupTally,
    scope: GroupScope,
    (sink, stop): (&mut dyn PlanSink, &dyn Fn() -> bool),
) -> bool {
    sink.text("\u{FEFF}");
    if !emit(&headings(tally), sink, stop) {
        return false;
    }
    let (filtered, total) = scope;
    let scope_word = if filtered { "shown_rows" } else { "all_rows" };
    let fixed = [
        String::from(scope_word),
        tally.rows().to_string(),
        total.to_string(),
    ];
    for entry in tally.groups() {
        let mut head = fixed.to_vec();
        head.extend(entry.keys().iter().map(key_value));
        head.extend(entry.keys().iter().map(|key| String::from(key_kind(key))));
        head.push(entry.rows().to_string());
        let rows = sum_rows(entry);
        if rows.is_empty() && !emit(&head, sink, stop) {
            return false;
        }
        for row in rows {
            let mut line = head.clone();
            line.extend(row);
            if !emit(&line, sink, stop) {
                return false;
            }
        }
    }
    true
}

/// 見出しの行。
fn headings(tally: &GroupTally) -> Vec<String> {
    let mut headings: Vec<String> = ["scope", "target_rows", "total_rows"]
        .map(String::from)
        .to_vec();
    let keys = tally.command().keys();
    headings.extend(keys.iter().map(|(column, part)| {
        let label = tally.label(*column);
        match part {
            GroupPart::Text => label,
            GroupPart::Year | GroupPart::Month | GroupPart::Day => {
                alloc::format!("{label} ({})", part.word())
            }
        }
    }));
    headings.extend((1..=keys.len()).map(|n| alloc::format!("key{n}_kind")));
    headings.push(String::from("group_rows"));
    if !tally.command().sums().is_empty() {
        headings.extend(SUM_HEADINGS.map(String::from));
    }
    headings
}

/// 組の値の項目（空欄・セルが無い・日付と読めないは空で、種類の列が区別する）。
fn key_value(key: &GroupKey) -> String {
    match key {
        GroupKey::Value(value) => value.clone(),
        GroupKey::Blank | GroupKey::Missing | GroupKey::Unreadable => String::new(),
    }
}

/// 組の値の種類（`value`・`blank`・`missing`・`unreadable`）。
const fn key_kind(key: &GroupKey) -> &'static str {
    match key {
        GroupKey::Value(_) => "value",
        GroupKey::Blank => "blank",
        GroupKey::Missing => "missing",
        GroupKey::Unreadable => "unreadable",
    }
}

/// 1 つの組の、集計の列 × 単位の行の後ろ半分。
fn sum_rows(entry: &GroupEntry) -> Vec<Vec<String>> {
    entry
        .sums()
        .iter()
        .flat_map(|totals| {
            totals
                .groups()
                .iter()
                .map(move |(unit, [tally, _])| sum_fields(totals, unit, tally))
        })
        .collect()
}

/// 集計の列 `totals` の単位 `unit` の項目。合計が収まらなければ `uncountable`、平均が無ければ空。
fn sum_fields(totals: &ColumnTotals, unit: &UnitKey, tally: &SumTally) -> Vec<String> {
    let mut unit_text = String::from(unit.unit().unwrap_or_default());
    let symbol = unit.mark().symbol();
    if !symbol.is_empty() {
        if !unit_text.is_empty() {
            unit_text.push(' ');
        }
        unit_text.push_str(symbol);
    }
    let total = tally.total().map_or_else(
        || String::from("uncountable"),
        nene_ledger_core::decimal::Decimal::to_plain,
    );
    let average = match tally.average_shown() {
        crate::sum_average::SumAverage::Value(value) => value.to_plain(),
        crate::sum_average::SumAverage::Uncountable => String::from("uncountable"),
        crate::sum_average::SumAverage::NoRows => String::new(),
    };
    let mut fields = Vec::from([
        String::from(totals.label()),
        unit_text,
        totals.sum().rules().text(),
    ]);
    fields.extend(
        [
            tally.used(),
            tally.zeros(),
            tally.blanks(),
            tally.blank_zeros(),
            tally.unmeasured(),
            tally.not_numbers(),
        ]
        .map(|count| count.to_string()),
    );
    fields.extend([total, average]);
    fields
}

/// 1 行を書く。
fn emit(fields: &[String], sink: &mut dyn PlanSink, stop: &dyn Fn() -> bool) -> bool {
    let Ok(line) = exported_row_checked(
        fields,
        (&Dialect::rfc4180(), QuotePolicy::AsNeeded),
        LineEnding::CrLf,
        stop,
    ) else {
        return false;
    };
    sink.text(&line);
    sink.text("\r\n");
    !sink.stopped()
}
