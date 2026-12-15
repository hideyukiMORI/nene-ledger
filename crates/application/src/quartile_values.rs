//! 数として読めた値の四分位点（STAT-01）。列の要約が終わったら原値を手放す。
use alloc::vec::Vec;
use nene_ledger_core::decimal::Decimal;

pub(crate) const LIMIT: usize = 1_048_576;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct QuartileValues {
    values: Option<Vec<Decimal>>,
    digest: Option<nene_ledger_core::quantile_digest::QuantileDigest>,
}

impl QuartileValues {
    pub(crate) const fn empty() -> Self {
        Self {
            values: Some(Vec::new()),
            digest: None,
        }
    }

    pub(crate) fn push(&mut self, number: Decimal) {
        if let Some(values) = &mut self.values {
            if values.len() < LIMIT {
                values.push(number);
            } else {
                self.values = None;
            }
        }
    }

    /// 列の要約だけ、上限を超える際にそれまでの全数を重心に移す。
    pub(crate) fn push_summary(&mut self, number: Decimal) {
        if self.values.as_ref().is_some_and(|v| v.len() < LIMIT) {
            self.push(number);
            return;
        }
        if let Some(values) = self.values.take() {
            let mut digest = nene_ledger_core::quantile_digest::QuantileDigest::empty();
            if values.into_iter().all(|v| digest.push(v)) {
                self.digest = Some(digest);
            }
        }
        if let Some(digest) = &mut self.digest
            && !digest.push(number)
        {
            self.digest = None;
        }
    }

    pub(crate) fn estimates(&mut self) -> Option<[Decimal; 3]> {
        self.digest.take()?.quartiles()
    }

    /// 値を手放す前に最小～最大を4等分。内側の境界は右の区間に含める。
    pub(crate) fn histogram(&self, limits: (Decimal, Decimal)) -> Option<[u64; 4]> {
        let values = self.values.as_ref().filter(|v| !v.is_empty())?;
        if limits.0.total_cmp(limits.1).is_eq() {
            return Some([u64::try_from(values.len()).ok()?, 0, 0, 0]);
        }
        let edges = boundaries(limits)?;
        let mut bins = [0_u64; 4];
        for value in values {
            let index = edges.partition_point(|edge| !edge.total_cmp(*value).is_gt());
            let count = bins.get_mut(index)?;
            *count = count.checked_add(1)?;
        }
        Some(bins)
    }

    pub(crate) fn take_median(&mut self) -> Option<Decimal> {
        median(&mut self.values.take()?)
    }

    /// 中央値を選ぶと上下に分かれる。奇数個では中央の1件を外す。1件なら3点ともその値。
    pub(crate) fn finish(&mut self) -> Option<[Option<Decimal>; 3]> {
        let mut values = self.values.take()?;
        let len = values.len();
        if len == 0 {
            return None;
        }
        let middle = median(&mut values);
        if len == 1 {
            return Some([middle; 3]);
        }
        let lower = median(values.get_mut(..len / 2)?);
        let upper = median(values.get_mut(len.div_ceil(2)..)?);
        Some([lower, middle, upper])
    }
}

/// 等幅の境界が正確に表せない場合は分布を出さない。表示と集計で共用する。
pub(crate) fn boundaries((low, high): (Decimal, Decimal)) -> Option<[Decimal; 3]> {
    use nene_ledger_core::decimal_sum::DecimalSum;
    let middle = DecimalSum::midpoint(low, high)?;
    Some([
        DecimalSum::midpoint(low, middle)?,
        middle,
        DecimalSum::midpoint(middle, high)?,
    ])
}

fn median(values: &mut [Decimal]) -> Option<Decimal> {
    let len = values.len();
    if len == 0 {
        return None;
    }
    let (lower, pivot, _) = values.select_nth_unstable_by(len / 2, |a, b| a.total_cmp(*b));
    if !len.is_multiple_of(2) {
        return Some(pivot.trimmed());
    }
    let other = lower.iter().copied().max_by(|a, b| a.total_cmp(*b))?;
    nene_ledger_core::decimal_sum::DecimalSum::midpoint(*pivot, other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quartiles_match_sorted_halves_for_odd_even_and_equal_values() {
        for len in 1_usize..=256 {
            let mut ranks = QuartileValues::empty();
            let mut sorted = Vec::new();
            for i in 0..len {
                let n = i128::try_from((i * 53 + len * 23) % 101).unwrap() - 50;
                ranks.push(Decimal::new(n, 1));
                sorted.push(n);
            }
            sorted.sort_unstable();
            let reference = |slice: &[i128]| {
                let sum = slice[(slice.len() - 1) / 2] + slice[slice.len() / 2];
                Some(Decimal::new(sum * 5, 2).trimmed())
            };
            let half = (len / 2).max(1);
            let expected = [
                reference(&sorted[..half]),
                reference(&sorted),
                reference(&sorted[len - half..]),
            ];
            assert_eq!(ranks.finish(), Some(expected), "{len}");
            assert!(ranks.values.is_none());
        }
    }

    fn mixed_scale(n: i128) -> Decimal {
        if n % 2 == 0 {
            Decimal::new(n, 1)
        } else {
            Decimal::new(n * 10, 2)
        }
    }

    #[test]
    fn histogram_matches_integer_intervals_for_mixed_scales() {
        for width in 1..=257_i128 {
            let mut ranks = QuartileValues::empty();
            let mut expected = [0_u64; 4];
            for offset in 0..=width {
                let n = offset - 103;
                ranks.push(mixed_scale(n));
                expected[usize::try_from((offset * 4 / width).min(3)).unwrap()] += 1;
            }
            let limits = (Decimal::new(-103, 1), Decimal::new(width - 103, 1));
            assert_eq!(ranks.histogram(limits), Some(expected));
            assert!(ranks.finish().is_some());
            assert_eq!(ranks.histogram(limits), None);
        }
    }

    #[test]
    fn histogram_equal_values_and_unrepresentable_edges() {
        let mut ranks = QuartileValues::empty();
        let equal = (Decimal::new(10, 1), Decimal::new(1, 0));
        assert_eq!(ranks.histogram(equal), None);
        ranks.push(equal.0);
        ranks.push(equal.1);
        assert_eq!(ranks.histogram(equal), Some([2, 0, 0, 0]));
        let max = Decimal::new(i128::MAX, 0);
        ranks.push(max);
        assert_eq!(ranks.histogram((equal.0, max)), None);
        assert!(ranks.finish().is_some());
    }

    #[test]
    fn quartiles_limit_discards_the_entire_set() {
        let mut ranks = QuartileValues::empty();
        for _ in 0..LIMIT {
            ranks.push(Decimal::ZERO);
        }
        assert_eq!(ranks.values.as_ref().unwrap().len(), LIMIT);
        ranks.push(Decimal::new(1, 0));
        ranks.push(Decimal::new(2, 0));
        assert_eq!(ranks.histogram((Decimal::ZERO, Decimal::new(2, 0))), None);
        assert_eq!(ranks.finish(), None);
    }
}
