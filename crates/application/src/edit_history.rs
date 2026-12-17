//! 元に戻す・やり直すの履歴（UNDO-01・ADR 0024 の決定 5）。
//!
//! 1 手は書き換えの束（確定 1 回で 1 つのセル。一括の入力・置換・貼り付けでは束が大きくなる）か、行の足し消し
//! （ADR 0027）か、それらをまとめた束（貼り付け・ADR 0029）。数は限らない（FR-006）。
//! 触ったセルの「ファイルの今の値」も覚えておき、戻した値がそれと同じなら差分を消す（保存すればバイト列まで元に戻る）。
//! 保存のときは、覚えたファイルの値を保存した値に進める。これで保存の後も履歴を残せる。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use nene_ledger_core::cell_change::CellChange;
use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::column_order::ColumnOrder;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::row_order::RowOrder;

use crate::applied_recipe::AppliedRecipe;
use crate::cell_patch::CellPatch;
use crate::column_change::ColumnChange;
use crate::edit_step::EditStep;
use crate::row_change::RowChange;

/// 元に戻す・やり直すの履歴と、触ったセルのファイルの値。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditHistory {
    done: Vec<EditStep>,
    undone: Vec<EditStep>,
    sources: BTreeMap<(RowId, ColumnId), String>,
    /// 履歴が変わるたびに 1 つ進む数（積む・戻す・やり直す・保存した）。切り取りの枠が古くないかを見る。
    revision: u64,
    /// 印を付けてから新しい手を積んだ位置（戻せる手の数）のいちばん低い所。積んでいなければ `usize::MAX`。履歴を
    /// 捨てたら 0。印の時の戻せる手の数より低ければ、印の時の手の並びはもう無い（手順の適用の記録・ADR 0054 の追記）。
    floor: usize,
    /// この表に当てた手順と、当てた直後の印（ADR 0054 の追記 #1410）。表を作り直す（別のファイル・読み直し・新しい表）
    /// と無い。
    recipe: Option<AppliedRecipe>,
    /// 現在の履歴に残る行の書き直しの最大幅。0なら通常のセル編集で履歴を検索しない。
    rewritten_width: usize,
}

