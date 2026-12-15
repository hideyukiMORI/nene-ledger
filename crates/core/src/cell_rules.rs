//! 型推測や書き換えを伴わない列の検査（FR-027）。

use crate::cell_fault::CellFault;
use crate::character_set::CharacterSet;
use crate::comparison::Comparison;
use core::num::NonZeroUsize;

/// 原文を変えず、指定した列の書式を検査する。
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// 禁止する絵文字の照合式。規則を作るときだけ組み立てる。
    pub forbidden_emoji: Option<alloc::sync::Arc<crate::find_query::FindQuery>>,
    /// 許可する文字の集合。
    pub characters: CharacterSet,
    /// 数値や日付を明示された場合だけ、同じ方法で読めることを確かめる。
    pub reading: Comparison,
    /// 空欄以外で許す値。表記を変えず照合する。
    pub choices: Option<alloc::sync::Arc<alloc::collections::BTreeSet<alloc::string::String>>>,
    /// 空でないセルが満たす検索式。抽出と画面で同じ式を使う。
    pub pattern: Option<alloc::sync::Arc<crate::find_query::FindQuery>>,
    /// 一意性を指定した場合の、表全体で重複した値。
    pub repeated: Option<alloc::sync::Arc<crate::repeated_values::RepeatedValues>>,
}

impl CellRules {
    /// UTS #51。既定で絵文字表示の字（VS15 指定は除外）、VS16、キーキャップ、絵記号の ZWJ 結合。
    #[must_use]
    pub fn emoji_query() -> crate::find_query::FindQuery {
        crate::find_query::FindQuery::new(
            concat!(
                // Unicode 16 の照合器に Emoji 17・18 の既定絵文字表示16字を補う（§419）。
                r"[\p{Emoji_Presentation}\x{1F6D8}-\x{1F6D9}\x{1FA8A}-\x{1FA8E}\x{1FAC8}",
                r"\x{1FACC}\x{1FACD}\x{1FADD}\x{1FAEA}\x{1FAEB}\x{1FAEF}\x{1FAF9}\x{1FAFA}]",
                r"(?:[^\x{FE0E}]|\z)|\p{Emoji}\x{FE0F}|",
                r"[0-9#*]\x{20E3}|\p{Extended_Pictographic}\x{200D}\p{Extended_Pictographic}"
            ),
            crate::find_options::FindOptions::standard()
                .matching_case()
                .toggled_regex(),
        )
    }

    fn reading_fault(&self, text: &str) -> Option<CellFault> {
        let reason = match self.reading {
            Comparison::Number => CellFault::UnreadableNumber,
            Comparison::Date(_) => CellFault::UnreadableDate,
            Comparison::Text | Comparison::Length | Comparison::Natural => return None,
        };
        self.reading
            .key(Some(text))
            .is_unreadable()
            .then_some(reason)
    }

    /// 欠落・空文字、前後空白、半角カナ、絵文字、文字集合、文字数、字幅、見方、選択肢、式、一意性、半角数字と桁数の順で最初の違反を返す。任意の列では空欄を検査しない。
    #[must_use]
    pub fn fault(&self, cell: Option<&str>) -> Option<CellFault> {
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
        if self
            .forbidden_emoji
            .as_ref()
            .is_some_and(|emoji| !text.is_ascii() && emoji.matches(text))
        {
            return Some(CellFault::Emoji);
        }
        if let Some(reason) = self.characters.first_outside(text) {
            return Some(reason);
        }
        if let Some(limit) = self.max_chars
            && text.chars().nth(limit.get()).is_some()
        {
            return Some(CellFault::Characters(limit.get()));
        }
        if let Some(limit) = self.max_width
            && crate::text_encoding::TextEncoding::check_width(text)
                > u64::try_from(limit.get()).unwrap_or(u64::MAX)
        {
            return Some(CellFault::Width(limit.get()));
        }
        if let Some(reason) = self.reading_fault(text) {
            return Some(reason);
        }
        if self
            .choices
            .as_ref()
            .is_some_and(|allowed| !allowed.contains(text))
        {
            return Some(CellFault::NotListed);
        }
        if self
            .pattern
            .as_ref()
            .is_some_and(|pattern| !pattern.matches(text))
        {
            return Some(CellFault::Pattern);
        }
        if self
            .repeated
            .as_ref()
            .is_some_and(|seen| seen.contains(text))
        {
            return Some(CellFault::Duplicate);
        }
        self.digit_fault(text)
    }

