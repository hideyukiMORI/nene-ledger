//! 列見出しからの問い合わせ。描画と当たり判定は同じ幅を使う。
use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::language::Language;
use nene_ledger_core::pixel_rect::PixelRect;

pub(crate) fn button_left(rect: PixelRect, metrics: GlyphMetrics) -> Option<u32> {
    let width = rect.size().width();
    // 幅変更用に右端 4px、見出し選択用に左端を残す。短い見出しでも矢印を出す。
    let button = metrics.px(22).min(width / 2 + metrics.px(3));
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

pub(crate) fn choices(language: Language, value: &str) -> Vec<String> {
    let [text, number, empty, clear, _] = labels(language);
    if value.is_empty() {
        return alloc::vec![
            alloc::format!("▲  {text}    A → Z"),
            alloc::format!("▼  {text}    Z → A"),
            alloc::format!("▲  {number}    1 → 9"),
            alloc::format!("▼  {number}    9 → 1"),
            String::from(empty),
            String::from(clear),
        ];
    }
    alloc::vec![
        alloc::format!("…{value}…"),
        alloc::format!("=  {value}"),
        alloc::format!("≥  {value}    {number}"),
        alloc::format!("≤  {value}    {number}")
    ]
}

pub(crate) fn command(column: usize, index: usize, value: &str) -> Option<String> {
    if value.is_empty() {
        let suffix = ["text asc", "text desc", "num asc", "num desc"];
        return match index {
            4 => Some(alloc::format!(":filter {column} text empty")),
            5 => Some(String::from(":clear")),
            _ => Some(alloc::format!(":sort {column} {}", suffix.get(index)?)),
        };
    }
    if value.contains(';') {
        return None;
    }
    let ops = ["text contains", "text =", "num >=", "num <="];
    Some(alloc::format!(
        ":filter {column} {} {value}",
        ops.get(index)?
    ))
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
        sort.click(3, 0);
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
        clear.click(5, 0);
        assert_eq!(clear.query(), ":clear");
    }
}
