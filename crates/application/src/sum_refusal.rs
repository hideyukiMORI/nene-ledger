//! 集計の列の指定を断る理由（ADR 0053 の追記 1）。

use alloc::string::{String, ToString};
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_sum_word::PaletteSumWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// `:check-split …`（集計の列と実行の記録）の指定を断る理由。黙って捨てずに、正しい形を添えて知らせる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SumRefusal {
    /// 形が違う（`sum` と列の番号・`by` と列の番号・1 度だけの `record` のほか）。
    Malformed,
    /// 表に無い列の番号（打った 1 始まりの番号）。
    NoColumn(usize),
}

impl SumRefusal {
    /// 言語 `language` で、幅 `width` の表に向けた断りの文（正しい形と列の範囲を添える）。
    #[must_use]
    pub fn sentence(self, language: Language, width: usize) -> String {
        let width = width.to_string();
        let (word, number) = match self {
            Self::Malformed => (PaletteSumWord::Syntax, None),
            Self::NoColumn(number) => (PaletteSumWord::NoColumn, Some(number.to_string())),
        };
        let word = Word::Palette(PaletteWord::Sum(word));
        match number {
            Some(number) => wording::fill(language, word, &[&number, &width]),
            None => wording::fill(language, word, &[&width]),
        }
    }
}
