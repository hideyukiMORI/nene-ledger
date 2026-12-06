//! 並べる向き（ADR 0040）。

use core::cmp::Ordering;

/// 並べる向き。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SortDirection {
    /// 昇順（小さいほうが先）。
    Ascending,
    /// 降順（大きいほうが先）。
    Descending,
}

impl SortDirection {
    /// 昇順での順 `order` を、この向きでの順にする。
    #[must_use]
    pub fn applied(self, order: Ordering) -> Ordering {
        match self {
            Self::Ascending => order,
            Self::Descending => order.reverse(),
        }
    }
}
