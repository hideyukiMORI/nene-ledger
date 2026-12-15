//! 見出しの列要約。行の種類と空欄を区別し、選べる行には矢印を付ける。
use crate::column_summary::ColumnSummary;
use crate::status_line::group_digits;
use alloc::{format, string::String, vec::Vec};
use nene_ledger_core::language::Language;

const JAPANESE: [&str; 10] = [
    "列の要約",
    "表示行",
    "全行",
    "重複行",
    "空欄",
    "欠落",
    "種類",
    "重複の種類",
    "文字数",
    "種類の集計上限",
];

const ENGLISH: [&str; 10] = [
    "Column summary",
    "Visible rows",
    "All rows",
    "Duplicate rows",
    "Blank",
    "Missing",
    "Distinct",
    "Repeated values",
    "Length",
    "Value limit exceeded",
];

const SIMPLIFIEDCHINESE: [&str; 10] = [
    "列摘要",
    "可见行",
    "所有行",
    "重复行",
    "空白",
    "缺失",
    "不同值",
    "重复值",
    "字符数",
    "超出统计上限",
];

const TRADITIONALCHINESE: [&str; 10] = [
    "欄摘要",
    "可見列",
    "所有列",
    "重複列",
    "空白",
    "缺少",
    "不同值",
    "重複值",
    "字元數",
    "超過統計上限",
];

const KOREAN: [&str; 10] = [
    "열 요약",
    "표시된 행",
    "모든 행",
    "중복 행",
    "빈 값",
    "누락",
    "고유 값",
    "중복 값",
    "글자 수",
    "값 개수 제한 초과",
];

const SPANISH: [&str; 10] = [
    "Resumen de columna",
    "Filas visibles",
    "Todas las filas",
    "Filas duplicadas",
    "Vacías",
    "Ausentes",
    "Valores distintos",
    "Valores repetidos",
    "Longitud",
    "Límite de valores superado",
];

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

pub(crate) fn label(language: Language) -> &'static str {
    let [title, ..] = words(language);
    title
}

pub(crate) fn rows(language: Language, stats: ColumnSummary, visible: bool) -> Vec<String> {
    let [
        _,
        shown,
        all,
        duplicates,
        blank,
        missing,
        distinct,
        repeated,
        length,
        limit,
    ] = words(language);
    let scope = if visible { shown } else { all };
    let action = |label: &str, n: u64| {
        let mark = if n == 0 { "" } else { "   ›" };
        format!("{label}    {}{mark}", group_digits(n))
    };
    let mut items = alloc::vec![
        format!("↔  {scope}    {}", group_digits(stats.rows)),
        stats
            .frequencies
            .map_or_else(|| format!("⚠  {limit}"), |(_, _, n)| action(duplicates, n)),
        action(blank, stats.blank),
        format!("{missing}    {}", group_digits(stats.missing)),
    ];
    if let Some((kinds, groups, _)) = stats.frequencies {
        items.push(format!("{distinct}    {kinds}"));
        items.push(format!("{repeated}    {groups}"));
    }
    let range = stats
        .lengths
        .map_or_else(|| String::from("—"), |(a, b)| format!("{a} – {b}"));
    items.push(format!("{length}    {range}"));
    items
}
