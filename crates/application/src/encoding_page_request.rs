//! 問題一覧のページ要求。位置の境界は含まないので同じセルを重複しない。

/// 全件の値を保持せずに、次に表示する区間を選ぶ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingPageRequest {
    /// 先頭の問題から。
    First,
    /// 指定した表内位置の後。
    After((u64, usize)),
    /// 指定した表内位置の前。
    Before((u64, usize)),
    /// 末尾の問題まで。
    Last,
}

impl EncodingPageRequest {
    /// 位置が要求した範囲にあるか。
    #[must_use]
    pub const fn includes(self, (row, column): (u64, usize)) -> bool {
        match self {
            Self::First | Self::Last => true,
            Self::After((line, cell)) => row > line || (row == line && column > cell),
            Self::Before((line, cell)) => row < line || (row == line && column < cell),
        }
    }

    /// 範囲の後ろ側を残す要求か。
    #[must_use]
    pub const fn from_end(self) -> bool {
        matches!(self, Self::Before(_) | Self::Last)
    }
}