impl EditHistory {
    /// 空の履歴。
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            done: Vec::new(),
            undone: Vec::new(),
            sources: BTreeMap::new(),
            revision: 0,
            floor: 0,
            recipe: None,
            rewritten_width: 0,
        }
    }

    /// 書き換え `change` を 1 手として積み、差分 `edits` に入れる。`source` はそのセルのファイルの今の値
    /// （初めて触ったときだけ覚える）。やり直しの列は捨てる。
    pub fn record(&mut self, change: CellChange, source: &str, edits: &mut CellEdits) {
        self.sources
            .entry((change.row(), change.column()))
            .or_insert_with(|| String::from(source));
        self.apply(&change, edits);
        self.push_new(EditStep::Cells(vec![change]));
        self.advance();
    }

    /// 列規則を重ね、1 手で戻せるようにする。
    pub fn record_transform(
        &mut self,
        step: nene_ledger_core::column_transform::ColumnTransform,
        edits: &mut CellEdits,
    ) {
        edits.push_transform(step.clone());
        self.push_new(EditStep::Transform(step));
        self.advance();
    }

    /// 行の足し消し `change`（並びにはもう行った）を 1 手として積む。やり直しの列は捨てる。
    pub fn record_rows(&mut self, change: RowChange) {
        self.push_new(EditStep::Rows(change));
        self.advance();
    }

    /// 行の後ろの余計なセルを消す `change` を差分 `edits` に行い、1 手として積む（GitHub Issue #413）。やり直しの列は捨てる。
    pub fn record_patch(&mut self, change: CellPatch, edits: &mut CellEdits) {
        change.redo(edits);
        self.rewritten_width = self.rewritten_width.max(change.written_width());
        self.push_new(EditStep::Patch(change));
        self.advance();
    }

    /// 列の足し消し `change`（並びにはもう行った）を 1 手として積む。やり直しの列は捨てる。
    pub fn record_columns(&mut self, change: ColumnChange) {
        self.push_new(EditStep::Columns(change));
        self.advance();
    }

    /// 行と列の足し消し `steps`（並びにはもう行った）とセルの書き換え `cells`（書き換えと、そのセルのファイルの今の値）を、
    /// 1 手の束として積む（貼り付け・ADR 0029 の決定 3）。書き換えは差分 `edits` に入れ、束の最後の手にする。ファイルの値は
    /// 初めて触ったセルだけ覚える。何も無ければ積まない。やり直しの列は捨てる。
    pub fn record_batch(
        &mut self,
        mut steps: Vec<EditStep>,
        cells: Vec<(CellChange, String)>,
        edits: &mut CellEdits,
    ) {
        let changes: Vec<CellChange> = cells
            .into_iter()
            .map(|(change, source)| {
                self.sources
                    .entry((change.row(), change.column()))
                    .or_insert(source);
                change
            })
            .collect();
        for change in &changes {
            self.apply(change, edits);
        }
        if !changes.is_empty() {
            steps.push(EditStep::Cells(changes));
        }
        if steps.is_empty() {
            return;
        }
        self.rewritten_width = self
            .rewritten_width
            .max(steps.iter().map(rewrite_width).max().unwrap_or(0));
        self.push_new(EditStep::Batch(steps));
        self.advance();
    }

    /// 1 手戻す。戻した手（セルなら戻した後の値への書き換え・束なら戻した順の中の手）を返す。戻すものが無ければ `None`。
    pub fn undo(
        &mut self,
        (edits, order, columns): (&mut CellEdits, &mut RowOrder, &mut ColumnOrder),
    ) -> Option<EditStep> {
        let step = self.done.pop()?;
        if rewrite_width(&step) > 0 {
            self.rewritten_width = self.done.iter().map(rewrite_width).max().unwrap_or(0);
        }
        let taken = self.undo_step(&step, (edits, order, columns));
        self.undone.push(step);
        self.advance();
        Some(taken)
    }

    /// 戻した 1 手をやり直す。やり直した手を返す。やり直すものが無ければ `None`。
    pub fn redo(
        &mut self,
        (edits, order, columns): (&mut CellEdits, &mut RowOrder, &mut ColumnOrder),
    ) -> Option<EditStep> {
        let step = self.undone.pop()?;
        self.redo_step(&step, (edits, order, columns));
        self.rewritten_width = self.rewritten_width.max(rewrite_width(&step));
        self.done.push(step.clone());
        self.advance();
        Some(step)
    }

    /// 手 `step` を戻し、戻した手を返す。束は中の手を逆の順に戻し、戻した順に並べて返す。
    fn undo_step(
        &self,
        step: &EditStep,
        (edits, order, columns): (&mut CellEdits, &mut RowOrder, &mut ColumnOrder),
    ) -> EditStep {
        match step {
            EditStep::Cells(changes) => {
                let reversed: Vec<CellChange> =
                    changes.iter().rev().map(CellChange::reversed).collect();
                for change in &reversed {
                    self.apply(change, edits);
                }
                EditStep::Cells(reversed)
            }
            EditStep::Rows(change) => {
                change.undo(order);
                step.clone()
            }
            EditStep::Columns(change) => {
                change.undo(columns);
                step.clone()
            }
            EditStep::Transform(rule) => {
                let removed = edits.pop_transform(rule);
                debug_assert!(removed);
                step.clone()
            }
            EditStep::Patch(change) => {
                change.undo(edits);
                step.clone()
            }
            EditStep::Batch(steps) => EditStep::Batch(
                steps
                    .iter()
                    .rev()
                    .map(|inner| self.undo_step(inner, (&mut *edits, &mut *order, &mut *columns)))
                    .collect(),
            ),
        }
    }

    /// 手 `step` をもう一度行う。束は中の手を順に行う。
    fn redo_step(
        &self,
        step: &EditStep,
        (edits, order, columns): (&mut CellEdits, &mut RowOrder, &mut ColumnOrder),
    ) {
        match step {
            EditStep::Cells(changes) => {
                for change in changes {
                    self.apply(change, edits);
                }
            }
            EditStep::Rows(change) => change.redo(order),
            EditStep::Columns(change) => change.redo(columns),
            EditStep::Transform(rule) => edits.push_transform(rule.clone()),
            EditStep::Patch(change) => change.redo(edits),
            EditStep::Batch(steps) => {
                for inner in steps {
                    self.redo_step(inner, (&mut *edits, &mut *order, &mut *columns));
                }
            }
        }
    }

    pub(crate) fn changes_order_next(&self, redo: bool) -> bool {
        let steps = if redo { &self.undone } else { &self.done };
        steps.last().is_some_and(changes_order)
    }

    /// 行か列の足し消しの手を持つか。持っていれば、保存の後は原本のレコードと列の番号が変わるので履歴を残せない。
    #[must_use]
    pub fn has_row_steps(&self) -> bool {
        self.done.iter().chain(&self.undone).any(changes_order)
    }

    /// 保存した。触ったセルのファイルの値を、保存した値（差分があればその値）に進める。差分は呼ぶ側が空にする。
    pub fn saved(&mut self, edits: &CellEdits) {
        self.advance();
        for ((row, column), source) in &mut self.sources {
            if let Some(CellValue::Text(value)) = edits.get(*row, *column) {
                source.clone_from(value);
            }
        }
    }

    /// 行列の同一性が変わる保存の後、手と原本基準を捨てる。古い背景結果を再受理しないよう世代は進める。
    pub fn clear_after_save(&mut self) {
        self.advance();
        *self = Self {
            revision: self.revision,
            ..Self::empty()
        };
    }

    /// 現在も有効な元の行の書き直しの最大幅。原本から観測した幅とは分けて持つ。
    #[must_use]
    pub const fn rewritten_width(&self) -> usize {
        self.rewritten_width
    }

    /// 履歴が変わるたびに進む数。同じなら、その間に表の値も並びも変わっていない。
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// 履歴が変わった。
    fn advance(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    /// 印を付ける：これから積む手の位置のいちばん低い所を数え直す。
    pub const fn mark(&mut self) {
        self.floor = usize::MAX;
    }

    /// 印を付けてから新しい手を積んだ位置（そのときの戻せる手の数）のいちばん低い所。積んでいなければ `usize::MAX`、
    /// 印の後に履歴を捨てたら 0。
    #[must_use]
    pub const fn floor(&self) -> usize {
        self.floor
    }

    /// 当てた手順の印。
    #[must_use]
    pub(crate) const fn recipe(&self) -> Option<&AppliedRecipe> {
        self.recipe.as_ref()
    }

    /// 当てた手順の印を置く（前の手順の印は捨てる）。
    pub(crate) fn set_recipe(&mut self, recipe: AppliedRecipe) {
        self.recipe = Some(recipe);
    }

    /// 当てた手順の印を外して返す。
    pub(crate) const fn take_recipe(&mut self) -> Option<AppliedRecipe> {
        self.recipe.take()
    }

    /// 新しい手 `step` を積み、やり直しの列を捨てる。積んだ位置を覚える。
    fn push_new(&mut self, step: EditStep) {
        self.floor = self.floor.min(self.done.len());
        self.done.push(step);
        self.undone.clear();
    }

    /// 戻せる手の数。
    #[must_use]
    pub fn undo_count(&self) -> usize {
        self.done.len()
    }

    /// やり直せる手の数。
    #[must_use]
    pub fn redo_count(&self) -> usize {
        self.undone.len()
    }

    /// `change` の後の値を差分に入れる。ファイルの値と同じなら差分を消す。
    fn apply(&self, change: &CellChange, edits: &mut CellEdits) {
        let (row, column) = (change.row(), change.column());
        let same_as_file = self
            .sources
            .get(&(row, column))
            .is_some_and(|source| source == change.after());
        let forced = same_as_file
            && self.rewritten_width > 0
            && self
                .done
                .iter()
                .any(|step| rewrites_cell(step, row, column));
        let _previous = if same_as_file && !forced {
            edits.clear(row, column)
        } else {
            edits.set(row, column, CellValue::Text(String::from(change.after())))
        };
    }
}

