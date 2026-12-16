//! 同じ表の別の位置。編集・絞り込み・原本は含まない（ADR 0050）。

use alloc::vec::Vec;

use crate::cell_position::CellPosition;
use crate::scrolling::clamp_first;
use crate::selection::Selection;
use crate::selection_mode::SelectionMode;
use crate::table_extent::TableExtent;

/// ペインを切り替えても保持する表示の先頭と選択範囲。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanePosition {
    pub(crate) first_body: u64,
    pub(crate) first_column: usize,
    pub(crate) selection: Selection,
    pub(crate) others: Vec<Selection>,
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
        let range = |s: Selection| {
            Selection::at(fit(s.anchor())).moved(fit(s.cursor()), SelectionMode::Extend)
        };
        self.selection = range(self.selection);
        self.others
            .retain(|s| fit(s.anchor()) == s.anchor() && fit(s.cursor()) == s.cursor());
        self.first_column = self.first_column.max(frozen).min(last);
        self.first_body = clamp_first(0, self.first_body, page, extent.rows());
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
