//! 絞り込みの条件の木（正本・ADR 0040 の決定 8）。
//!
//! 行に当たるかは真か偽の 2 つだけで決める。読めない値は比べる条件に当たらない（偽）ので、
//! 「でない」で包むと当たる（「10 万以上でない行」には、数として読めない行も入る）。

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::column_id::ColumnId;
use crate::filter_condition::FilterCondition;

/// 絞り込みの条件の木。閉じた集合。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    /// 条件 1 つ。
    Condition(FilterCondition),
    /// 全部に当たる（AND）。中身が無ければ、どの行にも当たる。
    All(Vec<Filter>),
    /// どれかに当たる（OR）。中身が無ければ、どの行にも当たらない。
    Any(Vec<Filter>),
    /// 当たらない（NOT）。
    Not(Box<Filter>),
}

impl Filter {
    /// 木の深さの上限。画面で組む木はこれよりずっと浅い。
    ///
    /// 🔴 行に当てる・写す・捨てるのは木の深さだけ再帰するので、深すぎる木はスタックをあふれさせる（プロセスが落ちる）。
    /// 外から木を読み戻す所（保存した条件・設定）は、**読みながら**深さを数え、これを超える木を組み立てない。
    pub const MAX_DEPTH: usize = 64;

    /// 木の深さが [`Self::MAX_DEPTH`] 以下か。再帰せずに数えるので、深すぎる木に呼んでも落ちない。
    #[must_use]
    pub fn is_shallow(&self) -> bool {
        let mut pending: Vec<(&Self, usize)> = Vec::new();
        pending.push((self, 1_usize));
        while let Some((part, depth)) = pending.pop() {
            if depth > Self::MAX_DEPTH {
                return false;
            }
            let below = depth.saturating_add(1_usize);
            match part {
                Self::Condition(_) => {}
                Self::All(parts) | Self::Any(parts) => {
                    pending.extend(parts.iter().map(|one| (one, below)));
                }
                Self::Not(inner) => pending.push((inner.as_ref(), below)),
            }
        }
        true
    }

    /// 行がこの木に当たるか。`cell_of` は、その行の列のセルを返す（`None` は「セルが無い」）。
    #[must_use]
    pub fn matches<'a, F: Fn(ColumnId) -> Option<&'a str>>(&self, cell_of: &F) -> bool {
        match self {
            Self::Condition(condition) => condition.holds(cell_of(condition.column)),
            Self::All(parts) => parts.iter().all(|part| part.matches(cell_of)),
            Self::Any(parts) => parts.iter().any(|part| part.matches(cell_of)),
            Self::Not(part) => !part.matches(cell_of),
        }
    }

    /// 木のどこかに、相手の値や式が読めない条件があるか。
    #[must_use]
    pub fn is_broken(&self) -> bool {
        match self {
            Self::Condition(condition) => condition.is_broken(),
            Self::All(parts) | Self::Any(parts) => parts.iter().any(Self::is_broken),
            Self::Not(part) => part.is_broken(),
        }
    }

    /// 木が見る列（重なりなし・昇順）。行に当てる前に、どの列を読めばよいかを知るのに使う。
    #[must_use]
    pub fn columns(&self) -> Vec<ColumnId> {
        let mut found = Vec::new();
        self.collect(&mut found);
        found.sort_unstable();
        found.dedup();
        found
    }

