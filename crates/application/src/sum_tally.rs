//! 1 つの値の列・1 つの単位の、計算の規則に従った集計（ADR 0055 の決定 1）。正常と要確認に分ける集計
//! （[`crate::column_totals`]）と、組ごとの集計（#1412）が同じ型で数える。

use nene_ledger_core::decimal::Decimal;
use nene_ledger_core::decimal_sum::DecimalSum;
use nene_ledger_core::ratio::Ratio;

use crate::round_timing::RoundTiming;
use crate::rounding::Rounding;
use crate::sum_rules::SumRules;
use crate::sum_value::SumValue;

/// 規則に従った合計と件数。数は十進で正確に、足す順に依らずに足す。使った件数と、除外した件数（空欄・測定不能・
/// 数と読めない）を足すと、数えた行の数になる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SumTally {
    round: Option<Rounding>,
    blank_zero: bool,
    /// 合計に足した値（`each` の丸めがあれば丸めた後）。
    summed: DecimalSum,
    /// 丸める前の値の合計（平均に使う）。
    exact: DecimalSum,
    /// 換算か `each` の丸めが収まらなかった。
    uncountable: bool,
    used: u64,
    zeros: u64,
    blank_zeros: u64,
    blanks: u64,
    unmeasured: u64,
    not_numbers: u64,
}

impl SumTally {
    /// 規則 `rules` で、まだ何も足していない集計。
    #[must_use]
    pub const fn new(rules: &SumRules) -> Self {
        Self {
            round: rules.round(),
            blank_zero: rules.blank_zero(),
            summed: DecimalSum::ZERO,
            exact: DecimalSum::ZERO,
            uncountable: false,
            used: 0,
            zeros: 0,
            blank_zeros: 0,
            blanks: 0,
            unmeasured: 0,
            not_numbers: 0,
        }
    }

    /// 1 つのセルの読み `value` を足す。
    pub fn add(&mut self, value: SumValue) {
        match value {
            SumValue::Blank if self.blank_zero => {
                self.used = self.used.saturating_add(1);
                self.blank_zeros = self.blank_zeros.saturating_add(1);
            }
            SumValue::Blank => self.blanks = self.blanks.saturating_add(1),
            SumValue::Unmeasured => self.unmeasured = self.unmeasured.saturating_add(1),
            SumValue::NotNumber => self.not_numbers = self.not_numbers.saturating_add(1),
            SumValue::Uncountable => {
                self.used = self.used.saturating_add(1);
                self.uncountable = true;
            }
            SumValue::Number(number) => self.add_number(number),
        }
    }

    /// 数 `number` を足す。`each` の丸めがあれば、丸めた値を合計に足す。
    fn add_number(&mut self, number: Decimal) {
        self.used = self.used.saturating_add(1);
        if number.mantissa() == 0 {
            self.zeros = self.zeros.saturating_add(1);
        }
        self.exact.add(number);
        let each = self
            .round
            .filter(|round| round.timing() == RoundTiming::Each);
        match each.map_or(Some(number), |round| round.apply(number)) {
            Some(summed) => self.summed.add(summed),
            None => self.uncountable = true,
        }
    }

    /// 合計（`total` の丸めがあれば丸めた後）。収まらなければ `None`（「計算できない」）。
    #[must_use]
    pub fn total(&self) -> Option<Decimal> {
        if self.uncountable {
            return None;
        }
        let total = self.summed.total()?;
        self.total_rounding()
            .map_or(Some(total), |round| round.apply(total))
    }

    /// 平均。丸める前の合計を使った件数で割る。`total` の丸めがあれば同じ桁と方法で丸め、無ければ今までの平均と同じ
    /// 表し方（小数 6 桁で四捨五入して末尾の 0 を落とす）。使った件数が 0 か、収まらなければ `None`。
    #[must_use]
    pub fn average(&self) -> Option<Decimal> {
        if self.uncountable || self.used == 0 {
            return None;
        }
        let exact = self.exact.total()?;
        match self.total_rounding() {
            Some(round) => {
                let count = Ratio::new(i128::from(self.used), 1)?;
                round.apply_ratio(Ratio::from_decimal(exact)?.checked_div(count)?)
            }
            None => exact.average(self.used).map(Decimal::trimmed),
        }
    }

