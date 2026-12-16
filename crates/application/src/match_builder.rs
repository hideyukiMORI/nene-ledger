//! 左右の行をキーでまとめ、両方を読み終えてから分類する（DIFF-01）。

use crate::{
    match_entry::MatchEntry, match_failure::MatchFailure, match_group::MatchGroup,
    match_kind::MatchKind, match_record::MatchRecord, match_spec::MatchSpec,
};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use nene_ledger_core::row_id::RowId;

const MAX_ROWS: usize = 250_000;
const MAX_CELLS: usize = 1_000_000;
const MAX_TEXT: usize = 64 * 1024 * 1024;

/// 完了するまで候補の参照を外へ渡さない。
#[derive(Debug)]
pub struct MatchBuilder {
    spec: MatchSpec,
    groups: BTreeMap<Vec<Option<String>>, MatchGroup>,
    missing: Vec<MatchEntry>,
    bytes: usize,
    rows: [usize; 2],
    failed: Option<MatchFailure>,
}

impl MatchBuilder {
    /// 検査済みの列対応で開始。
    #[must_use]
    pub fn new(spec: MatchSpec) -> Self {
        Self {
            spec,
            groups: BTreeMap::new(),
            missing: Vec::new(),
            bytes: 0,
            rows: [0; 2],
            failed: None,
        }
    }

    /// 行番号は見出しを含む0始まり。セルは指定したキー列、比較列の順。
    ///
    /// # Errors
    /// 列数違いまたは上限超過で中止し、その後の確定も拒む。
    pub fn push(
        &mut self,
        right: bool,
        (line, row): (u64, RowId),
        cells: &[Option<String>],
    ) -> Result<(), MatchFailure> {
        if let Some(error) = self.failed {
            return Err(error);
        }
        if let Err(error) = self.account(right, cells) {
            self.failed = Some(error);
            return Err(error);
        }
        let (key, values) = cells.split_at(self.spec.keys());
        let missing = key
            .iter()
            .any(|field| field.as_ref().is_none_or(String::is_empty));
        let mut single = MatchGroup::empty();
        let group = if missing {
            &mut single
        } else {
            self.groups
                .entry(key.to_vec())
                .or_insert_with(MatchGroup::empty)
        };
        let target = if right {
            &mut group.right
        } else {
            &mut group.left
        };
        target.push(MatchRecord {
            line,
            row,
            values: values.to_vec(),
        });
        if missing {
            self.missing.push(MatchEntry {
                key: key.to_vec(),
                group: single,
                kind: MatchKind::Missing,
            });
        }
        Ok(())
    }

    fn account(&mut self, right: bool, cells: &[Option<String>]) -> Result<(), MatchFailure> {
        if cells.len() != self.spec.columns().len() {
            return Err(MatchFailure::Invalid);
        }
        let count = if right {
            &mut self.rows[1]
        } else {
            &mut self.rows[0]
        };
        *count = count.saturating_add(1);
        let total = self.rows[0].saturating_add(self.rows[1]);
        self.bytes = cells
            .iter()
            .flatten()
            .fold(self.bytes, |sum, value| sum.saturating_add(value.len()));
        if total > MAX_ROWS
            || total.saturating_mul(cells.len()) > MAX_CELLS
            || self.bytes > MAX_TEXT
        {
            return Err(MatchFailure::Limit);
        }
        Ok(())
    }

    /// 完了時に左右の件数を照合する。
    ///
    /// # Errors
    /// 件数違い、中止、途中での失敗は部分結果を返さない。
    pub fn finish(
        self,
        expected: [usize; 2],
        stopped: &dyn Fn() -> bool,
    ) -> Result<Vec<MatchEntry>, MatchFailure> {
        if let Some(error) = self.failed {
            return Err(error);
        }
        if self.rows != expected {
            return Err(MatchFailure::Invalid);
        }
        let mut out = self.missing;
        for (key, group) in self.groups {
            if stopped() {
                return Err(MatchFailure::Cancelled);
            }
            let kind = group.classify();
            out.push(MatchEntry { key, group, kind });
        }
        if stopped() {
            return Err(MatchFailure::Cancelled);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    fn add(builder: &mut MatchBuilder, right: bool, line: u64, fields: &[&str]) {
        let cells = fields
            .iter()
            .map(|s| Some(s.to_string()))
            .collect::<Vec<_>>();
        builder
            .push(right, (line, RowId::Source(line)), &cells)
            .unwrap();
    }

    #[test]
    fn match_builder_distinguishes_keys_and_counts_every_candidate_once() {
        let spec = MatchSpec::parse(":match 1=2,2=1 3=3", (3, 3)).unwrap();
        let mut builder = MatchBuilder::new(spec);
        for (i, fields) in (1_u64..).zip([
            ["01", "a,b", "v"],
            ["1", "a,b", "v"],
            [" ", "x", "a"],
            ["", "x", "1"],
            ["q", "x", "1"],
            ["q", "x", "2"],
        ]) {
            add(&mut builder, false, i, &fields);
        }
        for (i, fields) in (1_u64..).zip([
            ["q", "x", "1"],
            ["", "x", "1"],
            [" ", "x", "b"],
            ["1,a", "b", "v"],
            ["01", "a,b", "v"],
        ]) {
            add(&mut builder, true, i, &fields);
        }
        let result = builder.finish([6, 5], &|| false).unwrap();
        let mut counts = BTreeMap::new();
        for entry in result {
            let (a, b) = counts.entry(entry.kind).or_insert((0_usize, 0_usize));
            *a += entry.group.left.len();
            *b += entry.group.right.len();
        }
        assert_eq!(
            counts,
            BTreeMap::from([
                (MatchKind::Equal, (1, 1)),
                (MatchKind::Changed, (1, 1)),
                (MatchKind::LeftOnly, (1, 0)),
                (MatchKind::RightOnly, (0, 1)),
                (MatchKind::Duplicate, (2, 1)),
                (MatchKind::Missing, (1, 1))
            ])
        );
    }

    #[test]
    fn match_builder_skew_does_not_expand_pairs() {
        let mut builder = MatchBuilder::new(MatchSpec::parse(":match 1=2", (1, 2)).unwrap());
        for i in 0..10000_u64 {
            add(&mut builder, false, i, &["same"]);
            add(&mut builder, true, i, &["same"]);
        }
        let result = builder.finish([10000, 10000], &|| false).unwrap();
        assert_eq!(result.len(), 1);
        let group = &result.first().unwrap().group;
        assert_eq!((group.left.len(), group.right.len()), (10000, 10000));
    }

    #[test]
    fn match_builder_never_publishes_incomplete_results() {
        let new = || MatchBuilder::new(MatchSpec::parse(":match 1=1", (1, 1)).unwrap());
        assert_eq!(new().finish([0, 1], &|| false), Err(MatchFailure::Invalid));
        assert_eq!(new().finish([0, 0], &|| true), Err(MatchFailure::Cancelled));
        let mut builder = new();
        builder.bytes = MAX_TEXT;
        assert_eq!(
            builder.push(false, (0, RowId::Added(0)), &[Some(String::from("a"))]),
            Err(MatchFailure::Limit)
        );
        assert_eq!(builder.finish([1, 0], &|| false), Err(MatchFailure::Limit));
    }
}
