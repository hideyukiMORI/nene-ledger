//! 明示的に選んだ列変換の、セル 1 個への作用（ADR 0005）。

use alloc::borrow::Cow;
use alloc::string::String;

/// 引用を外した値にだけ適用する。欠けたセルは作らない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transform {
    /// 英数記号・空白・カナを全角へ。
    Wide,
    /// 英数記号・空白・カナを半角へ。
    Narrow,
    /// 検索条件と置換式を履歴・保存・表示で共有する。
    Replace(alloc::sync::Arc<(crate::find_query::FindQuery, String)>),
    /// Unicode の大文字。
    Upper,
    /// Unicode の小文字。
    Lower,
    /// 先頭の 1 文字だけ大文字にし、続きはそのまま。
    UpperFirst,
    /// 検査規則の前後空白と同じ範囲を除く。
    Trim,
    /// 連続した半角スペースだけを一つにする。
    CompactSpaces,
    /// 指定した1文字だけをすべて除く。
    Remove(char),
    /// 指定した順で読み取れた日付だけを書き直す。
    Date(crate::date_order::DateOrder, crate::date_style::DateStyle),
}

impl Transform {
    /// 変化がなければ None。影響件数にも保存時の原文保持にも同じ判定を使う。
    #[must_use]
    pub fn change<'a>(&self, value: &'a str) -> Option<Cow<'a, str>> {
        self.evaluate(value).0
    }

    /// 変更と、空でないのに解釈不能または置換上限を超えたかを返す。
    #[must_use]
    pub fn evaluate<'a>(&self, value: &'a str) -> (Option<Cow<'a, str>>, bool) {
        if value.is_empty() {
            return (None, false);
        }
        let result: Cow<'_, str> = match self {
            Self::Replace(pair) => {
                use core::ops::ControlFlow;
                match pair
                    .0
                    .replaced_with_limit((value, &pair.1), 1024 * 1024, &mut || false)
                {
                    ControlFlow::Break(()) => return (None, true),
                    ControlFlow::Continue(None) => return (None, false),
                    ControlFlow::Continue(Some(text)) => text.into(),
                }
            }
            Self::Wide => crate::character_width::wide(value).into(),
            Self::Narrow => crate::character_width::narrow(value).into(),
            Self::Upper => value.to_uppercase().into(),
            Self::Lower => value.to_lowercase().into(),
            Self::UpperFirst => {
                let mut chars = value.chars();
                let Some(first) = chars.next() else {
                    return (None, false);
                };
                let mut text: String = first.to_uppercase().collect();
                text.push_str(chars.as_str());
                text.into()
            }
            Self::Date(order, style) => match style.render(value, *order) {
                Some(text) => text.into(),
                None => return (None, true),
            },
            Self::Trim => value.trim().into(),
            Self::Remove(target) => {
                if !value.contains(*target) {
                    return (None, false);
                }
                value.replace(*target, "").into()
            }
            Self::CompactSpaces => {
                if !value.contains("  ") {
                    return (None, false);
                }
                let mut text = String::from(value);
                let mut space = false;
                text.retain(|ch| {
                    let previous = space;
                    space = ch == ' ';
                    !space || !previous
                });
                text.into()
            }
        };
        ((result != value).then_some(result), false)
    }
}

#[cfg(test)]
mod tests {
    use super::Transform::{CompactSpaces, Lower, Trim, Upper, UpperFirst};

    #[test]
    fn replacement_transform_checks_captured_output_size() {
        use crate::{find_options::FindOptions, find_query::FindQuery};
        use alloc::string::String;
        let query = FindQuery::new("(x+)", FindOptions::standard().toggled_regex());
        let rule = super::Transform::Replace((query, String::from("$1$1")).into());
        let mut input = "x".repeat(512 * 1024);
        assert_eq!(rule.change(&input).map(|v| v.len()), Some(1024 * 1024));
        input.push('!');
        assert_eq!(rule.evaluate(&input), (None, true));
    }

    #[test]
    fn unchanged_values_keep_original_bytes() {
        for rule in [Upper, Lower, UpperFirst, Trim, CompactSpaces] {
            for text in ["", "0001", "東京", "1 2"] {
                assert_eq!(rule.change(text), None);
            }
        }
    }

    #[test]
    fn case_can_expand_and_depends_on_context() {
        assert_eq!(Upper.change("Straße").as_deref(), Some("STRASSE"));
        assert_eq!(Lower.change("İΟΣ").as_deref(), Some("i\u{307}ος"));
        assert_eq!(UpperFirst.change("ßaB").as_deref(), Some("SSaB"));
        assert_eq!(UpperFirst.change(" aB"), None);
    }

    #[test]
    fn spacing_rules_are_independent() {
        let text = "\t　 001   2\r\n  \u{a0}";
        assert_eq!(Trim.change(text).as_deref(), Some("001   2"));
        assert_eq!(Trim.change("　 ").as_deref(), Some(""));
        assert_eq!(
            CompactSpaces.change(text).as_deref(),
            Some("\t　 001 2\r\n \u{a0}")
        );
    }
}
