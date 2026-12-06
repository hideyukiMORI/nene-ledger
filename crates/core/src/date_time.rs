//! 日付と時刻として読んだ値（並べ替えと絞り込みの比較のため・ADR 0040 の決定 3・4）。

/// 年月日と時分秒。暦に在る日付だけを作れる。比べると、古いほうが小さい。時刻の無い日付は 0 時 0 分 0 秒。
/// 時差は持たない（書かれた字のとおりに比べる）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    year: u32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
}

/// 年 `year` の `month` 月の日数（グレゴリオ暦）。月が 1〜12 でなければ 0。
fn days_in(year: u32, month: u32) -> u32 {
    let leap = year.is_multiple_of(4_u32)
        && (!year.is_multiple_of(100_u32) || year.is_multiple_of(400_u32));
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31_u32,
        4 | 6 | 9 | 11 => 30_u32,
        2 if leap => 29_u32,
        2 => 28_u32,
        _ => 0_u32,
    }
}

impl DateTime {
    /// 年月日 `(年, 月, 日)` と時分秒 `(時, 分, 秒)` から。年は 1〜9999。暦に無い日付（2 月 30 日・13 月）と、
    /// 範囲の外の時刻（24 時・60 分）は `None`。
    #[must_use]
    pub fn new(
        (year, month, day): (u32, u32, u32),
        (hour, minute, second): (u32, u32, u32),
    ) -> Option<Self> {
        let date =
            (1_u32..=9999_u32).contains(&year) && (1_u32..=days_in(year, month)).contains(&day);
        let time = hour < 24_u32 && minute < 60_u32 && second < 60_u32;
        (date && time).then_some(Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
        })
    }

    /// 年月日 `(年, 月, 日)`。
    #[must_use]
    pub fn date(self) -> (u32, u32, u32) {
        (self.year, self.month, self.day)
    }

    /// 時分秒 `(時, 分, 秒)`。
    #[must_use]
    pub fn time(self) -> (u32, u32, u32) {
        (self.hour, self.minute, self.second)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIDNIGHT: (u32, u32, u32) = (0, 0, 0);

    #[test]
    fn only_dates_on_the_calendar_are_made() {
        assert!(DateTime::new((2026, 11, 16), MIDNIGHT).is_some());
        assert!(DateTime::new((2024, 2, 29), MIDNIGHT).is_some());
        assert!(DateTime::new((2000, 2, 29), MIDNIGHT).is_some());
        for date in [
            (2026, 2, 29),
            (1900, 2, 29),
            (2026, 4, 31),
            (2026, 13, 1),
            (2026, 0, 1),
            (2026, 1, 0),
            (0, 1, 1),
            (10000, 1, 1),
        ] {
            assert_eq!(DateTime::new(date, MIDNIGHT), None, "{date:?}");
        }
        for time in [(24, 0, 0), (0, 60, 0), (0, 0, 60)] {
            assert_eq!(DateTime::new((2026, 1, 1), time), None, "{time:?}");
        }
        let read = DateTime::new((2026, 12, 31), (23, 59, 59)).unwrap();
        assert_eq!((read.date(), read.time()), ((2026, 12, 31), (23, 59, 59)));
    }

    #[test]
    fn older_is_smaller_and_a_bare_date_is_midnight() {
        let at = |date, time| DateTime::new(date, time).unwrap();
        assert!(at((2025, 12, 31), (23, 59, 59)) < at((2026, 1, 1), MIDNIGHT));
        assert!(at((2026, 1, 31), MIDNIGHT) < at((2026, 2, 1), MIDNIGHT));
        assert!(at((2026, 2, 1), MIDNIGHT) < at((2026, 2, 1), (0, 0, 1)));
        assert!(at((2026, 2, 1), (9, 59, 59)) < at((2026, 2, 1), (10, 0, 0)));
        assert_eq!(at((2026, 2, 1), MIDNIGHT), at((2026, 2, 1), (0, 0, 0)));
    }
}
