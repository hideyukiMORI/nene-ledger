//! 列の分割と結合と、式で列を作る段の仕事（ADR 0037・ADR 0046）。

use alloc::string::{String, ToString};
use nene_ledger_core::formula_function::FormulaFunction;

use nene_ledger_core::language::Language;
use nene_ledger_core::palette_columns_word::PaletteColumnsWord;
use nene_ledger_core::palette_formula_word::PaletteFormulaWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::split_kind::SplitKind;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::formula_place::FormulaPlace;

/// 列の分割と結合の段の仕事。欄に打った文字列を、分割なら分け方（種類は `SplitKind`）、結合ならつなぐ区切りとして読む。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColumnTask {
    /// カーソルの列を分ける。
    Split(SplitKind),
    /// 選んだ続いた列をつなぐ。
    Join,
    /// 式の結果を、カーソルの列のすぐ右の新しい列か、式で作った列そのものに書く（欄に打った文字列は式・ADR 0046）。
    Formula(FormulaPlace),
}

impl ColumnTask {
    /// Tab で替えた仕事。分割は分け方の種類を次へ、式は書く先を替え、結合はそのまま。
    #[must_use]
    pub const fn turned(self) -> Self {
        match self {
            Self::Split(kind) => Self::Split(kind.next()),
            Self::Join => Self::Join,
            Self::Formula(place) => Self::Formula(place.turned()),
        }
    }

    /// 言語 `language` での、欄が空のときの案内。
    #[must_use]
    pub const fn placeholder(self, language: Language) -> &'static str {
        wording::text(
            language,
            match self {
                Self::Split(SplitKind::Literal) => word(PaletteColumnsWord::SplitLiteral),
                Self::Split(SplitKind::Pattern) => word(PaletteColumnsWord::SplitPattern),
                Self::Split(SplitKind::Widths) => word(PaletteColumnsWord::SplitWidths),
                Self::Join => word(PaletteColumnsWord::Join),
                Self::Formula(_) => formula(PaletteFormulaWord::Field),
            },
        )
    }

    /// 言語 `language` での、欄の下の案内の行。分割は、今の分け方の名前を添える。
    #[must_use]
    pub fn hint(self, language: Language) -> String {
        match self {
            Self::Split(kind) => wording::fill(
                language,
                word(PaletteColumnsWord::SplitHint),
                &[wording::text(language, Word::Split(kind))],
            ),
            Self::Join => String::from(wording::text(language, word(PaletteColumnsWord::JoinHint))),
            Self::Formula(place) => String::from(wording::text(
                language,
                formula(match place {
                    FormulaPlace::Right => PaletteFormulaWord::Hint,
                    FormulaPlace::Rewrite => PaletteFormulaWord::RewriteHint,
                    FormulaPlace::Beside => PaletteFormulaWord::BesideHint,
                }),
            )),
        }
    }

    /// 言語 `language` での、見本の行が無いときに候補の所に出す 1 行。
    #[must_use]
    pub const fn empty_note(self, language: Language) -> &'static str {
        wording::text(
            language,
            match self {
                Self::Split(_) => word(PaletteColumnsWord::SplitEmpty),
                Self::Join => word(PaletteColumnsWord::JoinEmpty),
                Self::Formula(_) => formula(PaletteFormulaWord::Empty),
            },
        )
    }
}

/// 列の分割と結合の段の語 `word` を、文言の表の語にする。
const fn word(word: PaletteColumnsWord) -> Word {
    Word::Palette(PaletteWord::Columns(word))
}

/// 式で列を作る段の語 `word` を、文言の表の語にする。
const fn formula(word: PaletteFormulaWord) -> Word {
    Word::Palette(PaletteWord::Formula(word))
}

/// 関数名は式のまま、引数の意味と語順は表示言語に合わせる。
pub(crate) fn argument_hint(language: Language, function: FormulaFunction, at: usize) -> String {
    use FormulaFunction as F;
    use PaletteFormulaWord as W;
    let meaning = match function {
        F::If => match at {
            1 => W::Condition,
            2 => W::WhenTrue,
            _ => W::WhenFalse,
        },
        F::And | F::Or | F::Not => W::Condition,
        F::Round | F::RoundUp | F::RoundDown => {
            if at == 1 {
                W::Number
            } else {
                W::Digits
            }
        }
        F::Nz => {
            if at == 1 {
                W::Value
            } else {
                W::Fallback
            }
        }
        F::Left => {
            if at == 1 {
                W::TextValue
            } else {
                W::Characters
            }
        }
    };
    let label = wording::text(language, formula(meaning));
    wording::fill(
        language,
        formula(W::Argument),
        &[function.name(), &at.to_string(), label],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formula_argument_hints_cover_each_language_and_function() {
        for language in Language::ALL {
            for function in FormulaFunction::ALL {
                let hint = argument_hint(language, function, 1);
                assert!(hint.contains(function.name()) && hint.contains('1'));
                assert!(!hint.contains('{'));
            }
        }
        assert_eq!(
            argument_hint(Language::Japanese, FormulaFunction::If, 3),
            "IF · 第3引数 · 偽のときの値"
        );
        assert_eq!(
            argument_hint(Language::English, FormulaFunction::Nz, 2),
            "NZ · Argument 2 · Value if blank (optional)"
        );
    }
}
