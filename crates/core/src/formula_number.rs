//! 式の中で、文字列を数として読む規則（ADR 0046 の決定 3）。
//!
//! 正本の [`read_number`] に、式の中でだけ「終わりの `%` は 100 で割る」を足す（選んだ範囲の集計は `%` を読まない
//! まま）。空のセルと空白だけのセルは 0 にせず、「空」として分けて知らせる。

use crate::formula_blank::FormulaBlank;
use crate::number_reading::read_number;
use crate::ratio::Ratio;

/// 全角の空白。
const IDEOGRAPHIC_SPACE: char = '\u{3000}';

/// 前後の空白（半角と全角）を落とした値。
fn trimmed(text: &str) -> &str {
    text.trim_matches(|character: char| {
        character.is_ascii_whitespace() || character == IDEOGRAPHIC_SPACE
    })
}

/// 値 `text` は、空か空白（半角と全角）だけか。`NZ` が置き換える値で、数として読めない「空」。
#[must_use]
pub fn is_blank(text: &str) -> bool {
    trimmed(text).is_empty()
}

/// 値 `text` を数として読む。読めた数と、`%` を読み替えたか。
///
/// # Errors
///
/// 空（空白だけを含む）なら [`FormulaBlank::Empty`]、空でないが読めなければ [`FormulaBlank::Unreadable`]、
/// 桁が収まらなければ [`FormulaBlank::Overflow`]。
pub fn read(text: &str) -> Result<(Ratio, bool), FormulaBlank> {
    let value = trimmed(text);
    if value.is_empty() {
        return Err(FormulaBlank::Empty);
    }
    if let Some(number) = read_number(value) {
        let ratio = Ratio::from_decimal(number).ok_or(FormulaBlank::Overflow)?;
        return Ok((ratio, false));
    }
    let rate = value
        .strip_suffix('%')
        .or_else(|| value.strip_suffix('％'))
        .and_then(read_number)
        .ok_or(FormulaBlank::Unreadable)?;
    let hundred = Ratio::new(100, 1).ok_or(FormulaBlank::Overflow)?;
    Ratio::from_decimal(rate)
        .and_then(|ratio| ratio.checked_div(hundred))
        .map(|ratio| (ratio, true))
        .ok_or(FormulaBlank::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(text: &str) -> (alloc::string::String, bool) {
        let (ratio, percent) = read(text).unwrap();
        (ratio.to_plain().unwrap(), percent)
    }

    #[test]
    fn numbers_are_read_by_the_canonical_rule_plus_a_trailing_percent() {
        assert_eq!(plain("1200"), ("1200".into(), false));
        assert_eq!(plain(" ¥1,200 "), ("1200".into(), false));
        assert_eq!(plain("▲100"), ("-100".into(), false));
        assert_eq!(plain("００１２"), ("12".into(), false));
        assert_eq!(plain("10%"), ("0.1".into(), true));
        assert_eq!(plain("8％"), ("0.08".into(), true));
        assert_eq!(plain("-2.5%"), ("-0.025".into(), true));
    }

    #[test]
    fn blank_and_unreadable_values_are_told_apart() {
        for blank in ["", " ", "\u{3000}", " \t\u{3000} "] {
            assert!(is_blank(blank));
            assert_eq!(read(blank), Err(FormulaBlank::Empty));
        }
        for unreadable in ["-", "―", "abc", "8%※", "軽減8%", "%", "1.2.3"] {
            assert!(!is_blank(unreadable));
            assert_eq!(
                read(unreadable),
                Err(FormulaBlank::Unreadable),
                "{unreadable}"
            );
        }
    }
}
