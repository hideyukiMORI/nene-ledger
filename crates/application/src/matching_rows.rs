//! 保存順で一致した行の集合。512行ごとの累計で行番号と表示位置を相互に引く。
use alloc::vec::Vec;

const WORDS: usize = 8;

/// 表の行数が既知で、保存順に読む絞り込み用。位置は両方向とも0始まり。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchingRows {
    limit: u64,
    words: Vec<u64>,
    before: Vec<usize>,
    len: usize,
    last: Option<u64>,
}

impl MatchingRows {
    /// 全行のビット列と累計の配列に必要なバイト数。
    #[must_use]
    pub fn storage(limit: u64) -> Option<usize> {
        let words = usize::try_from(limit.div_ceil(64)).ok()?;
        let ranks = words.div_ceil(WORDS).checked_mul(size_of::<usize>())?;
        words.checked_mul(size_of::<u64>())?.checked_add(ranks)
    }

    /// 全行のビット列と累計を確保できないときは作らない。
    #[must_use]
    pub fn new(limit: u64) -> Option<Self> {
        let count = usize::try_from(limit.div_ceil(64)).ok()?;
        let mut words = Vec::new();
        words.try_reserve_exact(count).ok()?;
        words.resize(count, 0);
        let mut before = Vec::new();
        before.try_reserve_exact(count.div_ceil(WORDS)).ok()?;
        Some(Self {
            limit,
            words,
            before,
            len: 0,
            last: None,
        })
    }

    /// 前の行より大きい表内の行だけを受け取る。空の区間の累計も同時に確定する。
    #[must_use]
    pub fn push(&mut self, line: u64) -> bool {
        if line >= self.limit || self.last.is_some_and(|last| last >= line) {
            return false;
        }
        let Ok(index) = usize::try_from(line / 64) else {
            return false;
        };
        let Some(word) = self.words.get_mut(index) else {
            return false;
        };
        self.before
            .resize((index / WORDS).saturating_add(1), self.len);
        *word |= 1_u64 << (line % 64);
        self.len = self.len.saturating_add(1);
        self.last = Some(line);
        true
    }

    /// 一致した行数。
    #[must_use]
    pub fn count(&self) -> usize {
        self.len
    }

    /// 指定行より前の一致件数。指定行の一致・不一致には依存しない。
    #[must_use]
    pub fn rank(&self, line: u64) -> usize {
        if self.last.is_none_or(|last| line > last) {
            return self.len;
        }
        let Ok(index) = usize::try_from(line / 64) else {
            return self.len;
        };
        let block = index / WORDS;
        let Some(&start) = self.before.get(block) else {
            return self.len;
        };
        let whole = self
            .words
            .get(block.saturating_mul(WORDS)..index)
            .unwrap_or_default();
        let mask = (1_u64 << (line % 64)).wrapping_sub(1);
        let tail = self.words.get(index).copied().unwrap_or_default() & mask;
        whole
            .iter()
            .chain(core::iter::once(&tail))
            .fold(start, |sum, word| {
                sum.saturating_add(usize::try_from(word.count_ones()).unwrap_or_default())
            })
    }

    /// この行が一致したときだけ表示位置を返す。
    #[must_use]
    pub fn position(&self, line: u64) -> Option<usize> {
        let word = self.words.get(usize::try_from(line / 64).ok()?)?;
        (word & (1_u64 << (line % 64)) != 0).then(|| self.rank(line))
    }

    /// 表示位置から保存順の行番号を返す。
    #[must_use]
    pub fn original(&self, index: usize) -> Option<u64> {
        if index >= self.len {
            return None;
        }
        let block = self
            .before
            .partition_point(|&count| count <= index)
            .checked_sub(1)?;
        let start = block.checked_mul(WORDS)?;
        let mut within = index.checked_sub(*self.before.get(block)?)?;
        for (offset, &word) in self.words.get(start..)?.iter().take(WORDS).enumerate() {
            let ones = usize::try_from(word.count_ones()).unwrap_or_default();
            if within < ones {
                let base = u64::try_from(start.checked_add(offset)?)
                    .ok()?
                    .checked_mul(64)?;
                return base.checked_add(select(word, within));
            }
            within = within.checked_sub(ones)?;
        }
        None
    }
}

fn select(mut word: u64, within: usize) -> u64 {
    if word == u64::MAX {
        return u64::try_from(within).unwrap_or_default();
    }
    for _ in 0..within {
        word &= word.wrapping_sub(1);
    }
    u64::from(word.trailing_zeros())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_rows_agree_with_sorted_positions() {
        for limit in [0, 1, 63, 64, 65, 511, 512, 513, 4097, 65537] {
            for stride in [1, 2, 5, 31, 63, 64, 65, 512, 1537, 100_000] {
                compare(limit, stride);
            }
        }
    }

    fn compare(limit: u64, stride: usize) {
        let mut rows = MatchingRows::new(limit).unwrap();
        let expected: Vec<_> = (0..limit).step_by(stride).collect();
        for (index, &line) in expected.iter().enumerate() {
            assert!(rows.push(line));
            assert!(!rows.push(line));
            assert_eq!(rows.original(index), Some(line));
        }
        assert!(!rows.push(0));
        assert!(!rows.push(limit));
        assert!(!rows.push(u64::MAX));
        assert_eq!(rows.count(), expected.len());
        assert_eq!(rows.original(expected.len()), None);
        verify(&rows, &expected, limit);
    }

    fn verify(rows: &MatchingRows, expected: &[u64], limit: u64) {
        for line in 0..=limit {
            assert_eq!(rows.rank(line), expected.partition_point(|&n| n < line));
            assert_eq!(rows.position(line), expected.binary_search(&line).ok());
        }
        for (i, &line) in expected.iter().enumerate() {
            assert_eq!(rows.original(i), Some(line));
        }
    }
}
