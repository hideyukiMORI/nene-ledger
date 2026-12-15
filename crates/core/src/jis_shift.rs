//! 明示指定用の JIS X 0201 / 0208 と CP932 の差（JP-01、ADR 0015・#1340）。
//! 拡張の除外はバイトで行う。ここでは対応が入れ替わる9点を双方向で共有する。

/// (CP932 で復号した字, 旧対応表での字)。逆引きも必ず同じ表から行う。
const SYMBOLS: [(char, char); 3] = [('\\', '\u{00a5}'), ('~', '\u{203e}'), ('\u{ff3c}', '\\')];

/// CP932 の保存前にも知らせる6組。
pub(crate) const MAPPING_PAIRS: [(char, char); 6] = [
    ('\u{ff5e}', '\u{301c}'),
    ('\u{2225}', '\u{2016}'),
    ('\u{ff0d}', '\u{2212}'),
    ('\u{ffe0}', '\u{00a2}'),
    ('\u{ffe1}', '\u{00a3}'),
    ('\u{ffe2}', '\u{00ac}'),
];

fn differences() -> impl Iterator<Item = (char, char)> {
    SYMBOLS.into_iter().chain(MAPPING_PAIRS)
}

/// 拡張を除いた後、CP932 で復号した1字を旧対応表の文字に直す。
#[must_use]
pub fn from_cp932(decoded: char) -> char {
    differences()
        .find_map(|(cp, jis)| (cp == decoded).then_some(jis))
        .unwrap_or(decoded)
}

/// CP932 の符号化器へ渡す字。置き換わった字のうち別の位置にもないものを拒否する。
/// 表の対象外の入力、CP932 の拡張・別名は呼び出し側で符号化時に検査する。
#[must_use]
pub fn to_cp932(text: char) -> Option<char> {
    if let Some((cp, _)) = differences().find(|(_, jis)| *jis == text) {
        return Some(cp);
    }
    (from_cp932(text) == text).then_some(text)
}

/// 旧対応表で表せる文字のバイト数。制御文字も1バイトとする。
#[must_use]
pub fn width(text: char) -> u64 {
    let cp = to_cp932(text).unwrap_or(text);
    if cp.is_ascii() || ('\u{ff61}'..='\u{ff9f}').contains(&cp) {
        1
    } else {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jis_shift_maps_both_directions() {
        for (cp, jis) in differences() {
            assert_eq!(from_cp932(cp), jis);
            assert_eq!(to_cp932(jis), Some(cp));
            if cp != '\\' {
                assert_eq!(to_cp932(cp), None);
            }
        }
    }

    #[test]
    fn jis_shift_uses_the_other_reverse_solidus_position() {
        assert_eq!(width('\\'), 2);
        assert_eq!(width('¥'), 1);
        assert_eq!(width('‾'), 1);
        assert_eq!(width('ｿ'), 1);
        assert_eq!(width('表'), 2);
    }
}
