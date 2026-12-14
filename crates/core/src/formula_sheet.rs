//! 式に付ける名前と、式のファイルの形（ADR 0046 の補足 3）。
//!
//! 段では `税込 = [単価]*1.1` と打つと、新しい列の名前が `税込` になる。式のファイルは 1 行に `列の名前 = 式`（UTF-8 の
//! テキスト・`#` で始まる行は注）。ファイルに書くのは利用者が手で書き出したときだけで、読み書きそのものはアダプターの仕事。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::formula::Formula;
use crate::formula_complete::{column_reference, escape_name};

/// 名前に使えない字（式の記号と、表計算ソフトが式として読む頭の字）。
const MARKS: &str = "[]［］\"＂()（）+-*/<>＜＞&,!^%@=＝#";

/// 式のファイルの最初の行（注）。
const HEAD: &str = "# NeNe Ledger formulas 1";

/// 式のファイルとして読み戻せる UTF-8 の最大バイト数。
pub const FILE_LIMIT: u64 = 1_048_576;

/// 読み書き両方で、文字数ではなくファイルのバイト数で判定する。
#[must_use]
pub fn fits_file(text: &str) -> bool {
    u64::try_from(text.len()).is_ok_and(|length| length <= FILE_LIMIT)
}

/// 段に打った字 `text` を、列の名前と式に分ける。最初の `=` の左が名前として読める（式の記号を含まず、それだけで式として
/// 読めない）ときだけ名前にする。`[単価]=[数量]` や `1=1` は、比べる式のまま。頭の `=` だけ（表計算ソフトの癖）は捨てる。
#[must_use]
pub fn named(text: &str) -> (Option<&str>, &str) {
    let Some((left, body)) = split_equal(text) else {
        return (None, text);
    };
    let name = left.trim();
    if name.is_empty() {
        return (None, body);
    }
    if plain(name) {
        (Some(name), body)
    } else {
        (None, text)
    }
}

/// 式 `text` の中の番号の参照（`[#3]`）を、名前でただ 1 つに決まる列なら名前（`[数量]`）に書き直す。`headers` は、式を
/// 読んだときの列の名前の並び。覚える式と書き出す式を、後で列を足したり別の表で使ったりしても同じ列を指す形にする。
/// 文字列の中と、名前で決まらない列（名前が空・同じ名前が 2 つ）と、`#3` という名前の列がある表には触らない。
#[must_use]
pub fn name_references(text: &str, headers: &[String]) -> String {
    let mut out = String::new();
    let mut spare = crate::formula_scanner::MAX_FORMULA_CHARS.saturating_sub(text.chars().count());
    let mut rest = text;
    let mut quoted = false;
    while let Some(letter) = rest.chars().next() {
        if !quoted && let Some((name, tail)) = bracketed(rest) {
            let raw = rest
                .get(..rest.len().saturating_sub(tail.len()))
                .unwrap_or("");
            let replacement = renamed(&name, raw, headers);
            // 後ろの式が元のまま入る分を確保し、名前へ直しても再読込できるようにする。
            let available = spare.saturating_add(raw.chars().count());
            let length = replacement.chars().count();
            // 改行入りの手入力だけは、収まらなくても別の列を指すより読込時の長さエラーを優先する。
            if length <= available || name.contains(['\r', '\n']) {
                out.push_str(&replacement);
                spare = available.saturating_sub(length);
            } else {
                out.push_str(raw);
            }
            rest = tail;
            continue;
        }
        if matches!(letter, '"' | '＂') {
            quoted = !quoted;
        }
        out.push(letter);
        rest = rest.get(letter.len_utf8()..).unwrap_or("");
    }
    out
}

/// `[…]` の中身 `name`（元の字は `raw`）が番号の参照で、名前に直せるなら直した参照。直せなければ元の字。
fn renamed(name: &str, raw: &str, headers: &[String]) -> String {
    // 改行を空白にすると別の見出しを指し得る。手入力の @名前 も通常の式と同じ規則で解決する。
    if name.contains(['\r', '\n'])
        && let Ok(formula) = Formula::parse(raw, headers)
        && let [index] = formula.columns().as_slice()
    {
        return format!("[{}]", column_reference(*index, headers));
    }
    let numbered = name
        .strip_prefix('#')
        .and_then(|digits| digits.parse::<usize>().ok())
        .and_then(|number| number.checked_sub(1))
        .filter(|index| *index < headers.len());
    match numbered {
        Some(index) if !headers.iter().any(|header| header == name) => {
            format!("[{}]", column_reference(index, headers))
        }
        Some(_) | None => String::from(raw),
    }
}

