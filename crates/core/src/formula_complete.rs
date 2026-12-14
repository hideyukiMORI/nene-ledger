//! 式を打っている途中の、列の名前と関数名の補完（ADR 0046 の補足 1）。
//!
//! 絞り込みは打った字そのもので行う（前から当たる列が先、途中に含む列が後・大文字小文字は区別しない）。特定の言語の
//! 読み（かな・ローマ字）には頼らない。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::formula_function::FormulaFunction;
use crate::formula_scanner::{FormulaScanner, MAX_FORMULA_CHARS};
use crate::formula_sheet;
use crate::formula_token::FormulaToken;

/// 入力中の最も内側の関数と引数の番号（1 始まり）。閉じていない文字列・列名はその手前まで読む。
#[must_use]
pub fn active_argument(text: &str) -> Option<(FormulaFunction, usize)> {
    use crate::formula_fault::FormulaFault;

    if !text.contains(['(', '（']) {
        return None;
    }
    let (_, body) = formula_sheet::named(text);
    let tokens = match FormulaScanner::scan(body) {
        Ok(tokens) => tokens,
        Err(error)
            if matches!(
                error.fault(),
                FormulaFault::UnclosedText | FormulaFault::UnclosedColumn
            ) =>
        {
            let (end, _) = body.char_indices().nth(error.at())?;
            FormulaScanner::scan(body.get(..end)?).ok()?
        }
        Err(_) => return None,
    };
    open_argument(&tokens)
}

fn open_argument(tokens: &[crate::formula_scanner::Spanned]) -> Option<(FormulaFunction, usize)> {
    let mut stack = Vec::new();
    let mut previous = None;
    for (_, token) in tokens {
        if token == &FormulaToken::Open {
            stack.push((previous, 1_usize));
        } else if token == &FormulaToken::Close {
            stack.pop()?;
        } else if token == &FormulaToken::Comma {
            let (_, position) = stack.last_mut()?;
            *position = position.saturating_add(1);
        }
        previous = if let FormulaToken::Name(name) = token {
            FormulaFunction::named(name)
        } else {
            None
        };
    }
    let (function, position) = stack
        .into_iter()
        .rev()
        .find_map(|(call, at)| Some((call?, at)))?;
    (position <= function.arity().1).then_some((function, position))
}

/// 式の最後の名前に前方一致する関数と、補完で残す入力の先頭部分。列名と文字列の扱いは式の字句解析に従う。
#[must_use]
pub fn function_candidates(text: &str) -> Option<(&str, Vec<&'static str>)> {
    if !text.chars().next_back()?.is_alphabetic() {
        return None;
    }
    let (_, body) = formula_sheet::named(text);
    let mut tokens = FormulaScanner::scan(body).ok()?;
    let (_, FormulaToken::Name(name)) = tokens.pop()? else {
        return None;
    };
    if let Some((
        _,
        FormulaToken::Number(..)
        | FormulaToken::Column(_)
        | FormulaToken::Close
        | FormulaToken::Text(_)
        | FormulaToken::Name(_),
    )) = tokens.last()
    {
        return None;
    }
    let found: Vec<_> = FormulaFunction::ALL
        .into_iter()
        .map(FormulaFunction::name)
        .filter(|function| function.starts_with(&name))
        .collect();
    // 字句の英字は半角になっているので、元の入力は文字数でさかのぼる。
    let (start, _) = text.char_indices().rev().nth(name.len().checked_sub(1)?)?;
    (!found.is_empty()).then_some((text.get(..start)?, found))
}

/// 打ちかけの式 `text` の終わりが、閉じていない `[` の中なら、その `[` の次のバイトの位置。文字列（`"…"`）の中の `[` と、
/// 閉じた列（`[…]`・名前の中の `]]`）は数えない。全角の `［` `］` `＂` も同じに読む。
#[must_use]
pub fn open_column(text: &str) -> Option<usize> {
    let mut inside: Option<usize> = None;
    let mut quoted = false;
    let mut characters = text.char_indices().peekable();
    while let Some((index, character)) = characters.next() {
        let next = characters.peek().map(|&(_, next)| next);
        match (character, inside) {
            ('"' | '＂', None) => quoted = !quoted,
            ('[' | '［', None) if !quoted => {
                inside = Some(index.saturating_add(character.len_utf8()));
            }
            (']' | '］', Some(_)) if matches!(next, Some(']' | '］')) => {
                characters.next();
            }
            (']' | '］', Some(_)) => inside = None,
            _ => {}
        }
    }
    inside
}

/// 列の名前 `headers`（表の列の順）のうち、打ちかけの字 `typed`（`[` の後ろ）に当たる列の番号（0 始まり）。前から当たる
/// 列が先、途中に含む列が後。`#` や `@#` で始まる打ちかけ（番号を打っている）には候補を出さない。
#[must_use]
pub fn column_candidates(typed: &str, headers: &[String]) -> Vec<usize> {
    let typed = typed.strip_prefix(['@', '＠']).unwrap_or(typed);
    if typed.starts_with(['#', '＃']) {
        return Vec::new();
    }
    let wanted = typed.to_lowercase();
    let lowered: Vec<String> = headers.iter().map(|name| name.to_lowercase()).collect();
    let from_start = |name: &String| name.starts_with(&wanted);
    let starting = lowered
        .iter()
        .enumerate()
        .filter(|(_, name)| from_start(name));
    let holding = lowered
        .iter()
        .enumerate()
        .filter(|(_, name)| !from_start(name) && name.contains(&wanted));
    starting.chain(holding).map(|(index, _)| index).collect()
}

