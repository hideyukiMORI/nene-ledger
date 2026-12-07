//! 操作の名前の語：編集（FR-034・ADR 0011 の決定 2）。

/// 「編集」の区分の操作の名前。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EditCommandWord {
    /// 「元に戻す」。
    Undo,
    /// 「やり直す」。
    Redo,
    /// 「選んだ範囲をコピーする」。
    Copy,
    /// 「選んだ範囲を切り取る（貼るまで元は消さない）」。
    Cut,
    /// 「読み取り専用を切り替える」。
    ToggleReadOnly,
}

impl EditCommandWord {
    /// 全部の語。
    pub const ALL: [Self; 5] = [
        Self::Undo,
        Self::Redo,
        Self::Copy,
        Self::Cut,
        Self::ToggleReadOnly,
    ];
}
