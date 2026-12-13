//! 操作の名前の語：移動と選択（FR-034・ADR 0011 の決定 2）。

/// 「移動と選択」の区分の操作の名前。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MoveCommandWord {
    /// 「表の先頭に移る」。
    Top,
    /// 「表の末尾に移る」。
    Bottom,
    /// 「行へ飛ぶ…」。
    GoTo,
    /// 「印を出して飛ぶ」（行番号と列見出しの印・ADR 0044）。
    JumpByLabels,
    /// 「すべてのセルを選ぶ」。
    SelectAll,
    /// 「行全体を選ぶ」。
    SelectRows,
    /// 「列全体を選ぶ」。
    SelectColumns,
}

impl MoveCommandWord {
    /// 全部の語。
    pub const ALL: [Self; 7] = [
        Self::Top,
        Self::Bottom,
        Self::GoTo,
        Self::JumpByLabels,
        Self::SelectAll,
        Self::SelectRows,
        Self::SelectColumns,
    ];
}
