//! グループ集計の組の値 1 つ（ADR 0055 の決定 2）。集計と明細の絞り込みが同じ関数 [`GroupKey::of`] で作るので、
//! 明細を数え直すと同じ件数と合計になる。

use alloc::format;
use alloc::string::String;

use crate::date_order::DateOrder;
use crate::date_reading::read_date;
use crate::group_part::GroupPart;

/// 1 つの列の組の値。閉じた集合。空欄・セルが無い・日付と読めないは、値と別の組にする（捨てない）。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GroupKey {
    /// 値（文字列の完全一致で比べる。日付の見方なら `2026`・`2026-01`・`2026-01-05` の形）。
    Value(String),
    /// 空のセル。
    Blank,
    /// 行にセルが無い（列より短い行）。
    Missing,
    /// 日付の見方で、日付と読めない値。
    Unreadable,
}

impl GroupKey {
    /// セル `cell`（`None` はセルが無い）を見方 `part` で読んだ組の値。
    #[must_use]
    pub fn of(cell: Option<&str>, part: GroupPart) -> Self {
        let Some(text) = cell else {
            return Self::Missing;
        };
        if text.is_empty() {
            return Self::Blank;
        }
        let (year, month, day) = match part {
            GroupPart::Text => return Self::Value(String::from(text)),
            GroupPart::Year | GroupPart::Month | GroupPart::Day => {
                match read_date(text, DateOrder::YearFirst) {
                    Some(date) => date.date(),
                    None => return Self::Unreadable,
                }
            }
        };
        Self::Value(match part {
            GroupPart::Year => format!("{year:04}"),
            GroupPart::Month => format!("{year:04}-{month:02}"),
            GroupPart::Day | GroupPart::Text => format!("{year:04}-{month:02}-{day:02}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_keys_are_exact_and_name_blank_and_missing() {
        let text = |cell| GroupKey::of(cell, GroupPart::Text);
        assert_eq!(text(Some("001")), GroupKey::Value(String::from("001")));
        assert_ne!(text(Some("001")), text(Some("1")));
        assert_ne!(text(Some(" A")), text(Some("A")));
        assert_eq!(text(Some("")), GroupKey::Blank);
        assert_eq!(text(None), GroupKey::Missing);
    }

    #[test]
    fn date_keys_read_like_date_comparison_and_keep_unreadable_apart() {
        let month = |cell| GroupKey::of(cell, GroupPart::Month);
        assert_eq!(
            month(Some("2026/1/5")),
            GroupKey::Value(String::from("2026-01"))
        );
        assert_eq!(month(Some("20260131 09:00")), month(Some("2026-01-02")));
        assert_eq!(month(Some("1/5/2026")), GroupKey::Unreadable);
        assert_eq!(month(Some("")), GroupKey::Blank);
        assert_eq!(month(None), GroupKey::Missing);
        assert_eq!(
            GroupKey::of(Some("2026-11-16T12:00"), GroupPart::Day),
            GroupKey::Value(String::from("2026-11-16"))
        );
        assert_eq!(
            GroupKey::of(Some("2026年11月16日"), GroupPart::Year),
            GroupKey::Value(String::from("2026"))
        );
    }
}
