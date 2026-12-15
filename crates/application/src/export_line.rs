//! 書き出しの段の 1 行（ADR 0036 の決定 1）。

use nene_ledger_core::language::Language;
use nene_ledger_core::palette_export_word::PaletteExportWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::export_aspect::ExportAspect;

/// 書き出しの段の 1 行。形式の面（Enter か左右で値を替える）か、書き出す行（Enter で書き出す先を選ぶ）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExportLine {
    /// 形式の面。
    Aspect(ExportAspect),
    /// この形式で書き出す。
    Write,
}

impl ExportLine {
    /// 通常の行（表示条件があれば対象を先頭に追加する）。
    pub const ALL: [Self; 5] = [
        Self::Aspect(ExportAspect::Encoding),
        Self::Aspect(ExportAspect::Delimiter),
        Self::Aspect(ExportAspect::LineBreak),
        Self::Aspect(ExportAspect::Quotes),
        Self::Write,
    ];

    pub(crate) fn items(offer: bool) -> alloc::vec::Vec<crate::palette_item::PaletteItem> {
        offer
            .then_some(Self::Aspect(ExportAspect::Rows))
            .into_iter()
            .chain(Self::ALL)
            .map(crate::palette_item::PaletteItem::Export)
            .collect()
    }

    /// 言語 `language` での行の名前。
    #[must_use]
    pub const fn name(self, language: Language) -> &'static str {
        match self {
            Self::Aspect(aspect) => aspect.name(language),
            Self::Write => wording::text(
                language,
                Word::Palette(PaletteWord::Export(PaletteExportWord::Write)),
            ),
        }
    }
}
