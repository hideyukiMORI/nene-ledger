//! セルの書き換えの差分（ADR 0024 の層 2）。行と列は同一性で指す（ADR 0024 の決定 1）。

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::cell_value::CellValue;
use crate::column_id::ColumnId;
use crate::column_transform::ColumnTransform;
use crate::row_id::RowId;

/// 行の昇順にまとめた、列の同一性と借用した編集値。
pub type EditedRows<'edits> = Vec<(RowId, Vec<(ColumnId, &'edits CellValue)>)>;

/// セルの書き換えの疎な写像。記憶は書き換えたセルの数と列規則の数に比例する（BIG-13）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellEdits {
    cells: BTreeMap<(RowId, ColumnId), CellValue>,
    /// 原本列で明示的に欠落させた数。0 の行は持たない。
    absent: BTreeMap<RowId, usize>,
    transforms: BTreeMap<ColumnId, Vec<ColumnTransform>>,
}

impl CellEdits {
    /// 書き換えの無い差分。
    #[must_use]
    pub fn empty() -> Self {
        Self {
            cells: BTreeMap::new(),
            absent: BTreeMap::new(),
            transforms: BTreeMap::new(),
        }
    }

    /// 列規則を追加する。セル単位の差分は変更しない。
    pub fn push_transform(&mut self, step: ColumnTransform) {
        self.transforms.entry(step.column).or_default().push(step);
    }

    /// その列の最後の規則が一致するときだけ取り消す。
    pub fn pop_transform(&mut self, step: &ColumnTransform) -> bool {
        let Some(rules) = self.transforms.get_mut(&step.column) else {
            return false;
        };
        if rules.last() != Some(step) {
            return false;
        }
        rules.pop();
        if rules.is_empty() {
            self.transforms.remove(&step.column);
        }
        true
    }

