//! 同じ表の別の位置。編集・絞り込み・原本は含まない（ADR 0050）。

use crate::selection_totals::SelectionTotals;
use crate::window_view::WindowView;
use alloc::vec::Vec;

use crate::cell_position::CellPosition;
use crate::scrolling::clamp_first;
use crate::selection::Selection;
use crate::selection_mode::SelectionMode;
use crate::table_extent::TableExtent;

/// ペインを切り替えても保持する表示の先頭と選択範囲。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanePosition {
    first_body: u64,
    first_column: usize,
    selection: Selection,
    others: Vec<Selection>,
}

impl PanePosition {
    /// 同期するのはスクロール位置だけ。選択は移さない。
    pub fn follow(&mut self, source: &Self) {
        self.first_body = source.first_body;
        self.first_column = source.first_column;
    }

    /// 別のペインで行や列が減った後にも範囲外を選ばない。
    pub(crate) fn fit(&mut self, extent: TableExtent, page: u64, frozen: usize) {
        let last = extent.columns().saturating_sub(1);
        let row = extent
            .rows()
            .map_or(u64::MAX, |rows| rows.saturating_sub(1));
        let fit = |at: CellPosition| CellPosition::new(at.body().min(row), at.column().min(last));
        let selected = self.selection;
        self.selection = Selection::at(fit(selected.anchor()))
            .moved(fit(selected.cursor()), SelectionMode::Extend);
        self.others
            .retain(|s| fit(s.anchor()) == s.anchor() && fit(s.cursor()) == s.cursor());
        self.first_column = self.first_column.max(frozen).min(last);
        self.first_body = clamp_first(0, self.first_body, page, extent.rows());
    }

    /// 別のペインに移る前に表示位置と選択だけを取り出す（ADR 0050）。
    #[must_use]
    pub(super) fn capture(doc: &super::Document) -> Self {
        Self {
            first_body: doc.view.first_body(),
            first_column: doc.first_column,
            selection: doc.selection,
            others: doc.others.clone(),
        }
    }

    /// 表の現在の大きさに合わせて位置を戻し、読み直す本体の先頭を返す。
    #[must_use]
    pub(super) fn restore_pane(
        doc: &mut super::Document,
        mut position: PanePosition,
        window: WindowView,
    ) -> u64 {
        position.fit(doc.extent(), doc.page_rows(window), doc.frozen);
        doc.selection = position.selection;
        doc.others = position.others;
        doc.first_column = position.first_column;
        doc.hold = None;
        doc.hovered = None;
        doc.detail_scroll = None;
        doc.totals = SelectionTotals::Hidden;
        doc.focus.end_entry();
        doc.focus.stop();
        doc.fit_columns(window);
        position.first_body
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn following_a_longer_table_keeps_the_local_selection() {
        let mut target = PanePosition {
            first_body: 0,
            first_column: 0,
            selection: Selection::at(CellPosition::new(2, 1)),
            others: Vec::new(),
        };
        let mut source = target.clone();
        source.first_body = 110;
        source.first_column = 8;
        source.selection = Selection::at(CellPosition::new(114, 10));
        target.follow(&source);
        target.fit(TableExtent::new(Some(85), 4), 20, 0);
        assert_eq!(target.first_body, 65);
        assert_eq!(target.first_column, 3);
        assert_eq!(target.selection.cursor(), CellPosition::new(2, 1));
        assert_eq!(source.first_body, 110);
    }
}
