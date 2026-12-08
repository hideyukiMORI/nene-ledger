//! 操作の名前の語：探す・置き換える（FR-034・ADR 0011 の決定 2）。

/// 「探す・置き換える」の区分の操作の名前。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FindCommandWord {
    /// 「探す（見えている値で）」。
    Find,
    /// 「次を探す」。
    FindNext,
    /// 「前を探す」。
    FindPrevious,
    /// 「置き換える（探して）」。
    Replace,
    /// 「次の問題の行へ」。
    NextRaggedRow,
    /// 「前の問題の行へ」。
    PreviousRaggedRow,
    /// 「文字コードの問題の一覧…」。
    EncodingIssues,
    /// 「問題の一覧…」。
    Problems,
    /// 「閉じていない引用符の行へ飛ぶ」。
    GoToUnclosedQuote,
}

impl FindCommandWord {
    /// 全部の語。
    pub const ALL: [Self; 9] = [
        Self::Find,
        Self::FindNext,
        Self::FindPrevious,
        Self::Replace,
        Self::NextRaggedRow,
        Self::PreviousRaggedRow,
        Self::EncodingIssues,
        Self::Problems,
        Self::GoToUnclosedQuote,
    ];
}
