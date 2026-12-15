//! 列変換を適用する前の影響調査。件数と最初の差だけを残す。

use alloc::string::String;
use nene_ledger_core::transform::Transform;

/// 見出しを除く保存順で調べる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformPreview {
    /// 確認した変換の規則。
    pub rule: Transform,
    /// 指定した位置（1 始まり）。
    pub column: usize,
    /// 欠落セルを含む対象行数。
    pub rows: u64,
    /// 読めない値（空のセル・欠落を除く）。
    pub unreadable: u64,
    /// 変換で値が変わる行数。
    pub changed: u64,
    /// 保存順で最初の差の前後を切り出した表示用の例。
    pub example: Option<String>,
}

impl TransformPreview {
    pub(crate) const HELP: &'static str =
        ":transform 2 upper  lower  first  trim  compact  remove U+200B";

    pub(crate) fn parse(input: &str, width: usize) -> Option<(usize, Self)> {
        let mut parts = input.split_ascii_whitespace();
        (parts.next()? == ":transform").then_some(())?;
        let column = parts.next()?.parse::<usize>().ok()?;
        (1..=width).contains(&column).then_some(())?;
        let rule = match parts.next()? {
            "upper" => Transform::Upper,
            "lower" => Transform::Lower,
            "first" => Transform::UpperFirst,
            "trim" => Transform::Trim,
            "date" => date_rule(parts.next()?, parts.next()?)?,
            "remove" => Transform::Remove(invisible(parts.next()?)?),
            "compact" => Transform::CompactSpaces,
            _ => return None,
        };
        parts.next().is_none().then_some((
            column,
            Self {
                rule,
                column,
                rows: 0,
                unreadable: 0,
                changed: 0,
                example: None,
            },
        ))
    }

    pub(crate) fn visit(&mut self, cell: Option<&str>) {
        self.rows = self.rows.saturating_add(1);
        let Some(value) = cell else { return };
        let (changed, unreadable) = self.rule.evaluate(value);
        self.unreadable = self.unreadable.saturating_add(u64::from(unreadable));
        let Some(after) = changed else {
            return;
        };
        self.changed = self.changed.saturating_add(1);
        self.example.get_or_insert_with(|| example(value, &after));
    }
}

fn date_rule(order: &str, style: &str) -> Option<Transform> {
    use nene_ledger_core::{date_order::DateOrder, date_style::DateStyle};
    let read = match order {
        "ymd" => DateOrder::YearFirst,
        "mdy" => DateOrder::MonthDayYear,
        "dmy" => DateOrder::DayMonthYear,
        _ => return None,
    };
    let write = match style {
        "iso" => DateStyle::Iso,
        "slash" => DateStyle::Slash,
        "compact" => DateStyle::Compact,
        "jp" => DateStyle::Japanese,
        _ => return None,
    };
    Some(Transform::Date(read, write))
}

fn invisible(input: &str) -> Option<char> {
    let code = input
        .strip_prefix("U+")
        .or_else(|| input.strip_prefix("u+"))?;
    if code.len() != 4 || !code.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let symbol = char::from_u32(u32::from_str_radix(code, 16).ok()?)?;
    crate::cell_display::mark_of(symbol).map(|_| symbol)
}

fn example(before: &str, after: &str) -> String {
    let difference = before
        .chars()
        .zip(after.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let start = difference.saturating_sub(6);
    let sample = |text: &str| {
        let mut chars = text.chars().skip(start);
        let mut part = String::new();
        if start != 0 {
            part.push('…');
        }
        part.extend(chars.by_ref().take(18));
        if chars.next().is_some() {
            part.push('…');
        }
        part
    };
    alloc::format!("{:?} → {:?}", sample(before), sample(after))
}

#[cfg(test)]
mod tests {
    use crate::row_query::RowQuery;

    #[test]
    fn transform_preview_rejects_unknown_and_combined_commands() {
        for input in [
            ":transform 0 trim",
            ":transform 3 upper",
            ":transform 1",
            ":transform 2 up",
            ":transform 1 first; sort 1",
            ":transform 2 trim extra",
        ] {
            assert!(RowQuery::transform(input, 2).is_none());
        }
    }

    #[test]
    fn transform_preview_remove_requires_one_marked_character() {
        for code in [
            "U+0041",
            "U+D800",
            "U+200",
            "U+200B U+200C",
            "200B",
            "U+00000",
            "U++020",
        ] {
            let input = alloc::format!(":transform 1 remove {code}");
            assert!(RowQuery::transform(&input, 1).is_none());
        }
        for code in ["U+200b", "u+0000", "U+2060", "U+FEFF", "U+00A0", "U+0009"] {
            let input = alloc::format!(":transform 1 remove {code}");
            assert!(RowQuery::transform(&input, 1).is_some());
        }
    }

    #[test]
    fn transform_preview_reads_one_column_and_keeps_bounded_example() {
        let mut query = RowQuery::transform(":transform 2 trim", 2).unwrap();
        assert_eq!(query.required_columns(), [1]);
        assert!(query.push(0, &[]));
        let long = alloc::format!("{} \n", "字".repeat(10000));
        assert!(query.push(1, &[None, Some(long)]));
        for pos in 2..10004 {
            assert!(query.push(pos, &[None, Some(alloc::format!(" {pos}"))]));
        }
        let results = query.finish();
        let preview = results.transform_preview().unwrap();
        assert_eq!((preview.changed, preview.rows), (10003, 10004));
        assert_eq!(
            preview.example.as_deref(),
            Some("\"…字字字字字字 \\n\" → \"…字字字字字字\"")
        );
    }
}