    /// 規則のある列。列を削除しても取り消すまでは識別子を保持する。
    pub fn transformed_columns(&self) -> impl Iterator<Item = ColumnId> + '_ {
        self.transforms.keys().copied()
    }

    /// 見出しの除外を考慮し、原本から変換用に読む必要があるか調べる。
    #[must_use]
    pub fn has_transform(&self, row: RowId, column: ColumnId) -> bool {
        self.transforms
            .get(&column)
            .is_some_and(|rules| rules.iter().any(|rule| !rule.excludes(row)))
    }

    /// 編集を反映済みの値に規則を重ね、変わる場合だけ結果を返す。
    #[must_use]
    pub fn transformed<'a>(
        &self,
        row: RowId,
        column: ColumnId,
        value: &'a str,
    ) -> Option<alloc::borrow::Cow<'a, str>> {
        ColumnTransform::change(self.transforms.get(&column)?, row, value)
    }

    /// 差分まで反映した所有値に列規則を重ねる。変化しないときはバッファを保つ。
    pub fn transform_owned(&self, row: RowId, column: ColumnId, value: &mut alloc::string::String) {
        if let Some(changed) = self.transformed(row, column, value) {
            *value = changed.into_owned();
        }
    }

    /// 原本に差分と列規則を順に重ねる。欠落は欠落のまま。
    #[must_use]
    pub fn effective<'a>(
        &'a self,
        row: RowId,
        column: ColumnId,
        source: Option<&'a str>,
    ) -> Option<alloc::borrow::Cow<'a, str>> {
        let value = self.resolved(row, column, source)?;
        Some(
            self.transformed(row, column, value)
                .unwrap_or(alloc::borrow::Cow::Borrowed(value)),
        )
    }

    /// 表示に使う差分。規則で値が変わるときだけ呼び側の一時領域に置く。
    /// 原本の未読部分は None で渡す。差分がないときは描画済みの文字列をそのまま使える。
    pub fn shown_edit<'a>(
        &'a self,
        (row, column): (RowId, ColumnId),
        source: Option<&str>,
        scratch: &'a mut Option<CellValue>,
    ) -> Option<&'a CellValue> {
        let edit = self.get(row, column);
        if edit.is_none() && self.past_split_end(row, column) {
            return Some(scratch.insert(CellValue::Absent));
        }
        if !self.transforms.is_empty()
            && let Some(value) = self.resolved(row, column, source)
            && let Some(result) = self.transformed(row, column, value)
        {
            return Some(scratch.insert(CellValue::Text(result.into_owned())));
        }
        edit
    }

    /// セルを書き換える。前の書き換えを返す（Undo の逆の操作に使う）。
    pub fn set(&mut self, row: RowId, column: ColumnId, value: CellValue) -> Option<CellValue> {
        let absent = value == CellValue::Absent;
        let old = self.cells.insert((row, column), value);
        update_absent(
            &mut self.absent,
            (row, column),
            old == Some(CellValue::Absent),
            absent,
        );
        old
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
            let before = *value == CellValue::Absent;
            let result = map(row, column, value);
            // 写し替えてからエラーになっても索引を実際の差分に合わせる。
            update_absent(
                &mut self.absent,
                (row, column),
                before,
                *value == CellValue::Absent,
            );
            result?;
        }
        Ok(())
    }

    /// セルの書き換えを外す（原本の値に戻す）。外した書き換えを返す。
    pub fn clear(&mut self, row: RowId, column: ColumnId) -> Option<CellValue> {
        let old = self.cells.remove(&(row, column));
        update_absent(
            &mut self.absent,
            (row, column),
            old == Some(CellValue::Absent),
            false,
        );
        old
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
            None if self.past_split_end(row, column) => None,
            None => source,
        }
    }

    /// 表示用に幅を埋めた空文字列より、分割した追加行の末尾を優先する。
    /// 列の移動や挿入で、末尾より右の原本列が表の途中に現れることがある。
    fn past_split_end(&self, row: RowId, column: ColumnId) -> bool {
        matches!((row, column), (RowId::Added(_), ColumnId::Source(index))
            // 未編集の列は連続した末尾の欠落には含まれない。
            if self.absent.contains_key(&row) && index >= self.edited_width(row))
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

    /// 足した行のセル数。分割の境界より先に書いても、その右に表の幅までセルを補わない。
    /// 通常の挿入行は表の幅を使う。元の行を分割した短い行へ、後から空セルを補わない。
    #[must_use]
    pub fn added_width(&self, row: RowId, table_width: usize) -> usize {
        let width = self.edited_width(row);
        if width == 0 {
            return table_width;
        }
        if self.absent.contains_key(&row) {
            self.kept_width(row, width)
        } else {
            width.max(table_width)
        }
    }

    /// 書き換えが 1 つも無いか。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty() && self.transforms.is_empty()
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

/// 挿入列の欠落は元の行の末尾に影響しない。
fn update_absent(
    counts: &mut BTreeMap<RowId, usize>,
    (row, column): (RowId, ColumnId),
    before: bool,
    after: bool,
) {
    if before == after || matches!(column, ColumnId::Added(_)) {
        return;
    }
    if after {
        let count = counts.entry(row).or_default();
        *count = count.saturating_add(1);
    } else if let Some(count) = counts.get_mut(&row) {
        *count = count.saturating_sub(1);
        if *count == 0 {
            counts.remove(&row);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn split_marks_follow_overwrites_clear_and_partial_mapping() {
        let mut edits = CellEdits::empty();
        let row = RowId::Added(3);
        let first = ColumnId::Source(1);
        let last = ColumnId::Source(4);
        edits.set(row, ColumnId::Added(0), CellValue::Absent);
        edits.set(row, first, CellValue::Absent);
        edits.set(row, first, CellValue::Absent);
        edits.set(row, last, CellValue::Absent);
        assert_eq!(edits.added_width(row, 9), 4);
        assert_eq!(edits.resolved(row, ColumnId::Source(3), Some("")), Some(""));
        edits.set(row, last, CellValue::Text(String::new()));
        assert_eq!(edits.added_width(row, 9), 5);
        edits.clear(row, first);
        assert_eq!(edits.added_width(row, 9), 9);
        let result = edits.try_map_values(|_, _, value| {
            *value = CellValue::Absent;
            Err::<(), _>(1_u8)
        });
        assert_eq!(result, Err(1_u8));
        assert_eq!(edits.added_width(row, 9), 4);
        edits
            .try_map_values(|_, _, value| {
                *value = CellValue::Text(String::new());
                Ok::<_, ()>(())
            })
            .unwrap();
        assert_eq!(edits.added_width(row, 9), 9);
        edits.clear(row, last);
        edits.clear(row, ColumnId::Added(0));
        assert_eq!(edits, CellEdits::empty());
    }

    #[test]
    fn split_end_overrides_display_padding_but_keeps_real_blanks() {
        let mut edits = CellEdits::empty();
        let row = RowId::Added(0);
        let column = ColumnId::Source(2);
        assert_eq!(edits.resolved(row, column, Some("")), Some(""));
        edits.set(row, ColumnId::Source(1), CellValue::Absent);
        assert_eq!(edits.effective(row, column, Some("")), None);
        assert_eq!(edits.resolved(row, ColumnId::Added(0), Some("")), Some(""));
        edits.set(row, column, CellValue::Text(String::from("new")));
        assert_eq!(edits.resolved(row, column, Some("")), Some("new"));
        edits.clear(row, column);
        assert_eq!(edits.resolved(row, column, Some("")), None);
    }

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
