//! 正確な頻度表が上限を超えた列だけで使う HyperLogLog（ADR 0007）。
use alloc::vec::Vec;

const BITS: u32 = 14;
const SIZE: usize = 1 << BITS;
const M: u128 = 1 << BITS;
const SCALE: u128 = 1 << (65 - BITS);

/// UTF-8 の FNV-1a を最終混合して連番の上位ビットにも差を広げる。認証には使わない。
fn fingerprint(text: &str) -> u64 {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |acc, byte| {
        (acc ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    let first = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let second = (first ^ (first >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    second ^ (second >> 31)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cardinality {
    registers: Vec<u8>,
}

impl Cardinality {
    pub(crate) fn new() -> Self {
        Self {
            registers: alloc::vec![0; SIZE],
        }
    }

    pub(crate) fn add(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let hash = fingerprint(text);
        let index = usize::try_from(hash >> (64 - BITS)).unwrap_or_default();
        let tail = (hash << BITS) | (1 << (BITS - 1));
        let rank = u8::try_from(tail.leading_zeros() + 1).unwrap_or_default();
        if let Some(slot) = self.registers.get_mut(index) {
            *slot = (*slot).max(rank);
        }
    }

    pub(crate) fn estimate(&self) -> u64 {
        let mut empty = 0_u128;
        let mut sum = 0_u128;
        for &rank in &self.registers {
            empty += u128::from(rank == 0);
            sum += SCALE >> rank;
        }
        // α = 0.7213 / (1 + 1.079 / m)。積は107ビット以下。
        let numerator = 7213 * M * M * M * SCALE;
        let denominator = 10 * (1000 * M + 1079) * sum;
        let raw = (numerator + denominator / 2) / denominator;
        if raw <= M * 7 / 2 && empty > 0 {
            // 少数域は各占有数に達するまでの期待試行数を足す。対数の積分近似を避ける。
            let trials: u128 = (empty + 1..=M).map(|n| M * SCALE / n).sum();
            return u64::try_from((trials + SCALE / 2) / SCALE).unwrap_or(u64::MAX);
        }
        u64::try_from(raw).unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::Cardinality;

    #[test]
    fn cardinality_skips_empty_and_counts_repetitions_once() {
        let mut model = Cardinality::new();
        model.add("");
        assert_eq!(model.estimate(), 0);
        for _ in 0_u32..1000 {
            model.add("東京");
        }
        assert_eq!(model.estimate(), 1);
        model.add("001");
        model.add("1");
        assert_eq!(model.estimate(), 3);
    }

    #[test]
    fn cardinality_covers_both_estimation_ranges() {
        let mut model = Cardinality::new();
        for n in 1_u64..=100_000 {
            model.add(&alloc::format!("台帳-{n:08}"));
            if matches!(n, 10_001 | 40_000 | 50_000 | 100_000) {
                assert!(model.estimate().abs_diff(n) <= n / 25);
            }
        }
    }
}
