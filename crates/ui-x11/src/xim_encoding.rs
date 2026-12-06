//! XIM サーバと交渉した文字列の符号化（ADR 0026・GitHub Issue #749）。

use crate::compound_text;

/// 確定した文字列と確定前の文字列の符号化。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum XimEncoding {
    /// UTF-8（`UTF8_STRING`）。
    Utf8,
    /// `COMPOUND_TEXT`（交渉しなかったときの既定）。
    CompoundText,
}

impl XimEncoding {
    /// 交渉で望む順の名前。UTF-8 を先に望み、だめなら `COMPOUND_TEXT`。
    pub(crate) const NAMES: [&'static [u8]; 2] = [b"UTF8_STRING", b"COMPOUND_TEXT"];

    /// 交渉の答え（`NAMES` の何番目か）から。0 番目（UTF-8）のほかは、決まらなかったときも `COMPOUND_TEXT`。
    pub(crate) const fn chosen(index: i16) -> Self {
        if index == 0 {
            Self::Utf8
        } else {
            Self::CompoundText
        }
    }

    /// サーバの文字列を読む。読めない並び（壊れた UTF-8・表の無い文字集合）は `None`（欄に入れない）。
    pub(crate) fn decode(self, bytes: &[u8]) -> Option<String> {
        match self {
            Self::Utf8 => String::from_utf8(bytes.to_vec()).ok(),
            Self::CompoundText => compound_text::decode(bytes),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_is_chosen_only_by_index_zero() {
        assert_eq!(XimEncoding::chosen(0), XimEncoding::Utf8);
        assert_eq!(XimEncoding::chosen(1), XimEncoding::CompoundText);
        assert_eq!(XimEncoding::chosen(-1), XimEncoding::CompoundText);
        assert_eq!(
            XimEncoding::Utf8.decode("日本".as_bytes()).as_deref(),
            Some("日本")
        );
        assert_eq!(XimEncoding::Utf8.decode(&[0xff]), None);
        assert_eq!(
            XimEncoding::CompoundText.decode(b"abc").as_deref(),
            Some("abc")
        );
    }
}
