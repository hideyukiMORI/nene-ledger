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
        };
        for arg in parts {
            match arg {
                "required" if !rules.required => rules.required = true,
                "trim" if !rules.no_outer_space => rules.no_outer_space = true,
                value if rules.digits.is_none() => {
                    let n = value.strip_prefix("digits=")?;
                    n.bytes().all(|b| b.is_ascii_digit()).then_some(())?;
                    rules.digits = Some(n.parse::<NonZeroUsize>().ok()?);
                }
                _ => return None,
            }
        }
        (rules.required || rules.no_outer_space || rules.digits.is_some())
            .then_some(Self { column, rules })
    }

    pub(crate) fn filter(self) -> Filter {
        Filter::Condition(FilterCondition {
            column: ColumnId::Source(self.column),
            comparison: Comparison::Text,
            test: FilterTest::Invalid(self.rules),
        })
    }

    pub(crate) fn reason(self, language: Language, cell: Option<&str>) -> String {
        let key = match self.rules.fault(cell) {
            None => ValidationWord::Corrected,
            Some(CellFault::Missing) => ValidationWord::Missing,
            Some(CellFault::Blank) => ValidationWord::Blank,
            Some(CellFault::OuterSpace) => ValidationWord::Space,
            Some(CellFault::NotDigits) => ValidationWord::Number,
            Some(CellFault::Digits(n)) => {
                return wording::fill(
                    language,
                    Word::Palette(PaletteWord::Validation(ValidationWord::Length)),
                    &[&alloc::format!("{n}")],
                );
            }
        };
        String::from(label(language, key))
    }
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
