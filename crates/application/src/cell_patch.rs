//! セルの差分を明示した値へ替え、前の差分へ戻せる1手（余計なセルの除去・元の行の編集）。

use alloc::vec::Vec;

use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::row_id::RowId;

/// 行のセルの差分を、明示した値へ替える1手。変更前の差分（なければ `None`）も持ち、Undoでそのまま戻す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellPatch {
    row: RowId,
    cells: Vec<(ColumnId, Option<CellValue>, CellValue)>,
    /// この手で表の列の数が増えたときの、前と後の列の数（元の 1 行の直しで列の多い行にした・#1499）。
    widened: Option<(usize, usize)>,
}

impl CellPatch {
    /// 行 `row` の列 `columns` を消す手。消す前の値は差分 `edits` から覚える。
    #[must_use]
    pub fn new(row: RowId, columns: &[ColumnId], edits: &CellEdits) -> Self {
        Self {
            row,
            cells: columns
                .iter()
                .map(|&column| (column, edits.get(row, column).cloned(), CellValue::Absent))
                .collect(),
            widened: None,
        }
    }

    /// 行全体の値を書き直し、余ったセルは「セルが無い」にする（ADR 0038）。
    /// 原本と同じ値でも差分を残す。引用符の形だけを直した行も保存で書き直すため。
    #[must_use]
    pub fn replaced(
        row: RowId,
        values: &[alloc::string::String],
        previous_width: usize,
        edits: &CellEdits,
    ) -> Self {
        let cells = (0..previous_width.max(values.len()))
            .map(|index| {
                let column = ColumnId::Source(index);
                let after = values
                    .get(index)
                    .map_or(CellValue::Absent, |text| CellValue::Text(text.clone()));
                (column, edits.get(row, column).cloned(), after)
            })
            .collect();
        Self {
            row,
            cells,
            widened: None,
        }
    }

    /// この手で表の列の数が `from` から `to` に増えたと覚える（戻すとき足した列を外す・#1499）。
    #[must_use]
    pub(crate) const fn with_widened(mut self, from: usize, to: usize) -> Self {
        self.widened = Some((from, to));
        self
    }

    /// この手で増えた表の列の数（前と後）。
    pub(crate) const fn widened(&self) -> Option<(usize, usize)> {
        self.widened
    }

    /// 明示して書き直す原本のセルの幅（末尾の欠けたセルは含めない）。
    pub(crate) fn written_width(&self) -> usize {
        self.cells
            .iter()
            .filter_map(|(column, _, after)| match (column, after) {
                (ColumnId::Source(index), CellValue::Text(_)) => Some(index.saturating_add(1)),
                (ColumnId::Added(_), _) | (ColumnId::Source(_), CellValue::Absent) => None,
            })
            .max()
            .unwrap_or(0)
    }

    /// このセルを原本と同じ値でも書き直すか。
    pub(crate) fn rewrites(&self, row: RowId, column: ColumnId) -> bool {
        self.row == row
            && self
                .cells
                .iter()
                .any(|(at, _, after)| *at == column && matches!(after, CellValue::Text(_)))
    }

    /// 差分を替える行。
    #[must_use]
    pub const fn row(&self) -> RowId {
        self.row
    }

    /// 差分を替えるセルの数。
    #[must_use]
    pub fn count(&self) -> usize {
        self.cells.len()
    }

    /// 差分 `edits` を確定後の値へ替える。
    pub fn redo(&self, edits: &mut CellEdits) {
        for (column, _, after) in &self.cells {
            let _previous = edits.set(self.row, *column, after.clone());
        }
    }

    /// 差分 `edits` を変更前の値に戻す。
    pub fn undo(&self, edits: &mut CellEdits) {
        for (column, before, _) in &self.cells {
            let _previous = match before {
                Some(value) => edits.set(self.row, *column, value.clone()),
                None => edits.clear(self.row, *column),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn trimming_marks_the_cells_missing_and_undo_restores_the_edits() {
        let row = RowId::Source(3);
        let mut edits = CellEdits::empty();
        edits.set(row, ColumnId::Source(4), CellValue::Text(String::from("x")));
        let change = CellPatch::new(row, &[ColumnId::Source(3), ColumnId::Source(4)], &edits);
        change.redo(&mut edits);
        assert_eq!(
            edits.get(row, ColumnId::Source(3)),
            Some(&CellValue::Absent)
        );
        assert_eq!(
            edits.get(row, ColumnId::Source(4)),
            Some(&CellValue::Absent)
        );
        change.undo(&mut edits);
        assert_eq!(edits.get(row, ColumnId::Source(3)), None);
        assert_eq!(
            edits.get(row, ColumnId::Source(4)),
            Some(&CellValue::Text(String::from("x")))
        );
        assert_eq!(change.count(), 2);
    }
}
