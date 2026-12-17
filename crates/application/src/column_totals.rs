//! 1 つの集計の列の、単位ごと・区分（正常・要確認）ごとの合計（ADR 0053 の追記 2〜6）。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::currency_mark::CurrencyMark;
use nene_ledger_core::language::Language;
use nene_ledger_core::number_reading::currency_mark;
use nene_ledger_core::palette_sum_word::PaletteSumWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::selection_stats::SelectionStats;
use crate::status_line::{decimal_status, group_digits};
use crate::sum_column::SumColumn;
use crate::unit_key::UnitKey;

/// 1 つの集計の列が持てる単位の種類の数。超えれば列の指定の誤りとみなす（ADR 0053 の追記 4）。
pub const UNIT_LIMIT: usize = 20;

/// 集計の列の合計。単位は表に初めて出た順。区分ごとの [`SelectionStats`] は、数と読めた値を十進で正確に足し、空の値・
/// セルが無い・数と読めない値を除外として数える（どちらかに必ず入るので、足すとその区分のその単位の行数になる）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnTotals {
    sum: SumColumn,
    label: String,
    /// 単位と、正常・要確認の集計。
    groups: Vec<(UnitKey, [SelectionStats; 2])>,
}

impl ColumnTotals {
    /// 列 `sum` の、まだ何も足していない合計。`label` は画面に出す列の名前。
    #[must_use]
    pub const fn new(sum: SumColumn, label: String) -> Self {
        Self {
            sum,
            label,
            groups: Vec::new(),
        }
    }

    /// 集計する列と単位の列。
    #[must_use]
    pub const fn column(&self) -> SumColumn {
        self.sum
    }

    /// 集計の列と単位の列。
    #[must_use]
    pub const fn sum(&self) -> SumColumn {
        self.sum
    }

    /// 列の名前。
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// 単位と、正常・要確認の集計（表に初めて出た順）。
    #[must_use]
    pub fn groups(&self) -> &[(UnitKey, [SelectionStats; 2])] {
        &self.groups
    }

    /// 1 行 `row`（表の列の位置で並ぶ・`None` はセルが無い）を、正常（`flagged` が偽）か要確認の区分に足す。
    /// 単位の種類が [`UNIT_LIMIT`] を超えれば足さずに `false`。
    pub(crate) fn add(&mut self, flagged: bool, row: &[Option<String>]) -> bool {
        let cell = |column: usize| row.get(column).and_then(Option::as_deref);
        let value = cell(self.sum.column()).unwrap_or_default();
        let unit = self
            .sum
            .unit()
            .and_then(cell)
            .map(str::trim)
            .filter(|unit| !unit.is_empty())
            .map(String::from);
        let key = UnitKey::new(unit, currency_mark(value));
        let index = match self.groups.iter().position(|(known, _)| *known == key) {
            Some(index) => index,
            None if self.groups.len() >= UNIT_LIMIT => return false,
            None => {
                self.groups
                    .push((key, [SelectionStats::empty(), SelectionStats::empty()]));
                self.groups.len().saturating_sub(1)
            }
        };
        if let Some((_, classes)) = self.groups.get_mut(index)
            && let Some(stats) = classes.get_mut(usize::from(flagged))
        {
            stats.add(value);
        }
        true
    }

    /// 確認と完了の画面の行。単位ごとに 1 行で、正常と要確認のうち行のある区分を並べる。
    #[must_use]
    pub fn lines(&self, language: Language) -> Vec<String> {
        self.groups
            .iter()
            .map(|(key, classes)| self.line(language, key, classes))
            .collect()
    }

    /// 単位 `key` の 1 行。
    fn line(&self, language: Language, key: &UnitKey, classes: &[SelectionStats; 2]) -> String {
        let [passed, flagged] = classes;
        let parts: Vec<String> = [
            (
                passed,
                PaletteSumWord::Passed,
                PaletteSumWord::PassedExcluded,
            ),
            (
                flagged,
                PaletteSumWord::Flagged,
                PaletteSumWord::FlaggedExcluded,
            ),
        ]
        .into_iter()
        .filter_map(|(stats, plain, excluded)| class_part(language, *stats, [plain, excluded]))
        .collect();
        let shown = match parts.as_slice() {
            [first, second] => fill(language, PaletteSumWord::Both, &[first, second]),
            [only] => only.clone(),
            _ => String::new(),
        };
        match self.unit_text(language, key) {
            Some(unit) => fill(
                language,
                PaletteSumWord::Line,
                &[&self.label, &unit, &shown],
            ),
            None => fill(language, PaletteSumWord::LineBare, &[&self.label, &shown]),
        }
    }

    /// 単位の見え。`by` があれば値か「単位なし」に印を添え、無ければ印だけ（印なしは `None`）。
    fn unit_text(&self, language: Language, key: &UnitKey) -> Option<String> {
        let symbol = key.mark().symbol();
        let value = match (self.sum.unit(), key.unit()) {
            (None, _) => None,
            (Some(_), Some(unit)) => Some(String::from(unit)),
            (Some(_), None) => Some(fill(language, PaletteSumWord::NoUnit, &[])),
        };
        match (value, key.mark()) {
            (Some(value), CurrencyMark::Unmarked) => Some(value),
            (Some(value), CurrencyMark::Yen | CurrencyMark::Dollar) => Some(fill(
                language,
                PaletteSumWord::UnitMarked,
                &[&value, symbol],
            )),
            (None, CurrencyMark::Unmarked) => None,
            (None, CurrencyMark::Yen | CurrencyMark::Dollar) => Some(String::from(symbol)),
        }
    }
}

/// 1 つの区分の見え（合計・集計した件数・除外した件数）。その区分に行が無ければ `None`。
fn class_part(
    language: Language,
    stats: SelectionStats,
    [plain, excluded]: [PaletteSumWord; 2],
) -> Option<String> {
    let left_out = stats.empties().saturating_add(stats.not_numbers());
    if stats.numbers() == 0 && left_out == 0 {
        return None;
    }
    let total = stats.sum().map_or_else(
        || fill(language, PaletteSumWord::Uncountable, &[]),
        decimal_status,
    );
    let summed = group_digits(stats.numbers());
    Some(if left_out == 0 {
        fill(language, plain, &[&total, &summed])
    } else {
        fill(
            language,
            excluded,
            &[&total, &summed, &group_digits(left_out)],
        )
    })
}

/// 集計の文 `word` を `arguments` で埋める。
fn fill(language: Language, word: PaletteSumWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Palette(PaletteWord::Sum(word)), arguments)
}

/// 合計を数えた区分の行数（集計した件数と除外した件数の和）。
#[must_use]
pub fn class_rows(stats: SelectionStats) -> u64 {
    stats
        .numbers()
        .saturating_add(stats.empties())
        .saturating_add(stats.not_numbers())
}
