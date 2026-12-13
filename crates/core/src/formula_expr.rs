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
