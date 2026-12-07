//! 知らせの語：行の足し消しの知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 行の足し消しの知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeRowsWord {
    /// 行を足した（{0} は行の数）。
    Inserted,
    /// 行を複製した（{0} は行の数）。
    Duplicated,
    /// 行を移した（{0} は行の数）。
    Moved,
    /// 行を消した（{0} は行の数）。
    Removed,
    /// 行の操作を元に戻した（{0} は行の数）。
    Undone,
    /// 行の操作をやり直した（{0} は行の数）。
    Redone,
    /// 行を読めなくて操作を中止した。
    Unread,
    /// 行が多すぎる（{0} は上限の行の数）。
    TooMany,
    /// 表の末尾は、行の数が分かるまで扱えない。
    AwaitIndex,
}

impl NoticeRowsWord {
    /// 全部の語。
    pub const ALL: [Self; 9] = [
        Self::Inserted,
        Self::Duplicated,
        Self::Moved,
        Self::Removed,
        Self::Undone,
        Self::Redone,
        Self::Unread,
        Self::TooMany,
        Self::AwaitIndex,
    ];
}
