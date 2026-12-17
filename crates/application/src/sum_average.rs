//! 集計の平均の出し方（ADR 0055 の決定 6・#1412 追記 5・#1487）。箱とグループ集計の書き出しが同じ判定を使う。

use nene_ledger_core::decimal::Decimal;

/// 平均として出すもの。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SumAverage {
    /// 平均の値。
    Value(Decimal),
    /// 使った件数が 0 で、平均が無い（箱は「なし」・書き出しは空）。
    NoRows,
    /// 合計か平均が収まらない（「計算できない」・書き出しは `uncountable`）。近い値は出さない。
    Uncountable,
}
