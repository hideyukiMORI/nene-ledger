//! 絞り込みの条件 1 つ（ADR 0040 の決定 8）。

use core::cmp::Ordering;

use crate::column_id::ColumnId;
use crate::comparison::Comparison;
use crate::filter_test::FilterTest;
use crate::number_reading::read_number;
use crate::sort_direction::SortDirection;
use crate::sort_key::SortKey;

/// 条件 1 つ: どの列を、どの方法で読んで、何と比べるか。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterCondition {
    /// 見る列。
    pub column: ColumnId,
    /// 値の読み方。
    pub comparison: Comparison,
    /// 演算と相手の値。
    pub test: FilterTest,
}

/// 長さの条件の相手の値 `text`（字の数）。0 以上の整数として読めなければ `None`。
///
/// 数と同じ読み方（[`read_number`]）で読むので、全角の数字や桁区切りも読める（`５`・`1,000`・`3.0`）。
fn length_operand(text: &str) -> Option<usize> {
    let number = read_number(text)?.trimmed();
    (number.scale() == 0_u32)
        .then(|| usize::try_from(number.mantissa()).ok())
        .flatten()
}

/// 条件に書いた相手の値 `text` を、方法 `comparison` で読んだ鍵。読めなければ `None`。
///
/// 長さの条件の相手は字の数そのもの（`5`）で、文字列の長さではない。ほかはセルと同じ読み方。
fn operand(comparison: Comparison, text: &str) -> Option<SortKey<'_>> {
    let key = match comparison {
        Comparison::Length => length_operand(text).map_or(SortKey::Unreadable, SortKey::Length),
        Comparison::Text | Comparison::Number | Comparison::Date(_) | Comparison::Natural => {
            comparison.key(Some(text))
        }
    };
    (!key.is_unreadable()).then_some(key)
}

impl FilterCondition {
    /// セル `cell` の鍵と、相手の値 `text` の鍵の順。どちらかが読めなければ `None`。
    fn against(&self, cell: Option<&str>, text: &str) -> Option<Ordering> {
        let key = self.comparison.key(cell);
        let other = operand(self.comparison, text)?;
        (!key.is_unreadable()).then(|| key.compare(&other, SortDirection::Ascending))
    }

    /// 相手の値が、この条件の方法で読めないか（どの行にも当たらない・画面はそう知らせる）。
    #[must_use]
    pub fn is_broken(&self) -> bool {
        match &self.test {
            FilterTest::Equal(text) | FilterTest::AtLeast(text) | FilterTest::AtMost(text) => {
                operand(self.comparison, text).is_none()
            }
            FilterTest::Between(low, high) => {
                operand(self.comparison, low).is_none() || operand(self.comparison, high).is_none()
            }
            FilterTest::Invalid(rules) => rules.pattern.as_ref().is_some_and(|q| q.is_broken()),
            FilterTest::TextIn(_)
            | FilterTest::Empty
            | FilterTest::NotEmpty
            | FilterTest::Readable
            | FilterTest::Unreadable
            | FilterTest::Group(_, _) => false,
            FilterTest::Find(query) => query.is_broken(),
        }
    }

    /// 範囲の条件で、始まりが終わりより後か（両方とも読めるのに、どの行にも当たらない・画面はそう知らせる）。
    #[must_use]
    pub fn is_reversed(&self) -> bool {
        let FilterTest::Between(low, high) = &self.test else {
            return false;
        };
        operand(self.comparison, low)
            .zip(operand(self.comparison, high))
            .is_some_and(|(start, end)| {
                start.compare(&end, SortDirection::Ascending) == Ordering::Greater
            })
    }

