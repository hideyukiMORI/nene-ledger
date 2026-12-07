//! 知らせの語：置き換えた結果の知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 置き換えた結果の知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeReplaceWord {
    /// 置き換えた（{0} はセルの数・{1} は飛ばした行の添え書きで、無ければ空）。
    Replaced,
    /// 置き換えるセルが無かった（{0} は飛ばした行の添え書きで、無ければ空）。
    NothingToReplace,
    /// 100 万セルを越えるので置き換えなかった。
    TooMany,
    /// 数えている間に表が変わったので置き換えなかった。
    Changed,
    /// 置き換えるのをやめた。
    Stopped,
    /// ファイルを読めなくて置き換えるのをやめた。
    Failed,
    /// 1 MiB で切り詰めた行を飛ばした添え書き（{0} は行の数）。文の途中に挟むので、つなぎの字で始まる。
    SkippedNote,
}

impl NoticeReplaceWord {
    /// 全部の語。
    pub const ALL: [Self; 7] = [
        Self::Replaced,
        Self::NothingToReplace,
        Self::TooMany,
        Self::Changed,
        Self::Stopped,
        Self::Failed,
        Self::SkippedNote,
    ];
}
