//! 列の四分位点用の線形スケールの t-digest（ADR 0007、STAT-08）。
use crate::{decimal::Decimal, decimal_sum::DecimalSum};
use alloc::vec::Vec;

/// 線形スケールの分解能。同値のまとまりを残す場合も群数は5倍未満。
const RESOLUTION: u64 = 1024;
const BUFFER: usize = 8192;

/// 入力は十進のまま。近似値を原本や選択範囲の集計に使わない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuantileDigest {
    groups: Vec<(Decimal, u64)>,
    count: u64,
}

impl QuantileDigest {
    /// 空の集計器。
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            groups: Vec::new(),
            count: 0,
        }
    }
    /// 1件追加。集約できない桁数なら以降の概算を断念する。
    #[must_use]
    pub fn push(&mut self, value: Decimal) -> bool {
        if self.groups.len() >= BUFFER {
            return false;
        }
        self.groups.push((value, 1));
        self.count = self.count.saturating_add(1);
        self.groups.len() < BUFFER || self.compress().is_some()
    }

    fn compress(&mut self) -> Option<()> {
        self.groups.sort_unstable_by(|a, b| a.0.total_cmp(b.0));
        let limit = (self.count / RESOLUTION).max(1);
        let runs = self.groups.chunk_by(|a, b| a.0.total_cmp(b.0).is_eq());
        if runs.clone().take(1025).count() <= 1024 {
            let mut exact = Vec::new();
            for run in runs {
                combine(run, limit, &mut exact)?;
            }
            self.groups = exact;
            return Some(());
        }
        let mut merged = Vec::new();
        combine(&self.groups, limit, &mut merged)?;
        self.groups = merged;
        Some(())
    }

    fn middle(&self, offset: u64, len: u64) -> Option<Decimal> {
        let at = |index: u64| {
            let mut covered = 0_u64;
            self.groups.iter().find_map(|&(mean, weight)| {
                covered = covered.saturating_add(weight);
                (covered > index).then_some(mean)
            })
        };
        let low = at(offset + len.checked_sub(1)? / 2)?;
        let high = at(offset + len / 2)?;
        if low.total_cmp(high).is_eq() {
            Some(low.trimmed())
        } else {
            DecimalSum::midpoint(low, high)
        }
    }

    /// 正確な集計と同じ上下半分の順位で重心を選ぶ。空か桁あふれなら結果を返さない。
    #[must_use]
    pub fn quartiles(mut self) -> Option<[Decimal; 3]> {
        if self.groups.len() >= BUFFER {
            return None;
        }
        self.compress()?;
        let half = (self.count / 2).max(1);
        Some([
            self.middle(0, half)?,
            self.middle(0, self.count)?,
            self.middle(self.count.checked_sub(half)?, half)?,
        ])
    }
}

fn combine(
    mut tail: &[(Decimal, u64)],
    limit: u64,
    merged: &mut Vec<(Decimal, u64)>,
) -> Option<()> {
    while let Some(&(first, weight)) = tail.first() {
        let (n, size) = extent(tail, weight, limit)?;
        let (cluster, rest) = tail.split_at_checked(n)?;
        let mean = if n == 1 {
            first
        } else {
            centroid(cluster, size)?
        };
        merged.push((mean, size));
        tail = rest;
    }
    Some(())
}

fn extent(tail: &[(Decimal, u64)], weight: u64, limit: u64) -> Option<(usize, u64)> {
    let mut size = weight;
    let mut n = 1_usize;
    for &(_, next) in tail.iter().skip(1) {
        if size.checked_add(next)? > limit {
            break;
        }
        size += next;
        n += 1;
    }
    Some((n, size))
}

fn centroid(cluster: &[(Decimal, u64)], size: u64) -> Option<Decimal> {
    let low = cluster.first()?.0;
    let high = cluster.last()?.0;
    if low.total_cmp(high).is_eq() {
        return Some(low.trimmed());
    }
    let mut sum = DecimalSum::ZERO;
    for &(mean, weight) in cluster {
        let mantissa = mean.mantissa().checked_mul(i128::from(weight))?;
        sum.add(Decimal::new(mantissa, mean.scale()));
    }
    let average = sum.total()?.average(size)?.trimmed();
    if average.total_cmp(low).is_lt() || average.total_cmp(high).is_gt() {
        return None;
    }
    Some(average)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_bounds_storage_and_keeps_weights() {
        let mut digest = QuantileDigest::empty();
        for i in 0..100_000_u64 {
            assert!(digest.push(Decimal::new(i128::from((i * 73) % 100_000) - 50_000, 1)));
            assert!(digest.groups.len() < BUFFER);
        }
        digest.compress().unwrap();
        assert_eq!(digest.groups.iter().map(|g| g.1).sum::<u64>(), 100_000);
        assert!(digest.groups.iter().all(|g| g.1 <= 100_000 / RESOLUTION));
        for (estimate, target) in digest
            .quartiles()
            .unwrap()
            .into_iter()
            .zip([-2500_i128, 0, 2500])
        {
            assert!(estimate.total_cmp(Decimal::new(target - 30, 0)).is_gt());
            assert!(estimate.total_cmp(Decimal::new(target + 30, 0)).is_lt());
        }
    }

    #[test]
    fn digest_preserves_midpoint_between_two_large_tied_groups() {
        for step in [1_u64, 99_999, 29_831] {
            let mut digest = QuantileDigest::empty();
            for i in 0..100_000_u64 {
                let group = (i * step % 100_000) / 50_000;
                assert!(digest.push(Decimal::new(i128::from(group) * 10_000, 0)));
            }
            assert_eq!(
                digest.quartiles(),
                Some([Decimal::ZERO, Decimal::new(5000, 0), Decimal::new(10000, 0)])
            );
        }
    }

    #[test]
    fn digest_keeps_equal_extremes_and_refuses_overflow() {
        assert_eq!(QuantileDigest::empty().quartiles(), None);
        let mut digest = QuantileDigest::empty();
        let max = Decimal::new(i128::MAX, 0);
        for _ in 0..BUFFER {
            assert!(digest.push(max));
        }
        assert_eq!(digest.quartiles(), Some([max; 3]));
        assert_eq!(centroid(&[(Decimal::new(1, 0), 1), (max, 1)], 2), None);
    }
}
