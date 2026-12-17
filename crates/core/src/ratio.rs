//! 分数（約分した分子と分母）の数。式の計算の途中を正確に持つ（ADR 0046 の決定 4）。
//!
//! `[金額]/3*3` が元の金額に戻るように、割り算を途中で丸めない。分子か分母が `i128` に収まらなくなったら `None`
//! を返す（誤った値を出さない）。浮動小数は使わない。

use alloc::string::String;
use core::cmp::Ordering;

use crate::decimal::Decimal;
use crate::round_mode::RoundMode;

/// 書くときの小数点以下の桁数（ADR 0046 の決定 4）。
pub const WRITTEN_SCALE: u32 = 10;

/// 丸めの桁の絶対値の上限（`10^38` は `i128` に収まる）。
const MAX_PLACES: u32 = 38;

/// 分数 `numerator / denominator`。分母は正で、分子と分母は互いに素。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ratio {
    numerator: i128,
    denominator: i128,
}

/// 最大公約数（負でない 2 つの数）。
fn gcd(left: i128, right: i128) -> i128 {
    let (mut larger, mut smaller) = (left, right);
    while smaller != 0 {
        (larger, smaller) = (smaller, larger % smaller);
    }
    larger
}

/// 10 の `places` 乗。
fn power_of_ten(places: u32) -> Option<i128> {
    10_i128.checked_pow(places)
}

/// 負でない `numerator / denominator` を、丸め方 `mode` で整数にする。
fn rounded_quotient(numerator: i128, denominator: i128, mode: RoundMode) -> Option<i128> {
    let quotient = numerator.checked_div(denominator)?;
    let remainder = numerator.checked_rem(denominator)?;
    let up = match mode {
        RoundMode::Down => false,
        RoundMode::Up => remainder != 0,
        // 余りの 2 倍が分母以上なら切り上げる（余りは分母より小さいので、引き算で比べて桁あふれを避ける）。
        RoundMode::Half => remainder >= denominator.checked_sub(remainder)?,
    };
    if up {
        quotient.checked_add(1)
    } else {
        Some(quotient)
    }
}

impl Ratio {
    /// 0。
    pub const ZERO: Self = Self {
        numerator: 0,
        denominator: 1,
    };

    /// `numerator / denominator` を約分して作る。分母が 0 か、符号を直せない（`i128::MIN`）なら `None`。
    #[must_use]
    pub fn new(numerator: i128, denominator: i128) -> Option<Self> {
        if denominator == 0 {
            return None;
        }
        let divisor = gcd(numerator.checked_abs()?, denominator.checked_abs()?);
        let (top, bottom) = (
            numerator.checked_div(divisor)?,
            denominator.checked_div(divisor)?,
        );
        if bottom < 0 {
            Some(Self {
                numerator: top.checked_neg()?,
                denominator: bottom.checked_neg()?,
            })
        } else {
            Some(Self {
                numerator: top,
                denominator: bottom,
            })
        }
    }

    /// 10 進の数 `value` と同じ値の分数。
    #[must_use]
    pub fn from_decimal(value: Decimal) -> Option<Self> {
        Self::new(value.mantissa(), power_of_ten(value.scale())?)
    }

    /// 0 か。
    #[must_use]
    pub fn is_zero(self) -> bool {
        self.numerator == 0
    }

    /// 0 へ向けて小数部を捨てた整数。
    #[must_use]
    pub fn truncated(self) -> i128 {
        self.numerator.checked_div(self.denominator).unwrap_or(0)
    }

    /// 符号を反転した数。
    #[must_use]
    pub fn checked_neg(self) -> Option<Self> {
        Some(Self {
            numerator: self.numerator.checked_neg()?,
            denominator: self.denominator,
        })
    }

