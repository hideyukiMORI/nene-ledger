//! 知らせの語：列の足し消しの知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 列の足し消しの知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeColumnsWord {
    /// 列を足した（{0} は列の数）。
    Inserted,
    /// 列を消した（{0} は列の数）。
    Removed,
    /// 列の操作を元に戻した（{0} は列の数）。
    Undone,
    /// 列の操作をやり直した（{0} は列の数）。
    Redone,
    /// 入れ替えた列が離れているので足し消しできない。
    Reordered,
    /// すべての列は消せない。
    KeepOne,
    /// 列を移した（{0} は列の数）。
    Moved,
    /// 列を複製した（{0} は列の数）。
    Duplicated,
    /// 列の複製・分割・結合は、行の数が分かるまでできない。
    AwaitIndex,
    /// 列を分けて右に列を足した（{0} は足した列の数）。
    Split,
    /// 列をつないで右に 1 列を足した（{0} はつないだ列の数）。
    Joined,
    /// 分けるのは 1 列だけ。
    SplitNeedsOne,
    /// つなぐ列を続けて 2 列以上選ぶ。
    JoinNeedsTwo,
    /// 分け方を読めない。
    UnreadableSplit,
    /// その分け方では、どの行の値も分かれない。
    NothingSplits,
}

impl NoticeColumnsWord {
    /// 全部の語。
    pub const ALL: [Self; 15] = [
        Self::Inserted,
        Self::Removed,
        Self::Undone,
        Self::Redone,
        Self::Reordered,
        Self::KeepOne,
        Self::Moved,
        Self::Duplicated,
        Self::AwaitIndex,
        Self::Split,
        Self::Joined,
        Self::SplitNeedsOne,
        Self::JoinNeedsTwo,
        Self::UnreadableSplit,
        Self::NothingSplits,
    ];
}
