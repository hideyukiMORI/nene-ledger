//! 式のファイル（式を書き出す・読み込む）の知らせの語（FR-034・ADR 0046 の補足 3）。

/// 式のファイルの知らせの語。行の番号は 1 から数える。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeSheetWord {
    /// 式を書き出そうとしたが、式で作った列が無い。
    NoFormulas,
    /// 式のファイルに式が 1 つも無い。
    Empty,
    /// 行が「名前 = 式」の形でない（{0} は行の番号）。
    Form,
    /// 行の名前の列が既にある（{0} は行の番号）。
    Name,
    /// 行の式が読めない（{0} は行の番号・{1} は理由）。
    Formula,
    /// 式の参照が循環している（{0} は行番号）。
    Cycle,
    /// 式のファイルから列を足した（{0} は列の数）。
    Read,
    /// 式を書き出した（{0} は式の数）。
    Written,
    /// 式のファイルに書けなかった。
    Unwritable,
    /// 式のファイルが大きすぎて書き出せなかった。
    TooLarge,
    /// 式のファイルを読めなかった（無い・大きすぎる・UTF-8 でない）。
    Unreadable,
    /// 書き出す先が、開いている表のファイルそのもの。
    Source,
}

impl NoticeSheetWord {
    /// 全部の語。
    pub const ALL: [Self; 12] = [
        Self::NoFormulas,
        Self::Empty,
        Self::Form,
        Self::Name,
        Self::Formula,
        Self::Cycle,
        Self::Read,
        Self::Written,
        Self::Unwritable,
        Self::TooLarge,
        Self::Unreadable,
        Self::Source,
    ];
}
