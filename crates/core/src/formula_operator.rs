//! 式の四則と連結（ADR 0046 の決定 2）。

/// 2 つの値から 1 つの値を作る演算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormulaOperator {
    /// `+`。
    Add,
    /// `-`。
    Subtract,
    /// `*`。
    Multiply,
    /// `/`。
    Divide,
    /// `&`（文字の連結）。
    Concat,
}
