//! 集計の列の計算の規則：丸め・単位の換算・空欄と測定不能の扱い（ADR 0055 の決定 1）。節の読み方は
//! [`crate::sum_column`]。元のセルは変えず、集計だけに効く。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::decimal::Decimal;
use nene_ledger_core::number_reading::read_number;
use nene_ledger_core::ratio::Ratio;

use crate::column_values::csv_field;
use crate::rounding::Rounding;
use crate::sum_value::SumValue;
use crate::unit_rates::{UnitRates, separator};

/// 1 つの集計の列の計算の規則。規則の語が無ければ、今までの集計と同じ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SumRules {
    round: Option<Rounding>,
    rates: Option<UnitRates>,
    unmeasured: Vec<String>,
    blank_zero: bool,
}

impl SumRules {
    /// 規則の無い集計。
    #[must_use]
    pub const fn none() -> Self {
        Self {
            round: None,
            rates: None,
            unmeasured: Vec::new(),
            blank_zero: false,
        }
    }

    /// 丸め `round`・換算 `rates`・測定不能の語 `unmeasured`・空欄を 0 とみなすか `blank_zero` の規則。
    #[must_use]
    pub const fn new(
        round: Option<Rounding>,
        rates: Option<UnitRates>,
        unmeasured: Vec<String>,
        blank_zero: bool,
    ) -> Self {
        Self {
            round,
            rates,
            unmeasured,
            blank_zero,
        }
    }

    /// 規則の語が 1 つも無いか。
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.round.is_none()
            && self.rates.is_none()
            && self.unmeasured.is_empty()
            && !self.blank_zero
    }

    /// 丸め。
    #[must_use]
    pub const fn round(&self) -> Option<Rounding> {
        self.round
    }

    /// 単位の換算。
    #[must_use]
    pub const fn rates(&self) -> Option<&UnitRates> {
        self.rates.as_ref()
    }

    /// 空欄を 0 とみなすか（`blank zero`）。
    #[must_use]
    pub const fn blank_zero(&self) -> bool {
        self.blank_zero
    }

    /// 節に書く規則の語（`round 0 half each unmeasured ND blank zero`）。規則が無ければ空。語の順は固定。
    #[must_use]
    pub fn text(&self) -> String {
        let mut words: Vec<String> = Vec::new();
        words.extend(self.round.map(Rounding::text));
        words.extend(self.rates.as_ref().map(UnitRates::text));
        if !self.unmeasured.is_empty() {
            let listed: Vec<String> = self
                .unmeasured
                .iter()
                .map(|word| csv_field(word, separator))
                .collect();
            words.push(alloc::format!("unmeasured {}", listed.join(",")));
        }
        if self.blank_zero {
            words.push(String::from("blank zero"));
        }
        words.join(" ")
    }

    /// 単位の列の値 `unit`（前後の空白を外した値・無ければ `None`）を集計する単位と、換算の率。率を書いた単位は
    /// `to` の単位に入れ、書いていない単位はそのままの単位で率は `None`。
    #[must_use]
    pub fn unit_rate(&self, unit: Option<&str>) -> (Option<String>, Option<Decimal>) {
        let converted = self.rates.as_ref().zip(unit).and_then(|(rates, name)| {
            rates
                .rate(name)
                .map(|rate| (Some(String::from(rates.to())), Some(rate)))
        });
        converted.unwrap_or_else(|| (unit.map(String::from), None))
    }

    /// セルの値 `cell`（セルが無ければ `None`）の読み。率 `rate` があれば掛けて換算する（丸めより先）。
    #[must_use]
    pub fn value(&self, cell: Option<&str>, rate: Option<Decimal>) -> SumValue {
        let text = cell.unwrap_or_default();
        if text.is_empty() {
            return SumValue::Blank;
        }
        if self.unmeasured.iter().any(|word| word == text) {
            return SumValue::Unmeasured;
        }
        let Some(number) = read_number(text) else {
            return SumValue::NotNumber;
        };
        match rate {
            None => SumValue::Number(number),
            Some(factor) => {
                converted(number, factor).map_or(SumValue::Uncountable, SumValue::Number)
            }
        }
    }
}

/// 数 `number` に率 `rate` を掛けた数。小数点以下 38 桁か `i128` に収まらなければ `None`。
fn converted(number: Decimal, rate: Decimal) -> Option<Decimal> {
    Ratio::from_decimal(number)?
        .checked_mul(Ratio::from_decimal(rate)?)?
        .to_decimal()
}
