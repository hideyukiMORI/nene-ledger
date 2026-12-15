//! 開き直すときに選ぶ、読み方の 1 つの面。

use alloc::vec::Vec;

use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_aspect_word::PaletteAspectWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::quoting::Quoting;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::unclosed_quote::UnclosedQuote;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::reading_choice::ReadingChoice;

/// 区切りの候補（カンマ・タブ・セミコロン・縦棒・空白・キャレット・コロン）。
const DELIMITERS: &[u8; 7] = b",\t;| ^:";
/// 見出しの最初の行の候補の数（「見出しなし」の後に 1〜10 行目。それぞれ 1〜3 行・ADR 0034）。
const HEADER_ROWS: u64 = 10;

/// 開き直すときに選ぶ、読み方の 1 つの面（OPEN-01・05・09・11）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadingAspect {
    /// 文字コード。
    Encoding,
    /// 区切り。
    Delimiter,
    /// 引用符の扱い。
    Quoting,
    /// 見出しの行。
    Header,
    /// 閉じていない引用符の読み方（ADR 0018 の決定 3・OPEN-15・GitHub Issue #511）。
    UnclosedQuote,
}

impl ReadingAspect {
    /// 候補の一覧（決まった順）。
    #[must_use]
    pub fn options(self) -> Vec<ReadingChoice> {
        match self {
            Self::Encoding => [
                TextEncoding::Utf8,
                TextEncoding::Utf8WithBom,
                TextEncoding::ShiftJis,
                TextEncoding::JisShift,
                TextEncoding::EucJp,
                TextEncoding::Windows1252,
                TextEncoding::Utf16LeWithBom,
                TextEncoding::Utf16BeWithBom,
                TextEncoding::Utf16Le,
                TextEncoding::Utf16Be,
            ]
            .into_iter()
            .map(ReadingChoice::Encoding)
            .collect(),
            Self::Delimiter => DELIMITERS
                .iter()
                .copied()
                .map(ReadingChoice::Delimiter)
                .collect(),
            Self::Quoting => [
                (Quoting::Doubled, b'"'),
                (Quoting::Doubled, b'\''),
                (Quoting::QuotedBackslash, b'"'),
                (Quoting::Backslash, b'"'),
                (Quoting::Plain, b'"'),
            ]
            .into_iter()
            .map(|(quoting, quote)| ReadingChoice::quoting(quoting, quote))
            .collect(),
            Self::UnclosedQuote => [UnclosedQuote::ToEnd, UnclosedQuote::Literal]
                .into_iter()
                .map(ReadingChoice::UnclosedQuote)
                .collect(),
            Self::Header => core::iter::once(ReadingChoice::Header(None))
                .chain((0..HEADER_ROWS).flat_map(|first| {
                    (1..=HeaderRows::MAX)
                        .map(move |count| ReadingChoice::Header(HeaderRows::new(first, count)))
                }))
                .collect(),
        }
    }

    /// 言語 `language` での段の名前（候補が無いときの知らせ・件数）。
    #[must_use]
    pub const fn noun(self, language: Language) -> &'static str {
        let word = match self {
            Self::Encoding => PaletteAspectWord::Encoding,
            Self::Delimiter => PaletteAspectWord::Delimiter,
            Self::Quoting => PaletteAspectWord::Quoting,
            Self::Header => PaletteAspectWord::HeaderRow,
            Self::UnclosedQuote => PaletteAspectWord::UnclosedQuote,
        };
        wording::text(language, Word::Palette(PaletteWord::Aspect(word)))
    }
}
