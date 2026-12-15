//! 検索の照合と列変換で共有する英数記号・空白・カタカナの幅対応。

use alloc::string::String;

/// 半角カタカナ（U+FF61〜U+FF9F）に当たる全角の字。並びは符号の順。
const HALF_WIDTH_KANA: [char; 63] = [
    '。', '「', '」', '、', '・', 'ヲ', 'ァ', 'ィ', 'ゥ', 'ェ', 'ォ', 'ャ', 'ュ', 'ョ', 'ッ', 'ー',
    'ア', 'イ', 'ウ', 'エ', 'オ', 'カ', 'キ', 'ク', 'ケ', 'コ', 'サ', 'シ', 'ス', 'セ', 'ソ', 'タ',
    'チ', 'ツ', 'テ', 'ト', 'ナ', 'ニ', 'ヌ', 'ネ', 'ノ', 'ハ', 'ヒ', 'フ', 'ヘ', 'ホ', 'マ', 'ミ',
    'ム', 'メ', 'モ', 'ヤ', 'ユ', 'ヨ', 'ラ', 'リ', 'ル', 'レ', 'ロ', 'ワ', 'ン', '゛', '゜',
];

/// 半角の濁点（ﾞ）。
const HALF_VOICED: char = '\u{FF9E}';
/// 半角の半濁点（ﾟ）。
const HALF_SEMI_VOICED: char = '\u{FF9F}';

/// 半角カタカナを全角にした `full`（元の範囲の終わり `end`）に、続く半角の濁点・半濁点 `rest` の頭を合わせた字と、
/// 合わせた後の終わり（合わせたら印を読み進める）。
pub(crate) fn joined_with_mark<I: Iterator<Item = (usize, char)>>(
    full: char,
    end: usize,
    rest: &mut core::iter::Peekable<I>,
) -> (char, usize) {
    let Some(&(at, mark @ (HALF_VOICED | HALF_SEMI_VOICED))) = rest.peek() else {
        return (full, end);
    };
    let Some(joined) = voiced(full, mark == HALF_SEMI_VOICED) else {
        return (full, end);
    };
    let _mark = rest.next();
    (joined, at.saturating_add(mark.len_utf8()))
}

/// 全角の英数字・記号（U+FF01〜U+FF5E）と全角の空白を半角に。ほかはそのまま。
pub(crate) fn narrowed(character: char) -> char {
    match character {
        '\u{3000}' => ' ',
        '\u{FF01}'..='\u{FF5E}' => {
            char::from_u32(u32::from(character).saturating_sub(0xFEE0)).unwrap_or(character)
        }
        _ => character,
    }
}

/// 半角カタカナなら全角の字。
pub(crate) fn widened_kana(character: char) -> Option<char> {
    let offset = u32::from(character).checked_sub(0xFF61)?;
    HALF_WIDTH_KANA.get(usize::try_from(offset).ok()?).copied()
}

/// 濁点を合わせると次の符号の字になる全角カタカナ。
const VOICEABLE: &str = "カキクケコサシスセソタチツテトハヒフヘホ";
/// 半濁点を合わせると 2 つ先の符号の字になる全角カタカナ。
const SEMI_VOICEABLE: &str = "ハヒフヘホ";

/// 全角カタカナ `base` に濁点（`semi` なら半濁点）を合わせた字。合わせられなければ `None`。
fn voiced(base: char, semi: bool) -> Option<char> {
    let step = match (semi, base) {
        (false, 'ウ') => return Some('ヴ'),
        (false, _) if VOICEABLE.contains(base) => 1_u32,
        (true, _) if SEMI_VOICEABLE.contains(base) => 2_u32,
        (false | true, _) => return None,
    };
    char::from_u32(u32::from(base).checked_add(step)?)
}

pub(crate) fn wide(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let full = match c {
            ' ' => '\u{3000}',
            '!'..='~' => char::from_u32(u32::from(c).saturating_add(0xFEE0)).unwrap_or(c),
            _ => widened_kana(c).map_or(c, |kana| {
                joined_with_mark(kana, at.saturating_add(c.len_utf8()), &mut chars).0
            }),
        };
        result.push(full);
    }
    result
}

fn half_kana(c: char) -> Option<char> {
    let index = HALF_WIDTH_KANA.iter().position(|&kana| kana == c)?;
    char::from_u32(0xFF61_u32.checked_add(u32::try_from(index).ok()?)?)
}

/// 逆引きも検索が使う合成可能な文字に限る。
fn split_kana(c: char) -> Option<(char, char)> {
    if c == 'ヴ' {
        return Some((half_kana('ウ')?, HALF_VOICED));
    }
    for (step, mark) in [(1_u32, HALF_VOICED), (2, HALF_SEMI_VOICED)] {
        let base = char::from_u32(u32::from(c).checked_sub(step)?)?;
        if voiced(base, mark == HALF_SEMI_VOICED) == Some(c) {
            return Some((half_kana(base)?, mark));
        }
    }
    None
}

pub(crate) fn narrow(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for c in text.chars() {
        if !matches!(c, '\u{3000}'..='\u{30FF}') {
            result.push(narrowed(c));
        } else if let Some(kana) = half_kana(c) {
            result.push(kana);
        } else if let Some((base, mark)) = split_kana(c) {
            result.push(base);
            result.push(mark);
        } else {
            result.push(narrowed(c));
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{narrow, wide};
    use crate::transform::Transform;

    #[test]
    fn width_ascii_kana_and_voicing_round_trip() {
        let original = " 09Az,~｢ｱｲｳ｣ｳﾞｶﾞｼﾞﾂﾞﾎﾟﾞﾟ｡①㍿あ漢😀\t";
        let expected = "　０９Ａｚ，～「アイウ」ヴガジヅポ゛゜。①㍿あ漢😀\t";
        assert_eq!(wide(original), expected);
        assert_eq!(narrow(expected), original);
        assert_eq!(Transform::Wide.change(expected), None);
        assert_eq!(Transform::Narrow.change(original), None);
    }

    #[test]
    fn width_each_ascii_and_each_half_kana_pair_round_trips() {
        for c in (' '..='~').chain('\u{FF61}'..='\u{FF9F}') {
            for mark in ["", "ﾞ", "ﾟ"] {
                let value = alloc::format!("{c}{mark}");
                let converted = wide(&value);
                assert_eq!(narrow(&converted), value);
                assert_eq!(wide(&converted), converted);
            }
        }
    }
}