    /// セル `cell`（`None` は「セルが無い」）が、この条件に当たるか。
    ///
    /// 比べる演算（等しい・以上・以下・範囲）は、セルか相手の値が読めなければ当たらない。
    #[must_use]
    pub fn holds(&self, cell: Option<&str>) -> bool {
        match &self.test {
            FilterTest::Invalid(rules) => rules.fault(cell).is_some(),
            FilterTest::TextIn(values) => cell.is_some_and(|text| values.contains(text)),
            FilterTest::Equal(text) => self.against(cell, text) == Some(Ordering::Equal),
            FilterTest::AtLeast(text) => self
                .against(cell, text)
                .is_some_and(|order| order != Ordering::Less),
            FilterTest::AtMost(text) => self
                .against(cell, text)
                .is_some_and(|order| order != Ordering::Greater),
            FilterTest::Between(low, high) => {
                self.against(cell, low)
                    .is_some_and(|order| order != Ordering::Less)
                    && self
                        .against(cell, high)
                        .is_some_and(|order| order != Ordering::Greater)
            }
            FilterTest::Readable | FilterTest::Unreadable => {
                cell.is_some_and(|text| !text.is_empty())
                    && self.comparison.key(cell).is_unreadable()
                        == matches!(self.test, FilterTest::Unreadable)
            }
            FilterTest::Empty => cell.is_none_or(str::is_empty),
            FilterTest::NotEmpty => cell.is_some_and(|text| !text.is_empty()),
            FilterTest::Find(query) => cell.is_some_and(|text| query.matches(text)),
            FilterTest::Group(part, key) => crate::group_key::GroupKey::of(cell, *part) == *key,
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use super::*;
    use crate::date_order::DateOrder;
    use crate::find_options::FindOptions;
    use crate::find_query::FindQuery;

    fn condition(comparison: Comparison, test: FilterTest) -> FilterCondition {
        FilterCondition {
            column: ColumnId::Source(0_usize),
            comparison,
            test,
        }
    }

    fn text(value: &str) -> String {
        String::from(value)
    }

    /// 条件 `made` に、セルの並び `cells` のそれぞれが当たるか。
    fn answers(made: &FilterCondition, cells: &[Option<&str>]) -> alloc::vec::Vec<bool> {
        cells.iter().map(|cell| made.holds(*cell)).collect()
    }

    #[test]
    fn comparing_tests_read_both_sides_by_the_method() {
        let cells = [
            Some("100,000"),
            Some("¥99,999"),
            Some("1.0e5"),
            Some("未定"),
            Some(""),
            None,
        ];
        let number = |test| answers(&condition(Comparison::Number, test), &cells);
        assert_eq!(
            number(FilterTest::Equal(text("100000.0"))),
            [true, false, true, false, false, false]
        );
        assert_eq!(
            number(FilterTest::AtLeast(text("100,000"))),
            [true, false, true, false, false, false]
        );
        assert_eq!(
            number(FilterTest::AtMost(text("99999"))),
            [false, true, false, false, false, false]
        );
        assert_eq!(
            number(FilterTest::Between(text("99,999"), text("100000"))),
            [true, true, true, false, false, false]
        );
        // 文字列として比べると、書き方が違えば等しくない。
        assert_eq!(
            answers(
                &condition(Comparison::Text, FilterTest::Equal(text("100,000"))),
                &cells
            ),
            [true, false, false, false, false, false]
        );
    }

    #[test]
    fn dates_and_lengths_have_their_own_operands() {
        let dated = condition(
            Comparison::Date(DateOrder::YearFirst),
            FilterTest::Between(text("2026/07/01"), text("2026-08-31")),
        );
        assert_eq!(
            answers(
                &dated,
                &[
                    Some("2026年7月1日"),
                    Some("2026/08/31 23:59"),
                    Some("2026/09/01"),
                    Some("7月")
                ]
            ),
            [true, false, false, false]
        );
        // 長さの相手は字の数で、数と同じ読み方（全角・小数点の後ろの 0）。字の数にならない相手は読めない。
        for three in [" 3 ", "３", "3.0", "+3", "03"] {
            let long = condition(Comparison::Length, FilterTest::AtLeast(text(three)));
            assert_eq!(
                answers(&long, &[Some("東京都"), Some("大阪"), Some(""), None]),
                [true, false, false, false],
                "{three}"
            );
        }
        for unreadable in ["abc", "3.5", "-1", ""] {
            let broken = condition(Comparison::Length, FilterTest::Equal(text(unreadable)));
            assert!(broken.is_broken(), "{unreadable}");
        }
        let none = condition(Comparison::Length, FilterTest::Equal(text("-0")));
        assert_eq!(answers(&none, &[Some(""), Some("a")]), [true, false]);
    }

    #[test]
    fn an_unreadable_operand_matches_nothing_and_says_so() {
        let broken = condition(Comparison::Number, FilterTest::AtLeast(text("たくさん")));
        assert!(broken.is_broken());
        assert_eq!(
            answers(&broken, &[Some("1"), Some("たくさん")]),
            [false, false]
        );
        let half = condition(
            Comparison::Number,
            FilterTest::Between(text("1"), text("上限なし")),
        );
        assert!(half.is_broken());
        assert_eq!(answers(&half, &[Some("5")]), [false]);
        assert!(!condition(Comparison::Number, FilterTest::Equal(text("1"))).is_broken());
        assert!(!condition(Comparison::Text, FilterTest::Empty).is_broken());
    }

    #[test]
    fn a_reversed_range_matches_nothing_and_says_so() {
        let range = |low: &str, high: &str| {
            condition(
                Comparison::Number,
                FilterTest::Between(text(low), text(high)),
            )
        };
        assert!(range("10", "1").is_reversed());
        assert!(!range("10", "1").is_broken());
        assert_eq!(
            answers(&range("10", "1"), &[Some("5"), Some("10"), Some("1")]),
            [false; 3]
        );
        // 同じ値の範囲・読めない端・範囲でない条件は、逆ではない。
        assert!(!range("1", "1.0").is_reversed());
        assert!(!range("10", "上限なし").is_reversed());
        assert!(!condition(Comparison::Number, FilterTest::AtLeast(text("10"))).is_reversed());
    }

    #[test]
    fn empty_takes_the_empty_cell_and_the_missing_cell() {
        let cells = [Some(""), None, Some(" "), Some("0")];
        assert_eq!(
            answers(&condition(Comparison::Text, FilterTest::Empty), &cells),
            [true, true, false, false]
        );
        assert_eq!(
            answers(&condition(Comparison::Text, FilterTest::NotEmpty), &cells),
            [false, false, true, true]
        );
    }

    #[test]
    fn finding_goes_through_the_find_query() {
        let contains = FilterTest::Find(FindQuery::new("tokyo", FindOptions::standard()));
        // 探すと同じ畳み方: 大文字小文字・全角半角を区別しない。
        assert_eq!(
            answers(
                &condition(Comparison::Number, contains),
                &[Some("TOKYO 支店"), Some("ｔｏｋｙｏ"), Some("東京"), None]
            ),
            [true, true, false, false]
        );
        let pattern = FindQuery::new(r"^A\d+-", FindOptions::standard().toggled_regex());
        assert!(!pattern.is_broken());
        assert_eq!(
            answers(
                &condition(Comparison::Text, FilterTest::Find(pattern)),
                &[Some("A10-3"), Some("B1-1")]
            ),
            [true, false]
        );
        let unreadable = FindQuery::new("(", FindOptions::standard().toggled_regex());
        assert!(condition(Comparison::Text, FilterTest::Find(unreadable)).is_broken());
    }
}
