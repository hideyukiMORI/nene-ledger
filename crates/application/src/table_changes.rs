//! 保存に渡す、原本への差分の全部（ADR 0024 の層 1 と層 2・ADR 0027）。

use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::column_order::ColumnOrder;
use nene_ledger_core::row_order::RowOrder;

use crate::added_row_shape::AddedRowShape;

/// 保存に渡す差分。行の並び・列の並び・セルの書き換え・足した行の書き方。
#[derive(Debug, Clone, Copy)]
pub struct TableChanges<'changes> {
    order: &'changes RowOrder,
    columns: &'changes ColumnOrder,
    edits: &'changes CellEdits,
    shape: AddedRowShape,
    export_view: Option<&'changes crate::export_view::ExportView>,
}

impl<'changes> TableChanges<'changes> {
    /// 行の並びと列の並び `(order, columns)`・セルの書き換え `edits`・足した行の書き方 `shape`
    /// （セルの数は表の列の数）。
    #[must_use]
    pub const fn new(
        (order, columns): (&'changes RowOrder, &'changes ColumnOrder),
        edits: &'changes CellEdits,
        shape: AddedRowShape,
    ) -> Self {
        Self {
            order,
            columns,
            edits,
            shape,
            export_view: None,
        }
    }

    /// 表示順の別ファイル書き出し・同じ対象の文字コード検査だけに使う。
    #[must_use]
    pub fn with_export_view(
        mut self,
        view: Option<&'changes crate::export_view::ExportView>,
    ) -> Self {
        self.export_view = view;
        self
    }

    /// 書き出し用の表示順。通常保存と全行の書き出しは None。
    #[must_use]
    pub const fn export_view(&self) -> Option<&'changes crate::export_view::ExportView> {
        self.export_view
    }

    /// 列の並び。
    #[must_use]
    pub const fn columns(&self) -> &'changes ColumnOrder {
        self.columns
    }

    /// 行の並び。
    #[must_use]
    pub const fn order(&self) -> &'changes RowOrder {
        self.order
    }

    /// セルの書き換え。
    #[must_use]
    pub const fn edits(&self) -> &'changes CellEdits {
        self.edits
    }

    /// 現在の行・列に残る編集と、その表での位置。削除済みの履歴を除く。
    pub fn edits_in_table(
        &self,
    ) -> impl Iterator<
        Item = (
            u64,
            usize,
            &'changes nene_ledger_core::cell_value::CellValue,
        ),
    > + use<'changes> {
        self.edits_in_table_checked(&|| false)
            .filter_map(core::ops::ControlFlow::continue_value)
    }

    /// 削除した行・列を除く前にも中止を確かめ、一覧を作らず差分を借用する。
    pub fn edits_in_table_checked<'stop>(
        &self,
        stopped: &'stop dyn Fn() -> bool,
    ) -> impl Iterator<
        Item = core::ops::ControlFlow<
            (),
            (
                u64,
                usize,
                &'changes nene_ledger_core::cell_value::CellValue,
            ),
        >,
    > + use<'changes, 'stop> {
        let Self {
            order,
            columns,
            edits,
            ..
        } = *self;
        let mut last = None;
        edits.cells().filter_map(move |(row, column, value)| {
            if stopped() {
                return Some(core::ops::ControlFlow::Break(()));
            }
            if last.is_none_or(|(previous, _)| previous != row) {
                last = Some((row, order.position_of(row)));
            }
            let position = last.and_then(|(_, position)| position);
            position
                .zip(columns.position_of(column))
                .map(|(line, column)| core::ops::ControlFlow::Continue((line, column, value)))
        })
    }

    /// 編集セルだけについて、`Shift_JIS` で往復に注意するセルを数える。
    #[must_use]
    pub fn roundtrip_findings(
        &self,
        encoding: nene_ledger_core::text_encoding::TextEncoding,
    ) -> crate::export_findings::ExportFindings {
        self.roundtrip_findings_checked(encoding, &|| false)
            .continue_value()
            .unwrap_or_else(crate::export_findings::ExportFindings::none)
    }

    /// 往復注意の同じ集合とセル位置を使い、巨大値の検査中にも中止する。
    pub fn roundtrip_findings_checked(
        &self,
        encoding: nene_ledger_core::text_encoding::TextEncoding,
        stopped: &dyn Fn() -> bool,
    ) -> core::ops::ControlFlow<(), crate::export_findings::ExportFindings> {
        if stopped() {
            return core::ops::ControlFlow::Break(());
        }
        let mut found = crate::export_findings::ExportFindings::none();
        if !nene_ledger_core::shift_jis_roundtrip::checks_encoding(encoding) {
            return core::ops::ControlFlow::Continue(found);
        }
        for item in self.edits_in_table_checked(stopped) {
            let (row, column, value) = item?;
            let nene_ledger_core::cell_value::CellValue::Text(text) = value else {
                continue;
            };
            if nene_ledger_core::shift_jis_roundtrip::first_risk_in_checked(
                text, encoding, stopped,
            )?
            .is_some()
            {
                found.add_roundtrip(row, column);
            }
        }
        core::ops::ControlFlow::Continue(found)
    }

    /// 足した行の書き方。
    #[must_use]
    pub const fn shape(&self) -> AddedRowShape {
        self.shape
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_core::{
        cell_value::CellValue, column_id::ColumnId, line_ending::LineEnding, row_id::RowId,
    };

    #[test]
    fn hidden_edits_can_stop_before_the_first_visible_cell() {
        for remove_rows in [false, true] {
            let mut rows = RowOrder::whole();
            let mut columns = ColumnOrder::whole();
            if remove_rows {
                rows.remove(0, 1);
            } else {
                columns.remove(0, 3000);
            }
            let mut edits = CellEdits::empty();
            for column in 0..3000 {
                edits.set(
                    RowId::Source(0),
                    ColumnId::Source(column),
                    CellValue::Absent,
                );
            }
            let changes = TableChanges::new(
                (&rows, &columns),
                &edits,
                AddedRowShape::new(1, LineEnding::Lf),
            );
            assert_eq!(changes.edits_in_table().count(), 0);
            let calls = core::cell::Cell::new(0_usize);
            let stopped = || {
                calls.set(calls.get() + 1);
                calls.get() == 2
            };
            assert_eq!(
                changes.edits_in_table_checked(&stopped).next(),
                Some(core::ops::ControlFlow::Break(()))
            );
            assert_eq!(calls.get(), 2);
        }
    }
}
