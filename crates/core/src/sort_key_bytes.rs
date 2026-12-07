//! 並べ替えの鍵を、バイト列の大小で比べられる形に符号化する（ADR 0040・ADR 0041 の決定 2）。
//!
//! 規則の正本は [`SortKey::compare`]。ここは鍵を持ち運ぶ（記憶に溜める・一時ファイルに書く・順に合わせる）ための形で、
//! **符号化した 2 つのバイト列の辞書順は、元の鍵の `compare` と必ず同じ**（テストで固定する・QLT-008）。
//!
//! 形: 頭に印 1 バイト（読めた値 `0x01`・読めない値 `0xFF`）、続けて中身。中身は、どの 2 つを取っても片方がもう片方の
//! 頭にならない（終わりの印か決まった長さを持つ）ので、降順は中身の全バイトを反転するだけでよく、鍵を続けてつないでも
//! 鍵ごとの順になる。読めない値の印は反転しないので、昇順でも降順でも末尾。

use alloc::string::ToString;
use alloc::vec::Vec;

use crate::date_time::DateTime;
use crate::decimal::Decimal;
use crate::natural_order::{significant_digits, split_first};
use crate::sort_direction::SortDirection;
use crate::sort_key::SortKey;

/// 読めた値の印。
const READABLE: u8 = 0x01;
/// 読めない値の印（どの読めた値よりも後）。
const UNREADABLE: u8 = 0xFF;
/// 文字列の中の 0 のバイトの後ろに置くバイト（終わりの印 `00 00` と区別する）。
const ESCAPED_ZERO: u8 = 0xFF;
/// 数の印: 負・0・正。
const NEGATIVE: u8 = 0x00;
/// 数の印: 0。
const ZERO: u8 = 0x01;
/// 数の印: 正。
const POSITIVE: u8 = 0x02;
/// 自然順の数字の続きの頭（半角の `0`。ほかの字の UTF-8 の頭のバイトと比べる位置）。
const DIGIT_RUN: u8 = 0x30;

/// 鍵 `key` を、向き `direction` で並べるためのバイト列にして `out` の後ろに足す。
///
/// 同じ向きで符号化した 2 つの鍵のバイト列の辞書順は、`key.compare(other, direction)` と同じ。複数の鍵は、
/// 続けて足せば、先の鍵から順に比べた順になる。
///
/// 🔴 成り立つのは、同じ種類の鍵どうし（同じ比較の方法で読んだ鍵と、読めない値）。バイト列は鍵の種類を持たないので、
/// 違う方法で読んだ鍵のバイト列どうしを比べてはいけない（列ごとに方法は 1 つ・[`crate::sort_spec::SortSpec`]）。
pub fn encode_sort_key(key: &SortKey<'_>, direction: SortDirection, out: &mut Vec<u8>) {
    let mut payload = Vec::new();
    match key {
        SortKey::Text(text) => terminated(text.as_bytes(), &mut payload),
        SortKey::Number(number) => number_payload(*number, &mut payload),
        SortKey::Date(date) => date_payload(*date, &mut payload),
        SortKey::Length(length) => {
            payload.extend_from_slice(&u64::try_from(*length).unwrap_or(u64::MAX).to_be_bytes());
        }
        SortKey::Natural(text) => natural_payload(text, &mut payload),
        SortKey::Unreadable => {
            out.push(UNREADABLE);
            return;
        }
    }
    out.push(READABLE);
    match direction {
        SortDirection::Ascending => out.extend_from_slice(&payload),
        SortDirection::Descending => out.extend(payload.iter().map(|byte| !byte)),
    }
}

/// バイト列を、0 のバイトを `00 FF` に替え、終わりに `00 00` を付けて足す（短いほうが先・0 のバイトを含む値も順を保つ）。
fn terminated(bytes: &[u8], out: &mut Vec<u8>) {
    escaped(bytes, out);
    out.extend_from_slice(&[0_u8, 0_u8]);
}

/// 数: 印（負・0・正）と、`0.d1d2… × 10^e`（`d1` は 0 でない・末尾の 0 は落とす）の `e`（偏りを足した 8 バイト）と
/// 数字（1 を足したバイト）と終わりの 0。負の数は、絶対値の中身の全バイトを反転する。
fn number_payload(number: Decimal, out: &mut Vec<u8>) {
    let digits = number.mantissa().unsigned_abs().to_string();
    let significant = digits.trim_end_matches('0');
    if significant.is_empty() {
        out.push(ZERO);
        return;
    }
    let exponent = i128::try_from(digits.len())
        .unwrap_or(i128::MAX)
        .saturating_sub(i128::from(number.scale()));
    let biased = u64::try_from(exponent.saturating_add(i128::from(i64::MAX))).unwrap_or(0_u64);
    let mut magnitude = biased.to_be_bytes().to_vec();
    magnitude.extend(
        significant
            .bytes()
            .map(|digit| digit.saturating_sub(b'0').saturating_add(1_u8)),
    );
    magnitude.push(0_u8);
    if number.mantissa() < 0_i128 {
        out.push(NEGATIVE);
        out.extend(magnitude.iter().map(|byte| !byte));
    } else {
        out.push(POSITIVE);
        out.extend_from_slice(&magnitude);
    }
}

