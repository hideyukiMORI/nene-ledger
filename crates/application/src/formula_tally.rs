//! 式で列を作った結果の数（ADR 0046 の決定 5）。

use nene_ledger_core::formula_blank::FormulaBlank;
use nene_ledger_core::formula_outcome::FormulaOutcome;

/// 式で列を作った結果の数。値を書いた行・結果が空になった行（理由ごと）・列の値の `%` を数に読み替えた行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormulaTally {
    written: u64,
    empty: u64,
    unreadable: u64,
    divide: u64,
    overflow: u64,
    argument: u64,
    percent: u64,
}

impl FormulaTally {
    /// まだ何も数えていない数。
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            written: 0,
            empty: 0,
            unreadable: 0,
            divide: 0,
            overflow: 0,
            argument: 0,
            percent: 0,
        }
    }

    /// 1 行の結果 `outcome` を数える。
    pub fn note(&mut self, outcome: &FormulaOutcome) {
        let counter = match outcome.blank() {
            None => &mut self.written,
            Some(FormulaBlank::Empty) => &mut self.empty,
            Some(FormulaBlank::Unreadable) => &mut self.unreadable,
            Some(FormulaBlank::DivideByZero) => &mut self.divide,
            Some(FormulaBlank::Overflow) => &mut self.overflow,
            Some(FormulaBlank::Argument) => &mut self.argument,
        };
        *counter = counter.saturating_add(1);
        if outcome.read_percent() {
            self.percent = self.percent.saturating_add(1);
        }
    }

    /// 値を書いた行の数。
    #[must_use]
    pub const fn written(self) -> u64 {
        self.written
    }

    /// 結果が空になった行の数（理由 `reason` ごと）。
    #[must_use]
    pub const fn blank(self, reason: FormulaBlank) -> u64 {
        match reason {
            FormulaBlank::Empty => self.empty,
            FormulaBlank::Unreadable => self.unreadable,
            FormulaBlank::DivideByZero => self.divide,
            FormulaBlank::Overflow => self.overflow,
            FormulaBlank::Argument => self.argument,
        }
    }

    /// 結果が空になった行の数（全部の理由）。
    #[must_use]
    pub fn blanks(self) -> u64 {
        FormulaBlank::ALL
            .into_iter()
            .fold(0, |sum, reason| sum.saturating_add(self.blank(reason)))
    }

    /// 列の値の `%` を数に読み替えた行の数。
    #[must_use]
    pub const fn percent(self) -> u64 {
        self.percent
    }
}
