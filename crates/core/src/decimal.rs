//! 10 進の固定小数点の数（合計を正確に出すため・浮動小数を使わない）。

use alloc::string::String;

/// 平均を出す小数点以下の桁数。
pub const AVERAGE_SCALE: u32 = 6;

/// 10 進の固定小数点の数。値は `mantissa / 10^scale`。`0.1 + 0.2` は正確に `0.3` になる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Decimal {
    mantissa: i128,
    scale: u32,
}

/// 負でない数 `left.0 / 10^left.1` と `right.0 / 10^right.1` を比べる。桁の少ないほうに 10 の冪を掛ける代わりに、
/// 桁の多いほうを割って商と余りで比べる（掛け算の桁あふれが起きない）。
fn magnitude_cmp(left: (u128, u32), right: (u128, u32)) -> core::cmp::Ordering {
    if left.1 > right.1 {
        return magnitude_cmp(right, left).reverse();
    }
    // 10 の冪が u128 を超えるなら、商は 0 で余りは割られる数そのもの。
    let (quotient, remainder) = 10_u128
        .checked_pow(right.1.saturating_sub(left.1))
        .and_then(|power| Some((right.0.checked_div(power)?, right.0.checked_rem(power)?)))
        .unwrap_or((0_u128, right.0));
    left.0.cmp(&quotient).then(if remainder == 0_u128 {
        core::cmp::Ordering::Equal
    } else {
        core::cmp::Ordering::Less
    })
}

impl Decimal {
    /// 0。
    pub const ZERO: Self = Self {
        mantissa: 0,
        scale: 0,
    };

    /// 仮数 `mantissa` と小数点以下の桁数 `scale` から作る。
    #[must_use]
    pub fn new(mantissa: i128, scale: u32) -> Self {
        Self { mantissa, scale }
    }

    /// 仮数。
    #[must_use]
    pub fn mantissa(self) -> i128 {
        self.mantissa
    }

    /// 小数点以下の桁数。
    #[must_use]
    pub fn scale(self) -> u32 {
        self.scale
    }