/// 名前と式の組 `entries`（式を作った順）を、式のファイルの形にする。名前がそのまま書けなければ `[…]` で囲む（中の `]` は
/// `]]`）。名前と式の中の改行は空白にする（1 行に 1 つの形を保つ）。
#[must_use]
pub fn encode(entries: &[(String, String)]) -> String {
    let mut out = String::from(HEAD);
    out.push('\n');
    for (name, formula) in entries {
        let name = one_line(name);
        if plain(&name) && name.trim() == name {
            out.push_str(&name);
        } else {
            out.push('[');
            out.push_str(&escape_name(&name));
            out.push(']');
        }
        out.push_str(" = ");
        out.push_str(one_line(formula).trim());
        out.push('\n');
    }
    out
}

/// 式のファイルの中身 `text` を、行の番号（1 から）・名前・式の組に読む。空の行と `#` で始まる行は飛ばす。
///
/// # Errors
///
/// `名前 = 式` の形でない行（名前か式が空・`=` が無い）の番号（1 から）。
pub fn parse(text: &str) -> Result<Vec<(usize, String, String)>, usize> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut entries = Vec::new();
    for (line, number) in text.lines().zip(1_usize..) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, formula) = entry(line).ok_or(number)?;
        entries.push((number, name, formula));
    }
    Ok(entries)
}

/// 1 行 `line` の名前と式。形が合わなければ `None`。
fn entry(line: &str) -> Option<(String, String)> {
    let (name, formula) = if line.starts_with(['[', '［']) {
        let (name, rest) = bracketed(line)?;
        let rest = rest.trim_start();
        let body = rest.strip_prefix('=').or_else(|| rest.strip_prefix('＝'))?;
        (name, body)
    } else {
        let (left, body) = split_equal(line)?;
        (String::from(left.trim()), body)
    };
    let formula = formula.trim();
    (!name.is_empty() && !formula.is_empty()).then(|| (name, String::from(formula)))
}

/// `[` で始まる行 `line` の、囲んだ名前（`]]` は `]`）と、閉じた後の残り。閉じていなければ `None`。
fn bracketed(line: &str) -> Option<(String, &str)> {
    let inner = line.strip_prefix('[').or_else(|| line.strip_prefix('［'))?;
    let mut name = String::new();
    let mut chars = inner.char_indices().peekable();
    while let Some((at, letter)) = chars.next() {
        if !closes(letter) {
            name.push(letter);
        } else if let Some((_, escaped)) = chars.next_if(|&(_, next)| closes(next)) {
            // 式の字句解析と同じく、幅が混ざっている場合も2文字目を採る。
            name.push(escaped);
        } else {
            let rest = inner.get(at.saturating_add(letter.len_utf8())..)?;
            return Some((name, rest));
        }
    }
    None
}

/// 列の名前を閉じる字か。
const fn closes(letter: char) -> bool {
    matches!(letter, ']' | '］')
}

/// `text` を、最初の `=`（全角も）の左と右に分ける。無ければ `None`。
fn split_equal(text: &str) -> Option<(&str, &str)> {
    let (at, letter) = text
        .char_indices()
        .find(|&(_, letter)| matches!(letter, '=' | '＝'))?;
    let left = text.get(..at)?;
    let right = text.get(at.saturating_add(letter.len_utf8())..)?;
    Some((left, right))
}

/// `name` が、囲まずに名前として書けるか（式の記号を含まず、それだけで式として読めない）。
fn plain(name: &str) -> bool {
    !name.is_empty()
        && !name.chars().any(|letter| MARKS.contains(letter))
        && Formula::parse(name, &[]).is_err()
}

