//! 式を 1 行で評価した結果（ADR 0046 の決定 1・5）。

use alloc::string::String;

use crate::formula_blank::FormulaBlank;

/// 1 行の結果。書く値か、空にする理由。途中で列の値の `%` を読み替えたかも持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaOutcome {
    value: Result<String, FormulaBlank>,
    percent: bool,
}

impl FormulaOutcome {
    /// 値（か空にする理由）`value` と、`%` を読み替えたか `percent` から作る。
    #[must_use]
    pub fn new(value: Result<String, FormulaBlank>, percent: bool) -> Self {
        Self { value, percent }
    }

    /// 書く値。空にする行は `None`。
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        self.value.as_deref().ok()
    }

    /// 書く値を複製せずに取り出す。空にする行は `None`。
    #[must_use]
    pub fn into_text(self) -> Option<String> {
        self.value.ok()
    }

    /// 空にする理由。値を書く行は `None`。
    #[must_use]
    pub fn blank(&self) -> Option<FormulaBlank> {
        self.value.as_ref().err().copied()
    }

    /// 途中で列の値の `%` を読み替えたか。
    #[must_use]
    pub fn read_percent(&self) -> bool {
        self.percent
    }
}
