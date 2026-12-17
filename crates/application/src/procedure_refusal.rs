//! 手順を読まない・当てない理由（ADR 0052 の決定 1・2・5）。段階の番号と理由を示し、推し量って進めない。

use alloc::string::{String, ToString};
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_procedure_fault_word::PaletteProcedureFaultWord;
use nene_ledger_core::palette_procedure_word::PaletteProcedureWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 手順を断る理由。段階の番号は 1 から（0 はファイル全体の理由）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcedureRefusal {
    step: usize,
    word: PaletteProcedureFaultWord,
    detail: String,
}

impl ProcedureRefusal {
    /// 段階 `step`（1 から）の理由 `word`（穴に入れる字 `detail`）。
    #[must_use]
    pub fn at(step: usize, word: PaletteProcedureFaultWord, detail: &str) -> Self {
        Self {
            step,
            word,
            detail: String::from(detail),
        }
    }

    /// ファイル全体の理由（識別の行・版・段階が無い・画面の状態）。
    #[must_use]
    pub fn whole(word: PaletteProcedureFaultWord, detail: &str) -> Self {
        Self::at(0, word, detail)
    }

    /// 段階の番号（1 から・ファイル全体なら 0）。
    #[must_use]
    pub const fn step(&self) -> usize {
        self.step
    }

    /// 理由の語。
    #[must_use]
    pub const fn word(&self) -> PaletteProcedureFaultWord {
        self.word
    }

    /// 手順のファイルの名前 `name` で言う、断る文（段階があれば `段階 N: 理由`）。
    #[must_use]
    pub fn sentence(&self, language: Language, name: &str) -> String {
        // ファイルの名前を言う語だけが、名前を最初の穴に取る。
        let reason = if matches!(
            self.word,
            PaletteProcedureFaultWord::NotProcedure | PaletteProcedureFaultWord::Empty
        ) {
            fault(language, self.word, &[name])
        } else if self.word == PaletteProcedureFaultWord::Version {
            fault(language, self.word, &[name, &self.detail])
        } else {
            fault(language, self.word, &[&self.detail])
        };
        if self.step == 0 {
            return reason;
        }
        fill(
            language,
            PaletteProcedureWord::Step,
            &[&self.step.to_string(), &reason],
        )
    }
}

/// 手順の段の語 `word` を、言語 `language` で引数 `arguments` を入れて引く。
#[must_use]
pub fn fill(language: Language, word: PaletteProcedureWord, arguments: &[&str]) -> String {
    wording::fill(
        language,
        Word::Palette(PaletteWord::Procedure(word)),
        arguments,
    )
}

/// 断る理由の語 `word` を、言語 `language` で引数 `arguments` を入れて引く。
#[must_use]
pub fn fault(language: Language, word: PaletteProcedureFaultWord, arguments: &[&str]) -> String {
    wording::fill(
        language,
        Word::Palette(PaletteWord::ProcedureFault(word)),
        arguments,
    )
}