/// 元の行の明示的な書き直しの最大幅（通常の編集では履歴走査を省く）。
fn rewrite_width(step: &EditStep) -> usize {
    match step {
        EditStep::Patch(patch) => patch.written_width(),
        EditStep::Batch(steps) => steps.iter().map(rewrite_width).max().unwrap_or(0),
        EditStep::Transform(_) | EditStep::Cells(_) | EditStep::Rows(_) | EditStep::Columns(_) => 0,
    }
}

/// まだUndoしていない元の行の修正が、このセルの書き直しを必要としているか。
fn rewrites_cell(step: &EditStep, row: RowId, column: ColumnId) -> bool {
    match step {
        EditStep::Patch(patch) => patch.rewrites(row, column),
        EditStep::Batch(steps) => steps.iter().any(|inner| rewrites_cell(inner, row, column)),
        EditStep::Transform(_) | EditStep::Cells(_) | EditStep::Rows(_) | EditStep::Columns(_) => {
            false
        }
    }
}

/// 手 `step` が行か列の足し消しを含むか（束は中を見る）。
fn changes_order(step: &EditStep) -> bool {
    match step {
        // 消したセルは保存すると原本から無くなり、列の番号が行の終わりを越えるので、履歴を残せない。
        EditStep::Rows(_) | EditStep::Columns(_) | EditStep::Patch(_) => true,
        EditStep::Transform(_) | EditStep::Cells(_) => false,
        EditStep::Batch(steps) => steps.iter().any(changes_order),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(row: u64, before: &str, after: &str) -> CellChange {
        CellChange::new(
            RowId::Source(row),
            ColumnId::Source(0),
            String::from(before),
            String::from(after),
        )
    }

    fn value(edits: &CellEdits, row: u64) -> Option<&CellValue> {
        edits.get(RowId::Source(row), ColumnId::Source(0))
    }

    fn text(value: &str) -> CellValue {
        CellValue::Text(String::from(value))
    }

    #[test]
    fn undo_walks_back_and_undoing_to_the_file_value_removes_the_edit() {
        let mut history = EditHistory::empty();
        let mut edits = CellEdits::empty();
        history.record(change(1, "a", "b"), "a", &mut edits);
        history.record(change(1, "b", "c"), "a", &mut edits);
        assert_eq!(value(&edits, 1), Some(&text("c")));
        assert_eq!(
            history.undo((
                &mut edits,
                &mut RowOrder::whole(),
                &mut ColumnOrder::whole()
            )),
            Some(EditStep::Cells(vec![change(1, "c", "b")]))
        );
        assert_eq!(value(&edits, 1), Some(&text("b")));
        history.undo((
            &mut edits,
            &mut RowOrder::whole(),
            &mut ColumnOrder::whole(),
        ));
        assert!(edits.is_empty());
        assert_eq!(
            history.undo((
                &mut edits,
                &mut RowOrder::whole(),
                &mut ColumnOrder::whole()
            )),
            None
        );
        assert_eq!(history.redo_count(), 2);
    }

    #[test]
    fn redo_walks_forward_until_a_new_edit_drops_the_rest() {
        let mut history = EditHistory::empty();
        let mut edits = CellEdits::empty();
        history.record(change(1, "a", "b"), "a", &mut edits);
        history.undo((
            &mut edits,
            &mut RowOrder::whole(),
            &mut ColumnOrder::whole(),
        ));
        history.redo((
            &mut edits,
            &mut RowOrder::whole(),
            &mut ColumnOrder::whole(),
        ));
        assert_eq!(value(&edits, 1), Some(&text("b")));
        history.undo((
            &mut edits,
            &mut RowOrder::whole(),
            &mut ColumnOrder::whole(),
        ));
        // 新しく書き換えると、やり直しの列は消える。
        history.record(change(2, "x", "y"), "x", &mut edits);
        assert_eq!(history.redo_count(), 0);
        assert_eq!(
            history.redo((
                &mut edits,
                &mut RowOrder::whole(),
                &mut ColumnOrder::whole()
            )),
            None
        );
        assert_eq!(history.undo_count(), 1);
    }

    #[test]
    fn after_saving_undo_writes_the_old_value_and_back_to_the_saved_value_removes_it() {
        let mut history = EditHistory::empty();
        let mut before_saving = CellEdits::empty();
        history.record(change(1, "a", "b"), "a", &mut before_saving);
        // 保存した（ファイルの値は b になり、差分は空になった）。
        history.saved(&before_saving);
        let mut edits = CellEdits::empty();
        history.undo((
            &mut edits,
            &mut RowOrder::whole(),
            &mut ColumnOrder::whole(),
        ));
        assert_eq!(value(&edits, 1), Some(&text("a")));
        history.redo((
            &mut edits,
            &mut RowOrder::whole(),
            &mut ColumnOrder::whole(),
        ));
        assert!(edits.is_empty());
    }

    #[test]
    fn clearing_after_save_advances_revision_and_forgets_steps_and_source_values() {
        let mut history = EditHistory::empty();
        let mut edits = CellEdits::empty();
        let mut rows = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        history.record(change(1, "a", "b"), "a", &mut edits);
        history.record(change(1, "b", "c"), "a", &mut edits);
        history.undo((&mut edits, &mut rows, &mut columns));
        assert_eq!((history.undo_count(), history.redo_count()), (1, 1));
        let previous = history.revision();
        history.clear_after_save();
        assert_eq!(history.revision(), previous + 1);
        assert_eq!((history.undo_count(), history.redo_count()), (0, 0));
        let mut current = CellEdits::empty();
        history.record(
            change(1, "new source", "edited"),
            "new source",
            &mut current,
        );
        history.undo((&mut current, &mut rows, &mut columns));
        assert!(
            current.is_empty(),
            "the old source value must not survive the structural save"
        );
    }

    /// 無作為な数 `state` を進める（xorshift）。
    fn next(state: &mut u32) -> u32 {
        *state ^= *state << 13_u32;
        *state ^= *state >> 17_u32;
        *state ^= *state << 5_u32;
        *state
    }

    /// 無作為の書き換えの列を積んだ履歴と差分。
    fn random_history(state: &mut u32) -> (EditHistory, CellEdits) {
        let mut history = EditHistory::empty();
        let mut edits = CellEdits::empty();
        let mut shown: BTreeMap<u64, String> = BTreeMap::new();
        let steps = 1 + next(state) % 20;
        for _ in 0..steps {
            let roll = next(state);
            let row = u64::from(roll % 4);
            let file = alloc::format!("f{row}");
            let before = shown.get(&row).cloned().unwrap_or_else(|| file.clone());
            // 3 回に 1 回はファイルの値に戻す。
            let after = match roll % 3 {
                0 => file.clone(),
                other => alloc::format!("v{other}"),
            };
            if before != after {
                history.record(change(row, &before, &after), &file, &mut edits);
                shown.insert(row, after);
            }
        }
        (history, edits)
    }

    /// 無作為の書き換えの列を、全部戻すと差分が空に、全部やり直すと元の差分に戻る（ADR 0024 の強制）。
    #[test]
    fn undoing_everything_empties_the_edits_and_redoing_restores_them() {
        let mut state = 0x9e37_79b9_u32;
        for _ in 0_u32..500 {
            let (mut history, mut edits) = random_history(&mut state);
            let finished = edits.clone();
            while history
                .undo((
                    &mut edits,
                    &mut RowOrder::whole(),
                    &mut ColumnOrder::whole(),
                ))
                .is_some()
            {}
            assert!(edits.is_empty(), "{edits:?}");
            while history
                .redo((
                    &mut edits,
                    &mut RowOrder::whole(),
                    &mut ColumnOrder::whole(),
                ))
                .is_some()
            {}
            assert_eq!(edits, finished);
        }
    }
}
