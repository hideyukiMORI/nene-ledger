//! セルの書き換えの差分（ADR 0024 の層 2）。行と列は同一性で指す（ADR 0024 の決定 1）。

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::cell_value::CellValue;
use crate::column_id::ColumnId;
use crate::row_id::RowId;

/// 行の昇順にまとめた、列の同一性と借用した編集値。
pub type EditedRows<'edits> = Vec<(RowId, Vec<(ColumnId, &'edits CellValue)>)>;

/// セルの書き換えの疎な写像。記憶は書き換えたセルの数に比例する（BIG-13）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellEdits {
    cells: BTreeMap<(RowId, ColumnId), CellValue>,
}

impl CellEdits {
    /// 書き換えの無い差分。
    #[must_use]
    pub fn empty() -> Self {
        Self {
            cells: BTreeMap::new(),
        }
    }

    /// セルを書き換える。前の書き換えを返す（Undo の逆の操作に使う）。
    pub fn set(&mut self, row: RowId, column: ColumnId, value: CellValue) -> Option<CellValue> {
        self.cells.insert((row, column), value)
    }

    /// 差分を行・列の同一性とともに写し替える。欠落の差分も渡す。
    ///
    /// # Errors
    /// `map` が拒否した場合。呼ぶ側は未適用のスナップショットを渡す。
    pub fn try_map_values<F, E>(&mut self, mut map: F) -> Result<(), E>
    where
        F: FnMut(RowId, ColumnId, &mut CellValue) -> Result<(), E>,
    {
        for (&(row, column), value) in &mut self.cells {
            map(row, column, value)?;
        }
        Ok(())
    }

    /// セルの書き換えを外す（原本の値に戻す）。外した書き換えを返す。
    pub fn clear(&mut self, row: RowId, column: ColumnId) -> Option<CellValue> {
        self.cells.remove(&(row, column))
    }

    /// セルの書き換え。無ければ `None`（原本の値のまま）。
    #[must_use]
    pub fn get(&self, row: RowId, column: ColumnId) -> Option<&CellValue> {
        self.cells.get(&(row, column))
    }

