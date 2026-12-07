//! 並んだ連から、等しい鍵をまとめて件数を数える（正本・ADR 0041 の決定 3）。
//!
//! 受け取るのは、鍵の順（等しければ行の位置の順）に並んだ 1 件の列（[`crate::run_merge::RunMerge`] の出力）。
//! 記憶に持つのは、いま数えているまとまり 1 つだけ。
//! 並んでいることは確かめない（並んでいない列を渡すと、同じ鍵が別のまとまりとして出る）。

use crate::run_entry::RunEntry;
use crate::run_group::RunGroup;

/// 並んだ 1 件の列を、等しい鍵のまとまりの列にする。読み出しが失敗したら、その失敗を 1 度出して終わる。
#[derive(Debug)]
pub struct RunGroups<E, I: Iterator<Item = Result<RunEntry, E>>> {
    source: I,
    /// 数えている途中のまとまり。
    open: Option<RunGroup>,
    /// 失敗を出した後か、元の列が尽きた後か。
    done: bool,
}

impl<E, I: Iterator<Item = Result<RunEntry, E>>> RunGroups<E, I> {
    /// 並んだ 1 件の列 `source` をまとめる。
    #[must_use]
    pub fn new(source: I) -> Self {
        Self {
            source,
            open: None,
            done: false,
        }
    }

    /// 1 件 `entry` を数える。鍵が変わったら、数え終えたまとまりを返す。
    fn tally(&mut self, entry: RunEntry) -> Option<RunGroup> {
        if let Some(group) = self.open.as_mut().filter(|group| group.key == entry.key) {
            group.count = group.count.saturating_add(1_u64);
            return None;
        }
        self.open.replace(RunGroup {
            key: entry.key,
            count: 1_u64,
            first: entry.position,
        })
    }

    /// 元の列から読んだ 1 つ `read` を進める。出すものがあれば返す。
    fn step(&mut self, read: Option<Result<RunEntry, E>>) -> Option<Result<RunGroup, E>> {
        match read {
            Some(Ok(entry)) => self.tally(entry).map(Ok),
            Some(Err(failure)) => {
                self.done = true;
                self.open = None;
                Some(Err(failure))
            }
            None => {
                self.done = true;
                self.open.take().map(Ok)
            }
        }
    }
}

impl<E, I: Iterator<Item = Result<RunEntry, E>>> Iterator for RunGroups<E, I> {
    type Item = Result<RunGroup, E>;

    fn next(&mut self) -> Option<Self::Item> {
        while !self.done {
            let read = self.source.next();
            if let Some(out) = self.step(read) {
                return Some(out);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeMap;
    use alloc::vec;
    use alloc::vec::Vec;
    use core::iter::once;

    use super::*;
    use crate::comparison::Comparison;
    use crate::run_merge::RunMerge;
    use crate::sort_direction::SortDirection;
    use crate::sort_key_bytes::encode_sort_key;

    const UP: SortDirection = SortDirection::Ascending;

    fn entry(key: &[u8], position: u64) -> RunEntry {
        RunEntry {
            key: key.to_vec(),
            position,
        }
    }

    fn group(key: &[u8], count: u64, first: u64) -> RunGroup {
        RunGroup {
            key: key.to_vec(),
            count,
            first,
        }
    }

    #[test]
    fn equal_keys_become_one_group_with_the_count_and_the_first_position() {
        let source = [
            entry(b"", 4_u64),
            entry(b"a", 1_u64),
            entry(b"a", 3_u64),
            entry(b"a", 8_u64),
            entry(b"ab", 0_u64),
            entry(b"b", 2_u64),
            entry(b"b", 5_u64),
        ];
        let groups: Result<Vec<RunGroup>, &str> =
            RunGroups::new(source.into_iter().map(Ok)).collect();
        assert_eq!(
            groups,
            Ok(vec![
                group(b"", 1_u64, 4_u64),
                group(b"a", 3_u64, 1_u64),
                group(b"ab", 1_u64, 0_u64),
                group(b"b", 2_u64, 2_u64),
            ])
        );
    }

    #[test]
    fn nothing_in_gives_nothing_out() {
        let empty: Vec<Result<RunEntry, &str>> = Vec::new();
        assert_eq!(RunGroups::new(empty.into_iter()).next(), None);
    }

    #[test]
    fn a_failed_read_ends_the_groups_without_a_half_counted_one() {
        let before = [entry(b"a", 0_u64), entry(b"b", 1_u64)];
        let source = before
            .into_iter()
            .map(Ok)
            .chain(once(Err("途中で切れた")))
            .chain(once(Ok(entry(b"b", 2_u64))));
        let mut groups = RunGroups::new(source);
        assert_eq!(groups.next(), Some(Ok(group(b"a", 1_u64, 0_u64))));
        // 「b」は数えている途中だった。件数の足りないまとまりとして出さない。
        assert_eq!(groups.next(), Some(Err("途中で切れた")));
        assert_eq!(groups.next(), None);
    }

    /// 値の並び `cells` を文字列の鍵にして `runs` 本の連に分け、合わせてまとめた結果（鍵・件数・最初の行の位置）。
    fn counted(cells: &[&str], runs: usize) -> Result<Vec<RunGroup>, &'static str> {
        let mut parts: Vec<Vec<RunEntry>> = vec![Vec::new(); runs];
        for ((cell, position), number) in cells.iter().zip(0_u64..).zip((0..runs).cycle()) {
            let mut key = Vec::new();
            encode_sort_key(&Comparison::Text.key(Some(cell)), UP, &mut key);
            if let Some(part) = parts.get_mut(number) {
                part.push(RunEntry { key, position });
            }
        }
        let sources = parts
            .into_iter()
            .map(|mut part| {
                part.sort();
                part.into_iter().map(Ok)
            })
            .collect();
        RunGroups::new(RunMerge::new(sources)?).collect()
    }

    #[test]
    fn counting_through_the_merge_matches_a_plain_count_however_the_runs_are_cut() {
        let cells = [
            "東京都",
            "大阪府",
            "",
            "東京都",
            "愛知県",
            "東京",
            "",
            "東京都",
            "大阪府",
            "a\0b",
        ];
        // 素朴な数え方: 値ごとの件数と、最初に出た位置。
        let mut plain: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
        for (cell, position) in cells.iter().zip(0_u64..) {
            let seen = plain.entry(cell).or_insert((0_u64, position));
            seen.0 = seen.0.saturating_add(1_u64);
        }
        let expected: Vec<(u64, u64)> = plain.values().copied().collect();
        for runs in [1_usize, 2_usize, 3_usize, 10_usize, 25_usize] {
            let got = counted(&cells, runs)
                .map(|groups| groups.iter().map(|one| (one.count, one.first)).collect());
            assert_eq!(got, Ok(expected.clone()), "{runs}");
        }
    }
}
