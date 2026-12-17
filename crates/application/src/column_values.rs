//! 列の一意な値。表示用の省略・改行置換とは別に元の値を保持する。
use crate::value_counts::ValueCounts;

use alloc::{collections::BTreeSet, string::String, vec::Vec};
use nene_ledger_core::{find_options::FindOptions, find_query::FindQuery};

const MAX_VALUES: usize = 10_000;
const MAX_BYTES: usize = 4096;
// 従来の一覧が保持できた文字列の総量（256種類 × 4096バイト）を維持する。
const MAX_TOTAL_BYTES: usize = 1_048_576;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ColumnValues {
    pub transform: Option<alloc::boxed::Box<crate::transform_preview::TransformPreview>>,
    pub ranks: crate::quartile_values::QuartileValues,
    pub estimate: Option<(crate::cardinality::Cardinality, u64)>,
    pub counts: ValueCounts,
    /// 通常の要約でだけ保持する上位の原文と件数。
    pub ranked: Vec<(String, u64)>,
    pub summary: Option<alloc::boxed::Box<crate::column_summary::ColumnSummary>>,
    pub checked: BTreeSet<String>,
    pub visible: Vec<String>,
    pub overflow: bool,
}

impl ColumnValues {
    pub(crate) fn new() -> Self {
        Self {
            transform: None,
            ranks: crate::quartile_values::QuartileValues::empty(),
            estimate: None,
            counts: ValueCounts::empty(),
            ranked: Vec::new(),
            summary: None,
            checked: BTreeSet::new(),
            visible: Vec::new(),
            overflow: false,
        }
    }
    pub(crate) fn finish(mut self) -> Self {
        if let Some((model, minimum)) = self.estimate.take()
            && let Some(stats) = &mut self.summary
        {
            stats.estimated_kinds = Some(model.estimate().max(minimum).min(stats.nonempty()));
        }
        if !self.overflow
            && let Some(stats) = &mut self.summary
        {
            if let Some(limits) = stats
                .numeric
                .and_then(crate::selection_stats::SelectionStats::extremes)
            {
                stats.histogram = self.ranks.histogram(limits);
            }
            stats.quartiles = self.ranks.finish();
            stats.estimated_quartiles = self.ranks.estimates();
            stats.finish(&self.counts);
            if stats.frequencies.is_some() {
                self.ranked = self.counts.top(5);
            }
        }
        self
    }

    pub(crate) fn visit_cell(&mut self, cell: Option<&str>) {
        if let Some(preview) = &mut self.transform {
            preview.visit(cell);
            return;
        }
        if let Some(stats) = &mut self.summary {
            stats.visit(cell, &mut self.ranks);
            if !stats.needs_frequencies() {
                return;
            }
        }
        if let Some(value) = cell {
            self.add(value);
        }
    }

    pub(crate) fn add(&mut self, value: &str) {
        if !self.overflow
            && (value.len() > MAX_BYTES || !self.counts.add(value, MAX_VALUES, MAX_TOTAL_BYTES))
        {
            self.start_estimate(value);
            self.overflow = true;
            self.counts = ValueCounts::empty();
        }
        if let Some((model, _)) = &mut self.estimate {
            model.add(value);
        }
    }

    fn start_estimate(&mut self, value: &str) {
        if self.summary.is_some() {
            let mut model = crate::cardinality::Cardinality::new();
            for prior in self.counts.values().keys() {
                model.add(prior);
            }
            // 上限を超えた値は既存のどのキーとも異なる。
            let known = self
                .counts
                .values()
                .keys()
                .filter(|key| !key.is_empty())
                .count();
            let minimum = u64::try_from(known).unwrap_or_default() + u64::from(!value.is_empty());
            self.estimate = Some((model, minimum));
        }
    }

    pub(crate) fn search(&mut self, query: &str) {
        let find = FindQuery::new(query, FindOptions::standard());
        self.visible = self
            .counts
            .values()
            .keys()
            .filter(|value| query.is_empty() || find.matches(value))
            .cloned()
            .collect();
    }