/// 日付: 年（2 バイト）・月・日・時・分・秒。決まった 7 バイト。
fn date_payload(date: DateTime, out: &mut Vec<u8>) {
    let ((year, month, day), (hour, minute, second)) = (date.date(), date.time());
    out.extend_from_slice(&u16::try_from(year).unwrap_or(u16::MAX).to_be_bytes());
    out.extend(
        [month, day, hour, minute, second]
            .iter()
            .map(|part| u8::try_from(*part).unwrap_or(u8::MAX)),
    );
}

/// 自然順: ほかの字は UTF-8 のバイト（0 は `00 FF`）、数字の続きは `0x30`・頭の 0 を除いた桁数（4 バイト）・数字。
/// 終わりに `00 00`。
fn natural_payload(text: &str, out: &mut Vec<u8>) {
    let mut rest = text;
    while let Some(((rank, run), tail)) = split_first(rest) {
        if run.is_empty() {
            let mut buffer = [0_u8; 4];
            let character = char::from_u32(rank).unwrap_or(char::REPLACEMENT_CHARACTER);
            escaped(character.encode_utf8(&mut buffer).as_bytes(), out);
        } else {
            let digits = significant_digits(run);
            out.push(DIGIT_RUN);
            out.extend_from_slice(
                &u32::try_from(digits.len())
                    .unwrap_or(u32::MAX)
                    .to_be_bytes(),
            );
            out.extend(
                digits
                    .iter()
                    .map(|digit| u8::try_from(*digit).unwrap_or(9_u8)),
            );
        }
        rest = tail;
    }
    out.extend_from_slice(&[0_u8, 0_u8]);
}

