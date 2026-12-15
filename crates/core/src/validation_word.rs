//! 列検査の操作と理由（FR-027・034）。

/// 操作名、検査結果、状態欄の語。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValidationWord {
    /// 列を検査。
    Check,
    /// 必須。
    Required,
    /// 半角数字3桁。
    Digits,
    /// 前後の空白を検査。
    Trim,
    /// 必須・半角数字3桁・前後空白。
    Combined,
    /// 必須列が欠落。
    Missing,
    /// 必須欄が空。
    Blank,
    /// 前後に空白。
    Space,
    /// 半角数字以外を含む。
    Number,
    /// 半角数字{0}桁が必要。
    Length,
    /// 修正済み。
    Corrected,
    /// 前回の検査。
    Previous,
    /// 非表示。
    Hidden,
}
impl ValidationWord {
    /// 列検査の全語。
    pub const ALL: [Self; 13] = [
        Self::Check,
        Self::Required,
        Self::Digits,
        Self::Trim,
        Self::Combined,
        Self::Missing,
        Self::Blank,
        Self::Space,
        Self::Number,
        Self::Length,
        Self::Corrected,
        Self::Previous,
        Self::Hidden,
    ];
}