    pub(crate) fn all(&self) -> bool {
        if self.visible.len() == self.counts.values().len() {
            return !self.visible.is_empty() && self.checked.len() == self.visible.len();
        }
        !self.visible.is_empty()
            && self
                .visible
                .iter()
                .all(|value| self.checked.contains(value))
    }

    pub(crate) fn toggle(&mut self, index: usize) {
        if index == 0 {
            let all = self.all();
            if all {
                self.checked
                    .retain(|value| self.visible.binary_search(value).is_err());
            } else {
                self.checked.extend(self.visible.iter().cloned());
            }
        } else if let Some(value) = self.visible.get(index.saturating_sub(1))
            && !self.checked.remove(value)
        {
            self.checked.insert(value.clone());
        }
    }

    pub(crate) fn command(&self, column: usize) -> String {
        if self.checked.iter().eq(self.counts.values().keys()) {
            return alloc::format!(":filter {column} clear");
        }
        self.exact_command(column)
    }

    pub(crate) fn frequency_command(
        &mut self,
        column: usize,
        matches: impl Fn(u64) -> bool,
    ) -> Option<String> {
        self.summary.as_ref()?.frequencies?;
        self.checked = self
            .counts
            .values()
            .iter()
            .filter(|(text, count)| !text.is_empty() && matches(**count))
            .map(|(text, _)| text.clone())
            .collect();
        (!self.checked.is_empty()).then(|| self.exact_command(column))
    }

    pub(crate) fn ranked_command(&mut self, column: usize, index: usize) -> Option<String> {
        let (text, _) = self.ranked.get(index)?;
        self.checked.clear();
        self.checked.insert(text.clone());
        Some(self.exact_command(column))
    }

    fn exact_command(&self, column: usize) -> String {
        use core::fmt::Write;
        // 区切り文字・空文字・改行を含む値も 1 つの条件として往復する。
        let mut command = alloc::format!(":filter {column} text in");
        for value in &self.checked {
            command.push_str(" +");
            for byte in value.bytes() {
                let _ = write!(command, "{byte:02x}");
            }
        }
        command
    }
}

/// one-of= に続く1行を、表本体と同じ CSV 規則で区切る。
pub(crate) fn choices(input: &str) -> Option<BTreeSet<String>> {
    let mut set = BTreeSet::new();
    for item in csv_names(input)? {
        set.insert(item).then_some(())?;
    }
    Some(set)
}

/// 1行の CSV を、並びと表記を保って読む。空の項目は許さない。
pub(crate) fn csv_names(input: &str) -> Option<alloc::vec::Vec<String>> {
    use nene_ledger_core::{dialect::Dialect, records::Records, row_shape::RowShape, value::value};
    (input.len() <= MAX_TOTAL_BYTES && !input.contains(['\r', '\n'])).then_some(())?;
    let dialect = Dialect::rfc4180();
    let row = Records::new(input.as_bytes(), dialect).next()?;
    (row.shape() == RowShape::Complete && row.fields().len() <= MAX_VALUES).then_some(())?;
    let mut result = alloc::vec::Vec::with_capacity(row.fields().len());
    for &field in row.fields() {
        let text = String::from_utf8(value(input.as_bytes(), field, &dialect)).ok()?;
        (!text.is_empty() && text.len() <= MAX_BYTES).then_some(())?;
        result.push(text);
    }
    (!result.is_empty()).then_some(result)
}

/// 名前 `name` を 1 行の CSV の項目として書く形。`"` か、区切りに当たる字 `special` を含めば引用符で囲み、中の `"` を
/// 2 つ重ねる（[`csv_names`] で読み戻せる）。
pub(crate) fn csv_field(name: &str, special: impl Fn(char) -> bool) -> String {
    if name.contains('"') || name.chars().any(special) {
        alloc::format!("\"{}\"", name.replace('"', "\"\""))
    } else {
        String::from(name)
    }
}

