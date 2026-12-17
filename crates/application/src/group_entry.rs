//! グループ集計の 1 つの組（ADR 0055 の決定 2）。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::group_key::GroupKey;

use crate::column_totals::ColumnTotals;

/// 組の値と、その組の行数と集計の列ごとの合計（単位ごと・規則どおり）。正常と要確認の区分は使わない（全部を正常の側に足す）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupEntry {
    keys: Vec<GroupKey>,
    rows: u64,
    sums: Vec<ColumnTotals>,
}

impl GroupEntry {
    pub(crate) const fn new(keys: Vec<GroupKey>, sums: Vec<ColumnTotals>) -> Self {
        Self {
            keys,
            rows: 0,
            sums,
        }
    }

    /// 組の値（組の列の順）。
    #[must_use]
    pub fn keys(&self) -> &[GroupKey] {
        &self.keys
    }

    /// 組の行数。
    #[must_use]
    pub const fn rows(&self) -> u64 {
        self.rows
    }

    /// 集計の列ごとの合計（命令に書いた順）。
    #[must_use]
    pub fn sums(&self) -> &[ColumnTotals] {
        &self.sums
    }

    /// 1 行を足す。どれかの集計の列で単位が多すぎれば、その列の名前を返す。
    pub(crate) fn add(&mut self, row: &[Option<String>]) -> Result<(), String> {
        self.rows = self.rows.saturating_add(1);
        for totals in &mut self.sums {
            if !totals.add(false, row) {
                return Err(String::from(totals.label()));
            }
        }
        Ok(())
    }
}