    /// 足し算。小数点以下の桁の多いほうにそろえる。桁あふれなら `None`。
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        let scale = self.scale.max(other.scale);
        let left = self.rescaled(scale)?;
        let right = other.rescaled(scale)?;
        Some(Self {
            mantissa: left.checked_add(right)?,
            scale,
        })
    }

    /// 大きさを比べる。小数点以下の桁の多いほうにそろえて比べ、そろえて桁あふれなら `None`（範囲の最小と最大・
    /// GitHub Issue #389）。`1.0` と `1` は等しい。
    #[must_use]
    pub fn checked_cmp(self, other: Self) -> Option<core::cmp::Ordering> {
        let scale = self.scale.max(other.scale);
        Some(self.rescaled(scale)?.cmp(&other.rescaled(scale)?))
    }

    /// 大きさを比べる。桁をそろえずに比べるので、どの 2 つも比べられる（並べ替えの比較・ADR 0040 の決定 3）。
    /// `1.0` と `1` は等しい。[`Self::checked_cmp`] が答えを出す組では、同じ答えになる。
    #[must_use]
    pub fn total_cmp(self, other: Self) -> core::cmp::Ordering {
        if self.scale == other.scale {
            return self.mantissa.cmp(&other.mantissa);
        }
        let signs = self.mantissa.signum().cmp(&other.mantissa.signum());
        if signs != core::cmp::Ordering::Equal {
            return signs;
        }
        let magnitudes = magnitude_cmp(
            (self.mantissa.unsigned_abs(), self.scale),
            (other.mantissa.unsigned_abs(), other.scale),
        );
        if self.mantissa < 0_i128 {
            magnitudes.reverse()
        } else {
            magnitudes
        }
    }

    /// `count` 個で割った平均を、小数点以下 `AVERAGE_SCALE` 桁で四捨五入する（0.5 は 0 から遠い側へ）。
    /// `count` が 0 か桁あふれなら `None`。
    #[must_use]
    pub fn average(self, count: u64) -> Option<Self> {
        if count == 0 {
            return None;
        }
        if self.scale <= AVERAGE_SCALE {
            return self.average_widened(count);
        }
        // 残す桁の次の1桁だけで四捨五入できる。個数と10の冪で順に0方向へ
        // 切り捨ててもこの桁は変わらない。仮数の2倍や個数との積を作らない（#1137）。
        let shift = self.scale.checked_sub(AVERAGE_SCALE)?.checked_sub(1)?;
        let quotient = self.mantissa.checked_div(i128::from(count))?;
        // 10^39 以上なら i128 のどの仮数もこの桁までで0。
        let digit = 10_i128.checked_pow(shift).map_or(0, |unit| quotient / unit);
        let adjustment = if (digit % 10).unsigned_abs() >= 5 {
            digit.signum()
        } else {
            0
        };
        let mantissa = (digit / 10).checked_add(adjustment)?;
        Some(Self {
            mantissa,
            scale: AVERAGE_SCALE,
        })
    }

    /// 小数点以下が [`AVERAGE_SCALE`] 桁以下の数の平均。先に割ってから桁を広げる（合計の仮数 × 10^6 が i128 を
    /// 越える大きな合計でも、平均が表せれば出す・GitHub Issue #42）。
    fn average_widened(self, count: u64) -> Option<Self> {
        let divisor = i128::from(count);
        let factor = 10_i128.checked_pow(AVERAGE_SCALE.checked_sub(self.scale)?)?;
        let (quotient, remainder) = (self.mantissa / divisor, self.mantissa % divisor);
        // 余りを広げて割り、0.5 は 0 から遠い側へ（余りは |余り| < count なので広げても収まる）。
        let widened = remainder.checked_abs()?.checked_mul(factor)?;
        let rounded = widened
            .checked_mul(2)?
            .checked_add(divisor)?
            .checked_div(divisor.checked_mul(2)?)?;
        let signed = if self.mantissa < 0 { -rounded } else { rounded };
        Some(Self {
            mantissa: quotient.checked_mul(factor)?.checked_add(signed)?,
            scale: AVERAGE_SCALE,
        })
    }

    /// 小数点以下の末尾の 0 を落とした数（`1.500000` → `1.5`・`2.000000` → `2`）。
    #[must_use]
    pub fn trimmed(self) -> Self {
        let mut value = self;
        while value.scale > 0 && value.mantissa % 10 == 0 {
            value.mantissa /= 10;
            value.scale = value.scale.saturating_sub(1);
        }
        value
    }

    /// 符号・整数部・小数部の文字列（`-1234.50`）。区切りは付けない。
    #[must_use]
    pub fn to_plain(self) -> String {
        let digits = alloc::format!("{}", self.mantissa.unsigned_abs());
        let scale = usize::try_from(self.scale).unwrap_or(usize::MAX);
        let padded = if digits.len() <= scale {
            alloc::format!(
                "{}{digits}",
                "0".repeat(scale.saturating_sub(digits.len()).saturating_add(1))
            )
        } else {
            digits
        };
        let (whole, fraction) = padded.split_at(padded.len().saturating_sub(scale));
        let sign = if self.mantissa < 0 { "-" } else { "" };
        if fraction.is_empty() {
            alloc::format!("{sign}{whole}")
        } else {
            alloc::format!("{sign}{whole}.{fraction}")
        }
    }

    /// 小数点以下を `scale` 桁にした仮数。桁あふれなら `None`。
    fn rescaled(self, scale: u32) -> Option<i128> {
        let factor = 10_i128.checked_pow(scale.checked_sub(self.scale)?)?;
        self.mantissa.checked_mul(factor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(mantissa: i128, scale: u32) -> Decimal {
        Decimal::new(mantissa, scale)
    }

    #[test]
    fn equal_scales_compare_signed_mantissas_at_both_extremes() {
        let values = [i128::MIN, i128::MIN + 1, -1, 0, 1, i128::MAX - 1, i128::MAX];
        for scale in [0, 1, 6, 38, 39, u32::MAX] {
            for (left, right) in values.into_iter().flat_map(|a| values.map(|b| (a, b))) {
                let actual = number(left, scale).total_cmp(number(right, scale));
                assert_eq!(actual, left.cmp(&right));
            }
        }
    }

    #[test]
    fn the_total_order_needs_no_common_scale() {
        use core::cmp::Ordering;
        let cases = [
            (number(1, 0), number(10, 1), Ordering::Equal),
            (number(110, 2), number(11, 1), Ordering::Equal),
            (number(0, 0), number(0, 38), Ordering::Equal),
            (number(0, 0), number(0, 90), Ordering::Equal),
            (number(9, 0), number(10, 0), Ordering::Less),
            (number(-9, 0), number(-10, 0), Ordering::Greater),
            (number(-1, 3), number(0, 0), Ordering::Less),
            (number(1, 38), number(0, 0), Ordering::Greater),
            (number(15, 1), number(149, 2), Ordering::Greater),
            (number(-15, 1), number(-149, 2), Ordering::Less),
            // 桁をそろえると i128 を超える組（`checked_cmp` は答えられない）。
            (number(i128::MAX, 0), number(1, 38), Ordering::Greater),
            (number(i128::MIN, 0), number(-1, 38), Ordering::Less),
            (
                number(i128::MAX, 0),
                number(i128::MAX, 1),
                Ordering::Greater,
            ),
            (number(i128::MIN, 0), number(i128::MAX, 38), Ordering::Less),
            (number(1, 0), number(i128::MAX, 38), Ordering::Less),
            (number(1, 0), number(i128::MAX, 39), Ordering::Greater),
            (number(1, 0), number(1, 90), Ordering::Greater),
            (number(-1, 0), number(-1, 90), Ordering::Less),
        ];
        for (left, right, expected) in cases {
            assert_eq!(left.total_cmp(right), expected, "{left:?} {right:?}");
            assert_eq!(
                right.total_cmp(left),
                expected.reverse(),
                "{right:?} {left:?}"
            );
        }
        assert_eq!(number(i128::MAX, 0).checked_cmp(number(1, 38)), None);
    }

    /// 種を固定した乱数の数（仮数は 0〜19 桁・符号つき、小数は 0〜21 桁）。
    fn random_numbers(count: usize) -> alloc::vec::Vec<Decimal> {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut next = || {
            state ^= state << 13_u32;
            state ^= state >> 7_u32;
            state ^= state << 17_u32;
            state
        };
        (0..count)
            .map(|_| {
                let digits = u32::try_from(next() % 20_u64).unwrap();
                let mantissa = i128::from(next()) % 10_i128.pow(digits).max(2_i128);
                let sign = i128::from(next() % 2_u64) * 2_i128 - 1_i128;
                number(mantissa * sign, u32::try_from(next() % 22_u64).unwrap())
            })
            .collect()
    }

    /// 種を固定した乱数の組で、`checked_cmp` が答えを出すときは同じ答えになる。
    #[test]
    fn the_total_order_agrees_with_the_checked_one() {
        let numbers = random_numbers(40_000);
        let answered = numbers
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[left, right]| (*left, *right))
            .filter_map(|(left, right)| Some((left.total_cmp(right), left.checked_cmp(right)?)))
            .inspect(|(total, checked)| assert_eq!(total, checked))
            .count();
        assert!(answered > 15_000, "{answered}");
    }

    #[test]
    fn addition_is_exact_in_decimal() {
        // 0.1 + 0.2 = 0.3（浮動小数なら 0.30000000000000004）。
        assert_eq!(number(1, 1).checked_add(number(2, 1)), Some(number(3, 1)));
        assert_eq!(
            number(150, 2).checked_add(number(2, 0)),
            Some(number(350, 2))
        );
        assert_eq!(
            Decimal::ZERO.checked_add(number(-5, 0)),
            Some(number(-5, 0))
        );
        assert_eq!(number(i128::MAX, 0).checked_add(number(1, 0)), None);
        assert_eq!(number(1, 0).checked_add(number(1, 40)), None);
    }

    #[test]
    fn averages_round_half_away_from_zero_at_six_places() {
        // 10 / 3 = 3.333333…、2 / 3 = 0.666667、-2 / 3 = -0.666667、1 / 8 = 0.125。
        assert_eq!(number(10, 0).average(3), Some(number(3_333_333, 6)));
        assert_eq!(number(2, 0).average(3), Some(number(666_667, 6)));
        assert_eq!(number(-2, 0).average(3), Some(number(-666_667, 6)));
        assert_eq!(
            number(1, 0).average(8).map(Decimal::trimmed),
            Some(number(125, 3))
        );
        // 小数点以下が 6 桁より多い値は 6 桁に丸める。
        assert_eq!(number(12_345_678, 7).average(1), Some(number(1_234_568, 6)));
        assert_eq!(number(1, 0).average(0), None);
    }

    #[test]
    fn averages_keep_the_rounding_digit_even_at_scale_38() {
        let unit = 10_i128.pow(38);
        assert_eq!(number(1 - unit, 38).average(3), Some(number(-333_333, 6)));
        assert_eq!(
            number(i128::MIN, 38).average(1),
            Some(number(-1_701_412, 6))
        );
        assert_eq!(number(i128::MAX, 38).average(u64::MAX), Some(number(0, 6)));
        let half = 15 * 10_i128.pow(31);
        for sign in [-1_i128, 1] {
            assert_eq!(number(sign * half, 38).average(3), Some(number(sign, 6)));
            assert_eq!(number(sign * (half - 1), 38).average(3), Some(number(0, 6)));
        }
    }

    #[test]
    fn numbers_print_plainly() {
        assert_eq!(number(-123_450, 2).to_plain(), "-1234.50");
        assert_eq!(number(5, 3).to_plain(), "0.005");
        assert_eq!(number(42, 0).to_plain(), "42");
        assert_eq!(number(2_000_000, 6).trimmed().to_plain(), "2");
        assert_eq!(number(0, 0).to_plain(), "0");
        assert_eq!(number(-5, 1).to_plain(), "-0.5");
    }

    /// 合計の仮数 × 10^6 が i128 を越えても、平均が表せれば出す（GitHub Issue #42。前は |合計| が約 1.7e32 を越えると消えた）。
    #[test]
    fn the_average_of_a_huge_sum_is_still_given() {
        // 4e32 × 10^6 は i128 を越えるが、平均 1e32 × 10^6 は収まる。
        let huge = Decimal::new(4 * 10_i128.pow(32), 0);
        assert_eq!(huge.average(4), Some(Decimal::new(10_i128.pow(38), 6)));
        assert_eq!(
            Decimal::new(10, 0).average(3),
            Some(Decimal::new(3_333_333, 6))
        );
        assert_eq!(
            Decimal::new(-10, 0).average(3),
            Some(Decimal::new(-3_333_333, 6))
        );
        assert_eq!(
            Decimal::new(5, 0).average(2),
            Some(Decimal::new(2_500_000, 6))
        );
        assert_eq!(Decimal::new(-1, 6).average(2), Some(Decimal::new(-1, 6)));
        assert_eq!(Decimal::new(1, 6).average(3), Some(Decimal::new(0, 6)));
    }

    /// 小数点以下の桁が違っても値で比べ、そろえて桁あふれなら比べない（GitHub Issue #389）。
    #[test]
    fn values_compare_across_scales() {
        use core::cmp::Ordering;
        assert_eq!(
            Decimal::new(10, 1).checked_cmp(Decimal::new(1, 0)),
            Some(Ordering::Equal)
        );
        assert_eq!(
            Decimal::new(-15, 1).checked_cmp(Decimal::new(-1, 0)),
            Some(Ordering::Less)
        );
        assert_eq!(
            Decimal::new(1_234, 2).checked_cmp(Decimal::new(12, 0)),
            Some(Ordering::Greater)
        );
        assert_eq!(
            Decimal::new(i128::MAX, 0).checked_cmp(Decimal::new(1, 30)),
            None
        );
    }
}
