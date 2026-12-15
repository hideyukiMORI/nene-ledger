//! セルの値を日付として読む規則（正本・ADR 0040 の決定 4）。
//!
//! 並べ替え・絞り込み・要約と明示的な日付変換が共有する。読み取りはセルの値を変えない（KEEP-01・FR-003）。

use crate::date_order::DateOrder;
use crate::date_time::DateTime;

/// 全角の空白。
const IDEOGRAPHIC_SPACE: char = '\u{3000}';

/// 年月日を分ける字（同じ字で 2 回分ける）。
const SEPARATORS: [char; 3] = ['-', '/', '.'];

/// セルの値 `text` を日付（と時刻）として読む。
///
/// 読む形は閉じた集合（初めの版）:
/// - 年が頭: `2026-11-16`・`2026/11/16`・`2026.11.16`・`2026年11月16日`・`20261116`（8 桁の数字）。月と日は 1 桁でもよい
/// - 年が後ろ: `11/16/2026`・`16/11/2026`（区切りは同じ 3 つ）。`order` が月日年か日月年のときだけ、その並びで読む
/// - 後ろに続く時刻: `T` か空白 1 つの後の `12:34`・`12:34:56`（時は 1 桁でもよい）
/// - 前後の空白（ASCII の空白と全角の空白）は無いものとして読む
///
/// 次は日付でない: 2 桁の年・和暦・月や曜日の名前・全角の数字・時差や秒の小数・暦に無い日付（`2026-02-30`）。
#[must_use]
pub fn read_date(text: &str, order: DateOrder) -> Option<DateTime> {
    read_parts(text, order).map(|(date, _)| date)
}

pub(crate) fn read_parts(
    text: &str,
    order: DateOrder,
) -> Option<(DateTime, core::ops::Range<usize>)> {
    let space = |character: char| character.is_ascii_whitespace() || character == IDEOGRAPHIC_SPACE;
    let tail = text.trim_start_matches(space);
    let start = text.len().saturating_sub(tail.len());
    let trimmed = tail.trim_end_matches(space);
    let (date, time) = match trimmed.split_once(['T', ' ']) {
        Some((date, time)) => (date, clock(time)?),
        None => (trimmed, (0_u32, 0_u32, 0_u32)),
    };
    Some((
        DateTime::new(calendar_day(date, order)?, time)?,
        start..start.saturating_add(date.len()),
    ))
}

/// `text` が `least`〜`most` 桁の半角の数字だけなら、その数。
fn digits(text: &str, least: usize, most: usize) -> Option<u32> {
    let plain =
        (least..=most).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_digit());
    plain.then(|| text.parse().ok()).flatten()
}

/// 年月日 `(年, 月, 日)`。暦に在るかは確かめない。
fn calendar_day(text: &str, order: DateOrder) -> Option<(u32, u32, u32)> {
    japanese(text).or_else(|| compact(text)).or_else(|| {
        SEPARATORS
            .iter()
            .find_map(|separator| separated(text, *separator, order))
    })
}

/// `2026年11月16日`。
fn japanese(text: &str) -> Option<(u32, u32, u32)> {
    let (year, rest) = text.strip_suffix('日')?.split_once('年')?;
    let (month, day) = rest.split_once('月')?;
    Some((
        digits(year, 4, 4)?,
        digits(month, 1, 2)?,
        digits(day, 1, 2)?,
    ))
}

/// `20261116`（8 桁の数字）。
fn compact(text: &str) -> Option<(u32, u32, u32)> {
    let whole = digits(text, 8, 8)?;
    Some((
        whole.checked_div(10_000_u32)?,
        whole.checked_div(100_u32)?.checked_rem(100_u32)?,
        whole.checked_rem(100_u32)?,
    ))
}

/// 字 `separator` で 3 つに分けた形。頭が 4 桁なら年が頭。そうでなければ、`order` が選んだ並びで年が後ろ。
fn separated(text: &str, separator: char, order: DateOrder) -> Option<(u32, u32, u32)> {
    let mut parts = text.split(separator);
    let (first, second, third) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    if let Some(year) = digits(first, 4, 4) {
        return Some((year, digits(second, 1, 2)?, digits(third, 1, 2)?));
    }
    let (year, one, other) = (
        digits(third, 4, 4)?,
        digits(first, 1, 2)?,
        digits(second, 1, 2)?,
    );
    match order {
        DateOrder::YearFirst => None,
        DateOrder::MonthDayYear => Some((year, one, other)),
        DateOrder::DayMonthYear => Some((year, other, one)),
    }
}

