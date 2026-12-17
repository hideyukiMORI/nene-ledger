//! `sum` の節の語を 1 つずつ読む途中の形（ADR 0055 の決定 1 の 7）。節を読む入口は [`crate::sum_column`] だけ。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::decimal::Decimal;
use nene_ledger_core::number_reading::{is_plain_number, read_number};
use nene_ledger_core::round_mode::RoundMode;

use crate::column_values::csv_names;
use crate::round_timing::RoundTiming;
use crate::rounding::Rounding;
use crate::sum_column::SumColumn;
use crate::sum_refusal::SumRefusal;
use crate::sum_rules::SumRules;
use crate::unit_rates::UnitRates;

/// 列の番号 `word`（1 始まり）を、`:check`・`:sort` の列と同じ読み方で 0 始まりにする。
pub(crate) fn column_at(word: &str, width: usize) -> Result<usize, SumRefusal> {
    let number = word.parse::<usize>().ok().ok_or(SumRefusal::Malformed)?;
    match crate::row_query::query_column(word, None, width) {
        Some((ColumnId::Source(index), _)) => Ok(index),
        Some((ColumnId::Added(_), _)) | None => Err(SumRefusal::NoColumn(number)),
    }
}

/// 読んでいる途中の `sum` の節の語。
pub(crate) struct SumDraft {
    unit: Option<usize>,
    round: Option<Rounding>,
    rates: Option<Vec<(String, Decimal)>>,
    to: Option<String>,
    unmeasured: Option<Vec<String>>,
    blank_zero: bool,
}

impl SumDraft {
    /// まだ何も読んでいない。
    pub(crate) const fn empty() -> Self {
        Self {
            unit: None,
            round: None,
            rates: None,
            to: None,
            unmeasured: None,
            blank_zero: false,
        }
    }

