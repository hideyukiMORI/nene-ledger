//! 列見出しからの問い合わせ。描画と当たり判定は同じ幅を使う。
use crate::column_check::label;
use crate::summary_menu::Mode;
use crate::text_condition::TextCondition;
use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::language::Language;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::validation_word::ValidationWord;

pub(crate) fn button_left(rect: PixelRect, metrics: GlyphMetrics) -> Option<u32> {
    let width = rect.size().width();
    // 幅変更用に右端 4px、見出し選択用に左端を残す。短い見出しでも矢印を出す。
    let button = metrics.px(28).min(width / 2 + metrics.px(3));
    (button >= metrics.px(14)).then(|| {
        rect.origin()
            .x()
            .saturating_add(width.saturating_sub(button))
    })
}

use nene_ledger_core::column_menu_word::ColumnMenuWord as MenuWord;

pub(crate) fn message(language: Language, key: MenuWord) -> &'static str {
    use nene_ledger_core::{palette_word::PaletteWord, word::Word, wording};
    wording::text(language, Word::Palette(PaletteWord::ColumnMenu(key)))
}

pub(crate) fn prompt(language: Language) -> &'static str {
    message(language, MenuWord::Prompt)
}

fn condition_label(condition: TextCondition, language: Language) -> String {
    let contains = message(language, MenuWord::Contains);
    let equal = message(language, MenuWord::Equal);
    match condition {
        TextCondition::Contains => alloc::format!("…   {contains}"),
        TextCondition::Equal => alloc::format!("=   {equal}"),
    }
}

fn choices(language: Language, value: &str) -> Vec<String> {
    let text = message(language, MenuWord::Text);
    let number = message(language, MenuWord::Number);
    let empty = message(language, MenuWord::Empty);
    let clear = message(language, MenuWord::Clear);
    let select = message(language, MenuWord::Select);
    let clear_column = message(language, MenuWord::ClearColumn);
    if value.is_empty() {
        return alloc::vec![
            alloc::format!("{select}   ›"),
            alloc::format!("{}   ›", condition_label(TextCondition::Contains, language)),
            alloc::format!("{}   ›", condition_label(TextCondition::Equal, language)),
            alloc::format!("↑   {text}    A → Z"),
            alloc::format!("↓   {text}    Z → A"),
            alloc::format!("↑   {number}    1 → 9"),
            alloc::format!("↓   {number}    9 → 1"),
            String::from(empty),
            String::from(clear_column),
            String::from(clear),
            alloc::format!("{}   ›", message(language, MenuWord::CompareSort)),
            alloc::format!("{}   ›", label(language, ValidationWord::Check)),
            alloc::format!("{}   ›", crate::summary_menu::label(language)),
        ];
    }
    alloc::vec![
        alloc::format!(
            "{}    {value}",
            condition_label(TextCondition::Contains, language)
        ),
        alloc::format!(
            "{}    {value}",
            condition_label(TextCondition::Equal, language)
        ),
        alloc::format!("≥  {value}    {number}"),
        alloc::format!("≤  {value}    {number}")
    ]
}

