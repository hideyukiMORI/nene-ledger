//! 式の比較（ADR 0046 の決定 2・3）。

use core::cmp::Ordering;

/// 2 つの値の比べ方。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormulaComparison {
    /// `=`。
    Equal,
    /// `<>`。
    NotEqual,
    /// `<`。
    Less,
    /// `>`。
    Greater,
    /// `<=`。
    LessOrEqual,
    /// `>=`。
    GreaterOrEqual,
}

impl FormulaComparison {
    /// 等しいか等しくないかだけを見る比較か（大小を見ない）。
    #[must_use]
    pub fn is_equality(self) -> bool {
        match self {
            Self::Equal | Self::NotEqual => true,
            Self::Less | Self::Greater | Self::LessOrEqual | Self::GreaterOrEqual => false,
        }
    }

    /// 左と右の大小が `ordering` のとき、この比較は真か。
    #[must_use]
    pub fn holds(self, ordering: Ordering) -> bool {
        match self {
            Self::Equal => ordering.is_eq(),
            Self::NotEqual => ordering.is_ne(),
            Self::Less => ordering.is_lt(),
            Self::Greater => ordering.is_gt(),
            Self::LessOrEqual => ordering.is_le(),
            Self::GreaterOrEqual => ordering.is_ge(),
        }
    }
}
