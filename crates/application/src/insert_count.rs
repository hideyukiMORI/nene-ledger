//! F1 で個数を指定する空行・空列の挿入（GitHub Issue #1067）。

use crate::column_place::ColumnPlace;
use crate::document::{MAX_PASTE_COLUMNS, MAX_PASTE_ROWS};
use crate::intent::Intent;
use crate::row_place::RowPlace;

/// 一括挿入の上限は同じ構造変更を行う貼り付けとそろえる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InsertCount<T>(T);

impl<T> InsertCount<T> {
    pub(crate) fn get(self) -> T {
        self.0
    }
}

/// 個数を直す間も方向を確認できる入力例。
pub const EXAMPLES: &str = ":above 1   :below 100   :left 1   :right 5  ↵";

/// 他のコマンドは None。方向が一致して個数が不正な場合は入力例を返す。
#[must_use]
pub fn parse(input: &str) -> Option<Result<Intent, &'static str>> {
    let mut words = input.split_whitespace();
    let direction = words.next()?;
    let number = words
        .next()
        .filter(|s| words.next().is_none() && s.bytes().all(|b| b.is_ascii_digit()));
    let intent = match direction {
        ":above" | ":below" => number
            .and_then(|s| s.parse::<u64>().ok())
            .filter(|n| (1..=MAX_PASTE_ROWS).contains(n))
            .map(|n| {
                Intent::InsertRows(if direction == ":above" {
                    RowPlace::AboveCount(InsertCount(n))
                } else {
                    RowPlace::BelowCount(InsertCount(n))
                })
            }),
        ":left" | ":right" => number
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|n| (1..=MAX_PASTE_COLUMNS).contains(n))
            .map(|n| {
                Intent::InsertColumns(if direction == ":left" {
                    ColumnPlace::LeftCount(InsertCount(n))
                } else {
                    ColumnPlace::RightCount(InsertCount(n))
                })
            }),
        _ => return None,
    };
    Some(intent.ok_or(EXAMPLES))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counted_insert_bounds_are_axis_specific() {
        assert_eq!(parse(":sort 1"), None);
        for invalid in [
            ":above",
            ":below 0",
            ":left -1",
            ":right +1",
            ":below 1 2",
            ":above 100001",
            ":left 16385",
            ":right 9999999999999999999999999",
        ] {
            assert_eq!(parse(invalid), Some(Err(EXAMPLES)));
        }
        assert_eq!(
            parse(":below  100000 "),
            Some(Ok(Intent::InsertRows(RowPlace::BelowCount(InsertCount(
                MAX_PASTE_ROWS
            )))))
        );
        assert_eq!(
            parse(":right 16384"),
            Some(Ok(Intent::InsertColumns(ColumnPlace::RightCount(
                InsertCount(MAX_PASTE_COLUMNS)
            ))))
        );
    }
}