/// `index` 番目（0 始まり）の列を式に書く形（`[` `]` の中身）。1 行の名前でただ 1 つに決まれば名前（中の `]` は `]]`）、
/// 決まらなければ `#` と 1 始まりの番号。
#[must_use]
pub fn column_reference(index: usize, headers: &[String]) -> String {
    let name = headers.get(index).map_or("", String::as_str);
    let alone = headers
        .iter()
        .filter(|other| other.as_str() == name)
        .count()
        == 1;
    let plain = !name.trim().is_empty()
        && !name.contains(['\r', '\n'])
        && !name.starts_with(['#', '@', '＃', '＠']);
    // UTF-8 は 1 字最大 4 バイト。極端に長い見出しを候補のために丸ごと複製しない。
    if alone && plain && name.len() <= MAX_FORMULA_CHARS.saturating_mul(4) {
        let escaped = escape_name(name);
        if escaped.chars().count().saturating_add(2) <= MAX_FORMULA_CHARS {
            return escaped;
        }
    }
    // 式は番号より同じ名前の見出しを優先する。番号の値を保ったまま衝突を避ける。
    let mut reference = format!("#{}", index.saturating_add(1));
    while headers.contains(&reference) {
        reference.insert(1, '0');
    }
    reference
}

/// 列参照と式ファイルの名前で、閉じ括弧を元の字のまま二重にする。
pub(crate) fn escape_name(name: &str) -> String {
    let mut escaped = String::with_capacity(name.len());
    for letter in name.chars() {
        if matches!(letter, ']' | '］') {
            escaped.push(letter);
        }
        escaped.push(letter);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::borrow::ToOwned;

    fn headers() -> Vec<String> {
        ["単価", "数量", "Price", "", "数量", "税[率]", "price2"]
            .iter()
            .map(|name| (*name).to_owned())
            .collect()
    }

    #[test]
    fn the_open_bracket_is_found_only_outside_texts_and_closed_columns() {
        let cases = [
            ("", None),
            ("[", Some(1)),
            ("[単", Some(1)),
            ("[単価]*[数", Some(10)),
            ("[単価]*", None),
            ("\"[\" & [", Some(7)),
            ("\"[a", None),
            ("[a]]b", Some(1)),
            ("[a]]]", None),
            ("ROUND(［", Some(9)),
            ("［単価］+1", None),
        ];
        for (text, expected) in cases {
            assert_eq!(open_column(text), expected, "{text}");
        }
    }

    #[test]
    fn active_argument_tracks_nesting_and_ignores_quoted_commas() {
        use FormulaFunction::{And, If, Left, RoundDown};
        for (input, function, at) in [
            ("税込 = ｉｆ（", If, 1),
            ("IF([a,b],(1+", If, 2),
            ("IF([a],ROUNDDOWN([b]、", RoundDown, 2),
            ("IF(1,LEFT(＂a,b＂,2),[x,y", If, 3),
            ("LEFT(＂a,b", Left, 1),
            ("AND(1,2,3,4,", And, 5),
        ] {
            assert_eq!(active_argument(input), Some((function, at)), "{input}");
        }
        for text in ["IF", "IF(1,2,3)", "NOT(1,", "ABC(", "[IF(", "＂IF(", "1)"] {
            assert_eq!(active_argument(text), None, "{text}");
        }
    }

    #[test]
    fn function_candidates_follow_the_scanner_and_keep_the_prefix() {
        let (before, rounding) = function_candidates("税込 = IF([数]>0, ｒＯ").unwrap();
        assert_eq!(before, "税込 = IF([数]>0, ");
        assert_eq!(rounding, ["ROUND", "ROUNDDOWN", "ROUNDUP"]);
        for function in FormulaFunction::ALL {
            let (_, names) = function_candidates(&function.name().to_ascii_lowercase()).unwrap();
            assert!(names.contains(&function.name()));
        }
        for text in [
            "", "[RO", "[RO]", "＂RO", "1RO", "RO ", "IF(", "[a]RO", "TRUE", "XX",
        ] {
            assert_eq!(function_candidates(text), None, "{text}");
        }
    }

    #[test]
    fn numbered_candidates_cannot_be_shadowed_by_headers() {
        use crate::formula::Formula;
        use crate::formula_sheet::name_references;

        let headers = ["#2", "", "#02", "item", "item", "#4", "#4"].map(String::from);
        // 手入力では完全一致する見出しが優先される。
        assert_eq!(Formula::parse("[#2]", &headers).unwrap().columns(), [0]);
        for index in 0..headers.len() {
            let text = format!("[{}]", column_reference(index, &headers));
            let kept = name_references(&text, &headers);
            for reference in [&text, &kept] {
                let parsed = Formula::parse(reference, &headers).unwrap();
                assert_eq!(parsed.columns(), [index], "{reference}");
            }
        }
    }

    #[test]
    fn candidates_come_prefix_first_then_inside_in_column_order() {
        let headers = headers();
        let found = |typed: &str| -> Vec<String> {
            column_candidates(typed, &headers)
                .into_iter()
                .map(|index| column_reference(index, &headers))
                .collect()
        };
        // 何も打たなければ全部の列。名前が無い列と、同じ名前の列は番号。名前の中の ] は ]]。
        assert_eq!(
            found(""),
            ["単価", "#2", "Price", "#4", "#5", "税[率]]", "price2"]
        );
        // 前から当たる列が先、途中に含む列が後。大文字小文字は区別しない。
        assert_eq!(found("p"), ["Price", "price2"]);
        assert_eq!(found("価"), ["単価"]);
        assert_eq!(found("率"), ["税[率]]"]);
        assert_eq!(found("@数"), ["#2", "#5"]);
        assert!(found("無い").is_empty());
        // 番号を打っている間は出さない。
        assert!(found("#").is_empty());
        assert!(found("@#2").is_empty());
    }
}
