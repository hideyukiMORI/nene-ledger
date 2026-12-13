//! パレットの語：式で列を作る段の文（FR-034・ADR 0011 の決定 2・ADR 0046）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 式で列を作る段の文。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteFormulaWord {
    /// 欄が空のときの案内（式の例）。
    Field,
    /// 欄の下の案内の行。
    Hint,
    /// 見本の行が無いときに候補の所に出す 1 行。
    Empty,
    /// 新しい列の見出し（{0} は番号）。
    Name,
    /// 式が読めない位置と理由（{0} は何文字目か・{1} は理由）。
    At,
    /// 見本の行の、結果が空になる行（{0} は理由）。
    Blank,
    /// 式で作った列にいるときの案内（Enter でその列を書き直す）。
    RewriteHint,
    /// 式で作った列にいて、Tab で新しい列に替えたときの案内。
    BesideHint,
    /// 列の名前を打っている途中の、いちばん上の候補の案内（{0} は入れる形）。
    Complete,
}

impl PaletteFormulaWord {
    /// 全部の語。
    pub const ALL: [Self; 9] = [
        Self::Field,
        Self::Hint,
        Self::Empty,
        Self::Name,
        Self::At,
        Self::Blank,
        Self::RewriteHint,
        Self::BesideHint,
        Self::Complete,
    ];
}
