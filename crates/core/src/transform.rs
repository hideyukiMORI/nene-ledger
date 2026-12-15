//! 明示的に選んだ列変換の、セル 1 個への作用（ADR 0005）。

use alloc::borrow::Cow;
use alloc::string::String;

/// 引用を外した値にだけ適用する。欠けたセルは作らない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transform {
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
}

impl Transform {
    /// 変化がなければ None。影響件数にも保存時の原文保持にも同じ判定を使う。
    #[must_use]
    pub fn change(self, value: &str) -> Option<Cow<'_, str>> {
        let result: Cow<'_, str> = match self {
            Self::Upper => value.to_uppercase().into(),
            Self::Lower => value.to_lowercase().into(),
            Self::UpperFirst => {
                let mut chars = value.chars();
                let first = chars.next()?;
                let mut text: String = first.to_uppercase().collect();
                text.push_str(chars.as_str());
                text.into()
            }
            Self::Trim => value.trim().into(),
            Self::Remove(target) => {
                if !value.contains(target) {
                    return None;
                }
                value.replace(target, "").into()
            }
            Self::CompactSpaces => {
                if !value.contains("  ") {
                    return None;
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
        (result != value).then_some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::Transform::{CompactSpaces, Lower, Trim, Upper, UpperFirst};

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
