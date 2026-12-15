//! 書き出しの形式のうち、選ぶ面（ADR 0036 の決定 1）。

use nene_ledger_core::language::Language;
use nene_ledger_core::palette_export_word::PaletteExportWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 書き出しの形式のうち、選ぶ面。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExportAspect {
    /// 文字コード（と BOM）。
    Encoding,
    /// 区切り。
    Delimiter,
    /// 行の終わり方。
    LineBreak,
    /// 引用符の付け方。
    Quotes,
    /// 対象と順序（行の表示条件があるとき）。
    Rows,
}

impl ExportAspect {
    /// 全部の面（段に並べる順）。
    pub const ALL: [Self; 5] = [
        Self::Encoding,
        Self::Delimiter,
        Self::LineBreak,
        Self::Quotes,
        Self::Rows,
    ];

    /// 言語 `language` での面の名前。
    #[must_use]
    pub const fn name(self, language: Language) -> &'static str {
        let word = match self {
            Self::Encoding => PaletteExportWord::Encoding,
            Self::Delimiter => PaletteExportWord::Delimiter,
            Self::LineBreak => PaletteExportWord::LineBreak,
            Self::Quotes => PaletteExportWord::Quotes,
            Self::Rows => PaletteExportWord::Rows,
        };
        wording::text(language, Word::Palette(PaletteWord::Export(word)))
    }
}
