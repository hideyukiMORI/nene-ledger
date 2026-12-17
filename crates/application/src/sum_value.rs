//! 集計での 1 つのセルの読み（ADR 0055 の決定 1 の 4）。

use nene_ledger_core::decimal::Decimal;

/// 1 つのセルの、集計での読み。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SumValue {
    /// 空欄（セルが無いときも）。
    Blank,
    /// `unmeasured` に書いた語と完全に同じ値。
    Unmeasured,
    /// 数と読めない値。
    NotNumber,
    /// 数（換算の後・丸める前）。
    Number(Decimal),
    /// 数と読めたが、換算した値が収まらない。
    Uncountable,
}
