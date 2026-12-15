//! 型推測や書き換えを伴わない列の検査（FR-027）。

use crate::cell_fault::CellFault;
use core::num::NonZeroUsize;

/// 原文を変えず、指定した列の書式を検査する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRules {
    /// 欠落と空文字を許さない。
    pub required: bool,
    /// 指定された場合、空でない値はちょうどこの桁数の半角数字に限る。
    pub digits: Option<NonZeroUsize>,
    /// 先頭と末尾に Unicode の空白を許さない。
    pub no_outer_space: bool,
    /// Unicode スカラー値の個数の上限。
    pub max_chars: Option<NonZeroUsize>,
    /// Shift JIS の字幅での上限。符号化の可否は別の検査。
    pub max_width: Option<NonZeroUsize>,
    /// 半角のカタカナと濁点・半濁点を許さない。
    pub no_half_kana: bool,
}

impl CellRules {
    /// 欠落・空文字、前後空白、半角カナ、文字数、字幅、半角数字と桁数の順で最初の違反を返す。任意の列では空欄を検査しない。
    #[must_use]
    pub fn fault(self, cell: Option<&str>) -> Option<CellFault> {
        let Some(text) = cell else {
            return self.required.then_some(CellFault::Missing);
        };
        if text.is_empty() {
            return self.required.then_some(CellFault::Blank);
        }
        if self.no_outer_space && text.trim() != text {
            return Some(CellFault::OuterSpace);
        }
        if self.no_half_kana && text.chars().any(crate::word_class::half_kana) {
            return Some(CellFault::HalfKana);
        }
        if let Some(limit) = self.max_chars
            && text.chars().nth(limit.get()).is_some()
        {
            return Some(CellFault::Characters(limit.get()));
        }
        if let Some(limit) = self.max_width
            && crate::text_encoding::TextEncoding::ShiftJis.encoded_length(text)
                > u64::try_from(limit.get()).unwrap_or(u64::MAX)
        {
            return Some(CellFault::Width(limit.get()));
        }
        let digits = self.digits?;
        if !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Some(CellFault::NotDigits);
        }
        // ここに届く文字は ASCII 数字だけなので、バイト数と文字数は等しい。
        (text.len() != digits.get()).then_some(CellFault::Digits(digits.get()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        column_id::ColumnId, comparison::Comparison, filter_condition::FilterCondition,
        filter_test::FilterTest,
    };

    fn rules() -> CellRules {
        CellRules {
            required: true,
            digits: NonZeroUsize::new(3),
            no_outer_space: true,
            max_chars: None,
            max_width: None,
            no_half_kana: false,
        }
    }

    #[test]
    fn cell_rules_check_unicode_scalars_and_japanese_width_separately() {
        let check = CellRules {
            required: false,
            digits: None,
            no_outer_space: false,
            max_chars: NonZeroUsize::new(3),
            max_width: NonZeroUsize::new(4),
            no_half_kana: false,
        };
        for text in ["東01", "東京", "ﾊﾟ1", "𠮷a", "e\u{301}", ""] {
            assert_eq!(check.fault(Some(text)), None, "{text}");
        }
        assert_eq!(check.fault(None), None);
        assert_eq!(check.fault(Some("0001")), Some(CellFault::Characters(3)));
        assert_eq!(check.fault(Some("東京1")), Some(CellFault::Width(4)));
        assert_eq!(check.fault(Some("ＡＢＣ")), Some(CellFault::Width(4)));
        assert_eq!(
            check.fault(Some("e\u{301}ab")),
            Some(CellFault::Characters(3))
        );
    }

    #[test]
    fn cell_rules_half_kana_include_marks_but_keep_punctuation() {
        let check = CellRules {
            digits: None,
            no_half_kana: true,
            ..rules()
        };
        for text in ["ｦ", "AｶﾞB", "ｰ", "ﾞ", "ﾟ"] {
            assert_eq!(check.fault(Some(text)), Some(CellFault::HalfKana));
        }
        for text in ["｡｢｣､･", "アイウ", "は\u{309a}", "ＡＢＣ"] {
            assert_eq!(check.fault(Some(text)), None);
        }
        assert_eq!(check.fault(Some(" ｱ")), Some(CellFault::OuterSpace));
    }

    #[test]
    fn cell_rules_preserve_zeroes_and_distinguish_character_kinds() {
        let check = rules();
        let condition = FilterCondition {
            column: ColumnId::Source(0),
            comparison: Comparison::Text,
            test: FilterTest::Invalid(check),
        };
        assert!(!condition.is_broken());
        for (text, reason) in [
            (None, Some(CellFault::Missing)),
            (Some(""), Some(CellFault::Blank)),
            (Some("001"), None),
            (Some("1"), Some(CellFault::Digits(3))),
            (Some("0001"), Some(CellFault::Digits(3))),
            (Some("１２３"), Some(CellFault::NotDigits)),
            (Some("１"), Some(CellFault::NotDigits)),
            (Some("+12"), Some(CellFault::NotDigits)),
            (Some("0 1"), Some(CellFault::NotDigits)),
            (Some(" 001"), Some(CellFault::OuterSpace)),
            (Some("001　"), Some(CellFault::OuterSpace)),
            (Some("001\n"), Some(CellFault::OuterSpace)),
        ] {
            assert_eq!(check.fault(text), reason, "{text:?}");
            assert_eq!(condition.holds(text), reason.is_some());
        }
    }

    #[test]
    fn cell_rules_optional_and_space_checks_do_not_infer_a_type() {
        let optional = CellRules {
            required: false,
            ..rules()
        };
        assert_eq!(optional.fault(None), None);
        assert_eq!(optional.fault(Some("")), None);
        let space = CellRules {
            digits: None,
            ..optional
        };
        assert_eq!(space.fault(Some("名 前")), None);
        assert_eq!(space.fault(Some("\t")), Some(CellFault::OuterSpace));
        let digits = CellRules {
            no_outer_space: false,
            ..optional
        };
        assert_eq!(digits.fault(Some(" 12")), Some(CellFault::NotDigits));
    }
}
