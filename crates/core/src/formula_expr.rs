//! 読んだ式の木（ADR 0046 の決定 2）。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::formula_comparison::FormulaComparison;
use crate::formula_function::FormulaFunction;
use crate::formula_operator::FormulaOperator;
use crate::ratio::Ratio;

/// 式の木の節。種類の検査は読む時点で済んでいる（評価のときに種類を選び直さない）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormulaExpr {
    /// 列（0 始まりの番号）。
    Column(usize),
    /// 数のリテラル。
    Number(Ratio),
    /// 文字列のリテラル。
    Text(String),
    /// `TRUE` / `FALSE`。
    Truth(bool),
    /// 頭の `-`。
    Negate(Box<FormulaExpr>),
    /// 四則と連結（演算と、左と右）。
    Binary(FormulaOperator, Box<FormulaExpr>, Box<FormulaExpr>),
    /// 比較（比べ方と、数で比べるか）と、左と右。
    Compare(
        (FormulaComparison, bool),
        Box<FormulaExpr>,
        Box<FormulaExpr>,
    ),
    /// 関数と引数。
    Call(FormulaFunction, Vec<FormulaExpr>),
}

impl FormulaExpr {
    /// この木が読む列の番号を、初めて出た順に `seen` へ足す（同じ列は 1 度だけ）。
    pub(crate) fn columns_into(&self, seen: &mut Vec<usize>) {
        match self {
            Self::Column(column) => {
                if !seen.contains(column) {
                    seen.push(*column);
                }
            }
            Self::Number(_) | Self::Text(_) | Self::Truth(_) => {}
            Self::Negate(inner) => inner.columns_into(seen),
            Self::Binary(_, left, right) | Self::Compare(_, left, right) => {
                left.columns_into(seen);
                right.columns_into(seen);
            }
            Self::Call(_, arguments) => {
                for argument in arguments {
                    argument.columns_into(seen);
                }
            }
        }
    }
}