    fn digit_fault(&self, text: &str) -> Option<CellFault> {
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
            forbidden_emoji: None,
            characters: CharacterSet::Unrestricted,
            reading: Comparison::Text,
            choices: None,
            pattern: None,
            repeated: None,
        }
    }

    #[test]
    fn cell_rules_unique_preserves_exact_text_and_required() {
        let mut seen = crate::repeated_values::RepeatedValues::empty();
        let mut budget = 4096;
        for value in ["", "", "01", "01", "1", "０１", "A", "a", "A", " "] {
            assert!(seen.observe(Some(value), &mut budget));
        }
        let mut rule = CellRules {
            digits: None,
            no_outer_space: false,
            repeated: Some(alloc::sync::Arc::new(seen)),
            ..rules()
        };
        assert_eq!(rule.fault(None), Some(CellFault::Missing));
        assert_eq!(rule.fault(Some("")), Some(CellFault::Blank));
        rule.required = false;
        for value in ["", "1", "０１", "a", " "] {
            assert_eq!(rule.fault(Some(value)), None);
        }
        for value in ["01", "A"] {
            assert_eq!(rule.fault(Some(value)), Some(CellFault::Duplicate));
        }
    }

    #[test]
    fn cell_rules_jis0201_keeps_roman_kana_and_space_distinct() {
        let rule = CellRules {
            characters: CharacterSet::Jis0201,
            required: false,
            digits: None,
            ..rules()
        };
        for value in ["", "A ¥‾[]}", "｡｢｣､･ｦｰﾊﾟﾞﾟ"] {
            assert_eq!(rule.fault(Some(value)), None);
        }
        for ch in [
            '\\', '~', '\t', '\n', '\u{7f}', '\u{80}', '\u{ff60}', '\u{ffa0}', 'ア', '。', '😀',
        ] {
            assert_eq!(
                rule.fault(Some(&alloc::format!("a{ch}字"))),
                Some(CellFault::OutsideJis0201(ch))
            );
        }
        assert_eq!(
            ('\0'..=char::MAX)
                .filter(|&ch| crate::character_set::jis0201(ch))
                .count(),
            158
        );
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
            forbidden_emoji: None,
            characters: CharacterSet::Unrestricted,
            reading: Comparison::Text,
            choices: None,
            pattern: None,
            repeated: None,
        };
        for text in ["東01", "東京", "ﾊﾟ1", "𠮷a", "e\u{301}", ""] {
            assert_eq!(check.fault(Some(text)), None, "{text}");
        }
        assert_eq!(check.fault(None), None);
        assert_eq!(check.fault(Some("0001")), Some(CellFault::Characters(3)));
        assert_eq!(check.fault(Some("¥‾1")), Some(CellFault::Width(4)));
        assert_eq!(check.fault(Some("東京1")), Some(CellFault::Width(4)));
        assert_eq!(check.fault(Some("ＡＢＣ")), Some(CellFault::Width(4)));
        assert_eq!(
            check.fault(Some("e\u{301}ab")),
            Some(CellFault::Characters(3))
        );
    }

    #[test]
    fn cell_rules_emoji_keep_ordinary_digits_symbols_and_text_variants() {
        let check = CellRules {
            digits: None,
            forbidden_emoji: Some(alloc::sync::Arc::new(CellRules::emoji_query())),
            ..rules()
        };
        for plain in [
            "123#*",
            "©™❤",
            "☕\u{fe0e}",
            "東京𠮷",
            "e\u{301}",
            "A\u{200d}B",
            "A\u{fe0f}",
        ] {
            assert_eq!(check.fault(Some(plain)), None, "{plain}");
        }
        for emoji in [
            "\u{1faea}",
            "\u{1faeb}",
            "👩‍💻",
            "🇯🇵",
            "👍🏽",
            "x😀y",
            "☕",
            "©\u{fe0f}",
            "1\u{20e3}",
            "*\u{fe0f}\u{20e3}",
            "❤\u{200d}🔥",
            "☕\u{fe0e}☕",
        ] {
            assert_eq!(check.fault(Some(emoji)), Some(CellFault::Emoji), "{emoji}");
        }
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
            test: FilterTest::Invalid(check.clone()),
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
            ..optional.clone()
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
