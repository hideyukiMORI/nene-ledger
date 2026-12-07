//! 自然順の比べ方（正本・ADR 0040 の決定 3）。
//!
//! 数字の続き（半角・全角）は数として、それ以外は符号位置の順で、左から比べる（`a2` < `a10`・`第2章` < `第10章`）。

use core::cmp::Ordering;

/// 数字の続きを、ほかの字と比べるときの符号位置（半角の `0`）。半角だけの文字列では、数字の続きが始まる所までは
/// 符号位置の順と同じ結果になる。
const DIGIT_RANK: u32 = 0x30;

/// 全角の `０` の符号位置。
const FULL_WIDTH_ZERO: u32 = 0xFF10;

/// 字 `character` が数字（半角か全角）なら、その数。
fn digit_value(character: char) -> Option<u32> {
    character
        .to_digit(10_u32)
        .filter(|_| character.is_ascii())
        .or_else(|| {
            u32::from(character)
                .checked_sub(FULL_WIDTH_ZERO)
                .filter(|value| *value < 10_u32)
        })
}

/// 頭の 1 つ（数字の続きか、ほかの 1 字）と残り。空なら `None`。1 つは `(比べる符号位置, 数字の続き)` で、
/// ほかの字のときの数字の続きは空。
pub(crate) fn split_first(text: &str) -> Option<((u32, &str), &str)> {
    let first = text.chars().next()?;
    if digit_value(first).is_none() {
        let rest = text.get(first.len_utf8()..)?;
        return Some(((u32::from(first), ""), rest));
    }
    let end = text
        .char_indices()
        .find(|(_, character)| digit_value(*character).is_none())
        .map_or(text.len(), |(index, _)| index);
    let (run, rest) = text.split_at_checked(end)?;
    Some(((DIGIT_RANK, run), rest))
}

/// 数字の続き `run` の、頭の 0 を除いた数字の並び（`007` は `[7]`・`000` は空）。
pub(crate) fn significant_digits(run: &str) -> alloc::vec::Vec<u32> {
    run.chars()
        .filter_map(digit_value)
        .skip_while(|value| *value == 0_u32)
        .collect()
}

/// 数字の続き 2 つを数として比べる（桁数に上限は無い）。頭の 0 は数えない（`007` と `7` は等しい）。
fn run_cmp(left: &str, right: &str) -> Ordering {
    let (one, other) = (significant_digits(left), significant_digits(right));
    one.len().cmp(&other.len()).then_with(|| one.cmp(&other))
}

/// `left` と `right` を自然順で比べる。
///
/// 等しいと出るのは、同じ文字列のほか、数字の続きの書き方だけが違う組（`a01` と `a1`・`１０` と `10`）。
/// 反射・推移を満たし、どの 2 つも比べられる（並べ替えの比較に使える）。
#[must_use]
pub fn natural_cmp(left: &str, right: &str) -> Ordering {
    let (mut one, mut other) = (left, right);
    loop {
        match (split_first(one), split_first(other)) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some((head, rest)), Some((other_head, other_rest))) => {
                let step = head
                    .0
                    .cmp(&other_head.0)
                    .then_with(|| run_cmp(head.1, other_head.1));
                if step != Ordering::Equal {
                    return step;
                }
                one = rest;
                other = other_rest;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;

    #[test]
    fn digit_runs_are_compared_as_numbers() {
        let sorted = |values: &[&'static str]| {
            let mut list: Vec<&str> = values.to_vec();
            list.sort_by(|one, other| natural_cmp(one, other));
            list
        };
        assert_eq!(sorted(&["a10", "a2", "a1"]), ["a1", "a2", "a10"]);
        assert_eq!(
            sorted(&["第10章", "第2章", "第1章"]),
            ["第1章", "第2章", "第10章"]
        );
        assert_eq!(
            sorted(&["file10.txt", "file9.txt", "file９９.txt", "file100.txt"]),
            ["file9.txt", "file10.txt", "file９９.txt", "file100.txt"]
        );
        assert_eq!(sorted(&["1.10", "1.9", "1.2"]), ["1.2", "1.9", "1.10"]);
        // 38 桁を超える数字の続きも比べられる。
        let (long, longer) = ("9".repeat(60), "1".repeat(61));
        assert_eq!(natural_cmp(&long, &longer), Ordering::Less);
        assert_eq!(natural_cmp(&longer, &long), Ordering::Greater);
    }

    #[test]
    fn ties_prefixes_and_other_characters() {
        let cases = [
            ("", "", Ordering::Equal),
            ("", "a", Ordering::Less),
            ("a", "a1", Ordering::Less),
            ("a1", "a1b", Ordering::Less),
            // 数字の続きの書き方だけが違う組は等しい。
            ("a01", "a1", Ordering::Equal),
            ("１０", "10", Ordering::Equal),
            ("000", "0", Ordering::Equal),
            // 数字でない字は符号位置の順（大文字が小文字より先・かなは英字より後）。
            ("B", "a", Ordering::Less),
            ("z", "あ", Ordering::Less),
            // 数字の続きは、半角の `0` の位置でほかの字と比べる（空白や記号より後・英字より前）。
            ("a 1", "a1", Ordering::Less),
            ("a-1", "a1", Ordering::Less),
            ("a1", "ab", Ordering::Less),
            ("a１", "ab", Ordering::Less),
            // 数字に見えるが数字でない字（漢数字）は、ほかの字として比べる。
            ("第二章", "第十章", "第二章".cmp("第十章")),
        ];
        for (left, right, expected) in cases {
            assert_eq!(natural_cmp(left, right), expected, "{left} {right}");
            assert_eq!(
                natural_cmp(right, left),
                expected.reverse(),
                "{right} {left}"
            );
        }
    }
}
