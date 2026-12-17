//! 集計の丸めの時点（ADR 0055 の決定 1 の 2）。

/// 丸める時点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundTiming {
    /// 1 行の値を丸めてから足す（`each`）。
    Each,
    /// 足した後に丸める（`total`）。
    Total,
}
