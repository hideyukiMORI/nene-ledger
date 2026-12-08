//! パレットの語：読み方の候補の名前（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 読み方の候補の名前。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteReadingWord {
    /// `終わりまでを 1 つのセルにする（既定・RFC 4180）`。
    UnclosedToEnd,
    /// `閉じていない引用符を文字として読む（その先はふつうに切る）`。
    UnclosedLiteral,
    /// `見出しなし`。
    NoHeader,
    /// `{0} 行目が見出し`（{0} は行の番号）。
    HeaderOne,
    /// `{0}〜{1} 行目が見出し`（{0}・{1} は最初と最後の行の番号）。
    HeaderRange,
    /// `引用符の中の "" で引用符（RFC 4180）`。
    QuoteRfc,
    /// `シングルクォート（'）で囲む`。
    QuoteSingle,
    /// `{0} で囲み、{0}{0} で {0} を書く`（{0} は引用符の字）。
    QuoteOther,
    /// `引用符の中の \ で逃がす`。
    QuoteBackslash,
    /// `{0} で囲み、中は \ で逃がす`（{0} は引用符の字）。
    QuoteOtherBackslash,
    /// `引用符なし・\ で逃がす`。
    NoQuoteBackslash,
    /// `引用符も \\ も特別に扱わない`。
    Plain,
    /// `{0}・{1}`（{0} は区切りの名前・{1} は引用の扱いの短い名前）。
    Dialect,
    /// `今の読み方`。
    Current,
}

impl PaletteReadingWord {
    /// 全部の語。
    pub const ALL: [Self; 14] = [
        Self::UnclosedToEnd,
        Self::UnclosedLiteral,
        Self::NoHeader,
        Self::HeaderOne,
        Self::HeaderRange,
        Self::QuoteRfc,
        Self::QuoteSingle,
        Self::QuoteOther,
        Self::QuoteBackslash,
        Self::QuoteOtherBackslash,
        Self::NoQuoteBackslash,
        Self::Plain,
        Self::Dialect,
        Self::Current,
    ];
}
