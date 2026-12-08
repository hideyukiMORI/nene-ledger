//! パレットの語：構造の問題の一覧の文（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 構造の問題の一覧の文。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteStructureWord {
    /// `列の数が見出しと違う`。
    Columns,
    /// `引用符が閉じていない`。
    UnclosedQuote,
    /// `文字コードで読めないバイト`。
    InvalidEncoding,
    /// `閉じた引用符の後ろに文字がある`。
    TrailingQuote,
    /// `索引ができたら構造を検査します`。
    Unasked,
    /// `構造を検査しています…`。
    Counting,
    /// `ファイルが外で変わりました。F5 で読み直してください`。
    Stale,
    /// `構造を検査できませんでした。F5 で読み直してから、もう一度試してください`。
    Failed,
    /// `変えた所があります。保存した後に構造を検査し直します`。
    Edited,
    /// `検査は一部だけです · 見出しの列の数が分からないので比べていません`。
    PartialUnknown,
    /// `検査は一部だけです · 見出しの列の数が分からないので比べていません · まだ読んでいない {0} 行`（{0} は読んでいない行の数）。
    PartialUnknownSkipped,
    /// `検査は一部だけです · 長い行 {0} 件は全体を読めていません`（{0} は長い行の数）。
    PartialLong,
    /// `構造の問題は見つかりませんでした`。
    NoProblems,
    /// `Enter で最初の行へ · F8 / Shift+F8 で同じ種類の次 / 前へ`。
    Keys,
}

impl PaletteStructureWord {
    /// 全部の語。
    pub const ALL: [Self; 14] = [
        Self::Columns,
        Self::UnclosedQuote,
        Self::InvalidEncoding,
        Self::TrailingQuote,
        Self::Unasked,
        Self::Counting,
        Self::Stale,
        Self::Failed,
        Self::Edited,
        Self::PartialUnknown,
        Self::PartialUnknownSkipped,
        Self::PartialLong,
        Self::NoProblems,
        Self::Keys,
    ];
}