fn filter_command(column: usize, operator: &str, value: &str) -> Option<String> {
    if value.is_empty() || value.contains(';') {
        return None;
    }
    Some(alloc::format!(":filter {column} {operator} {value}"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ColumnMenu {
    pub column: usize,
    pub condition: Option<TextCondition>,
    pub anchor: Option<nene_ledger_core::pixel_point::PixelPoint>,
    pub loading: bool,
    pub checking: bool,
    pub summary_visible: Option<bool>,
    pub mode: Mode,
    pub preferred: Mode,
    pub values: Option<crate::column_values::ColumnValues>,
}

pub(crate) fn count_scope(language: Language) -> &'static str {
    message(language, MenuWord::Scope)
}

fn sort_command(column: usize, index: usize) -> Option<String> {
    let suffix = [
        "text asc",
        "text desc",
        "num asc",
        "num desc",
        "date asc",
        "date desc",
    ];
    Some(alloc::format!(":sort {column} {}", suffix.get(index)?))
}

impl ColumnMenu {
    pub(crate) fn prompt(&self, language: Language) -> &'static str {
        if self.checking {
            return label(language, ValidationWord::Check);
        }
        let search = message(language, MenuWord::Search);
        let limit = message(language, MenuWord::Limit);
        if self.mode == Mode::Sort {
            return message(language, MenuWord::CompareSort);
        }
        if self.mode == Mode::Dates {
            return message(language, MenuWord::Date);
        }
        if self.mode == Mode::Numbers {
            return message(language, MenuWord::AsNumbers);
        }
        if self.summary_visible.is_some() {
            return crate::summary_menu::label(language);
        }
        match &self.values {
            Some(values) if values.overflow => limit,
            Some(_) => search,
            None => prompt(language),
        }
    }

    pub(crate) fn rows(&mut self, language: Language, query: &str) -> Vec<String> {
        if self.checking {
            return [
                ValidationWord::Required,
                ValidationWord::Digits,
                ValidationWord::Trim,
                ValidationWord::CheckKana,
                ValidationWord::Combined,
            ]
            .into_iter()
            .map(|word| String::from(label(language, word)))
            .collect();
        }
        if self.loading {
            return alloc::vec![String::from("…  Esc")];
        }
        if let Some(visible) = self.summary_visible
            && let Some(values) = self.values.as_ref()
            && let Some(stats) = values.summary.as_deref()
        {
            let mut lines = crate::summary_menu::rows(language, stats, visible);
            crate::summary_menu::append_top(language, stats, &values.ranked, &mut lines);
            return lines;
        }
        if let Some(condition) = self.condition {
            let label = condition_label(condition, language);
            let apply = message(language, MenuWord::Apply);
            return alloc::vec![if query.is_empty() {
                label
            } else {
                alloc::format!("{label}    ·    {apply}  ↵")
            }];
        }
        let Some(values) = self.values.as_mut().filter(|v| !v.overflow) else {
            return choices(language, query);
        };
        let all = message(language, MenuWord::SelectAll);
        let apply = message(language, MenuWord::Apply);
        let cancel = message(language, MenuWord::Cancel);
        let blank = message(language, MenuWord::Blank);
        values.search(query);
        let mut rows = alloc::vec![
            alloc::format!(
                "✓   {apply}    {} / {}",
                values.checked.len(),
                values.counts.values().len()
            ),
            alloc::format!("×   {cancel}"),
            alloc::format!("{all}    ({})", values.visible.len()),
        ];
        for value in &values.visible {
            let label = if value.is_empty() {
                alloc::format!("({blank})")
            } else {
                crate::summary_menu::visible_text(value)
            };
            rows.push(label);
        }
        rows
    }

    fn choose_summary(&mut self, index: usize, visible: bool) -> Option<String> {
        let values = self.values.as_mut()?;
        if self.mode == Mode::Sort {
            return sort_command(self.column, index);
        }
        match (matches!(self.mode, Mode::Numbers | Mode::Dates), index) {
            (_, 0) => self.summary_visible = Some(!visible),
            (true, 1) => self.mode = Mode::Text,
            (false, 4) => self.mode = Mode::Numbers,
            (false, 1) => return values.frequency_command(self.column, |n| n > 1),
            (false, 5) => return values.frequency_command(self.column, |n| n == 1),
            (false, 2) if values.summary.as_ref()?.blank > 0 => {
                return Some(alloc::format!(":filter {} text in +", self.column));
            }
            (false, i) => {
                return values
                    .ranked_command(self.column, i.checked_sub(crate::summary_menu::TOP_START)?);
            }
            (true, 2 | 4) => {
                let stats = values.summary.as_ref()?;
                let (method, read, failed) = if let Some(dates) = stats.dates {
                    (
                        "date",
                        dates.count,
                        stats.nonempty().saturating_sub(dates.count),
                    )
                } else {
                    let numbers = stats.numeric?;
                    ("num", numbers.numbers(), numbers.not_numbers())
                };
                let test = if index == 2 && failed > 0 {
                    "unreadable"
                } else if index == 4 && read > 0 {
                    "readable"
                } else {
                    return None;
                };
                return Some(alloc::format!(":filter {} {method} {test}", self.column));
            }
            (true, _) => return None,
        }
        self.loading = true;
        self.values = None;
        None
    }

    pub(crate) fn choose(&mut self, index: usize, query: &str) -> Option<String> {
        if self.loading {
            return None;
        }
        if self.checking {
            let rules = [
                "required",
                "digits=3",
                "trim",
                "no-half-kana",
                "required digits=3 trim",
            ];
            return Some(alloc::format!(
                ":check {} {}",
                self.column,
                rules.get(index)?
            ));
        }
        if let Some(visible) = self.summary_visible {
            return self.choose_summary(index, visible);
        }
        if let Some(values) = self.values.as_mut().filter(|v| !v.overflow) {
            if index == 0 {
                return Some(values.command(self.column));
            }
            values.toggle(index.saturating_sub(2));
            return None;
        }
        if let Some(condition) = self.condition {
            return filter_command(self.column, condition.operator(), query);
        }
        if !query.is_empty() {
            let ops = [
                TextCondition::Contains.operator(),
                TextCondition::Equal.operator(),
                "num >=",
                "num <=",
            ];
            return filter_command(self.column, ops.get(index)?, query);
        }
        self.choose_action(index)
    }

    fn choose_action(&mut self, index: usize) -> Option<String> {
        let column = self.column;
        match index {
            0 => self.loading = true,
            1 => self.condition = Some(TextCondition::Contains),
            2 => self.condition = Some(TextCondition::Equal),
            3..=6 => return sort_command(column, index.checked_sub(3)?),
            7 => return Some(alloc::format!(":filter {column} text empty")),
            8 => return Some(alloc::format!(":filter {column} clear")),
            9 => return Some(String::from(":clear")),
            11 => self.checking = true,
            10 | 12 => {
                self.mode = if index == 10 {
                    Mode::Sort
                } else {
                    self.preferred
                };
                self.summary_visible = Some(true);
                self.loading = true;
            }
            _ => return None,
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::command_palette::CommandPalette;
    use crate::row_query::RowQuery;
    use nene_ledger_core::language::Language;

    #[test]
    fn narrow_header_keeps_menu_and_resize_grip() {
        use nene_ledger_core::{
            glyph_metrics::GlyphMetrics, pixel_point::PixelPoint, pixel_rect::PixelRect,
            pixel_size::PixelSize,
        };
        let metrics = GlyphMetrics::new(12, 22, 17).with_scale(
            nene_ledger_core::display_scale::DisplayScale::of_percent(125),
        );
        let rect = PixelRect::new(PixelPoint::new(46, 0), PixelSize::new(46, 35));
        let left = super::button_left(rect, metrics).unwrap();
        assert!(left > 46 && left < 78);
        assert!(92 - left > metrics.px(4));
    }

    #[test]
    fn column_menu_sort_rates_do_not_need_a_value_list() {
        let mut scan = RowQuery::readings(1);
        for i in 0..10_001_u64 {
            assert!(scan.push(i, &[Some(alloc::format!("{i}"))]));
        }
        assert!(scan.push(10_001, &[None]));
        let result = scan.finish();
        let stats = result.column_summary().unwrap();
        assert_eq!(stats.readable, Some((10_001, 0)));
        assert!(stats.frequencies.is_none());
        let lines = crate::summary_menu::rows(Language::English, stats, true);
        check_sort_choices(&lines);
        assert!(result.into_values().unwrap().counts.values().is_empty());
    }

    fn check_sort_choices(lines: &[alloc::string::String]) {
        let choices = [
            ("↑   Text    100.0%", "text asc"),
            ("↓   Text    100.0%", "text desc"),
            ("↑   Number    100.0%", "num asc"),
            ("↓   Number    100.0%", "num desc"),
            ("↑   Date    0.0%", "date asc"),
            ("↓   Date    0.0%", "date desc"),
        ];
        for (index, (label, suffix)) in choices.into_iter().enumerate() {
            assert_eq!(lines[index], label);
            assert_eq!(
                super::sort_command(2, index),
                Some(alloc::format!(":sort 2 {suffix}"))
            );
        }
        assert!(super::sort_command(2, 6).is_none());
    }

    #[test]
    fn row_query_header_choices_combine_and_clear() {
        let mut sort = CommandPalette::column_menu(2, Language::Japanese);
        sort.click(6, 0);
        assert_eq!(sort.query(), ":sort 2 num desc");
        let sorted = RowQuery::parse(sort.query(), 2).unwrap().finish();
        let mut filter = CommandPalette::column_menu(1, Language::Japanese);
        filter.insert_text("東京");
        filter.click(1, 0);
        let combined = sorted.combined(filter.query());
        assert_eq!(combined, ":filter 1 text = 東京; sort 2 num desc");
        let results = RowQuery::parse(&combined, 2).unwrap().finish();
        assert_eq!(
            results.combined(":sort 1 text asc"),
            ":sort 1 text asc; filter 1 text = 東京"
        );
        let mut clear = CommandPalette::column_menu(1, Language::English);
        clear.click(9, 0);
        assert_eq!(clear.query(), ":clear");
    }

    #[test]
    fn column_menu_condition_first_keeps_choice_through_typing_and_erasing() {
        use crate::intent::Intent;
        for (index, label, op, partial) in
            [(1, "含む", "contains", true), (2, "完全一致", "=", false)]
        {
            let mut menu = CommandPalette::column_menu(2, Language::Japanese);
            assert!(menu.preview().get(index).unwrap().contains(label));
            menu.click(index, 0);
            menu.handle(Intent::Confirm, 0);
            assert!(menu.choosing_column_query());
            menu.insert_text("x");
            menu.handle(Intent::Erase, 0);
            menu.insert_text("Tokyo");
            assert!(menu.preview().first().unwrap().contains(label));
            menu.handle(Intent::Confirm, 0);
            assert_eq!(menu.query(), alloc::format!(":filter 2 text {op} Tokyo"));
            let query = RowQuery::parse(menu.query(), 2).unwrap();
            assert!(query.accepts("Tokyo"));
            assert_eq!(query.accepts("Tokyo Bay"), partial);
        }
    }
}
