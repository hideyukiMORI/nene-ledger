//! 検査規則の対象列を見出しの名前で読み替える（VALD-02・05、GitHub #1406）。
//!
//! `name=` を持つ規則は、保存した時の列番号ではなく現在の表で同じ見出しの列に当てる。見出しが無い・複数ある・
//! 表に見出しが無いときは、元の番号へ戻さず全体を止める。`name=` の無い従来の規則は番号のまま読む。
use crate::document::Document;
use alloc::{format, string::String, vec::Vec};
use nene_ledger_core::validation_word::ValidationWord;

/// 読み替えた規則と、番号が変わった規則（旧・新の列番号は 1 から・見出し）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reapplied {
    /// 現在の表に当てる検査欄。
    pub editor: String,
    /// 番号が変わった規則。
    pub moves: Vec<(usize, usize, String)>,
}

/// 検査欄の規則を 1 つずつ（列番号の字、続き）に分ける。
fn clauses(editor: &str) -> Option<Vec<(&str, &str)>> {
    let body = editor.strip_prefix(":checks ")?;
    body.split(';')
        .enumerate()
        .map(|(i, part)| {
            let clause = if i == 0 {
                part
            } else {
                part.trim_start().strip_prefix("check ")?
            };
            let clause = clause.trim_ascii_start();
            let number = clause.split_ascii_whitespace().next()?;
            Some((number, clause.strip_prefix(number)?))
        })
        .collect()
}

fn join(parts: &[String]) -> String {
    format!(":checks {}", parts.join("; check "))
}

/// 現在の表で見出しが `name` の列（0 から）。
fn find(doc: &Document, name: &str) -> Result<usize, (ValidationWord, String)> {
    let mut found = None;
    for column in 0..doc.changes().shape().columns() {
        if doc.checked_column_name(column).as_deref() != Some(name) {
            continue;
        }
        if found.replace(column).is_some() {
            return Err((ValidationWord::NameAmbiguous, String::from(name)));
        }
    }
    found.ok_or_else(|| (ValidationWord::NameMissing, String::from(name)))
}

/// `name=` を持つ規則を現在の表の見出しの列に読み替える。規則の形は変えない（形の検査は呼び手が対象の表の幅で行う）。
///
/// # Errors
/// 規則を分けられなければ `BadFile`、見出しの列が無ければ `NameMissing`、複数あれば `NameAmbiguous`（どちらも見出し付き）。
pub fn reapply(editor: &str, doc: &Document) -> Result<Reapplied, (ValidationWord, String)> {
    let bad = || (ValidationWord::BadFile, String::new());
    let mut parts = Vec::new();
    let mut moves = Vec::new();
    for (number, rest) in clauses(editor).ok_or_else(bad)? {
        let Some(named) = rest.trim_ascii_start().strip_prefix("name=") else {
            parts.push(format!("{number}{rest}"));
            continue;
        };
        let (name, _) = crate::column_check::parse_name(named).ok_or_else(bad)?;
        let old = number.parse::<usize>().map_err(|_error| bad())?;
        let new = find(doc, &name)?.saturating_add(1);
        if new != old {
            moves.push((old, new, name));
        }
        parts.push(format!("{new}{rest}"));
    }
    Ok(Reapplied {
        editor: join(&parts),
        moves,
    })
}

/// 見出しを `name=` に書ける形にする。空・制御文字・`;` を含む見出しは書けない。
fn quoted(name: &str) -> Option<String> {
    if name.is_empty()
        || name.len() > 4096
        || name.contains(';')
        || name.chars().any(char::is_control)
    {
        return None;
    }
    let plain = !name.contains('"') && !name.chars().any(|c| c.is_ascii_whitespace());
    Some(if plain {
        String::from(name)
    } else {
        format!("\"{}\"", name.replace('"', "\"\""))
    })
}

/// 保存の前に、`name=` の無い規則へ現在の見出しを足す。列の順が変わった表にも同じ列で当てられるようにする。
/// 見出しが無い表、書けない見出し、同じ見出しが複数ある列には足さない（番号のまま保存する）。
#[must_use]
pub fn with_names(editor: &str, doc: &Document) -> String {
    let Some(list) = clauses(editor) else {
        return String::from(editor);
    };
    if doc.file_header().is_none() {
        return String::from(editor);
    }
    let parts: Vec<String> = list
        .into_iter()
        .map(|(number, rest)| {
            let name = number
                .parse::<usize>()
                .ok()
                .and_then(|n| n.checked_sub(1))
                .filter(|_| !rest.trim_ascii_start().starts_with("name="))
                .and_then(|column| doc.checked_column_name(column))
                .filter(|name| find(doc, name).is_ok())
                .and_then(|name| quoted(&name));
            name.map_or_else(
                || format!("{number}{rest}"),
                |name| format!("{number} name={name}{rest}"),
            )
        })
        .collect();
    join(&parts)
}
