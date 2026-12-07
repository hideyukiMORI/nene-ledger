//! 件数の多いまとまりを上から選ぶ（ADR 0041 の決定 3）。
//!
//! 画面に出すのは上位と件数で、種類の全部は記憶に載せない。持つのは上位 `limit` 個までで、種類の数と行の数は数え切る。
//! 件数が同じまとまりは鍵の順（小さいほうが上）で選ぶので、結果はまとまりを渡す順に依らない（決定 9）。

use alloc::collections::BinaryHeap;
use alloc::vec::Vec;
use core::cmp::Reverse;

use crate::run_group::RunGroup;

/// 残すまとまりの順の鍵: 件数・鍵（大きいほうが下）・最初の行の位置。
type Kept = (u64, Reverse<Vec<u8>>, u64);

/// 上位のまとまりを選ぶ入れ物。
#[derive(Debug, Clone)]
pub struct TopGroups {
    limit: usize,
    /// 残している中でいちばん下（件数が少ない・同じなら鍵が大きい）ものが先に出る。
    kept: BinaryHeap<Reverse<Kept>>,
    kinds: u64,
    rows: u64,
}

impl TopGroups {
    /// 上位 `limit` 個までを残す入れ物。
    #[must_use]
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            kept: BinaryHeap::new(),
            kinds: 0_u64,
            rows: 0_u64,
        }
    }

    /// まとまり `group` を数に入れ、上位に入るなら残す。
    ///
    /// 🔴 同じ鍵のまとまりは 1 度だけ渡す（[`crate::run_groups::RunGroups`] の出力を 1 本）。2 度渡すと別の種類として数える。
    pub fn add(&mut self, group: RunGroup) {
        self.kinds = self.kinds.saturating_add(1_u64);
        self.rows = self.rows.saturating_add(group.count);
        self.kept
            .push(Reverse((group.count, Reverse(group.key), group.first)));
        if self.kept.len() > self.limit {
            drop(self.kept.pop());
        }
    }

    /// 渡されたまとまりの数（値の種類の数）。
    #[must_use]
    pub fn kinds(&self) -> u64 {
        self.kinds
    }

    /// 渡されたまとまりの件数の合計（行の数）。
    #[must_use]
    pub fn rows(&self) -> u64 {
        self.rows
    }

    /// 残した上位のまとまり。件数の多い順・同じ件数は鍵の小さい順。
    #[must_use]
    pub fn into_sorted(self) -> Vec<RunGroup> {
        let mut list: Vec<Kept> = self.kept.into_iter().map(|entry| entry.0).collect();
        list.sort_by(|one, other| other.cmp(one));
        list.into_iter()
            .map(|(count, Reverse(key), first)| RunGroup { key, count, first })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(key: &[u8], count: u64) -> RunGroup {
        RunGroup {
            key: key.to_vec(),
            count,
            first: count,
        }
    }

    /// 上位 `limit` 個の（鍵・件数）と、種類の数・行の数。
    fn top(limit: usize, groups: &[RunGroup]) -> (Vec<(Vec<u8>, u64)>, u64, u64) {
        let mut kept = TopGroups::new(limit);
        for one in groups {
            kept.add(one.clone());
        }
        let (kinds, rows) = (kept.kinds(), kept.rows());
        let list = kept
            .into_sorted()
            .into_iter()
            .map(|one| (one.key, one.count))
            .collect();
        (list, kinds, rows)
    }

    fn sample() -> [RunGroup; 6] {
        [
            group(b"a", 2_u64),
            group(b"b", 9_u64),
            group(b"c", 2_u64),
            group(b"d", 1_u64),
            group(b"e", 5_u64),
            group(b"f", 2_u64),
        ]
    }

    #[test]
    fn the_top_is_by_count_then_by_key_and_everything_is_counted() {
        let (list, kinds, rows) = top(4_usize, &sample());
        assert_eq!(
            list,
            [
                (b"b".to_vec(), 9_u64),
                (b"e".to_vec(), 5_u64),
                (b"a".to_vec(), 2_u64),
                (b"c".to_vec(), 2_u64),
            ]
        );
        assert_eq!((kinds, rows), (6_u64, 21_u64));
    }

    #[test]
    fn the_result_does_not_depend_on_the_order_of_adding() {
        let mut backwards = sample();
        backwards.reverse();
        let mut rotated = sample();
        rotated.rotate_left(2_usize);
        for limit in [0_usize, 1_usize, 3_usize, 4_usize, 6_usize, 9_usize] {
            let expected = top(limit, &sample());
            assert_eq!(top(limit, &backwards), expected, "{limit}");
            assert_eq!(top(limit, &rotated), expected, "{limit}");
            assert_eq!(expected.0.len(), limit.min(6_usize), "{limit}");
        }
    }

    #[test]
    fn the_first_position_is_kept_with_the_group() {
        let mut kept = TopGroups::new(1_usize);
        kept.add(RunGroup {
            key: b"x".to_vec(),
            count: 3_u64,
            first: 42_u64,
        });
        assert_eq!(
            kept.into_sorted(),
            [RunGroup {
                key: b"x".to_vec(),
                count: 3_u64,
                first: 42_u64
            }]
        );
    }
}
