//! 式の値の種類（ADR 0046 の決定 3）。式を読む時点で決まり、値を見て切り替えない。

use crate::formula_comparison::FormulaComparison;

/// 式の部分が出す値の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormulaKind {
    /// 列の値（文字列。数として使われた所でだけ数として読む）。種類の違う値のどちらかになる式もこれ。
    Cell,
    /// 文字列（リテラル・連結・`LEFT` の結果）。
    Text,
    /// 数（リテラル・計算の結果）。
    Number,
    /// 真偽。
    Truth,
}

impl FormulaKind {
    /// 2 つの枝のどちらかになる式（`IF`・`NZ`）の種類。真偽とほかの種類は混ぜられない（`None`）。
    #[must_use]
    pub fn merged(self, other: Self) -> Option<Self> {
        match (self, other) {
            (Self::Truth, Self::Truth) => Some(Self::Truth),
            (Self::Truth, Self::Cell | Self::Text | Self::Number)
            | (Self::Cell | Self::Text | Self::Number, Self::Truth) => None,
            (Self::Text, Self::Text) => Some(Self::Text),
            (Self::Number, Self::Number) => Some(Self::Number),
            (Self::Cell | Self::Text | Self::Number, Self::Cell | Self::Text | Self::Number) => {
                Some(Self::Cell)
            }
        }
    }

    /// この種類と `other` を `comparison` で比べるとき、数で比べるか（`Some(true)`）・字で比べるか（`Some(false)`）・
    /// 断るか（`None`）。ADR 0046 の比べ方の表。
    #[must_use]
    pub fn compared(self, other: Self, comparison: FormulaComparison) -> Option<bool> {
        let equality = comparison.is_equality();
        match (self, other) {
            (Self::Truth, Self::Truth) => equality.then_some(false),
            (Self::Truth, Self::Cell | Self::Text | Self::Number)
            | (Self::Cell | Self::Text | Self::Number, Self::Truth)
            | (Self::Text, Self::Number)
            | (Self::Number, Self::Text) => None,
            (Self::Number, Self::Number | Self::Cell) | (Self::Cell, Self::Number) => Some(true),
            (Self::Text, Self::Text | Self::Cell) | (Self::Cell, Self::Text) => {
                equality.then_some(false)
            }
            (Self::Cell, Self::Cell) => Some(!equality),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [FormulaKind; 4] = [
        FormulaKind::Cell,
        FormulaKind::Text,
        FormulaKind::Number,
        FormulaKind::Truth,
    ];

    #[test]
    fn the_comparison_table_is_symmetric() {
        let pairs = KINDS
            .into_iter()
            .flat_map(|left| KINDS.into_iter().map(move |right| (left, right)));
        for (left, right) in pairs {
            assert_eq!(left.merged(right), right.merged(left), "{left:?} {right:?}");
            let both = [FormulaComparison::Equal, FormulaComparison::Less]
                .map(|how| (left.compared(right, how), right.compared(left, how)));
            assert!(
                both.iter().all(|(one, other)| one == other),
                "{left:?} {right:?}"
            );
        }
    }

    #[test]
    fn the_comparison_table_matches_the_decision() {
        use FormulaComparison::{Equal, Less};
        use FormulaKind::{Cell, Number, Text, Truth};
        let cases = [
            // 文字列と比べるときは字。大小は断る。
            (Text, Cell, Equal, Some(false)),
            (Text, Cell, Less, None),
            (Text, Text, Less, None),
            // 文字列と数は断る。
            (Text, Number, Equal, None),
            // 数と比べるときは数。
            (Number, Cell, Equal, Some(true)),
            (Number, Number, Less, Some(true)),
            // 列と列は、等しいかは字、大小は数。
            (Cell, Cell, Equal, Some(false)),
            (Cell, Cell, Less, Some(true)),
            // 真偽は真偽とだけ、等しいかだけ。
            (Truth, Truth, Equal, Some(false)),
            (Truth, Truth, Less, None),
            (Truth, Cell, Equal, None),
        ];
        for (left, right, how, expected) in cases {
            assert_eq!(
                left.compared(right, how),
                expected,
                "{left:?} {right:?} {how:?}"
            );
        }
    }

    #[test]
    fn branches_of_different_kinds_become_a_cell_like_value() {
        use FormulaKind::{Cell, Number, Text, Truth};
        assert_eq!(Number.merged(Number), Some(Number));
        assert_eq!(Text.merged(Text), Some(Text));
        assert_eq!(Text.merged(Number), Some(Cell));
        assert_eq!(Cell.merged(Number), Some(Cell));
        assert_eq!(Truth.merged(Truth), Some(Truth));
        assert_eq!(Truth.merged(Number), None);
    }
}
