//! 集計の丸め：桁・方法・時点（ADR 0055 の決定 1 の 2）。丸め方は core の [`Ratio::rounded`] で、`:calc` と同じ。

use alloc::string::String;
use nene_ledger_core::decimal::Decimal;
use nene_ledger_core::ratio::Ratio;
use nene_ledger_core::round_mode::RoundMode;

use crate::round_timing::RoundTiming;

/// 丸めの桁・方法・時点（`round 0 half each`）。桁は `:calc` と同じ -38〜10。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rounding {
    places: i128,
    mode: RoundMode,
    timing: RoundTiming,
}

impl Rounding {
    /// 桁 `places`・方法 `mode`・時点 `timing` の丸め。
    #[must_use]
    pub const fn new(places: i128, mode: RoundMode, timing: RoundTiming) -> Self {
        Self {
            places,
            mode,
            timing,
        }
    }

    /// 丸める時点。
    #[must_use]
    pub const fn timing(self) -> RoundTiming {
        self.timing
    }

    /// 数 `value` を丸めた数。収まらなければ `None`（近い値を出さない）。
    #[must_use]
    pub fn apply(self, value: Decimal) -> Option<Decimal> {
        self.apply_ratio(Ratio::from_decimal(value)?)
    }

    /// 分数 `value` を丸めた 10 進の数。収まらなければ `None`。
    #[must_use]
    pub fn apply_ratio(self, value: Ratio) -> Option<Decimal> {
        value.rounded(self.places, self.mode)?.to_decimal()
    }

    /// 節に書く語（`round 0 half each`）。
    pub(crate) fn text(self) -> String {
        let mode = match self.mode {
            RoundMode::Half => "half",
            RoundMode::Down => "down",
            RoundMode::Up => "up",
        };
        let timing = match self.timing {
            RoundTiming::Each => "each",
            RoundTiming::Total => "total",
        };
        alloc::format!("round {} {mode} {timing}", self.places)
    }
}