/// 時刻 `(時, 分, 秒)`。`12:34` か `12:34:56`。範囲は確かめない。
fn clock(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.split(':');
    let (hour, minute) = (digits(parts.next()?, 1, 2)?, digits(parts.next()?, 2, 2)?);
    let second = match parts.next() {
        Some(second) => digits(second, 2, 2)?,
        None => 0_u32,
    };
    parts.next().is_none().then_some((hour, minute, second))
}

#[cfg(test)]
mod tests {
    use super::*;

    type Triple = (u32, u32, u32);

    fn read(text: &str) -> Option<(Triple, Triple)> {
        read_date(text, DateOrder::YearFirst).map(|read| (read.date(), read.time()))
    }

    const NOON: (u32, u32, u32) = (12, 34, 0);
    const MIDNIGHT: (u32, u32, u32) = (0, 0, 0);

    #[test]
    fn the_year_first_forms_are_read() {
        let day = Some(((2026, 11, 16), MIDNIGHT));
        for text in [
            "2026-11-16",
            "2026/11/16",
            "2026.11.16",
            "2026年11月16日",
            "20261116",
            "  2026-11-16 ",
            "\u{3000}2026/11/16\u{3000}",
        ] {
            assert_eq!(read(text), day, "{text}");
        }
        assert_eq!(read("2026-1-5"), Some(((2026, 1, 5), MIDNIGHT)));
        assert_eq!(read("2026年1月5日"), Some(((2026, 1, 5), MIDNIGHT)));
        assert_eq!(read("0001-01-01"), Some(((1, 1, 1), MIDNIGHT)));
    }

    #[test]
    fn a_time_may_follow_the_date() {
        assert_eq!(read("2026-11-16T12:34"), Some(((2026, 11, 16), NOON)));
        assert_eq!(read("2026/11/16 12:34"), Some(((2026, 11, 16), NOON)));
        assert_eq!(
            read("2026年11月16日 9:05:07"),
            Some(((2026, 11, 16), (9, 5, 7)))
        );
        assert_eq!(
            read("20261116 23:59:59"),
            Some(((2026, 11, 16), (23, 59, 59)))
        );
        for text in [
            "2026-11-16T",
            "2026-11-16 12",
            "2026-11-16 12:3",
            "2026-11-16 12:34:5",
            "2026-11-16 12:34:56:07",
            "2026-11-16  12:34",
            "2026-11-16 24:00",
            "2026-11-16 12:60",
            "2026-11-16 12:34:60",
            "2026-11-16 12:34:56.7",
            "2026-11-16T12:34Z",
            "2026-11-16 12:34+09:00",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn other_shapes_are_not_dates() {
        for text in [
            "",
            "abc",
            "26-11-16",
            "2026-11",
            "2026-11-16-1",
            "2026-11/16",
            "2026-02-30",
            "2026-13-01",
            "2026-00-10",
            "2026年11月16",
            "令和8年11月16日",
            "R8.11.16",
            "２０２６-11-16",
            "2026１１１６",
            "202611160",
            "2026111",
            "11/16/2026",
            "16/11/2026",
            "Nov 16, 2026",
            "2026-11-16 (月)",
            "+2026-11-16",
            "2026--11-16",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    fn with(text: &str, order: DateOrder) -> Option<Triple> {
        read_date(text, order).map(DateTime::date)
    }

    #[test]
    fn the_year_last_forms_are_read_only_in_the_chosen_order() {
        let cases = [
            ("11/16/2026", DateOrder::MonthDayYear, Some((2026, 11, 16))),
            ("16/11/2026", DateOrder::DayMonthYear, Some((2026, 11, 16))),
            ("3.4.2026", DateOrder::MonthDayYear, Some((2026, 3, 4))),
            ("3-4-2026", DateOrder::DayMonthYear, Some((2026, 4, 3))),
            // 選んだ並びで暦に無ければ、もう一方の並びでは読み直さない。
            ("16/11/2026", DateOrder::MonthDayYear, None),
            ("11/16/2026", DateOrder::DayMonthYear, None),
            // 2 桁の年は読まない。
            ("11/16/26", DateOrder::MonthDayYear, None),
            ("16/11/26", DateOrder::DayMonthYear, None),
        ];
        for (text, order, expected) in cases {
            assert_eq!(with(text, order), expected, "{text} {order:?}");
        }
        let timed = read_date("11/16/2026 12:34", DateOrder::MonthDayYear).map(DateTime::time);
        assert_eq!(timed, Some(NOON));
    }

    #[test]
    fn the_year_first_forms_are_read_in_every_order() {
        for order in [
            DateOrder::YearFirst,
            DateOrder::MonthDayYear,
            DateOrder::DayMonthYear,
        ] {
            for text in ["2026-11-16", "2026/11/16", "20261116", "2026年11月16日"] {
                assert_eq!(with(text, order), Some((2026, 11, 16)), "{text} {order:?}");
            }
        }
    }
}