    /// 語 `word` とその引数を `tail` から読み、残りの語を返す。
    pub(crate) fn take<'w>(
        &mut self,
        word: &str,
        tail: &'w [&'w str],
        width: usize,
    ) -> Result<&'w [&'w str], SumRefusal> {
        match word {
            "by" => self.take_by(tail, width),
            "round" => self.take_round(tail),
            "rate" => self.take_rate(tail),
            "to" => self.take_to(tail),
            "unmeasured" => self.take_unmeasured(tail),
            "blank" => self.take_blank(tail),
            _ => Err(SumRefusal::Malformed),
        }
    }

    /// `by 列`。
    fn take_by<'w>(
        &mut self,
        tail: &'w [&'w str],
        width: usize,
    ) -> Result<&'w [&'w str], SumRefusal> {
        once(self.unit.is_some(), "by")?;
        let [number, rest @ ..] = tail else {
            return Err(SumRefusal::Malformed);
        };
        self.unit = Some(column_at(number, width)?);
        Ok(rest)
    }

    /// `round 桁 half|down|up each|total`。3 つのどれかが欠けるか読めなければ断る（既定を補わない）。
    fn take_round<'w>(&mut self, tail: &'w [&'w str]) -> Result<&'w [&'w str], SumRefusal> {
        once(self.round.is_some(), "round")?;
        let [digits, method, moment, rest @ ..] = tail else {
            return Err(SumRefusal::Round);
        };
        let places = crate::calculation::places(digits).ok_or(SumRefusal::Round)?;
        let mode = match *method {
            "half" => RoundMode::Half,
            "down" => RoundMode::Down,
            "up" => RoundMode::Up,
            _ => return Err(SumRefusal::Round),
        };
        let timing = match *moment {
            "each" => RoundTiming::Each,
            "total" => RoundTiming::Total,
            _ => return Err(SumRefusal::Round),
        };
        self.round = Some(Rounding::new(places, mode, timing));
        Ok(rest)
    }

    /// `rate 単位=率,…`。
    fn take_rate<'w>(&mut self, tail: &'w [&'w str]) -> Result<&'w [&'w str], SumRefusal> {
        once(self.rates.is_some(), "rate")?;
        let [list, rest @ ..] = tail else {
            return Err(SumRefusal::Rate);
        };
        let mut rates: Vec<(String, Decimal)> = Vec::new();
        for item in csv_names(list).ok_or(SumRefusal::Name)? {
            let (name, rate) = item.rsplit_once('=').ok_or(SumRefusal::Rate)?;
            let unit = checked_name(name)?;
            if rates.iter().any(|(known, _)| *known == unit) {
                return Err(SumRefusal::RepeatedUnit);
            }
            rates.push((unit, positive_rate(rate)?));
        }
        self.rates = Some(rates);
        Ok(rest)
    }

    /// `to 単位`。
    fn take_to<'w>(&mut self, tail: &'w [&'w str]) -> Result<&'w [&'w str], SumRefusal> {
        once(self.to.is_some(), "to")?;
        let [unit, rest @ ..] = tail else {
            return Err(SumRefusal::Rate);
        };
        let names = csv_names(unit).ok_or(SumRefusal::Name)?;
        let [name] = names.as_slice() else {
            return Err(SumRefusal::Name);
        };
        self.to = Some(checked_name(name)?);
        Ok(rest)
    }

    /// `unmeasured 語,…`。
    fn take_unmeasured<'w>(&mut self, tail: &'w [&'w str]) -> Result<&'w [&'w str], SumRefusal> {
        once(self.unmeasured.is_some(), "unmeasured")?;
        let [list, rest @ ..] = tail else {
            return Err(SumRefusal::Malformed);
        };
        let names = csv_names(list).ok_or(SumRefusal::Name)?;
        let checked = names
            .iter()
            .map(|name| checked_name(name))
            .collect::<Result<Vec<String>, SumRefusal>>()?;
        self.unmeasured = Some(checked);
        Ok(rest)
    }

    /// `blank zero`。
    fn take_blank<'w>(&mut self, tail: &'w [&'w str]) -> Result<&'w [&'w str], SumRefusal> {
        once(self.blank_zero, "blank")?;
        let ["zero", rest @ ..] = tail else {
            return Err(SumRefusal::Malformed);
        };
        self.blank_zero = true;
        Ok(rest)
    }

    /// 列 `column` の指定。`rate` は `by` と `to` と組で書き、`to` の単位は `rate` に書かない。
    pub(crate) fn finish(self, column: usize) -> Result<SumColumn, SumRefusal> {
        let rates = match (self.rates, self.to) {
            (Some(rates), Some(to)) => {
                if self.unit.is_none() {
                    return Err(SumRefusal::Rate);
                }
                if rates.iter().any(|(name, _)| *name == to) {
                    return Err(SumRefusal::RepeatedUnit);
                }
                Some(UnitRates::new(rates, to))
            }
            (None, None) => None,
            (Some(_), None) | (None, Some(_)) => return Err(SumRefusal::Rate),
        };
        Ok(SumColumn::with_rules(
            column,
            self.unit,
            SumRules::new(
                self.round,
                rates,
                self.unmeasured.unwrap_or_default(),
                self.blank_zero,
            ),
        ))
    }
}

/// 語 `word` を既に読んでいれば（`seen`）断る。
const fn once(seen: bool, word: &'static str) -> Result<(), SumRefusal> {
    if seen {
        Err(SumRefusal::Repeated(word))
    } else {
        Ok(())
    }
}

/// 単位か測定不能の語 `name`。空・`;`・制御文字は断る。
fn checked_name(name: &str) -> Result<String, SumRefusal> {
    if name.is_empty() || name.contains(';') || name.chars().any(char::is_control) {
        return Err(SumRefusal::Name);
    }
    Ok(String::from(name))
}

/// 率 `text`。0 より大きい素の十進数（`12`・`0.5`）だけを読む。
fn positive_rate(text: &str) -> Result<Decimal, SumRefusal> {
    let rate = is_plain_number(text)
        .then(|| read_number(text))
        .flatten()
        .ok_or(SumRefusal::Rate)?;
    if rate.mantissa() > 0 {
        Ok(rate)
    } else {
        Err(SumRefusal::Rate)
    }
}
