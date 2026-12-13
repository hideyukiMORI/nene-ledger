//! 丸め方（ADR 0046 の決定 4）。

/// 数の丸め方。3 つとも Excel の `ROUND`・`ROUNDDOWN`・`ROUNDUP` と同じ向き。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundMode {
    /// 四捨五入（0.5 は 0 から遠い側へ）。
    Half,
    /// 0 へ向けて切り捨てる。
    Down,
    /// 0 から遠い側へ切り上げる。
    Up,
}
