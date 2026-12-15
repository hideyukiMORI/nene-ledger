//! 明示的な日付変換の書き方。時刻と外側の空白は置換しない。

use crate::date_order::DateOrder;
use crate::date_reading::read_parts;
use alloc::string::String;

/// 年を先頭にする。別の月日順で読み直しても日付が変わらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateStyle {
    /// YYYY-MM-DD。
    Iso,
    /// YYYY/MM/DD。
    Slash,
    /// YYYYMMDD。
    Compact,
    /// 年月日で区切る。
    Japanese,
}

impl DateStyle {
    pub(crate) fn render(self, text: &str, order: DateOrder) -> Option<String> {
        let (date, range) = read_parts(text, order)?;
        let (y, m, d) = date.date();
        let day = match self {
            Self::Iso => alloc::format!("{y:04}-{m:02}-{d:02}"),
            Self::Slash => alloc::format!("{y:04}/{m:02}/{d:02}"),
            Self::Compact => alloc::format!("{y:04}{m:02}{d:02}"),
            Self::Japanese => alloc::format!("{y:04}年{m}月{d}日"),
        };
        let mut result = String::from(text);
        result.replace_range(range, &day);
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date_order::DateOrder::{DayMonthYear, MonthDayYear, YearFirst};
    #[test]
    fn date_style_preserves_time_spacing_and_obeys_explicit_order() {
        let input = "\t　01/02/2026T0:05:00  ";
        assert_eq!(DateStyle::Iso.render(input, YearFirst), None);
        assert_eq!(
            DateStyle::Iso.render(input, DayMonthYear).as_deref(),
            Some("\t　2026-02-01T0:05:00  ")
        );
        assert_eq!(
            DateStyle::Japanese.render(input, MonthDayYear).as_deref(),
            Some("\t　2026年1月2日T0:05:00  ")
        );
        assert_eq!(
            DateStyle::Slash
                .render("20240229 00:00", YearFirst)
                .as_deref(),
            Some("2024/02/29 00:00")
        );
        assert_eq!(
            DateStyle::Compact
                .render("2026年1月3日", YearFirst)
                .as_deref(),
            Some("20260103")
        );
        assert_eq!(DateStyle::Iso.render("2026-02-29", YearFirst), None);
    }
}
