//! グループ集計の結果を操作の一覧の箱に並べる行（ADR 0055 の決定 2 の 5）。1 つの組は 1 つの項目で、箱の幅で折った
//! 続きの行を持つ。↑ ↓ は項目の頭の行だけを選ぶ。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::group_key::GroupKey;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_group_word::PaletteGroupWord;
use nene_ledger_core::palette_sum_word::PaletteSumWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::group_entry::GroupEntry;
use crate::group_tally::GroupTally;
use crate::run_comparison::wrapped;
use crate::run_record::CONTINUED;
use crate::status_line::{decimal_status, group_digits};
use crate::sum_tally::SumTally;

/// 範囲の事実：絞り込み中か（表示中の行だけを数えたか）と、表の全部の行の数。
pub type GroupScope = (bool, u64);

/// 箱の行と、項目の頭の行の番目。書き出す先の名前 `export` があり組があれば、範囲の行の次に書き出しの項目を置き、
/// その後に組を表に初めて出た順に置く。対象の行が無ければ、その旨の行だけで項目は無い。
#[must_use]
pub fn lines(
    tally: &GroupTally,
    language: Language,
    (filtered, total): GroupScope,
    export: Option<&str>,
) -> (Vec<String>, Vec<usize>) {
    let scope = word(
        language,
        if filtered {
            PaletteGroupWord::ScopeShown
        } else {
            PaletteGroupWord::ScopeAll
        },
        &[],
    );
    let counts = [tally.rows(), total].map(group_digits);
    let groups = group_digits(u64::try_from(tally.groups().len()).unwrap_or(u64::MAX));
    let mut lines = wrapped(&word(
        language,
        PaletteGroupWord::Scope,
        &[&scope, &counts[0], &counts[1], &groups],
    ));
    for sum in tally
        .command()
        .sums()
        .iter()
        .filter(|sum| !sum.rules().is_empty())
    {
        let rule = wording::fill(
            language,
            Word::Palette(PaletteWord::Sum(PaletteSumWord::Rule)),
            &[&tally.label(sum.column()), &sum.rules().text()],
        );
        lines.extend(wrapped(&rule));
    }
    let mut starts = Vec::new();
    if tally.groups().is_empty() {
        lines.push(word(language, PaletteGroupWord::NoRows, &[]));
        return (lines, starts);
    }
    if let Some(name) = export {
        starts.push(lines.len());
        lines.extend(wrapped(&word(language, PaletteGroupWord::Export, &[name])));
    }
    for entry in tally.groups() {
        starts.push(lines.len());
        lines.extend(entry_lines(entry, language));
    }
    (lines, starts)
}

/// 組の値の見え（空欄・セルが無い・日付と読めないは語で書く）。
#[must_use]
pub fn key_text(key: &GroupKey, language: Language) -> String {
    match key {
        GroupKey::Value(value) => value.clone(),
        GroupKey::Blank => word(language, PaletteGroupWord::Blank, &[]),
        GroupKey::Missing => word(language, PaletteGroupWord::Missing, &[]),
        GroupKey::Unreadable => word(language, PaletteGroupWord::Unreadable, &[]),
    }
}

/// 1 つの組の行（頭の行と、集計の列と単位ごとの続きの行）。
fn entry_lines(entry: &GroupEntry, language: Language) -> Vec<String> {
    let keys: Vec<String> = entry
        .keys()
        .iter()
        .map(|key| key_text(key, language))
        .collect();
    let head = word(
        language,
        PaletteGroupWord::Entry,
        &[&keys.join(" · "), &group_digits(entry.rows())],
    );
    let mut lines = wrapped(&head);
    for totals in entry.sums() {
        for (unit, classes) in totals.groups() {
            let [tally, _] = classes;
            let body = sum_text(tally, language);
            let line = totals.unit_line(language, unit, &body);
            lines.extend(wrapped(&alloc::format!("{CONTINUED}{line}")));
        }
    }
    lines
}

/// 1 つの単位の集計（合計・平均・使った件数・ゼロ・除外の内訳）。
fn sum_text(tally: &SumTally, language: Language) -> String {
    let (shape, blank) = if tally.zeroes_blanks() {
        (PaletteGroupWord::SumZeroed, tally.blank_zeros())
    } else {
        (PaletteGroupWord::Sum, tally.blanks())
    };
    let uncountable = || {
        wording::fill(
            language,
            Word::Palette(PaletteWord::Sum(PaletteSumWord::Uncountable)),
            &[],
        )
    };
    let total = tally.total().map_or_else(uncountable, decimal_status);
    let average = match tally.average_shown() {
        crate::sum_average::SumAverage::Value(average) => decimal_status(average),
        crate::sum_average::SumAverage::Uncountable => uncountable(),
        crate::sum_average::SumAverage::NoRows => word(language, PaletteGroupWord::NoAverage, &[]),
    };
    let counts = [
        tally.used(),
        tally.zeros(),
        blank,
        tally.unmeasured(),
        tally.not_numbers(),
    ]
    .map(group_digits);
    let [used, zeros, blanks, unmeasured, unreadable] = &counts;
    word(
        language,
        shape,
        &[
            &total, &average, used, zeros, blanks, unmeasured, unreadable,
        ],
    )
}

/// グループ集計の語を埋めた文。
#[must_use]
pub fn word(language: Language, word: PaletteGroupWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Palette(PaletteWord::Group(word)), arguments)
}
