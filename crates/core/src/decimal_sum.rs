//! 10 進の数を足し合わせる（足す順に依らない合計・GitHub Issue #42）。

use crate::decimal::Decimal;

/// 小数点以下の最大の桁数（10^38 が i128 に収まる）。これより細かい数を足すと桁あふれとする。
const MAX_SCALE: u32 = 38;

/// 10 進の数の合計。整数部と小数部を別に足す（`|小数部| < 10^scale`）。
///
/// 1 つの [`Decimal`] に足していくと、大きい数の後に小数の細かい数が来たとき、大きい数を細かい桁にそろえて
/// i128 を越え、後で打ち消す数が来ても戻らない（`[1e21, 1e-18, -1e21]` が桁あふれで、順を変えると `1e-18`）。
/// 整数部と小数部を分けて持てば、途中の合計は桁をそろえずに済み、最後の合計が表せる限り順に依らない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecimalSum {
    whole: i128,
    fraction: i128,
    scale: u32,
    overflowed: bool,
}

impl DecimalSum {
    /// 0。
    pub const ZERO: Self = Self {
        whole: 0,
        fraction: 0,
        scale: 0,
        overflowed: false,
    };

    /// `number` を足す。整数部が i128 を越えるか、小数点以下が 38 桁を越えれば、以後は桁あふれ。
    pub fn add(&mut self, number: Decimal) {
        if self.overflowed {
            return;
        }
        if self.added(number).is_none() {
            self.overflowed = true;
        }
    }

    fn added(&mut self, number: Decimal) -> Option<()> {
        let scale = number.scale();
        if scale > MAX_SCALE {
            return None;
        }
        let own = 10_i128.checked_pow(scale)?;
        let (whole, fraction) = (number.mantissa() / own, number.mantissa() % own);
        if scale > self.scale {
            self.fraction = self
                .fraction
                .checked_mul(10_i128.checked_pow(scale - self.scale)?)?;
            self.scale = scale;
        }
        let fraction = fraction.checked_mul(10_i128.checked_pow(self.scale - scale)?)?;
        let unit = 10_i128.checked_pow(self.scale)?;
        // 小数部はそれぞれ絶対値が unit 未満。同符号で足しきれない場合だけ
        // 先に整数部へ ±1 を送り、逆符号にした残りを足す（#1124）。
        let (carry, remainder) = if let Some(sum) = self.fraction.checked_add(fraction) {
            (sum / unit, sum % unit)
        } else {
            let sign = fraction.signum();
            let rest = fraction.checked_sub(sign.checked_mul(unit)?)?;
            (sign, self.fraction.checked_add(rest)?)
        };
        self.whole = self.whole.checked_add(whole)?.checked_add(carry)?;
        self.fraction = remainder;
        Some(())
    }

    /// 順位で選んだ二数の中点。丸めず、表せなければ None。入力は数の読み取り範囲（小数38桁まで）。
    #[must_use]
    pub fn midpoint(first: Decimal, second: Decimal) -> Option<Decimal> {
        let first_trimmed = first.trimmed();
        let second_trimmed = second.trimmed();
        let (a, b) = if first_trimmed.scale() <= second_trimmed.scale() {
            (first_trimmed, second_trimmed)
        } else {
            (second_trimmed, first_trimmed)
        };
        let scale = b.scale();
        let mut sum = Self::ZERO;
        // 桁をそろえた合計が奇数なら、正確な答えにはもう1桁必要。
        let left_odd = a.scale() == scale && a.mantissa() % 2 != 0;
        if left_odd != (b.mantissa() % 2 != 0) {
            sum.add(a);
            sum.add(b);
            return Some(Decimal::new(
                sum.total()?.mantissa().checked_mul(5)?,
                scale.checked_add(1)?,
            ));
        }
        // 合計や桁合わせの途中であふれないように、先に半分にして余りを戻す。
        sum.add(Decimal::new(a.mantissa() / 2, a.scale()));
        sum.add(Decimal::new(b.mantissa() / 2, scale));
        if a.scale() == scale {
            let rest = a.mantissa() % 2 + b.mantissa() % 2;
            sum.add(Decimal::new(rest / 2, scale));
        } else {
            sum.add(Decimal::new(
                (a.mantissa() % 2) * 5,
                a.scale().checked_add(1)?,
            ));
        }
        sum.total().map(Decimal::trimmed)
    }

