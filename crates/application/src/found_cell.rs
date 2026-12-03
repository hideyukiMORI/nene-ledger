//! 背景で照合を終えた検索結果。

use crate::search_stamp::SearchStamp;

/// 全体を照合済みの表示位置。原本レコード番号とは区別する。
#[derive(Debug, Clone, Copy)]
pub struct FoundCell {
    stamp: SearchStamp,
    cell: Option<(u64, usize)>,
}

impl FoundCell {
    /// 同じ要求で照合を終えた位置を作る。
    pub(crate) const fn new(stamp: SearchStamp, cell: Option<(u64, usize)>) -> Self {
        Self { stamp, cell }
    }

    /// 完成した結果の要求。
    #[must_use]
    pub const fn stamp(&self) -> SearchStamp {
        self.stamp
    }

    /// 完成した結果の表示位置と列。
    #[must_use]
    pub const fn cell(&self) -> Option<(u64, usize)> {
        self.cell
    }
}