    fn collect(&self, found: &mut Vec<ColumnId>) {
        match self {
            Self::Condition(condition) => found.push(condition.column),
            Self::All(parts) | Self::Any(parts) => {
                for part in parts {
                    part.collect(found);
                }
            }
            Self::Not(part) => part.collect(found),
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec;

    use super::*;
    use crate::comparison::Comparison;
    use crate::date_order::DateOrder;
    use crate::filter_test::FilterTest;

    const PREFECTURE: ColumnId = ColumnId::Source(2_usize);
    const DATE: ColumnId = ColumnId::Source(3_usize);
    const AMOUNT: ColumnId = ColumnId::Added(7_u64);

    /// 見本の行（都道府県・受付日・金額）。金額の `None` は「セルが無い」。
    const ROWS: [(&str, &str, Option<&str>); 8] = [
        ("東京都", "2026/11/16", Some("¥1,200,000")),
        ("大阪府", "2026/10/02", Some("¥980,000")),
        ("愛知県", "2026/11/01", Some("¥980,000")),
        ("東京都", "2026/09/30", Some("▲12,345")),
        ("北海道", "2026/12/01", Some("未定")),
        ("東京都", "2026/08/15", Some("¥45,000")),
        ("大阪府", "2026/11/20", None),
        ("東京都", "2026/07/07", Some("¥3,500")),
    ];

    fn one(column: ColumnId, comparison: Comparison, test: FilterTest) -> Filter {
        Filter::Condition(FilterCondition {
            column,
            comparison,
            test,
        })
    }

    fn tokyo() -> Filter {
        one(
            PREFECTURE,
            Comparison::Text,
            FilterTest::Equal(String::from("東京都")),
        )
    }

    fn large() -> Filter {
        one(
            AMOUNT,
            Comparison::Number,
            FilterTest::AtLeast(String::from("100,000")),
        )
    }

    fn summer() -> Filter {
        one(
            DATE,
            Comparison::Date(DateOrder::YearFirst),
            FilterTest::Between(String::from("2026/07/01"), String::from("2026/08/31")),
        )
    }

    /// 木 `tree` に当たる見本の行の位置（0 始まり）。
    fn hits(tree: &Filter) -> Vec<usize> {
        ROWS.iter()
            .zip(0_usize..)
            .filter(|(row, _)| {
                tree.matches(&|column| match column {
                    PREFECTURE => Some(row.0),
                    DATE => Some(row.1),
                    AMOUNT => row.2,
                    ColumnId::Source(_) | ColumnId::Added(_) => None,
                })
            })
            .map(|(_, position)| position)
            .collect()
    }

    #[test]
    fn all_any_and_not_combine_the_conditions() {
        assert_eq!(hits(&tokyo()), [0_usize, 3_usize, 5_usize, 7_usize]);
        assert_eq!(hits(&large()), [0_usize, 1_usize, 2_usize]);
        let tree = Filter::All(vec![tokyo(), Filter::Any(vec![large(), summer()])]);
        assert_eq!(hits(&tree), [0_usize, 5_usize, 7_usize]);
        assert_eq!(
            tree.columns(),
            [PREFECTURE, DATE, AMOUNT],
            "原本の列が先・足した列が後"
        );
    }

    #[test]
    fn not_takes_the_rows_whose_value_cannot_be_read() {
        // 「10 万以上でない」: 小さい数の行に加えて、数として読めない行（「未定」・セルが無い）も入る。
        assert_eq!(
            hits(&Filter::Not(Box::new(large()))),
            [3_usize, 4_usize, 5_usize, 6_usize, 7_usize]
        );
        assert_eq!(
            hits(&Filter::Not(Box::new(Filter::Not(Box::new(large()))))),
            hits(&large())
        );
    }

    #[test]
    fn an_empty_all_takes_every_row_and_an_empty_any_takes_none() {
        assert_eq!(hits(&Filter::All(Vec::new())).len(), ROWS.len());
        assert_eq!(hits(&Filter::Any(Vec::new())), [0_usize; 0]);
    }

    /// `Not` を `depth` 重ねた木（いちばん内側は条件 1 つ。全体の深さは `depth` ＋ 1）。
    fn nested(depth: usize) -> Filter {
        (0..depth).fold(tokyo(), |inner, _| Filter::Not(Box::new(inner)))
    }

    #[test]
    fn the_depth_check_does_not_recurse() {
        assert!(tokyo().is_shallow());
        assert!(Filter::All(vec![tokyo(), Filter::Any(vec![large(), summer()])]).is_shallow());
        assert!(nested(Filter::MAX_DEPTH.saturating_sub(1_usize)).is_shallow());
        assert!(!nested(Filter::MAX_DEPTH).is_shallow());
        // 横に広い木は深くない。
        assert!(Filter::All((0..500_usize).map(|_| large()).collect()).is_shallow());
        // 再帰で数えていれば落ちる深さでも、答えが返る。捨てるときに再帰しないよう、外側から 1 枚ずつ剥がす。
        let mut deep = nested(200_000_usize);
        assert!(!deep.is_shallow());
        while let Filter::Not(inner) = deep {
            deep = *inner;
        }
        assert_eq!(deep, tokyo());
    }

    #[test]
    fn a_broken_condition_anywhere_makes_the_tree_broken() {
        let broken = one(
            AMOUNT,
            Comparison::Number,
            FilterTest::AtMost(String::from("少し")),
        );
        assert!(!Filter::All(vec![tokyo(), large()]).is_broken());
        let tree = Filter::All(vec![
            tokyo(),
            Filter::Not(Box::new(Filter::Any(vec![broken]))),
        ]);
        assert!(tree.is_broken());
    }
}
