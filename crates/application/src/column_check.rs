//! 列の規則を指定し、同じ規則で絞り込みと現在行の理由を出す（FR-027）。
use alloc::string::String;
use core::num::NonZeroUsize;
use nene_ledger_core::{
    cell_fault::CellFault, cell_rules::CellRules, character_set::CharacterSet, column_id::ColumnId,
    comparison::Comparison, filter::Filter, filter_condition::FilterCondition,
    filter_test::FilterTest, language::Language, palette_word::PaletteWord,
    validation_word::ValidationWord, word::Word, wording,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ColumnCheck {
    pub column: usize,
    pub name: Option<String>,
    pub rules: CellRules,
}

impl ColumnCheck {
    pub(crate) fn parse(clause: &str, cp932: Option<&crate::cp932::Cp932>) -> Option<Self> {
        let clause = clause.strip_prefix("check ")?;
        let mut input = clause.split_ascii_whitespace();
        let number = input.next()?;
        let column = number.parse::<usize>().ok()?.checked_sub(1)?;
        let tail = clause
            .trim_ascii_start()
            .strip_prefix(number)?
            .trim_ascii_start();
        let (name, rest) = match tail.strip_prefix("name=") {
            Some(text) => {
                let (expected, rules) = parse_name(text)?;
                (Some(expected), rules)
            }
            None => (None, clause.trim_ascii_start().strip_prefix(number)?),
        };
        let (args, choices) = match rest.split_once(" one-of=") {
            Some((head, items)) => (
                head,
                Some(alloc::sync::Arc::new(crate::column_values::choices(items)?)),
            ),
            None => (rest, None),
        };
        let mut rules = CellRules {
            required: false,
            digits: None,
            no_outer_space: false,
            no_half_kana: false,
            forbidden_emoji: None,
            characters: CharacterSet::Unrestricted,
            choices,
            reading: Comparison::Text,
            pattern: None,
            repeated: None,
            max_chars: None,
            max_width: None,
        };
        set_rules(
            &mut rules,
            args.split_ascii_whitespace(),
            cp932,
            name.is_some(),
        )?;
        Some(Self {
            column,
            name,
            rules,
        })
    }

    pub(crate) fn filter(self) -> Filter {
        Filter::Condition(FilterCondition {
            column: ColumnId::Source(self.column),
            comparison: Comparison::Text,
            test: FilterTest::Invalid(self.rules),
        })
    }

    /// 未取得・途中までの行を未判定にし、確定した編集または表示用の記号にする前の値で判定する。
    pub(crate) fn current(
        &self,
        row: &crate::view_row::ViewRow,
        edited: Option<&nene_ledger_core::cell_value::CellValue>,
        cut: bool,
    ) -> Option<Result<(), CellFault>> {
        use nene_ledger_core::cell_value::CellValue;
        let value = match edited {
            Some(CellValue::Text(value)) => Some(value.as_str()),
            Some(CellValue::Absent) => None,
            None if cut || !row.values().holds(self.column) => return None,
            None => row.values().get(self.column),
        };
        Some(self.rules.fault(value).map_or(Ok(()), Err))
    }

    pub(crate) fn reason(language: Language, result: Result<(), CellFault>) -> String {
        let limit = |key, n: usize| {
            wording::fill(
                language,
                Word::Palette(PaletteWord::Validation(key)),
                &[&alloc::format!("{n}")],
            )
        };
        let key = match result {
            Ok(()) => ValidationWord::Corrected,
            Err(CellFault::Missing) => ValidationWord::Missing,
            Err(CellFault::Blank) => ValidationWord::Blank,
            Err(CellFault::OuterSpace) => ValidationWord::Space,
            Err(CellFault::NotDigits) => ValidationWord::Number,
            Err(CellFault::OutsideJis0201(ch) | CellFault::OutsideCp932(ch)) => {
                let key = if matches!(result, Err(CellFault::OutsideCp932(_))) {
                    ValidationWord::OutsideCp932
                } else {
                    ValidationWord::OutsideJis0201
                };
                return wording::fill(
                    language,
                    Word::Palette(PaletteWord::Validation(key)),
                    &[&alloc::format!("{:04X}", u32::from(ch))],
                );
            }
            Err(CellFault::NotListed) => ValidationWord::NotListed,
            Err(CellFault::Duplicate) => ValidationWord::Duplicate,
            Err(CellFault::UnreadableNumber) => ValidationWord::UnreadableNumber,
            Err(CellFault::UnreadableDate) => ValidationWord::UnreadableDate,
            Err(CellFault::Pattern) => ValidationWord::Pattern,
            Err(CellFault::Emoji) => ValidationWord::Emoji,
            Err(CellFault::HalfKana) => ValidationWord::HalfKana,
            Err(CellFault::Characters(n)) => return limit(ValidationWord::Characters, n),
            Err(CellFault::Width(n)) => return limit(ValidationWord::Width, n),
            Err(CellFault::Digits(n)) => return limit(ValidationWord::Length, n),
        };
        String::from(label(language, key))
    }
}

pub(crate) fn parse_name(text: &str) -> Option<(String, &str)> {
    let (name, rest) = if let Some(mut part) = text.strip_prefix('"') {
        let mut label = String::new();
        loop {
            let (head, tail) = part.split_once('"')?;
            label.push_str(head);
            let Some(next) = tail.strip_prefix('"') else {
                break (label, tail);
            };
            label.push('"');
            part = next;
        }
    } else {
        let label = text.split_ascii_whitespace().next()?;
        (!label.contains('"')).then_some(())?;
        (String::from(label), text.strip_prefix(label)?)
    };
    (!name.is_empty()
        && name.len() <= 4096
        && !name.chars().any(char::is_control)
        && (rest.is_empty() || rest.starts_with(|c: char| c.is_ascii_whitespace())))
    .then_some((name, rest))
}

fn set_rules<'a>(
    rules: &mut CellRules,
    parts: impl Iterator<Item = &'a str>,
    cp932: Option<&crate::cp932::Cp932>,
    named: bool,
) -> Option<()> {
    let mut specified = named || rules.choices.is_some();
    for arg in parts {
        match arg {
            "num" | "date" if rules.reading == Comparison::Text => {
                rules.reading = crate::row_query::method(arg)?;
            }
            "unique" if rules.repeated.is_none() => {
                rules.repeated = Some(alloc::sync::Arc::new(
                    nene_ledger_core::repeated_values::RepeatedValues::empty(),
                ));
            }
            "required" if !rules.required => rules.required = true,
            "trim" if !rules.no_outer_space => rules.no_outer_space = true,
            "jis0201" | "cp932" => set_charset(rules, arg, cp932)?,
            "no-emoji" => forbid_emoji(rules)?,
            "no-half-kana" if !rules.no_half_kana => rules.no_half_kana = true,
            value => set_value(rules, value)?,
        }
        specified = true;
    }
    specified.then_some(())
}

