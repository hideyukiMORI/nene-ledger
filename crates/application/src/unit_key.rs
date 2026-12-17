//! 集計を分ける単位（ADR 0053 の追記 3）。

use alloc::string::String;
use nene_ledger_core::currency_mark::CurrencyMark;

/// 単位の列の値（前後の空白を外す・空かセルが無ければ `None` で「単位なし」）と、値に書かれた通貨の印の組。
/// 印なしを円とみなさないので、`¥` と印なしは別の単位になる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitKey {
    unit: Option<String>,
    mark: CurrencyMark,
}

impl UnitKey {
    /// 単位の値 `unit` と通貨の印 `mark` の組。
    #[must_use]
    pub const fn new(unit: Option<String>, mark: CurrencyMark) -> Self {
        Self { unit, mark }
    }

    /// 単位の列の値（「単位なし」は `None`）。
    #[must_use]
    pub fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }

    /// 値に書かれた通貨の印。
    #[must_use]
    pub const fn mark(&self) -> CurrencyMark {
        self.mark
    }
}
