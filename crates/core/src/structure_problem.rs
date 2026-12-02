//! 構造検査の種類（ADR 0038）。

/// 原本の1レコードで検出する構造上の問題。値や原本は変更しない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureProblem {
    /// 見出しと列数が違う。
    Columns,
    /// 閉じない引用符（文字として読み直したものを含む）。
    UnclosedQuote,
    /// 選んだ文字コードでは復号できないバイト。
    InvalidEncoding,
    /// 閉じた引用符の後ろに区切り以外の文字が続く。
    TrailingQuote,
}

impl StructureProblem {
    /// 一覧で表示する順序。
    pub const ALL: [Self; 4] = [
        Self::Columns,
        Self::UnclosedQuote,
        Self::InvalidEncoding,
        Self::TrailingQuote,
    ];

    /// 種類ごとの集計の位置。
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Columns => 0,
            Self::UnclosedQuote => 1,
            Self::InvalidEncoding => 2,
            Self::TrailingQuote => 3,
        }
    }
}
