//! 知らせの語：保存できなかった理由の知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 保存できなかった理由の知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeSaveProblemWord {
    /// 開いた後にほかのアプリがファイルを変えた。
    ChangedOutside,
    /// ほかのアプリがファイルを開いている。
    Locked,
    /// ファイルの文字コードで表せない字がある（{0} は字）。
    Unrepresentable,
    /// ハードリンクのあるファイル。
    HardLinked,
    /// 保存先の空きが足りない（{0} は要る量・{1} は空き）。
    NoSpace,
    /// 置き換えが途中で止まった。
    Interrupted,
    /// 書き換えた行を読めない。
    Unplannable,
    /// 保存をやめた。
    Cancelled,
    /// 新しい表にはまだファイルが無い。
    Untitled,
    /// 保存できなかった（ほかの理由）。
    Other,
    /// 理由（{0}）に、直した値は残っていることを添える。
    Kept,
    /// 理由（{0}）に、値は残っていることと、閉じてからもう一度・別名で保存のキーを添える。
    KeptLocked,
    /// 1 KB に満たない量（{0} はバイト数）。
    Bytes,
}

impl NoticeSaveProblemWord {
    /// 全部の語。
    pub const ALL: [Self; 13] = [
        Self::ChangedOutside,
        Self::Locked,
        Self::Unrepresentable,
        Self::HardLinked,
        Self::NoSpace,
        Self::Interrupted,
        Self::Unplannable,
        Self::Cancelled,
        Self::Untitled,
        Self::Other,
        Self::Kept,
        Self::KeptLocked,
        Self::Bytes,
    ];
}