/// バイト列を、0 のバイトを `00 FF` に替えて足す（終わりの印は付けない）。
fn escaped(bytes: &[u8], out: &mut Vec<u8>) {
    for byte in bytes {
        out.push(*byte);
        if *byte == 0_u8 {
            out.push(ESCAPED_ZERO);
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use core::cmp::Ordering;

    use super::*;
    use crate::comparison::Comparison;
    use crate::comparison::tests::{DIRECTIONS, METHODS, random_cells};

    fn bytes(key: &SortKey<'_>, direction: SortDirection) -> Vec<u8> {
        let mut out = Vec::new();
        encode_sort_key(key, direction, &mut out);
        out
    }

    /// 乱数の値に、境目の値（0 のバイトを含む字・桁あふれの組・書き方だけが違う数）を足した表。
    fn cells() -> Vec<Option<String>> {
        let mut cells = random_cells(0x2545_F491_4F6C_DD1D, 60);
        cells.extend(
            [
                "a",
                "a\0",
                "a\0b",
                "a\u{1}",
                "\0",
                "0",
                "-0",
                "0.0",
                "1",
                "1.0",
                "1.10",
                "1.1",
                "-1.1",
                "-1.10",
                "1e38",
                "1e-38",
                "-1e-38",
                "99999999999999999999999999999999999999",
                "-99999999999999999999999999999999999999",
                "0.0000000000000000000000000000000000001",
                "1e-38",
                "1e-37",
                "007",
                "7",
                "a007b",
                "a7b",
                "a７b",
                "a7",
                "a70",
                "2026-01-01",
                "2026-01-01 00:00",
                "2026-01-01 00:00:01",
                "20251231 23:59:59",
            ]
            .iter()
            .map(|text| Some(String::from(*text))),
        );
        cells
    }

    /// `items` のすべての 2 つ組で、符号化したバイト列の大小が `expected` の順と同じか。
    fn agrees<T>(items: &[T], encoded: &[Vec<u8>], expected: impl Fn(&T, &T) -> Ordering) -> bool {
        let pairs: Vec<(&T, &Vec<u8>)> = items.iter().zip(encoded).collect();
        pairs.iter().all(|(item, one)| {
            pairs
                .iter()
                .all(|(other_item, other)| one.cmp(other) == expected(item, other_item))
        })
    }

    /// 符号化したバイト列の大小は、規則の正本（`SortKey::compare`）と同じ（どの方法・どの向きでも）。
    #[test]
    fn the_byte_order_is_the_key_order() {
        let cells = cells();
        for method in METHODS {
            let keys: Vec<SortKey<'_>> = cells
                .iter()
                .map(|cell| method.key(cell.as_deref()))
                .collect();
            for direction in DIRECTIONS {
                let encoded: Vec<Vec<u8>> = keys.iter().map(|key| bytes(key, direction)).collect();
                let same = agrees(&keys, &encoded, |one, other| one.compare(other, direction));
                assert!(same, "{method:?} {direction:?}");
            }
        }
    }

    type Row<'a> = (SortKey<'a>, SortKey<'a>);

    /// 鍵を 2 つ続けて符号化した大小は、1 つ目で比べ、等しければ 2 つ目で比べた順と同じ（決定 6 の複数キー）。
    #[test]
    fn concatenated_keys_order_by_the_first_then_the_second() {
        let (up, down) = (SortDirection::Ascending, SortDirection::Descending);
        let cells = cells();
        let pairs = [
            ((Comparison::Natural, up), (Comparison::Number, down)),
            ((Comparison::Number, down), (Comparison::Text, up)),
            ((Comparison::Text, down), (Comparison::Length, down)),
            ((Comparison::Length, up), (Comparison::Natural, down)),
        ];
        for ((first, first_direction), (second, second_direction)) in pairs {
            // 行は（i 番目の値・その 7 つ先の値）の 2 列。
            let rows: Vec<Row<'_>> = cells
                .iter()
                .zip(cells.iter().cycle().skip(7))
                .map(|(one, other)| (first.key(one.as_deref()), second.key(other.as_deref())))
                .collect();
            let encoded: Vec<Vec<u8>> = rows
                .iter()
                .map(|(one, other)| {
                    let mut out = bytes(one, first_direction);
                    encode_sort_key(other, second_direction, &mut out);
                    out
                })
                .collect();
            let same = agrees(&rows, &encoded, |left, right| {
                left.0
                    .compare(&right.0, first_direction)
                    .then_with(|| left.1.compare(&right.1, second_direction))
            });
            assert!(same, "{first:?} {second:?}");
        }
    }

    #[test]
    fn the_shapes_are_as_documented() {
        let (up, down) = (SortDirection::Ascending, SortDirection::Descending);
        let date = DateTime::new((2026, 11, 16), (12, 34, 56)).unwrap();
        let shapes: [(SortKey<'_>, SortDirection, &[u8]); 13] = [
            (SortKey::Unreadable, up, &[0xFF]),
            (SortKey::Unreadable, down, &[0xFF]),
            (SortKey::Text("a"), up, &[0x01, 0x61, 0x00, 0x00]),
            (SortKey::Text("a"), down, &[0x01, 0x9E, 0xFF, 0xFF]),
            (SortKey::Text("\0"), up, &[0x01, 0x00, 0xFF, 0x00, 0x00]),
            (SortKey::Length(258), up, &[0x01, 0, 0, 0, 0, 0, 0, 1, 2]),
            (SortKey::Number(Decimal::ZERO), up, &[0x01, 0x01]),
            // 1 と 1.0 は同じバイト列（`0.1 × 10^1`）。
            (
                SortKey::Number(Decimal::new(1, 0)),
                up,
                &[0x01, 0x02, 0x80, 0, 0, 0, 0, 0, 0, 0, 0x02, 0x00],
            ),
            (
                SortKey::Number(Decimal::new(10, 1)),
                up,
                &[0x01, 0x02, 0x80, 0, 0, 0, 0, 0, 0, 0, 0x02, 0x00],
            ),
            (
                SortKey::Date(date),
                up,
                &[0x01, 0x07, 0xEA, 11, 16, 12, 34, 56],
            ),
            // 自然順: `a07` は、a・数字の続き（頭の 0 を除いて 1 桁の 7）・終わり。`a7`・`a７` と同じ。
            (
                SortKey::Natural("a07"),
                up,
                &[0x01, 0x61, 0x30, 0, 0, 0, 1, 7, 0x00, 0x00],
            ),
            (
                SortKey::Natural("a7"),
                up,
                &[0x01, 0x61, 0x30, 0, 0, 0, 1, 7, 0x00, 0x00],
            ),
            (
                SortKey::Natural("a７"),
                up,
                &[0x01, 0x61, 0x30, 0, 0, 0, 1, 7, 0x00, 0x00],
            ),
        ];
        for (key, direction, expected) in shapes {
            assert_eq!(bytes(&key, direction), expected, "{key:?} {direction:?}");
        }
    }
}
