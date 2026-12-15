//! 行の幅と欠落を保つ列の投影。保存と書き出しが同じColumnOrderを使う。

use alloc::borrow::Cow;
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
            ids: Vec::new(),
        }
    }

    pub(crate) fn is_whole(&self) -> bool {
        self.order.is_whole()
    }

    /// 追加行でも、既知の幅より右に書いたセルまで列の操作を適用する。
    pub(crate) fn for_added(&mut self, edits: &CellEdits, row: RowId) -> &[ColumnId] {
        let width = if self.is_whole() {
            edits.added_width(row, self.minimum)
        } else {
            edits.edited_width(row)
        };
        self.for_source(width)
    }

    /// 列の操作がないときは行ごとの幅をそのまま使う。広げた領域は後の行にも再利用する。
    pub(crate) fn for_source(&mut self, source_width: usize) -> &[ColumnId] {
        if self.is_whole() {
            self.ids
                .extend((self.ids.len()..source_width).map(ColumnId::Source));
            return self.ids.get(..source_width).unwrap_or(&self.ids);
        }
        let width = self.minimum.max(self.order.len(source_width));
        self.ids
            .extend((self.ids.len()..width).filter_map(|at| self.order.column_at(at)));
        self.ids.get(..width).unwrap_or(&self.ids)
    }
}

/// 必要な列のうち最も右の位置まで確保する。行が短ければその幅まで。
pub(crate) fn projected_width(width: usize, selected: Option<&[usize]>) -> usize {
    selected.map_or(width, |indices| {
        indices
            .last()
            .map_or(0, |last| width.min(last.saturating_add(1)))
    })
}

/// 指定があれば昇順の列位置だけを元の位置とともに返す。短い行の右端で止める。
pub(crate) fn projected_columns<'a>(
    columns: &'a [ColumnId],
    selected: Option<&'a [usize]>,
) -> impl Iterator<Item = (usize, ColumnId)> + 'a {
    let count = selected.map_or(columns.len(), <[usize]>::len);
    (0..count).map_while(move |slot| {
        let at = selected
            .and_then(|indices| indices.get(slot))
            .copied()
            .unwrap_or(slot);
        columns.get(at).map(|&column| (at, column))
    })
}

/// 通常の挿入と元の行の分割で共通の、列変換を適用する前の値。
fn added_value<'a>(
    edits: &'a CellEdits,
    row: RowId,
    column: ColumnId,
    source_end: &mut Option<usize>,
) -> Option<&'a str> {
    match (edits.get(row, column), column) {
        (Some(CellValue::Text(text)), _) => Some(text.as_str()),
        (Some(CellValue::Absent), _) => None,
        (None, ColumnId::Source(index)) => {
            let end = source_end.get_or_insert_with(|| edits.added_width(row, usize::MAX));
            (index < *end).then_some("")
        }
        (None, ColumnId::Added(_)) => Some(""),
    }
}

/// 表示する追加行の幅。値の変換をせず、右端に続く欠落だけを除く。
pub(crate) fn added_display_width(edits: &CellEdits, row: RowId, columns: &[ColumnId]) -> usize {
    let mut source_end = None;
    columns
        .iter()
        .rposition(|&column| added_value(edits, row, column, &mut source_end).is_some())
        .map_or(0, |last| last.saturating_add(1))
}

/// 保存と書き出しで共通の列順で値を集める。途中の欠落は変換せず None で渡す。中止したら途中の行を返さない。
pub(crate) fn try_added_cells<'edits, T: Default, E>(
    edits: &'edits CellEdits,
    row: RowId,
    (columns, selected): (&[ColumnId], Option<&[usize]>),
    mut convert: impl FnMut(Option<Cow<'edits, str>>) -> Result<T, E>,
) -> Result<Vec<T>, E> {
    let mut source_end = None;
    let mut kept = 0;
    let mut cells = Vec::with_capacity(projected_width(columns.len(), selected));
    for (target, column) in projected_columns(columns, selected) {
        cells.resize_with(target, T::default);
        let value = added_value(edits, row, column, &mut source_end);
        let transformed = value.map(|text| {
            edits
                .transformed(row, column, text)
                .unwrap_or(Cow::Borrowed(text))
        });
        cells.push(convert(transformed)?);
        if value.is_some() {
            kept = cells.len();
        }
    }
    cells.truncate(kept);
    Ok(cells)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn added_cells_stop_before_converting_the_rest_of_a_wide_row() {
        use crate::save_plan_failure::SavePlanFailure;

        let columns: Vec<_> = (0..8192).map(ColumnId::Source).collect();
        let mut calls = 0_usize;
        let edits = CellEdits::empty();
        let result = try_added_cells(&edits, RowId::Added(0), (&columns, None), |value| {
            calls += 1;
            if calls == 2 {
                Err(SavePlanFailure::<()>::Stopped)
            } else {
                Ok(value)
            }
        });
        assert_eq!(result, Err(SavePlanFailure::Stopped));
        assert_eq!(calls, 2);
    }

    #[test]
    fn unedited_source_cells_keep_the_short_row_boundary_after_moving_columns() {
        let row = RowId::Added(0);
        let mut edits = CellEdits::empty();
        edits.set(row, ColumnId::Source(1), CellValue::Text(String::from("x")));
        edits.set(row, ColumnId::Source(2), CellValue::Absent);
        let check = |columns: &[ColumnId], expected: &[&str]| {
            let Ok(cells) = try_added_cells(&edits, row, (columns, None), |value| {
                Ok::<_, core::convert::Infallible>(value.unwrap_or_default())
            });
            assert_eq!(cells, expected);
            assert_eq!(added_display_width(&edits, row, columns), cells.len());
        };
        check(&[], &[]);
        check(&[ColumnId::Source(2), ColumnId::Source(3)], &[]);
        check(
            &[
                ColumnId::Source(0),
                ColumnId::Source(1),
                ColumnId::Source(2),
            ],
            &["", "x"],
        );
        check(
            &[
                ColumnId::Source(2),
                ColumnId::Source(0),
                ColumnId::Added(0),
                ColumnId::Source(1),
                ColumnId::Source(3),
            ],
            &["", "", "", "x"],
        );
    }
}
