//! 式が読めなかった位置と理由（ADR 0046 の決定 1）。

use crate::formula_fault::FormulaFault;

/// 式の `at` 文字目（0 始まり）で、理由 `fault` により読めなかった。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormulaError {
    at: usize,
    fault: FormulaFault,
}

impl FormulaError {
    /// 位置 `at`（0 始まりの文字の番号）と理由 `fault` から作る。
    #[must_use]
    pub fn new(at: usize, fault: FormulaFault) -> Self {
        Self { at, fault }
    }

    /// 読めなかった位置（0 始まりの文字の番号）。
    #[must_use]
    pub fn at(self) -> usize {
        self.at
    }

    /// 読めなかった理由。
    #[must_use]
    pub fn fault(self) -> FormulaFault {
        self.fault
    }
}
