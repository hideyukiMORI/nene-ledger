//! 利用者が指定した列の規則に合わない理由（FR-027）。

/// 値を変えずに見つけた、最初に直す箇所。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellFault {
    /// 必須の列までセルが無い。
    Missing,
    /// 必須のセルが空文字。
    Blank,
    /// 先頭または末尾に空白がある。
    OuterSpace,
    /// 半角数字以外を含む。
    NotDigits,
    /// 指定した文字数（半角数字の桁数）に合わない。
    Digits(usize),
}