    /// 平均として出すもの。合計が収まらなければ、平均が求まっても「計算できない」。使った件数があるのに平均が収まらない
    /// ときも「計算できない」で、「なし」は使った件数が 0 のときだけ（#1487）。
    #[must_use]
    pub fn average_shown(&self) -> crate::sum_average::SumAverage {
        use crate::sum_average::SumAverage;
        if self.total().is_none() {
            return SumAverage::Uncountable;
        }
        match self.average() {
            Some(value) => SumAverage::Value(value),
            None if self.used == 0 => SumAverage::NoRows,
            None => SumAverage::Uncountable,
        }
    }

    /// `total` の丸め。
    fn total_rounding(&self) -> Option<Rounding> {
        self.round
            .filter(|round| round.timing() == RoundTiming::Total)
    }

    /// 空欄を 0 とみなす規則（`blank zero`）で数えているか。
    #[must_use]
    pub const fn zeroes_blanks(&self) -> bool {
        self.blank_zero
    }

    /// 使った件数（数と、0 とみなした空欄）。
    #[must_use]
    pub const fn used(&self) -> u64 {
        self.used
    }

    /// 使った件数のうち、値が 0 の数（0 とみなした空欄は入らない）。
    #[must_use]
    pub const fn zeros(&self) -> u64 {
        self.zeros
    }

    /// 使った件数のうち、0 とみなした空欄（`blank zero`）。
    #[must_use]
    pub const fn blank_zeros(&self) -> u64 {
        self.blank_zeros
    }

    /// 除外した空欄（セルが無いときも）。
    #[must_use]
    pub const fn blanks(&self) -> u64 {
        self.blanks
    }

    /// 除外した測定不能の値。
    #[must_use]
    pub const fn unmeasured(&self) -> u64 {
        self.unmeasured
    }

    /// 除外した、数と読めない値。
    #[must_use]
    pub const fn not_numbers(&self) -> u64 {
        self.not_numbers
    }

    /// 除外した件数（空欄・測定不能・数と読めない）。
    #[must_use]
    pub const fn excluded(&self) -> u64 {
        self.blanks
            .saturating_add(self.unmeasured)
            .saturating_add(self.not_numbers)
    }

