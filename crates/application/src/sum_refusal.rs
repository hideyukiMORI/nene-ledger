//! 集計の列の指定を断る理由（ADR 0053 の追記 1・ADR 0055 の決定 1）。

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
    /// 丸めの桁・方法・時点のどれかが欠けたか、読めない。
    Round,
    /// 1 つの節に同じ語を 2 度書いた（その語）。
    Repeated(&'static str),
    /// 率が正の十進数でないか、`rate`・`to`・`by` の組がそろわない。
    Rate,
    /// 同じ単位を 2 度書いた（`to` の単位を `rate` に書いたときも）。
    RepeatedUnit,
    /// 単位か測定不能の語が空・`;` か制御文字を含む・引用符が閉じていない。
    Name,
    /// 規則の無い同じ集計（列と `by` の列）を 2 度書いた（打った 1 始まりの列の番号・#1491）。
    SameSum(usize),
}

impl SumRefusal {
    /// 言語 `language` で、幅 `width` の表に向けた断りの文（正しい形と列の範囲を添える）。
    #[must_use]
    pub fn sentence(self, language: Language, width: usize) -> String {
        let columns = width.to_string();
        let fill = |word, arguments: &[&str]| {
            wording::fill(language, Word::Palette(PaletteWord::Sum(word)), arguments)
        };
        match self {
            Self::Malformed => fill(PaletteSumWord::Syntax, &[&columns]),
            Self::NoColumn(number) => {
                fill(PaletteSumWord::NoColumn, &[&number.to_string(), &columns])
            }
            Self::Round => fill(PaletteSumWord::Round, &[]),
            Self::Repeated(word) => fill(PaletteSumWord::Repeated, &[word]),
            Self::Rate => fill(PaletteSumWord::Rate, &[]),
            Self::RepeatedUnit => fill(PaletteSumWord::RepeatedUnit, &[]),
            Self::Name => fill(PaletteSumWord::Name, &[]),
            Self::SameSum(number) => fill(PaletteSumWord::SameSum, &[&number.to_string()]),
        }
    }
}
