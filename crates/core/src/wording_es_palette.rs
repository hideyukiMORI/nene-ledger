//! 文言の表: Españolのパレット（見出し・欄の案内・段の文）（ADR 0011 の決定 2）。

use crate::palette_word::PaletteWord;

/// 語 `word` のEspañolの型紙。
pub(crate) const fn text(word: PaletteWord) -> &'static str {
    match word {
        PaletteWord::Theme => "tema",
    }
}
