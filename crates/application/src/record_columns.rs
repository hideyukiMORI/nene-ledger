//! 原本行の幅を保つ列の投影。保存と書き出しが同じColumnOrderを使う。

use alloc::vec::Vec;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::column_order::ColumnOrder;

/// 既知の表幅を下限にし、原本で初めて現れた列も列操作後の位置へ写す。
#[derive(Debug)]
pub(crate) struct RecordColumns<'order> {
    order: &'order ColumnOrder,
    minimum: usize,
    ids: Vec<ColumnId>,
}

impl<'order> RecordColumns<'order> {
    pub(crate) fn new(order: &'order ColumnOrder, minimum: usize) -> Self {
        Self {
            order,
            minimum,
            ids: order.columns(minimum),
        }
    }

    /// 必要な位置だけを延長して再利用する。後続の短い行や追加行へ以前の広い幅を漏らさない。
    pub(crate) fn for_source(&mut self, source_width: usize) -> &[ColumnId] {
        let width = self.minimum.max(self.order.len(source_width));
        self.ids
            .extend((self.ids.len()..width).filter_map(|at| self.order.column_at(at)));
        self.ids.get(..width).unwrap_or(&self.ids)
    }
}
