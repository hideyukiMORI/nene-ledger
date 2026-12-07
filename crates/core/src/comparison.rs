//! 比較の方法（正本・ADR 0040 の決定 3）。
//!
//! セルは文字列で、型を推し量らない（FR-003・KEEP-01）。数や日付として比べるのは、利用者が列ごとに選んだときだけ。

use crate::date_order::DateOrder;
use crate::date_reading::read_date;
use crate::number_reading::read_number;
use crate::sort_key::SortKey;

/// 比較の方法。利用者が列ごとに選ぶ閉じた集合。初めの値は文字列（決定 7）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Comparison {
    /// 文字列: Unicode の符号位置の順（UTF-8 のバイト列の順と同じ）。大文字小文字・全角半角を畳まない。
    Text,
    /// 数: [`read_number`] で読めた値を、10 進のまま比べる（`1.10` と `1.1` は等しい）。
    Number,
    /// 日付: [`read_date`] で読めた値を、年月日と時刻で比べる。年が後ろの形の読み方を持つ。
    Date(DateOrder),
    /// 長さ: 字の数（Unicode の符号位置の数）。
    Length,
    /// 自然順: 数字の続きは数として、それ以外は符号位置の順。
    Natural,
}

impl Comparison {
    /// セル `cell`（`None` は「セルが無い」）を、この方法で読んだ鍵。
    ///
    /// 読めない値になるのは、数・日付として読めない値（空のセルを含む）と、「セルが無い」（どの方法でも）。
    /// 空のセルは、文字列と自然順では空の文字列、長さでは 0 として読める（RS-004: 空のセルと「セルが無い」を分ける）。
    #[must_use]
    pub fn key(self, cell: Option<&str>) -> SortKey<'_> {
        let Some(text) = cell else {
            return SortKey::Unreadable;
        };
        match self {
            Self::Text => SortKey::Text(text),
            Self::Number => read_number(text).map_or(SortKey::Unreadable, SortKey::Number),
            Self::Date(order) => read_date(text, order).map_or(SortKey::Unreadable, SortKey::Date),
            Self::Length => SortKey::Length(text.chars().count()),
            Self::Natural => SortKey::Natural(text),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use alloc::string::String;
    use alloc::vec::Vec;
    use core::cmp::Ordering;

    use super::*;
    use crate::sort_direction::SortDirection;

    pub(crate) const METHODS: [Comparison; 7] = [
        Comparison::Text,
        Comparison::Number,
        Comparison::Date(DateOrder::YearFirst),
        Comparison::Date(DateOrder::MonthDayYear),
        Comparison::Date(DateOrder::DayMonthYear),
        Comparison::Length,
        Comparison::Natural,
    ];

    pub(crate) const DIRECTIONS: [SortDirection; 2] =
        [SortDirection::Ascending, SortDirection::Descending];

    /// 値を並べた結果（安定な並べ替え）。`None` は「セルが無い」。
    fn sorted<'a>(
        method: Comparison,
        direction: SortDirection,
        cells: &[Option<&'a str>],
    ) -> Vec<Option<&'a str>> {
        let mut list = cells.to_vec();
        list.sort_by(|one, other| method.key(*one).compare(&method.key(*other), direction));
        list
    }

    #[test]
    fn each_method_orders_by_its_own_reading() {
        let up = SortDirection::Ascending;
        let cells = [Some("10"), Some("9"), Some("１００"), Some("-1"), Some("b")];
        assert_eq!(
            sorted(Comparison::Text, up, &cells),
            [Some("-1"), Some("10"), Some("9"), Some("b"), Some("１００")]
        );
        assert_eq!(
            sorted(Comparison::Number, up, &cells),
            [Some("-1"), Some("9"), Some("10"), Some("１００"), Some("b")]
        );
        assert_eq!(
            sorted(Comparison::Natural, up, &cells),
            [Some("-1"), Some("9"), Some("10"), Some("１００"), Some("b")]
        );
        assert_eq!(
            sorted(Comparison::Length, up, &cells),
            [Some("9"), Some("b"), Some("10"), Some("-1"), Some("１００")]
        );
        let dates = [Some("2026/1/5"), Some("2025-12-31"), Some("20260104 09:00")];
        assert_eq!(
            sorted(Comparison::Date(DateOrder::YearFirst), up, &dates),
            [Some("2025-12-31"), Some("20260104 09:00"), Some("2026/1/5")]
        );
    }

