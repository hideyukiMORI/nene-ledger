//! パレットの語：列の分割と結合の段の文（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 列の分割と結合の段の文。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteColumnsWord {
    /// `分ける区切りの字（例: - や空白）`。
    SplitLiteral,
    /// `分ける所の正規表現（例: [-/年月]）`。
    SplitPattern,
    /// `字の数をカンマで並べる（例: 3,5,2）`。
    SplitWidths,
    /// `つなぐ区切りの字（空のままでもよい）`。
    Join,
    /// `Enter で右に列を足す（元の列は残る）· Tab で分け方: {0}`（{0} は分け方の名前）。
    SplitHint,
    /// `Enter で、選んだ列をつないだ 1 列を右に足す（元の列は残る）`。
    JoinHint,
    /// `打つと、見えている行の分け方をここに見せます`。
    SplitEmpty,
    /// `区切りを打たなければ、そのままつなぎます`。
    JoinEmpty,
}

impl PaletteColumnsWord {
    /// 全部の語。
    pub const ALL: [Self; 8] = [
        Self::SplitLiteral,
        Self::SplitPattern,
        Self::SplitWidths,
        Self::Join,
        Self::SplitHint,
        Self::JoinHint,
        Self::SplitEmpty,
        Self::JoinEmpty,
    ];
}
