//! 利用者が列ごとに選んだ見方と幅。表の値や保存内容には影響しない（ADR 0040）。
use alloc::collections::BTreeMap;
use nene_ledger_core::{column_id::ColumnId, column_order::ColumnOrder, comparison::Comparison};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ColumnViews {
    /// ドラッグで変えた幅（半角の字数・GitHub Issue #701）。
    pub widths: BTreeMap<ColumnId, u32>,
    pub comparisons: BTreeMap<ColumnId, Comparison>,
}

impl ColumnViews {
    pub(crate) const fn empty() -> Self {
        Self {
            widths: BTreeMap::new(),
            comparisons: BTreeMap::new(),
        }
    }

    /// 保存に成功してから、残った列だけを新しい原本での番号に付け替える。
    pub(crate) fn saved(&mut self, columns: &ColumnOrder) {
        self.widths = rebased(&self.widths, columns);
        self.comparisons = rebased(&self.comparisons, columns);
    }
}

fn rebased<T: Copy>(
    values: &BTreeMap<ColumnId, T>,
    columns: &ColumnOrder,
) -> BTreeMap<ColumnId, T> {
    values
        .iter()
        .filter_map(|(&id, &value)| Some((ColumnId::Source(columns.position_of(id)?), value)))
        .collect()
}
