//! 構造検査の表示文言（ADR 0038）。

use crate::status_line::group_digits;
use crate::structure_check::StructureCheck;
use alloc::string::String;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_structure_word::PaletteStructureWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::structure_problem::StructureProblem;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 構造の問題の一覧の語 `word` を、文言の表の語にする。
const fn word(word: PaletteStructureWord) -> Word {
    Word::Palette(PaletteWord::Structure(word))
}

/// 言語 `language` での、問題の種類の名前。
#[must_use]
pub const fn problem_name(language: Language, kind: StructureProblem) -> &'static str {
    wording::text(
        language,
        word(match kind {
            StructureProblem::Columns => PaletteStructureWord::Columns,
            StructureProblem::UnclosedQuote => PaletteStructureWord::UnclosedQuote,
            StructureProblem::InvalidEncoding => PaletteStructureWord::InvalidEncoding,
            StructureProblem::TrailingQuote => PaletteStructureWord::TrailingQuote,
        }),
    )
}

/// 言語 `language` での一覧の案内。問題0件は全体を検査した場合だけ言う。
#[must_use]
pub fn check_message(language: Language, check: StructureCheck) -> String {
    let fixed = match check {
        StructureCheck::Unasked => PaletteStructureWord::Unasked,
        StructureCheck::Counting => PaletteStructureWord::Counting,
        StructureCheck::Stale => PaletteStructureWord::Stale,
        StructureCheck::Failed => PaletteStructureWord::Failed,
        StructureCheck::Edited => PaletteStructureWord::Edited,
        StructureCheck::Counted(counts) => return counted_message(language, counts),
    };
    String::from(wording::text(language, word(fixed)))
}

/// 完了した検査の範囲を明示し、未検査を問題なしと取り違えない。
fn counted_message(language: Language, counts: crate::structure_counts::StructureCounts) -> String {
    let skipped = group_digits(counts.skipped());
    let (shown, arguments): (PaletteStructureWord, &[&str]) =
        match (counts.columns_unknown(), counts.skipped() > 0) {
            (true, true) => (PaletteStructureWord::PartialUnknownSkipped, &[&skipped]),
            (true, false) => (PaletteStructureWord::PartialUnknown, &[]),
            (false, true) => (PaletteStructureWord::PartialLong, &[&skipped]),
            (false, false) if counts.total() == 0 => (PaletteStructureWord::NoProblems, &[]),
            (false, false) => (PaletteStructureWord::Keys, &[]),
        };
    wording::fill(language, word(shown), arguments)
}

/// 一覧に並べる、件数がゼロでない問題の種類。
#[must_use]
pub fn problem_items(check: StructureCheck) -> alloc::vec::Vec<crate::palette_item::PaletteItem> {
    let StructureCheck::Counted(counts) = check else {
        return alloc::vec::Vec::new();
    };
    StructureProblem::ALL
        .into_iter()
        .filter_map(|kind| {
            let count = counts.count(kind);
            (count > 0).then_some(crate::palette_item::PaletteItem::Problem(kind, count))
        })
        .collect()
}
