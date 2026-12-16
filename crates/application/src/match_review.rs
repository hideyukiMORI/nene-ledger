//! 例外だけを一件ずつ確認する。カーソルと表示は同じ候補を参照する。
use crate::{
    document::Document, match_detail::MatchDetail, match_entry::MatchEntry, match_kind::MatchKind,
    match_record::MatchRecord, match_report::name, match_spec::MatchSpec,
};
use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use nene_ledger_core::{
    language::Language, palette_export_word::PaletteExportWord as Label, row_id::RowId,
};

/// 同じ結果の概要と例外の位置。
#[derive(Debug)]
pub struct MatchReview {
    spec: MatchSpec,
    labels: Vec<[String; 2]>,
    details: Vec<MatchDetail>,
    summary: Vec<String>,
    selected: usize,
    column: usize,
}

impl MatchReview {
    /// 見出しは左右の表から保存順で読む。
    #[must_use]
    pub fn new(spec: MatchSpec, [left, right]: [&Document; 2]) -> Self {
        let labels = spec
            .columns()
            .iter()
            .map(|&(a, b)| [label(left, a), label(right, b)])
            .collect();
        Self {
            spec,
            labels,
            details: Vec::new(),
            summary: Vec::new(),
            selected: 0,
            column: 0,
        }
    }

    /// 完了した走査だけを公開する。
    pub fn ready(&mut self, entries: &[MatchEntry], mut summary: Vec<String>, language: Language) {
        self.details = MatchDetail::exceptions(entries);
        summary.insert(1, String::from(name(language, Label::MatchKeys)));
        self.summary = summary;
    }

    /// 例外を前後する。0は概要。
    pub fn advance(&mut self, entries: &[MatchEntry], forward: bool) {
        self.selected = if forward {
            self.selected.saturating_add(1).min(self.details.len())
        } else {
            self.selected.saturating_sub(1)
        };
        self.column = self
            .current(entries)
            .and_then(|(entry, [left, right])| {
                if entry.kind != MatchKind::Changed {
                    return None;
                }
                let index = left?
                    .values
                    .iter()
                    .zip(&right?.values)
                    .position(|(a, b)| a != b)?;
                self.spec.keys().checked_add(index)
            })
            .unwrap_or(0);
    }

    /// キーとすべての比較列を巡る。
    pub fn next_field(&mut self) {
        self.column = self
            .column
            .saturating_add(1)
            .checked_rem(self.labels.len())
            .unwrap_or(0);
    }

    fn current<'a>(
        &self,
        entries: &'a [MatchEntry],
    ) -> Option<(&'a MatchEntry, [Option<&'a MatchRecord>; 2])> {
        self.details
            .get(self.selected.checked_sub(1)?)?
            .resolve(entries)
    }

    /// 存在しない側や概要では移動先を返さない。
    #[must_use]
    pub fn destination(&self, entries: &[MatchEntry], right: bool) -> Option<(RowId, usize)> {
        let (_, records) = self.current(entries)?;
        let &(a, b) = self.spec.columns().get(self.column)?;
        Some((
            records.get(usize::from(right))?.as_ref()?.row,
            if right { b } else { a },
        ))
    }

    /// 選択中の比較列と、両側の値・原本番号。
    #[must_use]
    pub fn lines(&self, entries: &[MatchEntry], language: Language) -> Vec<String> {
        let Some((entry, records)) = self.current(entries) else {
            return self.summary.clone();
        };
        let mut out = vec![
            format!(
                "{} / {}   {}",
                self.selected,
                self.details.len(),
                name(language, entry.kind.label())
            ),
            String::from(name(language, Label::MatchJump)),
        ];
        let key = entry
            .key
            .iter()
            .map(|v| shown(v.as_deref(), language))
            .collect::<Vec<_>>()
            .join(" · ");
        out.push(format!("⚿   {key}"));
        let Some(labels) = self.labels.get(self.column) else {
            return out;
        };
        for (side, record) in records.into_iter().enumerate() {
            let Some(row) = record else { continue };
            let Some(label) = labels.get(side) else {
                continue;
            };
            let value = if self.column < self.spec.keys() {
                entry.key.get(self.column)
            } else {
                row.values.get(self.column.saturating_sub(self.spec.keys()))
            };
            let mark = if side == 0 { "←" } else { "→" };
            let number = match row.row {
                RowId::Source(n) => n.saturating_add(1).to_string(),
                RowId::Added(_) => format!(
                    "{} {}",
                    name(language, Label::MatchAdded),
                    row.line.saturating_add(1)
                ),
            };
            out.push(format!(
                "{mark}  #{number}  {}",
                shown(Some(label), language)
            ));
            out.push(shown(value.and_then(Option::as_deref), language));
        }
        out
    }

    /// 出力も画面と同じ対応列を使用する。
    #[must_use]
    pub fn columns(&self) -> (&MatchSpec, &[[String; 2]]) {
        (&self.spec, &self.labels)
    }
}

fn shown(value: Option<&str>, language: Language) -> String {
    let Some(text) = value else {
        return String::from(name(language, Label::MatchAbsent));
    };
    let mut chars = text.chars();
    let mut line = chars
        .by_ref()
        .take(80)
        .collect::<String>()
        .replace(['\r', '\n'], "↵");
    if chars.next().is_some() {
        line.push('…');
    }
    format!("“{line}”")
}

fn label(document: &Document, column: usize) -> String {
    document
        .column_name(column)
        .unwrap_or_else(|| format!("#{}", column.saturating_add(1)))
}
