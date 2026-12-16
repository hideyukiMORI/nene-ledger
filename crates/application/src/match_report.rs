//! 照合結果の両側を行単位で検算して表示する。

use crate::{match_entry::MatchEntry, match_failure::MatchFailure, match_kind::MatchKind};
use alloc::{format, string::String, vec, vec::Vec};
use nene_ledger_core::{
    language::Language, palette_export_word::PaletteExportWord as Label, palette_word::PaletteWord,
    word::Word, wording,
};

/// 照合用の語。
#[must_use]
pub const fn name(language: Language, label: Label) -> &'static str {
    wording::text(language, Word::Palette(PaletteWord::Export(label)))
}

/// 全行照合の分類別件数。左右を同じ順で併記する。
///
/// # Errors
/// 入力件数と分類後の合計が異なるとき、または取消時。
pub fn lines(
    entries: &[MatchEntry],
    expected: [usize; 2],
    language: Language,
    stopped: &dyn Fn() -> bool,
) -> Result<Vec<String>, MatchFailure> {
    let mut counts = alloc::collections::BTreeMap::new();
    for entry in entries {
        if stopped() {
            return Err(MatchFailure::Cancelled);
        }
        let (left, right) = counts.entry(entry.kind).or_insert((0_usize, 0_usize));
        *left = left.saturating_add(entry.group.left.len());
        *right = right.saturating_add(entry.group.right.len());
    }
    let mut total = (0_usize, 0_usize);
    let mut out = vec![String::from(name(language, Label::MatchScope))];
    for kind in [
        MatchKind::Changed,
        MatchKind::LeftOnly,
        MatchKind::RightOnly,
        MatchKind::Duplicate,
        MatchKind::Missing,
        MatchKind::Equal,
    ] {
        let (left, right) = counts.get(&kind).copied().unwrap_or_default();
        total.0 = total.0.saturating_add(left);
        total.1 = total.1.saturating_add(right);
        out.push(format!(
            "{}   {left} / {right}",
            name(language, kind.label())
        ));
    }
    if [total.0, total.1] != expected {
        return Err(MatchFailure::Invalid);
    }
    out.push(format!(
        "{}   {} / {}",
        name(language, Label::MatchTotal),
        total.0,
        total.1
    ));
    Ok(out)
}
