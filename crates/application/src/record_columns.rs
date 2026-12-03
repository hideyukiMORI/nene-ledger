//! 行の幅と欠落を保つ列の投影。保存と書き出しが同じColumnOrderを使う。

use alloc::vec::Vec;
use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::column_order::ColumnOrder;
use nene_ledger_core::row_id::RowId;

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

/// 追加行の値。末尾欠落だけ除き、中間欠落は位置を保つ空セルにする。
pub(crate) fn added_cells<'edits>(
    edits: &'edits CellEdits,
    row: RowId,
    columns: &[ColumnId],
) -> Vec<&'edits str> {
    let mut source_end = None;
    let mut kept = 0;
    let mut cells = Vec::with_capacity(columns.len());
    for &column in columns {
        let value = match (edits.get(row, column), column) {
            (Some(CellValue::Text(text)), _) => Some(text.as_str()),
            (Some(CellValue::Absent), _) => None,
            (None, ColumnId::Source(index)) => {
                let end = source_end.get_or_insert_with(|| edits.added_width(row, usize::MAX));
                (index < *end).then_some("")
            }
            (None, ColumnId::Added(_)) => Some(""),
        };
        cells.push(value.unwrap_or(""));
        if value.is_some() {
            kept = cells.len();
        }
    }
    cells.truncate(kept);
    cells
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn unedited_source_cells_keep_the_short_row_boundary_after_moving_columns() {
        let row = RowId::Added(0);
        let mut edits = CellEdits::empty();
        edits.set(row, ColumnId::Source(1), CellValue::Text(String::from("x")));
        edits.set(row, ColumnId::Source(2), CellValue::Absent);
        assert_eq!(
            added_cells(
                &edits,
                row,
                &[
                    ColumnId::Source(0),
                    ColumnId::Source(1),
                    ColumnId::Source(2)
                ]
            ),
            ["", "x"]
        );
        assert_eq!(
            added_cells(
                &edits,
                row,
                &[
                    ColumnId::Source(2),
                    ColumnId::Source(0),
                    ColumnId::Added(0),
                    ColumnId::Source(1),
                    ColumnId::Source(3),
                ],
            ),
            ["", "", "", "x"]
        );
    }
}
