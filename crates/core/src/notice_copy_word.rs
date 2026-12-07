//! 知らせの語：コピーの知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// コピーの知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeCopyWord {
    /// コピーした（{0} は行・{1} は列の数）。
    Copied,
    /// コピーした中に 1 MiB で切り詰めた行がある（{0} は行・{1} は列・{2} は切り詰めた行の数）。
    CopiedCut,
    /// 選択が大きすぎてコピーしなかった。
    TooLarge,
    /// 文字のファイルではないらしい。
    LooksBinary,
    /// 離れた範囲の行か列が揃っていない。
    RangesNotAligned,
    /// 行を数え終えるまでコピーできない。
    AwaitsIndex,
    /// クリップボードへコピーできなかった。
    Failed,
    /// コピーする行が無い。
    Nothing,
}

impl NoticeCopyWord {
    /// 全部の語。
    pub const ALL: [Self; 8] = [
        Self::Copied,
        Self::CopiedCut,
        Self::TooLarge,
        Self::LooksBinary,
        Self::RangesNotAligned,
        Self::AwaitsIndex,
        Self::Failed,
        Self::Nothing,
    ];
}