    /// 合計。小数点以下の桁は足した数のうち最も多い桁。桁あふれか、合計が 1 つの [`Decimal`] に表せなければ `None`。
    #[must_use]
    pub fn total(self) -> Option<Decimal> {
        if self.overflowed {
            return None;
        }
        let unit = 10_i128.checked_pow(self.scale)?;
        // 2 − 0.9 のような逆符号の組は整数部分だけの桁合わせであふれ得る。
        let sign = self.whole.signum();
        let (whole, fraction) = if sign != 0 && self.fraction.signum() == -sign {
            (
                self.whole.checked_sub(sign)?,
                self.fraction.checked_add(sign.checked_mul(unit)?)?,
            )
        } else {
            (self.whole, self.fraction)
        };
        let mantissa = whole.checked_mul(unit)?.checked_add(fraction)?;
        Some(Decimal::new(mantissa, self.scale))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(mantissa: i128, scale: u32) -> Decimal {
        Decimal::new(mantissa, scale)
    }

    fn sum_of(numbers: &[Decimal]) -> Option<Decimal> {
        let mut sum = DecimalSum::ZERO;
        for &value in numbers {
            sum.add(value);
        }
        sum.total()
    }

    #[test]
    fn decimal_midpoint_does_not_overflow_while_aligning_scales() {
        assert_eq!(
            DecimalSum::midpoint(number(2, 0), number(2, 38)),
            Some(number(10_i128.pow(38) + 1, 38))
        );
        assert_eq!(
            DecimalSum::midpoint(number(-2, 38), number(-2, 0)),
            Some(number(-10_i128.pow(38) - 1, 38))
        );
        assert_eq!(
            DecimalSum::midpoint(number(2, 0), number(-169 * 10_i128.pow(36) + 1, 38)),
            Some(number(155 * 10_i128.pow(36) + 5, 39))
        );
    }

    #[test]
    fn decimal_midpoint_preserves_sign_precision_and_large_values() {
        let mid = |a: i128, b: i128| DecimalSum::midpoint(number(a, 0), number(b, 0));
        assert_eq!(
            mid(i128::MAX, i128::MAX - 2),
            Some(number(i128::MAX - 1, 0))
        );
        assert_eq!(mid(i128::MIN, i128::MIN), Some(number(i128::MIN, 0)));
        assert_eq!(mid(i128::MIN, i128::MAX), Some(number(-5, 1)));
        assert_eq!(mid(-7, 4), Some(number(-15, 1)));
        assert_eq!(
            DecimalSum::midpoint(number(1, 38), Decimal::ZERO),
            Some(number(5, 39))
        );
        assert_eq!(
            DecimalSum::midpoint(number(100, 2), number(15, 1)),
            Some(number(125, 2))
        );
        assert_eq!(DecimalSum::midpoint(number(1, 38), number(2, 0)), None);
    }

    #[test]
    fn small_sums_are_exact_and_keep_the_finest_scale() {
        assert_eq!(sum_of(&[]), Some(number(0, 0)));
        assert_eq!(sum_of(&[number(1, 1), number(2, 1)]), Some(number(3, 1)));
        assert_eq!(
            sum_of(&[number(150, 2), number(2, 0)]),
            Some(number(350, 2))
        );
        assert_eq!(
            sum_of(&[number(-15, 1), number(5, 1)]),
            Some(number(-10, 1))
        );
        assert_eq!(
            sum_of(&[number(-25, 1), number(1, 0), number(-75, 2)]),
            Some(number(-225, 2))
        );
    }

    /// 足す順に依らない（GitHub Issue #42。前は 1 つ目の順が桁あふれ）。
    #[test]
    fn the_order_of_huge_and_tiny_numbers_does_not_matter() {
        let (huge, tiny, minus) = (
            number(10_i128.pow(21), 0),
            number(1, 18),
            number(-(10_i128.pow(21)), 0),
        );
        for order in [
            [huge, tiny, minus],
            [huge, minus, tiny],
            [tiny, huge, minus],
            [minus, tiny, huge],
        ] {
            assert_eq!(sum_of(&order), Some(number(1, 18)), "{order:?}");
        }
        // 最後の合計が表せなければ、どの順でも None。
        assert_eq!(sum_of(&[huge, tiny]), None);
        assert_eq!(sum_of(&[tiny, huge]), None);
    }

    #[test]
    fn overflow_is_kept() {
        let largest = number(i128::MAX, 0);
        assert_eq!(sum_of(&[largest, number(1, 0)]), None);
        assert_eq!(sum_of(&[largest, number(1, 0), number(-1, 0)]), None);
        assert_eq!(sum_of(&[number(1, 39)]), None);
    }

    #[test]
    fn last_decimal_place_carries_in_both_directions() {
        let unit = 10_i128.pow(38);
        let tiny = number(1, 38);
        assert_eq!(sum_of(&[tiny]), Some(tiny));
        for sign in [-1_i128, 1] {
            let almost = number(sign * (unit - 1), 38);
            let undo = number(-sign, 0);
            assert_eq!(sum_of(&[almost, almost]), None);
            for order in [
                [almost, almost, undo],
                [almost, undo, almost],
                [undo, almost, almost],
            ] {
                assert_eq!(sum_of(&order), Some(number(sign * (unit - 2), 38)));
            }
            let offset = number(-sign * (unit - 1), 38);
            assert_eq!(
                sum_of(&[number(2 * sign, 0), offset]),
                Some(number(sign * (unit + 1), 38))
            );
        }
    }
}
