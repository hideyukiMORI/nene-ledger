//! 並んだ連を順に合わせる（正本・ADR 0041 の決定 2・9）。
//!
//! 連はそれぞれ [`RunEntry`] の順に並んでいる。合わせた結果は全部を 1 つに並べたものと同じで、連の切れ目
//! （どこで書き出したか）にも、連を渡す順にも依らない（行の位置は 1 件ごとに違うので、等しい 2 件が無い）。
//! 連が並んでいることは確かめない（並べて書くのは書く側の仕事）。ファイルの読み書きは持たない（決定 10）。

use alloc::collections::BinaryHeap;
use alloc::vec::Vec;
use core::cmp::Reverse;

use crate::run_entry::RunEntry;

/// 並んだ連を何本か受け取り、全体の順に 1 件ずつ出す。
///
/// 連の読み出しが失敗したら、その失敗を 1 度出して終わる（失敗の後に、残りを順に見せかけて出さない）。
#[derive(Debug)]
pub struct RunMerge<E, I: Iterator<Item = Result<RunEntry, E>>> {
    sources: Vec<I>,
    /// 各連の「次の 1 件」と、その連の番号。小さいものが先に出る。
    heads: BinaryHeap<Reverse<(RunEntry, usize)>>,
}

impl<E, I: Iterator<Item = Result<RunEntry, E>>> RunMerge<E, I> {
    /// 連 `sources` を合わせる。それぞれの頭の 1 件を読む（そこで失敗すれば、その失敗）。
    ///
    /// # Errors
    ///
    /// 連の読み出しが失敗したとき、その失敗をそのまま返す。
    pub fn new(sources: Vec<I>) -> Result<Self, E> {
        let mut merge = Self {
            heads: BinaryHeap::with_capacity(sources.len()),
            sources,
        };
        for number in 0..merge.sources.len() {
            merge.pull(number)?;
        }
        Ok(merge)
    }

    /// `number` 番の連から次の 1 件を読んで、頭の集まりに入れる。連が尽きていれば何もしない。
    fn pull(&mut self, number: usize) -> Result<(), E> {
        let Some(source) = self.sources.get_mut(number) else {
            return Ok(());
        };
        if let Some(entry) = source.next().transpose()? {
            self.heads.push(Reverse((entry, number)));
        }
        Ok(())
    }
}

impl<E, I: Iterator<Item = Result<RunEntry, E>>> Iterator for RunMerge<E, I> {
    type Item = Result<RunEntry, E>;

    fn next(&mut self) -> Option<Self::Item> {
        let Reverse((entry, number)) = self.heads.pop()?;
        let pulled = self.pull(number);
        if pulled.is_err() {
            self.heads.clear();
        }
        Some(pulled.map(|()| entry))
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;
    use alloc::vec::IntoIter;

    use super::*;

    type Source = IntoIter<Result<RunEntry, &'static str>>;

    /// 種を固定した xorshift（テストは乱数の名前に頼らない・ARC-007）。
    struct Random(u64);

    impl Random {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13_u32;
            self.0 ^= self.0 >> 7_u32;
            self.0 ^= self.0 << 17_u32;
            self.0
        }

        fn below(&mut self, bound: u64) -> u64 {
            self.next().checked_rem(bound).unwrap_or(0_u64)
        }
    }

    /// 乱数の 1 件の並び（鍵は 0〜3 バイトで種類を少なくし、等しい鍵を多く作る。行の位置は 0 からの通し）。
    fn entries(count: u64) -> Vec<RunEntry> {
        let mut random = Random(0x2026_1207_u64);
        (0..count)
            .map(|position| {
                let length = random.below(4_u64);
                let key = (0..length)
                    .map(|_| u8::try_from(random.below(3_u64)).unwrap_or(0_u8))
                    .collect();
                RunEntry { key, position }
            })
            .collect()
    }

    /// `all` を `runs` 本の連に乱数で振り分け、それぞれを並べる（空の連もできる）。
    fn split(all: &[RunEntry], runs: usize, seed: u64) -> Vec<Source> {
        let mut random = Random(seed);
        let mut parts: Vec<Vec<RunEntry>> = vec![Vec::new(); runs];
        for entry in all {
            let bound = u64::try_from(runs).unwrap_or(1_u64);
            let number = usize::try_from(random.below(bound)).unwrap_or(0_usize);
            if let Some(part) = parts.get_mut(number) {
                part.push(entry.clone());
            }
        }
        parts
            .into_iter()
            .map(|mut part| {
                part.sort();
                part.into_iter().map(Ok).collect::<Vec<_>>().into_iter()
            })
            .collect()
    }

    fn merged(sources: Vec<Source>) -> Result<Vec<RunEntry>, &'static str> {
        RunMerge::new(sources)?.collect()
    }

    #[test]
    fn the_result_does_not_depend_on_how_the_runs_were_cut() {
        let all = entries(500_u64);
        let mut sorted = all.clone();
        sorted.sort();
        let cuts = [
            (1_usize, 1_u64),
            (2_usize, 2_u64),
            (2_usize, 3_u64),
            (7_usize, 4_u64),
            (64_usize, 5_u64),
            (600_usize, 6_u64),
        ];
        for (runs, seed) in cuts {
            assert_eq!(
                merged(split(&all, runs, seed)),
                Ok(sorted.clone()),
                "{runs}"
            );
        }
    }

    #[test]
    fn no_runs_and_empty_runs_merge_to_nothing() {
        assert_eq!(merged(Vec::new()), Ok(Vec::new()));
        assert_eq!(merged(split(&[], 3_usize, 1_u64)), Ok(Vec::new()));
    }

    #[test]
    fn a_failed_read_comes_out_as_the_failure() {
        let one = |key: &[u8], position: u64| {
            Ok(RunEntry {
                key: key.to_vec(),
                position,
            })
        };
        // 頭の 1 件で失敗: 合わせ始められない。
        let broken_head: Vec<Source> = vec![vec![Err("読めない")].into_iter()];
        assert_eq!(merged(broken_head), Err("読めない"));
        // 途中で失敗: その連の次を読もうとした所で失敗が出て、そこで終わる（残りの連の中身は出さない）。
        let sources: Vec<Source> = vec![
            vec![one(b"a", 0_u64), Err("途中で切れた"), one(b"z", 9_u64)].into_iter(),
            vec![one(b"b", 1_u64)].into_iter(),
        ];
        let mut merge = RunMerge::new(sources);
        let first = merge.as_mut().ok().and_then(Iterator::next);
        assert_eq!(first, Some(Err("途中で切れた")));
        let second = merge.as_mut().ok().and_then(Iterator::next);
        assert_eq!(second, None);
    }
}
