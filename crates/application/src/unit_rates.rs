//! 集計の単位の換算の率（ADR 0055 の決定 1 の 3）。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::decimal::Decimal;

use crate::column_values::csv_field;

/// 単位の換算の率（`rate 箱=12,ケース=240 to 個`）。`to` の単位の率は 1 で、率の一覧には入らない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitRates {
    rates: Vec<(String, Decimal)>,
    to: String,
}

impl UnitRates {
    /// 単位と正の率の組 `rates`（単位は重ならない）と、換算した先の単位 `to`。
    #[must_use]
    pub const fn new(rates: Vec<(String, Decimal)>, to: String) -> Self {
        Self { rates, to }
    }

    /// 換算した先の単位。
    #[must_use]
    pub fn to(&self) -> &str {
        &self.to
    }

    /// 単位 `unit` の率。`to` の単位は 1。書いていない単位は `None`（推測しない）。
    #[must_use]
    pub fn rate(&self, unit: &str) -> Option<Decimal> {
        if unit == self.to {
            return Some(Decimal::new(1, 0));
        }
        self.rates
            .iter()
            .find(|(name, _)| name == unit)
            .map(|(_, rate)| *rate)
    }

    /// 節に書く語（`rate 箱=12,ケース=240 to 個`）。名前に区切りの字があれば `名前=率` の全体を引用符で囲む。
    pub(crate) fn text(&self) -> String {
        let entries: Vec<String> = self
            .rates
            .iter()
            .map(|(name, rate)| {
                let entry = alloc::format!("{name}={}", rate.to_plain());
                // 引用符で囲むかは名前だけで決める（`=` は項目の中に必ずある）。
                let quote = name.chars().any(separator);
                csv_field(&entry, |_| quote)
            })
            .collect();
        alloc::format!(
            "rate {} to {}",
            entries.join(","),
            csv_field(&self.to, separator)
        )
    }
}

/// 名前を引用符で囲む字（語と一覧の区切り・率の `=`）。`"` は [`csv_field`] が見る。
pub(crate) fn separator(character: char) -> bool {
    character.is_ascii_whitespace() || character == ',' || character == '='
}