    /// 読めない値（空のセル・「セルが無い」を含む）は、昇順でも降順でも末尾で、その中は元の順（決定 5・6）。
    #[test]
    fn unreadable_values_go_last_in_both_directions_keeping_their_order() {
        let cells = [
            Some("x"),
            Some("2"),
            None,
            Some(""),
            Some("1.10"),
            Some("y"),
            Some("1.1"),
        ];
        assert_eq!(
            sorted(Comparison::Number, SortDirection::Ascending, &cells),
            [
                Some("1.10"),
                Some("1.1"),
                Some("2"),
                Some("x"),
                None,
                Some(""),
                Some("y")
            ]
        );
        assert_eq!(
            sorted(Comparison::Number, SortDirection::Descending, &cells),
            [
                Some("2"),
                Some("1.10"),
                Some("1.1"),
                Some("x"),
                None,
                Some(""),
                Some("y")
            ]
        );
        // 文字列では、空のセルは読める値（空の文字列）で、「セルが無い」だけが末尾。
        let texts = [None, Some("b"), Some(""), Some("a")];
        assert_eq!(
            sorted(Comparison::Text, SortDirection::Ascending, &texts),
            [Some(""), Some("a"), Some("b"), None]
        );
        assert_eq!(
            sorted(Comparison::Text, SortDirection::Descending, &texts),
            [Some("b"), Some("a"), Some(""), None]
        );
        assert_eq!(Comparison::Length.key(Some("")), SortKey::Length(0));
        assert!(Comparison::Length.key(None).is_unreadable());
        assert!(Comparison::Natural.key(None).is_unreadable());
    }

    /// 種を固定した乱数の列。
    struct Dice(u64);

    impl Dice {
        fn below(&mut self, bound: usize) -> usize {
            self.0 ^= self.0 << 13_u32;
            self.0 ^= self.0 >> 7_u32;
            self.0 ^= self.0 << 17_u32;
            usize::try_from(self.0 % u64::try_from(bound).unwrap()).unwrap()
        }

