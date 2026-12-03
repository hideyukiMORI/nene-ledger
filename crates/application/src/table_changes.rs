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
        }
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
        let Self {
            order,
            columns,
            edits,
            ..
        } = *self;
        edits.rows().into_iter().flat_map(move |(row, cells)| {
            let position = order.position_of(row);
            cells.into_iter().filter_map(move |(column, value)| {
                position
                    .zip(columns.position_of(column))
                    .map(|(line, column)| (line, column, value))
            })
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
        for (row, column, value) in self.edits_in_table() {
            if stopped() {
                return core::ops::ControlFlow::Break(());
            }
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
