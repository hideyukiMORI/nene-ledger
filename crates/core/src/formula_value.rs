//! 式を評価している途中の値（ADR 0046 の決定 3）。

use alloc::string::String;

use crate::ratio::Ratio;

/// 式の部分を評価した値。列の値はいつも文字列。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormulaValue {
    /// 文字列（列の値・リテラル・連結の結果）。
    Text(String),
    /// 数。
    Number(Ratio),
    /// 真偽。
    Truth(bool),
}
