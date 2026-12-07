//! 知らせの語：書き出しの知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 書き出しの知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeExportWord {
    /// 書き出した（{0} は形式）。
    Written,
    /// 書き出している間は直せない。
    Busy,
    /// 表せない字のセルがあるので書き出さなかった（{0} は文字コード・{1} はセルの数）。
    Unrepresentable,
    /// 書き出す先が今のファイルと同じ。
    SameFile,
    /// 書き出しをやめた。
    Cancelled,
    /// 書き出す先の空きが足りない（{0} は要る量・{1} は空き）。
    NoSpace,
    /// 書き出す先をほかのアプリが開いている。
    Locked,
    /// 書き出しの間にファイルが外で変わった。
    ChangedOutside,
    /// 読めない行か長すぎる行がある。
    Unplannable,
    /// 書き出せなかった（ほかの理由）。
    Failed,
}

impl NoticeExportWord {
    /// 全部の語。
    pub const ALL: [Self; 10] = [
        Self::Written,
        Self::Busy,
        Self::Unrepresentable,
        Self::SameFile,
        Self::Cancelled,
        Self::NoSpace,
        Self::Locked,
        Self::ChangedOutside,
        Self::Unplannable,
        Self::Failed,
    ];
}