    /// 編集を重ねた値。明示した欠落は原本に戻さず、空文字列と区別する。
    #[must_use]
    pub fn resolved<'a>(
        &'a self,
        row: RowId,
        column: ColumnId,
        source: Option<&'a str>,
    ) -> Option<&'a str> {
        match self.get(row, column) {
            Some(CellValue::Text(text)) => Some(text),
            Some(CellValue::Absent) => None,
            None => source,
        }
    }

    /// 行 `row` のセルを 1 つでも書き換えているか。
    #[must_use]
    pub fn touches_row(&self, row: RowId) -> bool {
        self.cells
            .range((row, ColumnId::Source(0))..)
            .next()
            .is_some_and(|(&(found, _), _)| found == row)
    }

    /// セルが `width` 個の原本の行 `row` の、後ろの余計なセルを消した（「セルが無い」にした）後のセルの数（GitHub
    /// Issue #413）。
    #[must_use]
    pub fn kept_width(&self, row: RowId, width: usize) -> usize {
        let trimmed = (0..width)
            .rev()
            .take_while(|&column| {
                self.get(row, ColumnId::Source(column)) == Some(&CellValue::Absent)
            })
            .count();
        width.saturating_sub(trimmed)
    }

    /// 原本の行 `row` の書き換えのうち、いちばん右の原本の列までのセルの数（書き換えが無ければ 0）。原本の行に無い
    /// セルへ書いた行は、原本の行より長い。
    #[must_use]
    pub fn edited_width(&self, row: RowId) -> usize {
        self.cells
            .range((row, ColumnId::Source(0))..=(row, ColumnId::Source(usize::MAX)))
            .next_back()
            .map_or(0, |(&(_, column), _)| match column {
                ColumnId::Source(index) => index.saturating_add(1),
                ColumnId::Added(_) => 0,
            })
    }

    /// 足した行のセル数。末尾に「セルが無い」を明示した行は、その差分の長さで切る。
    /// 通常の挿入行は表の幅を使う。元の行を分割した短い行へ、後から空セルを補わない。
    #[must_use]
    pub fn added_width(&self, row: RowId, table_width: usize) -> usize {
        let width = self.edited_width(row);
        if width > 0 && self.get(row, ColumnId::Source(width - 1)) == Some(&CellValue::Absent) {
            self.kept_width(row, width)
        } else {
            table_width.max(width)
        }
    }

    /// 書き換えが 1 つも無いか。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// 書き換えた行ごとの、列と値の列。行の昇順（原本の行が先、足した行が後）、行の中は列の昇順。
    #[must_use]
    pub fn rows(&self) -> EditedRows<'_> {
        self.rows_checked(&|| false)
            .continue_value()
            .unwrap_or_default()
    }

    /// 行・列の昇順で差分を借用する。値と一覧を複製しない。
    pub fn cells(&self) -> impl Iterator<Item = (RowId, ColumnId, &CellValue)> {
        self.cells
            .iter()
            .map(|(&(row, column), value)| (row, column, value))
    }

    /// 行別の一覧を作る間も1024セルごとに中止を確かめる。部分一覧は返さない。
    pub fn rows_checked(
        &self,
        stopped: &dyn Fn() -> bool,
    ) -> core::ops::ControlFlow<(), EditedRows<'_>> {
        self.rows_matching_checked(|_, _| true, stopped)
    }

    /// 対象のセルだけを行別に借りる。対象外の差分が続く間にも中止を確認する。
    pub fn rows_matching_checked<F: FnMut(RowId, ColumnId) -> bool>(
        &self,
        mut keep: F,
        stopped: &dyn Fn() -> bool,
    ) -> core::ops::ControlFlow<(), EditedRows<'_>> {
        let mut rows: Vec<(RowId, Vec<(ColumnId, &CellValue)>)> = Vec::new();
        for (index, (row, column, value)) in self.cells().enumerate() {
            if index % 1024 == 0 && stopped() {
                return core::ops::ControlFlow::Break(());
            }
            if !keep(row, column) {
                continue;
            }
            match rows.last_mut() {
                Some((last, cells)) if *last == row => cells.push((column, value)),
                Some(_) | None => rows.push((row, alloc::vec![(column, value)])),
            }
        }
        if stopped() {
            return core::ops::ControlFlow::Break(());
        }
        core::ops::ControlFlow::Continue(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn row_collection_can_stop_inside_one_wide_row() {
        let mut edits = CellEdits::empty();
        for column in 0..3000 {
            edits.set(
                RowId::Source(0),
                ColumnId::Source(column),
                CellValue::Absent,
            );
        }
        let calls = core::cell::Cell::new(0_usize);
        let stopped = || {
            calls.set(calls.get() + 1);
            calls.get() == 2
        };
        assert_eq!(
            edits.rows_checked(&stopped),
            core::ops::ControlFlow::Break(())
        );
        assert_eq!(calls.get(), 2);
        calls.set(0);
        assert_eq!(
            edits.rows_matching_checked(|_, _| false, &stopped),
            core::ops::ControlFlow::Break(())
        );
        assert_eq!(calls.get(), 2);
        assert_eq!(
            edits.rows_checked(&|| false),
            core::ops::ControlFlow::Continue(edits.rows())
        );
    }

    #[test]
    fn edits_are_grouped_by_row_in_order_and_can_be_undone() {
        let mut edits = CellEdits::empty();
        assert!(edits.is_empty());
        let text = |value: &str| CellValue::Text(String::from(value));
        assert_eq!(
            edits.set(RowId::Source(5), ColumnId::Source(2), text("b")),
            None
        );
        edits.set(RowId::Source(1), ColumnId::Source(0), text("a"));
        edits.set(RowId::Added(0), ColumnId::Source(0), CellValue::Absent);
        edits.set(RowId::Source(5), ColumnId::Source(0), text("c"));
        assert_eq!(
            edits.set(RowId::Source(5), ColumnId::Source(2), text("d")),
            Some(text("b"))
        );
        let rows = edits.rows();
        let order: Vec<RowId> = rows.iter().map(|(row, _)| *row).collect();
        assert_eq!(order, [RowId::Source(1), RowId::Source(5), RowId::Added(0)]);
        let columns: Vec<ColumnId> = rows[1].1.iter().map(|(column, _)| *column).collect();
        assert_eq!(columns, [ColumnId::Source(0), ColumnId::Source(2)]);
        assert_eq!(
            edits.clear(RowId::Source(1), ColumnId::Source(0)),
            Some(text("a"))
        );
        assert_eq!(edits.get(RowId::Source(1), ColumnId::Source(0)), None);
    }
}
