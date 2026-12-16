//! 部分結果を返さない理由。

/// 照合を打ち切った理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchFailure {
    /// 利用者が中止した。
    Cancelled,
    /// 候補、列または値の量が上限を超えた。
    Limit,
    /// 入力の列対応・行数が走査条件と合わない。
    Invalid,
}