fn set_charset(
    rules: &mut CellRules,
    name: &str,
    cp932: Option<&crate::cp932::Cp932>,
) -> Option<()> {
    (rules.characters == CharacterSet::Unrestricted).then_some(())?;
    rules.characters = if name == "cp932" {
        cp932?.characters()
    } else {
        CharacterSet::Jis0201
    };
    Some(())
}

fn forbid_emoji(rules: &mut CellRules) -> Option<()> {
    rules.forbidden_emoji.is_none().then_some(())?;
    let query = CellRules::emoji_query();
    (!query.is_broken()).then_some(())?;
    rules.forbidden_emoji = Some(alloc::sync::Arc::new(query));
    Some(())
}

fn set_value(rules: &mut CellRules, value: &str) -> Option<()> {
    let (name, digits) = value.split_once('=')?;
    if name == "regex" {
        use nene_ledger_core::{find_options::FindOptions, find_query::FindQuery};
        (rules.pattern.is_none() && !digits.is_empty()).then_some(())?;
        let query = FindQuery::new(digits, FindOptions::standard().toggled_regex());
        (!query.is_broken()).then_some(())?;
        rules.pattern = Some(alloc::sync::Arc::new(query));
        return Some(());
    }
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
    fn column_check_only_marks_available_raw_values_and_completed_edits() {
        use crate::{cell_row::CellRow, view_row::ViewRow};
        use nene_ledger_core::{cell_fault::CellFault, cell_value::CellValue};
        let check = super::ColumnCheck::parse("check 2 required trim", None).unwrap();
        let row = ViewRow::new(0, &["a", "\tvalue"]);
        assert_eq!(
            check.current(&row, None, false),
            Some(Err(CellFault::OuterSpace))
        );
        assert_eq!(check.current(&row, None, true), None);
        let fixed = CellValue::Text(alloc::string::String::from("value"));
        assert_eq!(check.current(&row, Some(&fixed), true), Some(Ok(())));
        let partial = ViewRow::from_values(
            0,
            CellRow::new(&["a"]).holding(2, core::slice::from_ref(&(0..1))),
        );
        assert_eq!(check.current(&partial, None, false), None);
        let missing = ViewRow::new(0, &["a"]);
        assert_eq!(
            check.current(&missing, None, false),
            Some(Err(CellFault::Missing))
        );
    }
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
            "1 jis0201 jis0201",
            "1 one-of=",
            "1 one-of=a,,b",
            "1 one-of=a,a",
            "1 one-of=a,",
            r#"1 one-of="abc"#,
            "1 num num",
            "1 date num",
            "1 num date",
            "1 regex=",
            "1 regex=(",
            "1 regex=x regex=y",
            "1 max-chars=+1",
            "1 max-width=９",
            "1 trim; check 1 required",
            "1 trim; check 3 required",
        ] {
            assert!(
                RowQuery::parse(&alloc::format!(":check {clause}"), 2).is_none(),
                "{clause}"
            );
        }
        assert!(RowQuery::parse(":sort 1 text asc; check 2 digits=4 trim", 2).is_some());
    }
}
