//! 列の一意な値。表示用の省略・改行置換とは別に元の値を保持する。
use alloc::{collections::BTreeSet, string::String, vec::Vec};
use nene_ledger_core::{find_options::FindOptions, find_query::FindQuery};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ColumnValues {
    pub values: BTreeSet<String>,
    pub checked: BTreeSet<String>,
    pub visible: Vec<String>,
    pub overflow: bool,
}

impl ColumnValues {
    pub(crate) fn new() -> Self {
        Self {
            values: BTreeSet::new(),
            checked: BTreeSet::new(),
            visible: Vec::new(),
            overflow: false,
        }
    }
    pub(crate) fn add(&mut self, value: &str) {
        if self.overflow || (value.len() <= 4096 && self.values.contains(value)) {
            return;
        }
        if self.values.len() >= 256 || value.len() > 4096 {
            self.overflow = true;
            self.values.clear();
            return;
        }
        self.values.insert(String::from(value));
    }

    pub(crate) fn search(&mut self, query: &str) {
        let find = FindQuery::new(query, FindOptions::standard());
        self.visible = self
            .values
            .iter()
            .filter(|value| query.is_empty() || find.matches(value))
            .cloned()
            .collect();
    }

    pub(crate) fn all(&self) -> bool {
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
        use core::fmt::Write;
        if self.checked == self.values {
            return alloc::format!(":filter {column} clear");
        }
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

pub(crate) fn decode(input: &str) -> Option<BTreeSet<String>> {
    let mut values = BTreeSet::new();
    for part in input.split_ascii_whitespace() {
        let digits = part.strip_prefix('+')?;
        if !digits.is_ascii()
            || digits.len() > 8192
            || !digits.len().is_multiple_of(2)
            || values.len() >= 256
        {
            return None;
        }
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
    fn column_values_includes_blank_and_keeps_separators_literal() {
        let mut scan = RowQuery::distinct(1);
        let special = "亜; filter 2 text empty\n東京";
        for value in [special, "", "other", special] {
            assert!(scan.push(1, &[Some(String::from(value))]));
        }
        let mut values = scan.finish().into_values().unwrap();
        assert_eq!(values.values.len(), 3);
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
    fn column_values_limits_never_offer_a_partial_list() {
        let mut values = ColumnValues::new();
        for i in 0_usize..=256 {
            values.add(&alloc::format!("{i}"));
        }
        assert!(values.overflow && values.values.is_empty());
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
