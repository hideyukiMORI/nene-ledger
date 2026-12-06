//! `COMPOUND_TEXT` の中で呼び出されている文字集合（ADR 0026・GitHub Issue #749）。

/// `COMPOUND_TEXT` の片側（GL か GR）に呼び出されている文字集合。閉じた集合。表を持たない集合は `Unsupported`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CtCharset {
    /// ASCII（JIS X 0201 のローマ字も同じに読む）。
    Ascii,
    /// ISO 8859-1 の右半分。
    Latin1,
    /// JIS X 0201 の片仮名（半角カタカナ）。
    Kana,
    /// 表を持たない集合（JIS X 0208 など）。字が来たら読めない。
    Unsupported,
}

impl CtCharset {
    /// 終わりのバイト `last` が指す 94 字の集合。
    pub(crate) const fn of_94(last: u8) -> Self {
        match last {
            b'B' | b'J' => Self::Ascii,
            b'I' => Self::Kana,
            _ => Self::Unsupported,
        }
    }

    /// 終わりのバイト `last` が指す 96 字の集合。
    pub(crate) const fn of_96(last: u8) -> Self {
        match last {
            b'A' => Self::Latin1,
            _ => Self::Unsupported,
        }
    }

    /// 7 ビットに落とした `low`（0x20〜0x7F）と、右半分か（`right`）から字を引く。
    pub(crate) fn character(self, low: u8, right: bool) -> Option<char> {
        match self {
            Self::Ascii => (!right).then(|| char::from(low)),
            Self::Latin1 => right.then(|| char::from(low | 0x80)),
            Self::Kana => (0x21..=0x5f)
                .contains(&low)
                .then(|| char::from_u32(0xff61_u32.checked_add(u32::from(low - 0x21))?))
                .flatten(),
            Self::Unsupported => None,
        }
    }
}
