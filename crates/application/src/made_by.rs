//! 結果の作り方：表に当てた手順と、式で作った列（ADR 0054 の決定 9・追記 #1410）。実行の記録の項目と、記録を書く前の
//! 確認の画面の行を作る。セルの値とフォルダの道筋は持たない。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_split_word::PaletteSplitWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::applied_recipe::AppliedRecipe;
use crate::run_record::Entry;

/// 表に当てた手順（と、当てた後に表の中身か検査の条件が変わったか）と、式で作った列の名前と式（作った順）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MadeBy {
    recipe: Option<(AppliedRecipe, bool)>,
    formulas: Vec<(String, String)>,
}

impl MadeBy {
    /// 手順も式の列も無い。
    #[must_use]
    pub const fn none() -> Self {
        Self {
            recipe: None,
            formulas: Vec::new(),
        }
    }

    /// 当てた手順 `recipe`（当てた後に変わったか）と、式で作った列の名前と式 `formulas`（作った順）。
    #[must_use]
    pub const fn new(
        recipe: Option<(AppliedRecipe, bool)>,
        formulas: Vec<(String, String)>,
    ) -> Self {
        Self { recipe, formulas }
    }

    /// 手順も式の列も無いか（記録の版と項目を今までと同じにする）。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.recipe.is_none() && self.formulas.is_empty()
    }

    /// 記録の項目。手順は `recipe_name`（名前だけ）・`recipe_version`・`recipe_sha256`・`recipe_changed_after`
    /// （`yes`・`no`）、式の列は `formula[作った順の番号:列の名前]` に式。番号が頭にあるので、名前に `:`・`]`・`=`・
    /// カンマがあっても、同じ名前の列が 2 つあっても項目は重ならない。
    #[must_use]
    pub fn entries(&self) -> Vec<Entry> {
        let mut entries = Vec::new();
        if let Some((recipe, changed)) = &self.recipe {
            let changed = if *changed { "yes" } else { "no" };
            entries.extend(
                [
                    ("recipe_name", recipe.name()),
                    ("recipe_version", recipe.version()),
                    ("recipe_sha256", recipe.sha256()),
                    ("recipe_changed_after", changed),
                ]
                .map(|(key, value)| (String::from(key), String::from(value))),
            );
        }
        for (number, (name, text)) in (1_u32..=u32::MAX).zip(&self.formulas) {
            entries.push((alloc::format!("formula[{number}:{name}]"), text.clone()));
        }
        entries
    }

    /// 確認の画面の行（記録する手順の名前と、式の列ごとの名前と式）。折り返す前の 1 行ずつ。
    #[must_use]
    pub fn confirm_lines(&self, language: Language) -> Vec<String> {
        let fill = |word, arguments: &[&str]| {
            wording::fill(language, Word::Palette(PaletteWord::Split(word)), arguments)
        };
        let mut lines = Vec::new();
        if let Some((recipe, _)) = &self.recipe {
            lines.push(fill(PaletteSplitWord::RecordRecipe, &[recipe.name()]));
        }
        lines.extend(
            self.formulas
                .iter()
                .map(|(name, text)| fill(PaletteSplitWord::RecordFormula, &[name, text])),
        );
        lines
    }
}