    /// 数えた行の数（使った件数と除外した件数の和）。
    #[must_use]
    pub const fn rows(&self) -> u64 {
        self.used.saturating_add(self.excluded())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sum_column::SumColumn;
    use alloc::string::String;
    use alloc::vec::Vec;

    /// 節 `clause`（2 列の表）の規則で、値 `values`（`None` はセルが無い）を足した集計。
    fn tally(clause: &str, values: &[Option<&str>]) -> SumTally {
        let sum = SumColumn::clause(clause, 2).unwrap();
        let mut tally = SumTally::new(sum.rules());
        for value in values {
            tally.add(sum.rules().value(*value, None));
        }
        tally
    }

    /// 節 `clause` の規則で、値 `values` を足した合計の素の形（収まらなければ `計算できない`）。
    fn total(clause: &str, values: &[&str]) -> String {
        let cells: Vec<Option<&str>> = values.iter().copied().map(Some).collect();
        tally(clause, &cells)
            .total()
            .map_or_else(|| String::from(UNCOUNTABLE), Decimal::to_plain)
    }

    /// 収まらない合計の印。
    const UNCOUNTABLE: &str = "計算できない";

    /// 1 行ずつ丸めて足すか、足してから丸めるかで、合計が違う（手で計算した値・負の数と 0.5 を含む）。
    #[test]
    fn rounding_each_row_and_rounding_the_total_give_different_sums() {
        // 1.5 + 2.5 − 1.5 + 0.4 × 3 = 3.7。
        let values = ["1.5", "2.5", "-1.5", "0.4", "0.4", "0.4"];
        for (rule, expected) in [
            // 2 + 3 − 2 + 0 + 0 + 0（0.5 は 0 から遠い側へ・−1.5 は −2）。
            ("round 0 half each", "3"),
            ("round 0 half total", "4"),
            // 1 + 2 − 1 + 0 × 3 と、3.7 の切り捨て。
            ("round 0 down each", "2"),
            ("round 0 down total", "3"),
            // 2 + 3 − 2 + 1 × 3 と、3.7 の切り上げ。
            ("round 0 up each", "6"),
            ("round 0 up total", "4"),
        ] {
            let clause = alloc::format!("sum 1 {rule}");
            assert_eq!(total(&clause, &values), expected, "{rule}");
        }
        assert_eq!(total("sum 1", &values), "3.7");
    }

    /// 小数点以下 10 桁と、整数部の 2 桁（-2）でも同じ。
    #[test]
    fn rounding_at_ten_places_and_at_hundreds() {
        // 0.00000000005 × 3 − 0.00000000015 = 0。1 行ずつ 10 桁に丸めると 0.0000000001 × 3 − 0.0000000002。
        let tiny = [
            "0.00000000005",
            "0.00000000005",
            "0.00000000005",
            "-0.00000000015",
        ];
        assert_eq!(total("sum 1 round 10 half each", &tiny), "0.0000000001");
        assert_eq!(total("sum 1 round 10 half total", &tiny), "0");
        assert_eq!(total("sum 1 round 10 down each", &tiny), "-0.0000000001");
        // 149 × 3 − 50 = 397。1 行ずつ百の位に丸めると 100 × 3 − 100（−50 は −100）。
        let hundreds = ["149", "149", "149", "-50"];
        assert_eq!(total("sum 1 round -2 half each", &hundreds), "200");
        assert_eq!(total("sum 1 round -2 half total", &hundreds), "400");
        assert_eq!(total("sum 1 round -2 down each", &hundreds), "300");
        assert_eq!(total("sum 1 round -2 up each", &hundreds), "500");
        assert_eq!(total("sum 1 round -2 up total", &hundreds), "400");
    }

    /// 空欄・セルが無い・測定不能の語・数と読めない値・実測の 0 を別々に数える。
    #[test]
    fn blanks_unmeasured_unreadable_and_real_zeros_are_told_apart() {
        let counted = tally(
            r#"sum 1 unmeasured ND,"< 0.1""#,
            &[
                Some("ND"),
                Some("< 0.1"),
                Some(""),
                None,
                Some("abc"),
                // 前に空白のある値は、測定不能の語と完全には同じでない。
                Some(" ND"),
                Some("0"),
                Some("5"),
            ],
        );
        assert_eq!(counted.total(), Some(Decimal::new(5, 0)));
        assert_eq!(
            [
                counted.used(),
                counted.zeros(),
                counted.blanks(),
                counted.unmeasured(),
                counted.not_numbers(),
                counted.blank_zeros(),
            ],
            [2, 1, 2, 2, 2, 0]
        );
        assert_eq!((counted.excluded(), counted.rows()), (6, 8));
        // 測定不能の語が無ければ、ND は数と読めない値。
        let plain_rule = tally("sum 1", &[Some("ND"), Some("0")]);
        assert_eq!((plain_rule.not_numbers(), plain_rule.zeros()), (1, 1));
    }

    /// `blank zero` は、空欄とセルが無いを 0 として使い、平均の分母に入れる。
    #[test]
    fn blank_zero_counts_blanks_as_used_zeros_and_changes_the_average() {
        let values = [Some("4"), Some(""), Some("8"), None];
        let plain_rule = tally("sum 1", &values);
        assert_eq!(plain_rule.average(), Some(Decimal::new(6, 0)));
        assert_eq!((plain_rule.used(), plain_rule.blanks()), (2, 2));
        let zeroed = tally("sum 1 blank zero", &values);
        assert_eq!(zeroed.total(), Some(Decimal::new(12, 0)));
        assert_eq!(zeroed.average(), Some(Decimal::new(3, 0)));
        assert_eq!(
            [
                zeroed.used(),
                zeroed.blank_zeros(),
                zeroed.zeros(),
                zeroed.blanks()
            ],
            [4, 2, 0, 0]
        );
    }

    /// 平均は丸める前の合計を使った件数で割る。`total` の丸めは平均にも当て、`each` なら今までの平均の表し方。
    #[test]
    fn the_average_divides_the_unrounded_total() {
        // 5 / 3 = 1.666… を 1 桁で四捨五入。
        let thirds = tally(
            "sum 1 round 1 half total",
            &[Some("1"), Some("2"), Some("2")],
        );
        assert_eq!(thirds.total(), Some(Decimal::new(5, 0)));
        assert_eq!(thirds.average(), Some(Decimal::new(17, 1)));
        let unrounded = tally("sum 1", &[Some("1"), Some("2"), Some("2")]);
        assert_eq!(unrounded.average(), Some(Decimal::new(1_666_667, 6)));
        // 1 行ずつ丸めた合計は 2 だが、平均は丸める前の 2.8 / 2。
        let each = tally("sum 1 round 0 half each", &[Some("1.4"), Some("1.4")]);
        assert_eq!(each.total(), Some(Decimal::new(2, 0)));
        assert_eq!(each.average(), Some(Decimal::new(14, 1)));
        assert_eq!(tally("sum 1", &[Some("")]).average(), None);
    }

    /// 収まらない合計と丸めは、近い値を出さずに `None`（「計算できない」）。
    #[test]
    fn totals_that_do_not_fit_are_not_approximated() {
        let nines = "9".repeat(38);
        assert_eq!(total("sum 1", &[&nines, &nines]), UNCOUNTABLE);
        assert_eq!(
            total("sum 1 round 0 half total", &[&nines, &nines]),
            UNCOUNTABLE
        );
        // 38 桁の値を小数点以下 10 桁で表すと i128 を超える。
        let wide = tally("sum 1 round 10 half each", &[Some(&nines)]);
        assert_eq!((wide.total(), wide.used()), (None, 1));
        assert_eq!(wide.average(), None);
        // 百の位で切り上げた 10^38 は i128 に収まるので、正確に出す。
        let power = alloc::format!("1{}", "0".repeat(38));
        assert_eq!(total("sum 1 round -2 up total", &[&nines]), power);
    }

    /// 合計は出るのに丸める前の和が収まらないとき、平均は「なし」ではなく「計算できない」（#1487）。合計が収まらなければ
    /// 平均も「計算できない」、使った件数が 0 なら「なし」。
    #[test]
    fn an_average_that_does_not_fit_is_uncountable_not_absent() {
        use crate::sum_average::SumAverage;
        let narrow = [Some("0.12345678901234567890123456789012345678"), Some("2")];
        let each = tally("sum 1 round 0 half each", &narrow);
        assert_eq!(each.total(), Some(Decimal::new(2, 0)));
        assert_eq!((each.average(), each.used()), (None, 2));
        assert_eq!(each.average_shown(), SumAverage::Uncountable);
        let plain = tally("sum 1", &[Some("1"), Some("2")]);
        assert_eq!(
            plain.average_shown(),
            SumAverage::Value(Decimal::new(15, 1))
        );
        assert_eq!(
            tally("sum 1", &[Some("")]).average_shown(),
            SumAverage::NoRows
        );
        assert_eq!(tally("sum 1", &narrow).total(), None);
        assert_eq!(
            tally("sum 1", &narrow).average_shown(),
            SumAverage::Uncountable
        );
    }
}
