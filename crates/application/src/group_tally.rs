//! グループ集計の数え上げ（ADR 0055 の決定 2）。組は表に初めて出た順に並べる。組の値は [`GroupKey::of`] で作り、
//! 明細の絞り込み（[`GroupTally::detail_filter`]）も同じ関数を使うので、明細を数え直すと同じ件数と合計になる。

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::comparison::Comparison;
use nene_ledger_core::filter::Filter;
use nene_ledger_core::filter_condition::FilterCondition;
use nene_ledger_core::filter_test::FilterTest;
use nene_ledger_core::group_key::GroupKey;

use crate::column_totals::ColumnTotals;
use crate::group_command::GroupCommand;
use crate::group_entry::GroupEntry;
use crate::group_limit::GroupLimit;

/// 組の数の上限。
pub const GROUP_LIMIT: usize = 10_000;

/// 命令と、数えた組。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupTally {
    command: GroupCommand,
    /// 列の名前（表の列の位置の順・名前の無い列は番号）。
    labels: Vec<String>,
    groups: Vec<GroupEntry>,
    index: BTreeMap<Vec<GroupKey>, usize>,
    rows: u64,
}

impl GroupTally {
    /// 命令 `command` の、まだ何も数えていない集計。`labels` は列の名前（表の列の位置の順・空なら番号を使う）。
    #[must_use]
    pub fn new(command: GroupCommand, labels: Vec<String>) -> Self {
        Self {
            command,
            labels,
            groups: Vec::new(),
            index: BTreeMap::new(),
            rows: 0,
        }
    }

    /// 命令。
    #[must_use]
    pub const fn command(&self) -> &GroupCommand {
        &self.command
    }

    /// 組（表に初めて出た順）。
    #[must_use]
    pub fn groups(&self) -> &[GroupEntry] {
        &self.groups
    }

    /// 数えた行（対象の行）の数。
    #[must_use]
    pub const fn rows(&self) -> u64 {
        self.rows
    }

    /// 列 `column`（0 始まり）の名前。名前が無ければ 1 始まりの番号。
    #[must_use]
    pub fn label(&self, column: usize) -> String {
        self.labels
            .get(column)
            .filter(|name| !name.is_empty())
            .cloned()
            .unwrap_or_else(|| column.saturating_add(1).to_string())
    }

    /// 読む列（組の列・集計の列・単位の列。昇順・重なりなし）。
    #[must_use]
    pub fn required_columns(&self) -> Vec<usize> {
        let mut columns: Vec<usize> = self
            .command
            .keys()
            .iter()
            .map(|(column, _)| *column)
            .collect();
        for sum in self.command.sums() {
            columns.push(sum.column());
            columns.extend(sum.unit());
        }
        columns.sort_unstable();
        columns.dedup();
        columns
    }

    /// 1 行 `row`（表の列の位置で並ぶ・`None` はセルが無い）の組の値。
    #[must_use]
    pub fn key_of(&self, row: &[Option<String>]) -> Vec<GroupKey> {
        self.command
            .keys()
            .iter()
            .map(|(column, part)| GroupKey::of(row.get(*column).and_then(Option::as_deref), *part))
            .collect()
    }

    /// 1 行を足す。組か単位が上限を超えれば足さずに理由を返す（呼ぶ側は結果を捨てる）。
    ///
    /// # Errors
    /// 組が [`GROUP_LIMIT`] を超えた、1 つの組で単位が多すぎる。
    pub fn push(&mut self, row: &[Option<String>]) -> Result<(), GroupLimit> {
        let key = self.key_of(row);
        let at = if let Some(&at) = self.index.get(&key) {
            at
        } else {
            if self.groups.len() >= GROUP_LIMIT {
                return Err(GroupLimit::Groups);
            }
            let sums = self
                .command
                .sums()
                .iter()
                .map(|sum| ColumnTotals::new(sum.clone(), self.label(sum.column())))
                .collect();
            self.groups.push(GroupEntry::new(key.clone(), sums));
            let at = self.groups.len().saturating_sub(1);
            self.index.insert(key, at);
            at
        };
        self.rows = self.rows.saturating_add(1);
        match self.groups.get_mut(at) {
            Some(entry) => entry.add(row).map_err(GroupLimit::Units),
            None => Ok(()),
        }
    }

    /// `group` 番目の組の行だけに当たる絞り込み（行の問いに渡す）。組の値を作る関数は数えるときと同じ。
    #[must_use]
    pub fn detail_filter(&self, group: usize) -> Option<Filter> {
        let entry = self.groups.get(group)?;
        Some(Filter::All(
            self.command
                .keys()
                .iter()
                .zip(entry.keys())
                .map(|((column, part), key)| {
                    Filter::Condition(FilterCondition {
                        column: ColumnId::Source(*column),
                        comparison: Comparison::Text,
                        test: FilterTest::Group(*part, key.clone()),
                    })
                })
                .collect(),
        ))
    }
}