        fn pick(&mut self, choices: &[&'static str]) -> &'static str {
            choices
                .get(self.below(choices.len()))
                .copied()
                .unwrap_or("")
        }

        /// 部品をでたらめにつないだ値（文字・記号・数字の混ざり）。
        fn scrap(&mut self) -> String {
            const PARTS: [&str; 16] = [
                "", "0", "1", "10", "１", "007", "-", "/", ".", "年", " ", "a", "A", "あ", "¥", "(",
            ];
            let pieces = self.below(5);
            (0..pieces).map(|_| self.pick(&PARTS)).collect()
        }

        /// 数に見える値（等しい値と、読めない形が混ざる）。
        fn numeric(&mut self) -> String {
            let head = self.pick(&["", "", "-", "¥", "▲", "+", "("]);
            // 38 桁の数と 10 の -38 乗は、桁をそろえると i128 を超える組になる。
            let whole = self.pick(&[
                "0",
                "1",
                "1",
                "2",
                "10",
                "１０",
                "1,000",
                "12,34",
                "007",
                "99999999999999999999999999999999999999",
            ]);
            let tail = self.pick(&["", "", ".0", ".10", ".1", "e2", "e-38", "円", "%", ")"]);
            [head, whole, tail].concat()
        }

        /// 日付に見える値（年が頭・年が後ろ・時刻つき・暦に無い日付が混ざる）。
        fn dated(&mut self) -> String {
            let year = self.pick(&["2025", "2026", "2026", "26"]);
            let month = self.pick(&["1", "01", "2", "11", "12", "13"]);
            let day = self.pick(&["1", "05", "16", "30", "31"]);
            let separator = self.pick(&["-", "/", "."]);
            let time = self.pick(&["", "", " 12:34", "T09:05:07", " 24:00"]);
            let date = match self.below(4) {
                0 => [month, separator, day, separator, year].concat(),
                1 => [year, "年", month, "月", day, "日"].concat(),
                _ => [year, separator, month, separator, day].concat(),
            };
            [date.as_str(), time].concat()
        }
    }

    /// 種を固定した乱数で、数・日付・文字が混ざった値を作る（等しい値と読めない値がよく出るように）。
    pub(crate) fn random_cells(seed: u64, count: usize) -> Vec<Option<String>> {
        let mut dice = Dice(seed);
        (0..count)
            .map(|_| match dice.below(10) {
                0 => None,
                1..=3 => Some(dice.scrap()),
                4..=6 => Some(dice.numeric()),
                _ => Some(dice.dated()),
            })
            .collect()
    }

    /// 3 つの鍵の組が、反射・向きの入れ替え・推移を満たすか。
    fn lawful(keys: (&SortKey<'_>, &SortKey<'_>, &SortKey<'_>), direction: SortDirection) -> bool {
        let (one, two, three) = keys;
        let reflexive = one.compare(one, direction) == Ordering::Equal;
        let mirrored = one.compare(two, direction) == two.compare(one, direction).reverse();
        let chained = one.compare(two, direction) != Ordering::Greater
            && two.compare(three, direction) != Ordering::Greater;
        let transitive = !chained || one.compare(three, direction) != Ordering::Greater;
        reflexive && mirrored && transitive
    }

    /// 鍵の並び `keys` の、すべての 3 つ組が決まりを満たすか。
    fn all_lawful(keys: &[SortKey<'_>], direction: SortDirection) -> bool {
        keys.iter().all(|one| {
            keys.iter().all(|two| {
                keys.iter()
                    .all(|three| lawful((one, two, three), direction))
            })
        })
    }

    /// どの方法・どの向きでも、鍵の比較は反射・推移を満たし、どの 2 つも比べられる（QLT-008・ADR 0040 の強制）。
    #[test]
    fn every_method_is_a_total_preorder_on_random_cells() {
        let cells = random_cells(0x2545_F491_4F6C_DD1D, 60);
        for method in METHODS {
            let keys: Vec<SortKey<'_>> = cells
                .iter()
                .map(|cell| method.key(cell.as_deref()))
                .collect();
            for direction in DIRECTIONS {
                assert!(all_lawful(&keys, direction), "{method:?} {direction:?}");
            }
        }
    }

    /// 乱数の値の中に、数・日付として読める値と読めない値の両方が十分にある（上の試験が空回りしていない）。
    #[test]
    fn the_random_cells_exercise_readable_and_unreadable_values() {
        let cells = random_cells(0x2545_F491_4F6C_DD1D, 60);
        let readable = |method: Comparison| {
            cells
                .iter()
                .filter(|cell| !method.key(cell.as_deref()).is_unreadable())
                .count()
        };
        let (numbers, dates) = (
            readable(Comparison::Number),
            readable(Comparison::Date(DateOrder::YearFirst)),
        );
        let month_first = readable(Comparison::Date(DateOrder::MonthDayYear));
        assert!((10..=50).contains(&numbers), "{numbers}");
        assert!((5..=50).contains(&dates), "{dates}");
        assert!(month_first > dates, "{month_first} {dates}");
        assert!((50..60).contains(&readable(Comparison::Text)));
    }

    /// 違う方法で読んだ鍵どうしも、順が決まる（混ぜて使うことは無いが、比較が止まらないこと）。
    #[test]
    fn keys_of_different_methods_still_compare() {
        let up = SortDirection::Ascending;
        let (text, number) = (
            Comparison::Text.key(Some("1")),
            Comparison::Number.key(Some("1")),
        );
        assert_eq!(text.compare(&number, up), Ordering::Less);
        assert_eq!(number.compare(&text, up), Ordering::Greater);
        assert_eq!(
            number.compare(&text, SortDirection::Descending),
            Ordering::Less
        );
    }
}