    /// 和。桁あふれなら `None`。
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        let divisor = gcd(self.denominator, other.denominator);
        let (left, right) = (
            other.denominator.checked_div(divisor)?,
            self.denominator.checked_div(divisor)?,
        );
        let numerator = self
            .numerator
            .checked_mul(left)?
            .checked_add(other.numerator.checked_mul(right)?)?;
        Self::new(numerator, self.denominator.checked_mul(left)?)
    }

    /// 差。桁あふれなら `None`。
    #[must_use]
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.checked_add(other.checked_neg()?)
    }

    /// 積。掛ける前に互いに約分する。桁あふれなら `None`。
    #[must_use]
    pub fn checked_mul(self, other: Self) -> Option<Self> {
        let first = gcd(self.numerator.checked_abs()?, other.denominator);
        let second = gcd(other.numerator.checked_abs()?, self.denominator);
        let numerator = self
            .numerator
            .checked_div(first)?
            .checked_mul(other.numerator.checked_div(second)?)?;
        let denominator = self
            .denominator
            .checked_div(second)?
            .checked_mul(other.denominator.checked_div(first)?)?;
        Self::new(numerator, denominator)
    }

    /// 商。0 で割るか桁あふれなら `None`（0 で割ったかは、呼ぶ側が [`Self::is_zero`] で先に見る）。
    #[must_use]
    pub fn checked_div(self, other: Self) -> Option<Self> {
        self.checked_mul(Self::new(other.denominator, other.numerator)?)
    }

    /// 大小。桁あふれで比べられなければ `None`。
    #[must_use]
    pub fn checked_cmp(self, other: Self) -> Option<Ordering> {
        let left = self.numerator.checked_mul(other.denominator)?;
        let right = other.numerator.checked_mul(self.denominator)?;
        Some(left.cmp(&right))
    }

    /// 小数点以下 `places` 桁（負なら整数部の桁）に、丸め方 `mode` で丸めた数。丸めは 0 を挟んで対称
    /// （`sgn(x)·丸め(|x|·10^places) / 10^places`）。桁あふれなら `None`。
    #[must_use]
    pub fn rounded(self, places: i128, mode: RoundMode) -> Option<Self> {
        let limit = i128::from(MAX_PLACES);
        if places < -limit {
            return self.rounded_far(places, mode);
        }
        let digits = u32::try_from(places.min(limit).checked_abs()?).ok()?;
        let power = power_of_ten(digits)?;
        let magnitude = Self {
            numerator: self.numerator.checked_abs()?,
            denominator: self.denominator,
        };
        if places < 0 {
            return self.round_integer(power, mode);
        }
        let scaled = magnitude.checked_mul(Self::new(power, 1)?)?;
        let whole = rounded_quotient(scaled.numerator, scaled.denominator, mode)?;
        let signed = if self.numerator < 0 {
            whole.checked_neg()?
        } else {
            whole
        };
        Self::new(signed, power)
    }

    /// 整数部で丸める。power は 10 以上の偶数なので、半分の境界は常に整数。
    /// 小数部の有無は切り上げにだけ必要。分母と power は掛け合わせない。
    fn round_integer(self, power: i128, mode: RoundMode) -> Option<Self> {
        let magnitude = self.numerator.checked_abs()?;
        let whole = magnitude.checked_div(self.denominator)?;
        let remainder = whole.checked_rem(power)?;
        let up = match mode {
            RoundMode::Down => false,
            RoundMode::Half => remainder >= power / 2,
            RoundMode::Up => remainder != 0 || magnitude.checked_rem(self.denominator)? != 0,
        };
        let base = whole.checked_sub(remainder)?;
        let absolute = if up { base.checked_add(power)? } else { base };
        Self::new(
            if self.numerator < 0 {
                absolute.checked_neg()?
            } else {
                absolute
            },
            1,
        )
    }

    /// 値よりずっと上の桁で丸めたとき。切り捨てと四捨五入は 0、切り上げは 0 でなければ表せない。
    fn rounded_far(self, places: i128, mode: RoundMode) -> Option<Self> {
        let vanishes = match mode {
            RoundMode::Down | RoundMode::Half => true,
            RoundMode::Up => self.is_zero(),
        };
        (places < 0 && vanishes).then_some(Self::ZERO)
    }

    /// 丸めずに同じ値の 10 進の数（小数点以下の桁は最も少なく）。小数点以下 38 桁までの有限の小数で表せないか、
    /// 仮数が `i128` に収まらなければ `None`（近い値を出さない）。
    #[must_use]
    pub fn to_decimal(self) -> Option<Decimal> {
        (0..=MAX_PLACES).find_map(|scale| {
            let power = power_of_ten(scale)?;
            if power.checked_rem(self.denominator)? != 0 {
                return None;
            }
            let factor = power.checked_div(self.denominator)?;
            Some(Decimal::new(self.numerator.checked_mul(factor)?, scale))
        })
    }

    /// 書く形。小数点以下 [`WRITTEN_SCALE`] 桁で四捨五入し、末尾の 0 を落とした素の数（`1100`・`-0.5`）。
    /// 0 は符号を付けず `0`。桁あふれなら `None`。
    #[must_use]
    pub fn to_plain(self) -> Option<String> {
        let rounded = self.rounded(i128::from(WRITTEN_SCALE), RoundMode::Half)?;
        let power = power_of_ten(WRITTEN_SCALE)?;
        let factor = power.checked_div(rounded.denominator)?;
        let mantissa = rounded.numerator.checked_mul(factor)?;
        Some(Decimal::new(mantissa, WRITTEN_SCALE).trimmed().to_plain())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ratio(numerator: i128, denominator: i128) -> Ratio {
        Ratio::new(numerator, denominator).unwrap()
    }

    fn plain(value: Ratio) -> String {
        value.to_plain().unwrap()
    }

    #[test]
    fn a_ratio_is_reduced_and_keeps_a_positive_denominator() {
        assert_eq!(ratio(2, 4), ratio(1, 2));
        assert_eq!(ratio(1, -2), ratio(-1, 2));
        assert_eq!(ratio(0, -7), Ratio::ZERO);
        assert_eq!(Ratio::new(1, 0), None);
        assert_eq!(Ratio::new(i128::MIN, 1), None);
    }

    #[test]
    fn dividing_then_multiplying_gives_the_number_back() {
        let third = ratio(1, 3);
        for amount in [1_i128, 100, 99_999, -7, 30_000_000_000] {
            let value = ratio(amount, 1);
            let back = value
                .checked_mul(third)
                .unwrap()
                .checked_div(third)
                .unwrap();
            assert_eq!(back, value, "{amount}");
        }
        // 途中を小数で丸めると 0.9999999999 になる例（ADR 0046 の却下した選択肢）。
        let large = ratio(30_000_000_000, 1);
        let back = ratio(1, 1)
            .checked_div(large)
            .unwrap()
            .checked_mul(large)
            .unwrap();
        assert_eq!(plain(back.rounded(0, RoundMode::Down).unwrap()), "1");
    }

    /// 有限の小数で表せる分数だけを、丸めずに 10 進にする（#1411）。
    #[test]
    fn a_ratio_becomes_a_decimal_only_when_exact() {
        assert_eq!(ratio(5, 2).to_decimal(), Some(Decimal::new(25, 1)));
        assert_eq!(ratio(-3, 8).to_decimal(), Some(Decimal::new(-375, 3)));
        assert_eq!(ratio(1_200, 1).to_decimal(), Some(Decimal::new(1_200, 0)));
        assert_eq!(Ratio::ZERO.to_decimal(), Some(Decimal::new(0, 0)));
        assert_eq!(ratio(1, 3).to_decimal(), None);
        // 分母が 2^39 は小数点以下 39 桁が要る。
        assert_eq!(ratio(1, 1_i128 << 39).to_decimal(), None);
        assert_eq!(ratio(i128::MAX, 2).to_decimal(), None);
    }

    #[test]
    fn sums_of_decimals_are_exact() {
        let sum = ratio(1, 10).checked_add(ratio(2, 10)).unwrap();
        assert_eq!(sum, ratio(3, 10));
        assert_eq!(sum.checked_cmp(ratio(3, 10)), Some(Ordering::Equal));
        assert_eq!(
            plain(ratio(1, 10).checked_sub(ratio(3, 10)).unwrap()),
            "-0.2"
        );
        let decimal = Ratio::from_decimal(Decimal::new(-12_345, 2)).unwrap();
        assert_eq!(plain(decimal), "-123.45");
    }

    #[test]
    fn overflow_gives_none_instead_of_a_wrong_value() {
        let huge = ratio(i128::MAX, 1);
        assert_eq!(huge.checked_mul(ratio(2, 1)), None);
        assert_eq!(huge.checked_add(huge), None);
        assert_eq!(ratio(1, i128::MAX).checked_mul(ratio(1, 2)), None);
        assert_eq!(ratio(1, 1).checked_div(Ratio::ZERO), None);
        // 小数どうしの掛け算は、約分で収まる限り正確（小数で持つと 40 桁になって空になる例）。
        let third = ratio(1, 3);
        let fourth = third
            .checked_mul(third)
            .and_then(|value| value.checked_mul(third))
            .and_then(|value| value.checked_mul(third))
            .unwrap();
        assert_eq!(fourth, ratio(1, 81));
        assert_eq!(plain(fourth), "0.012345679");
    }

    #[test]
    fn rounding_matches_the_spreadsheet_functions() {
        let cases = [
            // (分子, 分母, 桁, 四捨五入, 切り捨て, 切り上げ)
            (25, 10, 0, "3", "2", "3"),
            (-25, 10, 0, "-3", "-2", "-3"),
            (-15, 10, 0, "-2", "-1", "-2"),
            (125, 100, 1, "1.3", "1.2", "1.3"),
            (1234, 1, -2, "1200", "1200", "1300"),
            (1250, 1, -2, "1300", "1200", "1300"),
            (5, 1, -1, "10", "0", "10"),
            (1, 1000, -3, "0", "0", "1000"),
            (-4, 10, 0, "0", "0", "-1"),
            (1, 3, 2, "0.33", "0.33", "0.34"),
            (2, 3, 0, "1", "0", "1"),
            (7, 1, 5, "7", "7", "7"),
            (0, 1, 2, "0", "0", "0"),
        ];
        for (numerator, denominator, places, half, down, up) in cases {
            let value = ratio(numerator, denominator);
            let got = [RoundMode::Half, RoundMode::Down, RoundMode::Up]
                .map(|mode| plain(value.rounded(places, mode).unwrap()));
            assert_eq!(
                got,
                [half, down, up],
                "{numerator}/{denominator} at {places}"
            );
        }
    }

    #[test]
    fn rounding_integer_places_keeps_the_half_when_denominator_would_overflow() {
        let power = 10_i128.pow(38);
        for sign in [-1_i128, 1] {
            let high = ratio(sign * i128::MAX, 3);
            let expected = Some(ratio(sign * power, 1));
            assert_eq!(high.rounded(-38, RoundMode::Half), expected);
            assert_eq!(high.rounded(-38, RoundMode::Up), expected);
            assert_eq!(high.rounded(-38, RoundMode::Down), Some(Ratio::ZERO));
            let low = ratio(sign * i128::MAX, 7);
            assert_eq!(low.rounded(-38, RoundMode::Half), Some(Ratio::ZERO));
            assert_eq!(low.rounded(-38, RoundMode::Up), expected);
        }
    }

    #[test]
    fn rounding_far_from_the_value_is_zero_or_none() {
        let value = ratio(123, 1);
        assert_eq!(value.rounded(-39, RoundMode::Half), Some(Ratio::ZERO));
        assert_eq!(value.rounded(-1000, RoundMode::Down), Some(Ratio::ZERO));
        assert_eq!(value.rounded(-39, RoundMode::Up), None);
        // 桁が大きすぎるときは 38 桁として扱う（値は変わらない）。
        assert_eq!(
            ratio(1, 4).rounded(1000, RoundMode::Half),
            Some(ratio(1, 4))
        );
        assert_eq!(ratio(1, 3).truncated(), 0);
        assert_eq!(ratio(-7, 2).truncated(), -3);
    }

    #[test]
    fn the_written_form_is_plain_and_has_no_negative_zero() {
        assert_eq!(plain(ratio(1100, 1)), "1100");
        assert_eq!(plain(ratio(-1, 2)), "-0.5");
        assert_eq!(plain(ratio(3, 2)), "1.5");
        assert_eq!(plain(ratio(1, 3)), "0.3333333333");
        assert_eq!(plain(ratio(2, 3)), "0.6666666667");
        assert_eq!(plain(ratio(-1, 100_000_000_000)), "0");
        assert_eq!(plain(Ratio::ZERO), "0");
        assert_eq!(ratio(i128::MAX, 1).to_plain(), None);
    }
}
