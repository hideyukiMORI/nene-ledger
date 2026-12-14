//! 選択範囲の集計を再利用できる条件と、単一列だけの対象切り替え。

use crate::selection::Selection;
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TotalsCache {
    counted: Option<(Vec<Selection>, u64)>,
    all_rows_column: Option<usize>,
}

impl TotalsCache {
    pub(crate) const fn empty() -> Self {
        Self {
            counted: None,
            all_rows_column: None,
        }
    }

    pub(crate) fn invalidate(&mut self) {
        self.counted = None;
    }

    pub(crate) fn select_visible(&mut self) {
        if self.all_rows_column.take().is_some() {
            self.invalidate();
        }
    }

    pub(crate) fn toggle(&mut self, column: usize) {
        self.all_rows_column = (self.all_rows_column != Some(column)).then_some(column);
        self.invalidate();
    }

    pub(crate) fn all_rows_column(&self) -> Option<usize> {
        self.all_rows_column
    }

    /// 同じ選択と履歴なら再利用する。列を離れたら通常の表示行の集計へ戻す。
    pub(crate) fn reuse(
        &mut self,
        ranges: Vec<Selection>,
        revision: u64,
        column: Option<usize>,
    ) -> bool {
        let key = (ranges, revision);
        if self.counted.as_ref() == Some(&key) {
            return true;
        }
        self.counted = Some(key);
        if self.all_rows_column != column {
            self.all_rows_column = None;
        }
        false
    }
}