pub(crate) fn decode(input: &str) -> Option<BTreeSet<String>> {
    let mut values = BTreeSet::new();
    let mut remaining = MAX_TOTAL_BYTES;
    for part in input.split_ascii_whitespace() {
        let digits = part.strip_prefix('+')?;
        if !digits.is_ascii()
            || digits.len() > MAX_BYTES * 2
            || !digits.len().is_multiple_of(2)
            || values.len() >= MAX_VALUES
        {
            return None;
        }
        remaining = remaining.checked_sub(digits.len() / 2)?;
        let bytes = digits
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).ok()?, 16).ok())
            .collect::<Option<Vec<_>>>()?;
        values.insert(String::from_utf8(bytes).ok()?);
    }
    Some(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row_query::RowQuery;

    #[test]
    fn column_values_choice_limits_apply_after_unquoting() {
        let encoded = alloc::format!("\"{}\"", "あ".repeat(MAX_BYTES / 3));
        assert!(choices(&encoded).is_some());
        assert!(choices(&"x".repeat(MAX_BYTES + 1)).is_none());
        let exact = (0..MAX_VALUES)
            .map(|n| alloc::format!("{n}"))
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(choices(&exact).unwrap().len(), MAX_VALUES);
        assert!(choices(&alloc::format!("{exact},extra")).is_none());
        assert!(choices("a\nb").is_none());
        assert!(choices(&"x".repeat(MAX_TOTAL_BYTES + 1)).is_none());
    }

    #[test]
    fn column_values_includes_blank_and_keeps_separators_literal() {
        let mut scan = RowQuery::distinct(1);
        let special = "亜; filter 2 text empty\n東京";
        for value in [special, "", "other", special] {
            assert!(scan.push(1, &[Some(String::from(value))]));
        }
        let mut values = scan.finish().into_values().unwrap();
        assert_eq!(values.counts.values().len(), 3);
        values.search("東京");
        values.toggle(0);
        values.search("");
        values.toggle(1);
        let query = RowQuery::parse(&values.command(1), 1).unwrap();
        assert!(query.accepts(special));
        assert!(query.accepts(""));
        assert!(!query.accepts("other"));
        values.toggle(0);
        assert_eq!(values.command(1), ":filter 1 clear");
        values.toggle(0);
        assert!(!RowQuery::parse(&values.command(1), 1).unwrap().accepts(""));
    }

    #[test]
    fn column_values_count_duplicates_before_testing_the_limit() {
        let mut values = ColumnValues::new();
        for n in 0..MAX_VALUES {
            values.add(&alloc::format!("{n:05}"));
        }
        values.add("00000");
        assert_eq!(values.counts.values().get("00000"), Some(&2));
        values.search("");
        values.toggle(0);
        values.toggle(2);
        let query = RowQuery::parse(&values.command(1), 1).unwrap();
        assert!(query.accepts("00000"));
        assert!(!query.accepts("00001"));
        assert!(query.accepts("09999"));
    }

    #[test]
    fn column_values_reject_a_combined_byte_overflow() {
        let mut scan = RowQuery::distinct(1);
        for n in 0_usize..256 {
            assert!(scan.push(
                0,
                &[Some(alloc::format!("{n:04}{}", "x".repeat(MAX_BYTES - 4)))]
            ));
        }
        assert!(!scan.values_limited());
        assert!(scan.push(0, &[Some(String::from("a"))]));
        assert!(scan.values_limited());
        assert!(
            scan.finish()
                .into_values()
                .unwrap()
                .counts
                .values()
                .is_empty()
        );
    }

    #[test]
    fn column_values_limits_never_offer_a_partial_list() {
        let mut values = ColumnValues::new();
        for i in 0_usize..=MAX_VALUES {
            values.add(&alloc::format!("{i}"));
        }
        assert!(values.overflow && values.counts.values().is_empty());
        let mut long = ColumnValues::new();
        long.add(&"x".repeat(4097));
        assert!(long.overflow);
    }

    #[test]
    fn column_values_clear_keeps_other_columns_and_sort() {
        let view = RowQuery::parse(
            ":filter 1 text in +61; sort 1 num desc; filter 2 text = Tokyo",
            2,
        )
        .unwrap()
        .finish();
        assert_eq!(
            view.combined(":filter 1 clear"),
            ":sort 1 num desc; filter 2 text = Tokyo"
        );
        let last = RowQuery::parse(":filter 1 text empty", 1).unwrap().finish();
        assert_eq!(last.combined(":filter 1 clear"), ":clear");
    }
}