/// 改行を空白にした `text`。
fn one_line(text: &str) -> String {
    text.replace(['\r', '\n'], " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_names_round_trip_as_sheet_names_and_cell_references() {
        let marks = [
            ' ', '　', '\t', '[', '［', ']', '］', '"', '＂', '#', '@', '=', '＝', '1', 'A', '名',
        ];
        let pairs = marks
            .iter()
            .flat_map(|first| marks.iter().map(move |middle| (first, middle)));
        for (first, middle) in pairs {
            for last in marks {
                check_short_name(&format!("{first}{middle}{last}"));
            }
        }
    }

    fn check_short_name(name: &str) {
        let headers = ["#2", name, "#02"].map(String::from);
        let reference = format!("[{}]", column_reference(1, &headers));
        let body = name_references(&reference, &headers);
        let sheet = encode(&[(String::from(name), body)]);
        let entries = parse(&sheet).unwrap();
        assert_eq!(entries.len(), 1, "{sheet:?}");
        let (line, saved, text) = &entries[0];
        assert_eq!(*line, 2);
        assert_eq!(saved, name, "{sheet:?}");
        let formula = Formula::parse(text, &headers).unwrap();
        assert_eq!(formula.columns(), [1], "{sheet:?}");
        let row = [Some("left"), Some("middle"), Some("right")];
        assert_eq!(formula.evaluate(&row).text(), Some("middle"), "{sheet:?}");
    }

    /// 段の字は、左が名前として読めるときだけ名前と式に分かれる。比べる式・数・頭の `=` は名前にならない。
    #[test]
    fn a_plain_left_side_is_the_name_and_comparisons_stay_formulas() {
        let cases = [
            ("税込 = [単価]*1.1", Some("税込"), " [単価]*1.1"),
            ("税込 金額＝[単価]", Some("税込 金額"), "[単価]"),
            ("[単価]=[数量]", None, "[単価]=[数量]"),
            ("1 = 1", None, "1 = 1"),
            ("１＞＝２", None, "１＞＝２"),
            ("２＜=１", None, "２＜=１"),
            ("2>＝1", None, "2>＝1"),
            ("比較＝１＜＝２", Some("比較"), "１＜＝２"),
            ("=[単価]*2", None, "[単価]*2"),
            ("[単価]*2", None, "[単価]*2"),
            ("\"a=b\"", None, "\"a=b\""),
            ("-x = 1", None, "-x = 1"),
            ("税込 =", Some("税込"), ""),
        ];
        for (text, name, body) in cases {
            assert_eq!(named(text), (name, body), "{text}");
        }
    }

    /// 書いた形は読み戻せる。そのまま書けない名前は囲み、注と空の行は飛ばし、行の番号を添える。
    #[test]
    fn the_sheet_round_trips_and_skips_notes() {
        let entries = [
            (String::from("計算1"), String::from("[単価]*[数量]")),
            (String::from("a]b=c"), String::from("[計算1]=\"x=y\"")),
            (String::from("2 行\nの名前"), String::from(" 1+1 ")),
            (String::from("100"), String::from("NZ([#2])")),
        ];
        let text = encode(&entries);
        assert_eq!(
            text,
            "# NeNe Ledger formulas 1\n計算1 = [単価]*[数量]\n[a]]b=c] = [計算1]=\"x=y\"\n2 行 の名前 = 1+1\n[100] = NZ([#2])\n"
        );
        let read = parse(&text).unwrap();
        assert_eq!(
            read.iter().map(|(line, _, _)| *line).collect::<Vec<_>>(),
            [2, 3, 4, 5]
        );
        assert_eq!(read.get(1).unwrap().1, "a]b=c");
        assert_eq!(read.get(3).unwrap().1, "100");
        assert_eq!(
            parse("\u{feff}\r\n# 注\r\n税込 ＝ [単価]*1.1\r\n").unwrap(),
            [(3, String::from("税込"), String::from("[単価]*1.1"))]
        );
    }

    #[test]
    fn long_header_references_keep_the_saved_formula_readable() {
        use crate::formula_scanner::MAX_FORMULA_CHARS;
        let limit = MAX_FORMULA_CHARS;
        for name in [
            "単".repeat(limit - 2),
            "価".repeat(limit - 1),
            "］".repeat(limit / 2),
            "記".repeat(limit * 8),
        ] {
            let headers = [name, String::from("数量")];
            let candidate = format!("[{}]", column_reference(0, &headers));
            assert_eq!(Formula::parse(&candidate, &headers).unwrap().columns(), [0]);
            for input in ["[#1]", "[#1]+1", "[#1]*[#2]", "[#1]+[#1]"] {
                let kept = name_references(input, &headers);
                let file = encode(&[(String::from("計"), kept)]);
                let read = parse(&file).unwrap();
                assert_eq!(
                    Formula::parse(&read[0].2, &headers),
                    Formula::parse(input, &headers)
                );
            }
        }
    }

    #[test]
    fn expanding_numbers_counts_each_escaped_bracket_and_the_rest_of_the_formula() {
        use crate::formula_scanner::MAX_FORMULA_CHARS;
        let name = "］".repeat((MAX_FORMULA_CHARS - 4) / 2);
        let headers = [name.clone(), String::from("数量")];
        let kept = name_references("[#1]+1", &headers);
        assert_eq!(kept, format!("[{}]+1", escape_name(&name)));
        assert_eq!(kept.chars().count(), MAX_FORMULA_CHARS);
        assert_eq!(name_references("[#1]+12", &headers), "[#1]+12");
        assert_eq!(name_references("[#1]*[#2]", &headers), "[#1]*[数量]");
    }

    #[test]
    fn a_full_formula_never_falls_back_to_a_different_spaced_name() {
        let headers = ["a\n", "a ", "#1"].map(String::from);
        let input = format!(
            "[a\n]{}+1",
            " ".repeat(crate::formula_scanner::MAX_FORMULA_CHARS - 6)
        );
        assert_eq!(Formula::parse(&input, &headers).unwrap().columns(), [0]);
        let kept = name_references(&input, &headers);
        assert!(kept.starts_with("[#01]"));
        assert_eq!(
            Formula::parse(&kept, &headers).unwrap_err().fault(),
            crate::formula_fault::FormulaFault::TooLong
        );
    }

    #[test]
    fn multiline_headers_remain_distinct_from_spaces_after_formula_export() {
        for ending in ["\n", "\r", "\r\n"] {
            let name = format!("売上{ending}金額");
            let headers = [name.clone(), one_line(&name), String::from("#1")];
            let generated = format!("[{}]", column_reference(0, &headers));
            for input in [
                generated,
                format!("[{name}]"),
                format!("[@{name}]"),
                String::from("[#01]"),
            ] {
                assert_eq!(Formula::parse(&input, &headers).unwrap().columns(), [0]);
                let kept = name_references(&input, &headers);
                let file = encode(&[(String::from("結果"), kept)]);
                let read = parse(&file).unwrap();
                assert_eq!(
                    Formula::parse(&read[0].2, &headers).unwrap().columns(),
                    [0],
                    "{file}"
                );
            }
        }
    }

    #[test]
    fn fullwidth_brackets_keep_the_referenced_column() {
        let headers = ["税]率", "税］率", "値]］"].map(String::from);
        for (index, header) in headers.iter().enumerate() {
            let reference = format!("[{}]", column_reference(index, &headers));
            let expression = Formula::parse(&reference, &headers).unwrap();
            assert_eq!(expression.columns(), [index], "{header}");
            assert_eq!(
                name_references(&format!("[#{}]", index + 1), &headers),
                reference
            );
        }
    }

    #[test]
    fn fullwidth_brackets_survive_formula_sheet_names() {
        for name in ["税］率", "値]］", "］］", "］]a", "１＞", "＜値"] {
            let text = encode(&[(String::from(name), String::from("1"))]);
            assert_eq!(
                parse(&text).unwrap(),
                [(2, String::from(name), String::from("1"))]
            );
        }
        assert_eq!(parse("[a]］b] = 1").unwrap()[0].1, "a］b");
    }

    /// 番号の参照は、名前で決まる列だけ名前に直す。文字列の中・名前の無い列・同じ名前の列・範囲の外の番号はそのまま。
    #[test]
    fn numbered_references_become_names_when_the_name_decides_the_column() {
        let headers = ["品名", "単価", "", "数量", "数量", "税]率"].map(String::from);
        let cases = [
            ("[#2]*[#4]+[#3]", "[単価]*[#4]+[#3]"),
            ("[#6] & \"[#2]\" & [単価]", "[税]]率] & \"[#2]\" & [単価]"),
            ("[#9]+[#0]+[#x]", "[#9]+[#0]+[#x]"),
            ("ROUND([#2", "ROUND([#2"),
        ];
        for (text, kept) in cases {
            assert_eq!(name_references(text, &headers), kept, "{text}");
        }
    }

    /// `名前 = 式` の形でない行は、その行の番号で断る。
    #[test]
    fn a_line_without_a_name_or_a_formula_is_refused_with_its_number() {
        for (text, line) in [
            ("a = 1\n[単価]*2\n", 2),
            ("= 1\n", 1),
            ("a =\n", 1),
            ("\n\n[a = 1\n", 3),
            ("[a] 1\n", 1),
        ] {
            assert_eq!(parse(text), Err(line), "{text}");
        }
    }
}
