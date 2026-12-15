//! 列の規則を指定し、同じ規則で絞り込みと現在行の理由を出す（FR-027）。
use alloc::string::String;
use core::num::NonZeroUsize;
use nene_ledger_core::{
    cell_fault::CellFault, cell_rules::CellRules, column_id::ColumnId, comparison::Comparison,
    filter::Filter, filter_condition::FilterCondition, filter_test::FilterTest, language::Language,
    palette_word::PaletteWord, validation_word::ValidationWord, word::Word, wording,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ColumnCheck {
    pub column: usize,
    pub rules: CellRules,
}

impl ColumnCheck {
    pub(crate) fn parse(clause: &str) -> Option<Self> {
        let mut parts = clause.strip_prefix("check ")?.split_ascii_whitespace();
        let column = parts.next()?.parse::<usize>().ok()?.checked_sub(1)?;
        let mut rules = CellRules {
            required: false,
            digits: None,
            no_outer_space: false,
            no_half_kana: false,
            max_chars: None,
            max_width: None,
        };
        let mut specified = false;
        for arg in parts {
            match arg {
                "required" if !rules.required => rules.required = true,
                "trim" if !rules.no_outer_space => rules.no_outer_space = true,
                "no-half-kana" if !rules.no_half_kana => rules.no_half_kana = true,
                value => set_limit(&mut rules, value)?,
            }
            specified = true;
        }
        specified.then_some(Self { column, rules })
    }

    pub(crate) fn filter(self) -> Filter {
        Filter::Condition(FilterCondition {
            column: ColumnId::Source(self.column),
            comparison: Comparison::Text,
            test: FilterTest::Invalid(self.rules),
        })
    }

    pub(crate) fn reason(self, language: Language, cell: Option<&str>) -> String {
        let limit = |key, n: usize| {
            wording::fill(
                language,
                Word::Palette(PaletteWord::Validation(key)),
                &[&alloc::format!("{n}")],
            )
        };
        let key = match self.rules.fault(cell) {
            None => ValidationWord::Corrected,
            Some(CellFault::Missing) => ValidationWord::Missing,
            Some(CellFault::Blank) => ValidationWord::Blank,
            Some(CellFault::OuterSpace) => ValidationWord::Space,
            Some(CellFault::NotDigits) => ValidationWord::Number,
            Some(CellFault::HalfKana) => ValidationWord::HalfKana,
            Some(CellFault::Characters(n)) => return limit(ValidationWord::Characters, n),
            Some(CellFault::Width(n)) => return limit(ValidationWord::Width, n),
            Some(CellFault::Digits(n)) => return limit(ValidationWord::Length, n),
        };
        String::from(label(language, key))
    }
}

fn set_limit(rules: &mut CellRules, value: &str) -> Option<()> {
    let (name, digits) = value.split_once('=')?;
    let limit = match name {
        "digits" => &mut rules.digits,
        "max-chars" => &mut rules.max_chars,
        "max-width" => &mut rules.max_width,
        _ => return None,
    };
    (limit.is_none() && digits.bytes().all(|b| b.is_ascii_digit())).then_some(())?;
    *limit = Some(digits.parse::<NonZeroUsize>().ok()?);
    Some(())
}

pub(crate) fn label(language: Language, key: ValidationWord) -> &'static str {
    wording::text(language, Word::Palette(PaletteWord::Validation(key)))
}

#[cfg(test)]
mod tests {
    use crate::row_query::RowQuery;
    #[test]
    fn column_check_rejects_incomplete_duplicate_and_unknown_rules() {
        for clause in [
            "0 required",
            "3 trim",
            "1",
            "1 digits=0",
            "1 digits=-1",
            "1 digits=３",
            "1 trim trim",
            "1 digits=3 digits=4",
            "1 required unknown",
            "1 max-chars=0",
            "1 max-width=-1",
            "1 max-width=1 max-width=2",
            "1 no-half-kana no-half-kana",
            "1 max-chars=+1",
            "1 max-width=９",
            "1 trim; check 2 required",
        ] {
            assert!(
                RowQuery::parse(&alloc::format!(":check {clause}"), 2).is_none(),
                "{clause}"
            );
        }
        assert!(RowQuery::parse(":sort 1 text asc; check 2 digits=4 trim", 2).is_some());
    }
}
