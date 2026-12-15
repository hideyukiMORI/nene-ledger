//! 列見出しからの問い合わせ。描画と当たり判定は同じ幅を使う。
use crate::text_condition::TextCondition;
use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::language::Language;
use nene_ledger_core::pixel_rect::PixelRect;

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

fn labels(language: Language) -> [&'static str; 5] {
    match language {
        Language::Japanese => [
            "文字順",
            "数値順",
            "空欄のみ",
            "並べ替え・絞り込みを解除",
            "絞り込む値を入力",
        ],
        Language::English => [
            "Text",
            "Number",
            "Empty cells",
            "Clear sort and filters",
            "Type a value to filter",
        ],
        Language::SimplifiedChinese => {
            ["文本", "数值", "空白单元格", "清除排序和筛选", "输入筛选值"]
        }
        Language::TraditionalChinese => {
            ["文字", "數值", "空白儲存格", "清除排序與篩選", "輸入篩選值"]
        }
        Language::Korean => [
            "텍스트",
            "숫자",
            "빈 셀",
            "정렬 및 필터 해제",
            "필터 값 입력",
        ],
        Language::Spanish => [
            "Texto",
            "Número",
            "Celdas vacías",
            "Quitar orden y filtros",
            "Escribe un valor para filtrar",
        ],
    }
}

pub(crate) fn prompt(language: Language) -> &'static str {
    let [_, _, _, _, prompt] = labels(language);
    prompt
}

fn condition_label(condition: TextCondition, language: Language) -> String {
    let [_, _, _, _, _, contains, equal, _, _, _] = words(language);
    match condition {
        TextCondition::Contains => alloc::format!("…   {contains}"),
        TextCondition::Equal => alloc::format!("=   {equal}"),
    }
}

fn choices(language: Language, value: &str) -> Vec<String> {
    let [text, number, empty, clear, _] = labels(language);
    let [select, _, _, _, _, _, _, clear_column, _, _] = words(language);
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
    pub summary_visible: Option<bool>,
    pub values: Option<crate::column_values::ColumnValues>,
}

const JAPANESE: [&str; 10] = [
    "値を選択",
    "値を検索",
    "すべて選択",
    "適用",
    "キャンセル",
    "含む",
    "完全一致",
    "この列の絞り込みを解除",
    "空欄",
    "候補が多いか長すぎます。条件を入力",
];
const ENGLISH: [&str; 10] = [
    "Select values",
    "Search values",
    "Select all",
    "Apply",
    "Cancel",
    "contains",
    "equals",
    "Clear column filter",
    "Blank",
    "Too many or long values. Type a condition",
];
const SIMPLIFIEDCHINESE: [&str; 10] = [
    "选择值",
    "搜索值",
    "全选",
    "应用",
    "取消",
    "包含",
    "完全匹配",
    "清除此列筛选",
    "空白",
    "值太多或过长。请输入条件",
];
const TRADITIONALCHINESE: [&str; 10] = [
    "選取值",
    "搜尋值",
    "全選",
    "套用",
    "取消",
    "包含",
    "完全符合",
    "清除此欄篩選",
    "空白",
    "值太多或過長。請輸入條件",
];
const KOREAN: [&str; 10] = [
    "값 선택",
    "값 검색",
    "모두 선택",
    "적용",
    "취소",
    "포함",
    "일치",
    "이 열 필터 해제",
    "빈 셀",
    "값이 많거나 깁니다. 조건 입력",
];
const SPANISH: [&str; 10] = [
    "Seleccionar valores",
    "Buscar valores",
    "Seleccionar todo",
    "Aplicar",
    "Cancelar",
    "contiene",
    "igual a",
    "Quitar filtro de columna",
    "Vacío",
    "Valores largos o numerosos. Escriba condición",
];
pub(crate) fn count_scope(language: Language) -> &'static str {
    match language {
        Language::Japanese => "全行の件数",
        Language::English => "Count · all rows",
        Language::SimplifiedChinese => "全部行计数",
        Language::TraditionalChinese => "全部列計數",
        Language::Korean => "전체 행 개수",
        Language::Spanish => "Total de filas",
    }
}

fn words(language: Language) -> [&'static str; 10] {
    match language {
        Language::Japanese => JAPANESE,
        Language::English => ENGLISH,
        Language::SimplifiedChinese => SIMPLIFIEDCHINESE,
        Language::TraditionalChinese => TRADITIONALCHINESE,
        Language::Korean => KOREAN,
        Language::Spanish => SPANISH,
    }
}

impl ColumnMenu {
    pub(crate) fn prompt(&self, language: Language) -> &'static str {
        let [_, search, _, _, _, _, _, _, _, limit] = words(language);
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
        if self.loading {
            return alloc::vec![String::from("…  Esc")];
        }
        if let Some(visible) = self.summary_visible
            && let Some(stats) = self.values.as_ref().and_then(|v| v.summary.as_deref())
        {
            return crate::summary_menu::rows(language, *stats, visible);
        }
        if let Some(condition) = self.condition {
            let label = condition_label(condition, language);
            let [_, _, _, apply, _, _, _, _, _, _] = words(language);
            return alloc::vec![if query.is_empty() {
                label
            } else {
                alloc::format!("{label}    ·    {apply}  ↵")
            }];
        }
        let Some(values) = self.values.as_mut().filter(|v| !v.overflow) else {
            return choices(language, query);
        };
        let [_, _, all, apply, cancel, _, _, _, blank, _] = words(language);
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
                value
                    .replace('\n', "↵")
                    .replace('\r', "␍")
                    .replace('\t', "⇥")
            };
            rows.push(label);
        }
        rows
    }

    pub(crate) fn choose(&mut self, index: usize, query: &str) -> Option<String> {
        if self.loading {
            return None;
        }
        if let Some(visible) = self.summary_visible {
            let values = self.values.as_mut()?;
            match index {
                0 => {
                    self.summary_visible = Some(!visible);
                    self.loading = true;
                    self.values = None;
                }
                1 => return values.repeated_command(self.column),
                2 if values.summary.as_ref()?.blank > 0 => {
                    return Some(alloc::format!(":filter {} text in +", self.column));
                }
                _ => {}
            }
            return None;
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
        let column = self.column;
        match index {
            0 => self.loading = true,
            1 => self.condition = Some(TextCondition::Contains),
            2 => self.condition = Some(TextCondition::Equal),
            3..=6 => {
                let suffix = ["text asc", "text desc", "num asc", "num desc"];
                return Some(alloc::format!(
                    ":sort {column} {}",
                    suffix.get(index.checked_sub(3)?)?
                ));
            }
            7 => return Some(alloc::format!(":filter {column} text empty")),
            8 => return Some(alloc::format!(":filter {column} clear")),
            9 => return Some(String::from(":clear")),
            10 => {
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
