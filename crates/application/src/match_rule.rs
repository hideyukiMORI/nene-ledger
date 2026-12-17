//! 版と左右の見出しを持つ照合条件。入力値・原本名・出力先は含めない（AUTO-01）。
use crate::{
    column_template_error::{ColumnTemplateError as Error, resolve},
    document::Document,
    match_spec::MatchSpec,
};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use nene_ledger_core::{
    dialect::Dialect, line_ending::LineEnding, quote_policy::QuotePolicy, row_export::exported_row,
};

const VERSION: &str = "NeNe Ledger Match 1 all";

/// 元の条件と新しい列対応を明示し、承認されるまで実行しない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchRule {
    /// 版、保存時の列位置、左右の見出しだけを含む。
    pub text: String,
    /// 現在の表での照合コマンド。
    pub command: String,
    /// 左右の見出しと旧・新の列番号。
    pub mappings: Vec<String>,
}

impl MatchRule {
    /// 現在の表でも同じ列へ再解決できることを確かめてから保存用の内容を返す。
    ///
    /// # Errors
    /// 不正な列、見出しの欠落や重複、非対応の名前。
    pub fn capture(command: &str, docs: [&Document; 2]) -> Result<Self, Error> {
        let spec = MatchSpec::parse(command, widths(docs)).ok_or(Error::Invalid)?;
        let mut names = [Vec::new(), Vec::new()];
        for &(a, b) in spec.columns() {
            for ((list, doc), at) in names.iter_mut().zip(docs).zip([a, b]) {
                let text = doc.checked_column_name(at).ok_or(Error::Unavailable)?;
                list.push(text);
            }
        }
        let mut text = format!("{VERSION}\n{}\n", command.trim());
        for (side, list) in ["left", "right"].into_iter().zip(names) {
            let row = exported_row(
                &list,
                (&Dialect::rfc4180(), QuotePolicy::All),
                LineEnding::Lf,
            )
            .map_err(|_error| Error::Invalid)?;
            text.push_str(side);
            text.push(' ');
            text.push_str(&row);
            text.push('\n');
        }
        Self::load(&text, docs)
    }

    /// 完全一致で再対応する。元の列番号へのフォールバックはしない。
    ///
    /// # Errors
    /// 未知の版・条件、見出しの欠落、同名列では結果を返さない。
    pub fn load(text: &str, docs: [&Document; 2]) -> Result<Self, Error> {
        let mut lines = text.lines();
        if lines.next() != Some(VERSION) {
            return Err(Error::Invalid);
        }
        let original = MatchSpec::parse(
            lines.next().ok_or(Error::Invalid)?,
            (usize::MAX, usize::MAX),
        )
        .ok_or(Error::Invalid)?;
        let left = side(lines.next(), "left ", docs[0])?;
        let right = side(lines.next(), "right ", docs[1])?;
        if lines.next().is_some()
            || left.len() != original.columns().len()
            || left.len() != right.len()
        {
            return Err(Error::Invalid);
        }
        let pairs: Vec<(usize, usize)> = left.into_iter().zip(right).collect();
        let command = command_of(original.keys(), &pairs);
        let mut mappings = Vec::new();
        for (&(a, b), &(x, y)) in original.columns().iter().zip(&pairs) {
            let new = format!("{}={}", x.saturating_add(1), y.saturating_add(1));
            let l = docs[0].checked_column_name(x).ok_or(Error::Unavailable)?;
            let r = docs[1].checked_column_name(y).ok_or(Error::Unavailable)?;
            mappings.push(format!(
                "{}={} → {new}   {l} ↔ {r}",
                a.saturating_add(1),
                b.saturating_add(1)
            ));
        }
        MatchSpec::parse(&command, widths(docs)).ok_or(Error::Invalid)?;
        Ok(Self {
            text: String::from(text),
            command,
            mappings,
        })
    }
}

/// 左右の列の組 `pairs`（0 から）の照合の命令（`:match 1=2,3=4 5=6`）。先頭の `keys` 組が鍵、残りが比べる列。
/// 条件ファイルの読み替えと手順の読み替えが同じ形を作る（ADR 0052 の実装の順 4）。
pub(crate) fn command_of(keys: usize, pairs: &[(usize, usize)]) -> String {
    let mut command = String::from(":match");
    for (index, &(x, y)) in pairs.iter().enumerate() {
        command.push(if index == 0 || index == keys {
            ' '
        } else {
            ','
        });
        command.push_str(&x.saturating_add(1).to_string());
        command.push('=');
        command.push_str(&y.saturating_add(1).to_string());
    }
    command
}

fn widths([left, right]: [&Document; 2]) -> (usize, usize) {
    (
        left.changes().shape().columns(),
        right.changes().shape().columns(),
    )
}

fn side(line: Option<&str>, prefix: &str, doc: &Document) -> Result<Vec<usize>, Error> {
    if doc.file_header().is_none_or(|header| header.count() != 1) {
        return Err(Error::Unavailable);
    }
    let input = line
        .and_then(|s| s.strip_prefix(prefix))
        .ok_or(Error::Invalid)?;
    resolve(input, doc.changes().shape().columns(), |i| {
        doc.checked_column_name(i)
    })
}
