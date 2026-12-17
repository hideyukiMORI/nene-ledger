//! 2 つのファイルへの書き出しで、正常と要確認を別に集計する列（ADR 0053 の追記 1）と、その計算の規則
//! （ADR 0055 の決定 1）。`sum` の節を読む道はここだけ。命令の読み方は [`crate::check_split_command`]。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::number_reading::currency_mark;

use crate::sum_draft::{SumDraft, column_at};
use crate::sum_refusal::SumRefusal;
use crate::sum_rules::SumRules;
use crate::sum_value::SumValue;
use crate::unit_key::UnitKey;

/// 集計する列 `sum 4` と、単位の列 `by 5`（どちらも 0 始まりで持つ）と、計算の規則。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SumColumn {
    column: usize,
    unit: Option<usize>,
    rules: SumRules,
}

impl SumColumn {
    /// 集計する列（0 始まり）。
    #[must_use]
    pub const fn column(&self) -> usize {
        self.column
    }

    /// 単位の列（0 始まり）。`by` が無ければ `None`。
    #[must_use]
    pub const fn unit(&self) -> Option<usize> {
        self.unit
    }

    /// 計算の規則。
    #[must_use]
    pub const fn rules(&self) -> &SumRules {
        &self.rules
    }

    /// 命令に書く節（`sum 4`・`sum 6 by 5`・`sum 6 by 7 rate 箱=12 to 個`）。`:check-split` の節として読み戻すと
    /// 同じ指定になる。規則の語は決まった順に並べる。
    #[must_use]
    pub fn text(&self) -> String {
        let mut words = alloc::vec![alloc::format!("sum {}", self.column.saturating_add(1))];
        words.extend(
            self.unit
                .map(|unit| alloc::format!("by {}", unit.saturating_add(1))),
        );
        let rules = self.rules.text();
        if !rules.is_empty() {
            words.push(rules);
        }
        words.join(" ")
    }

    /// 1 行 `row`（表の列の位置で並ぶ・`None` はセルが無い）の、集計する単位と値の読み。単位は単位の列の値
    /// （前後の空白を外す・空なら単位なし）と値の通貨の印の組で、率を書いた単位は `to` の単位にする。
    #[must_use]
    pub fn read(&self, row: &[Option<String>]) -> (UnitKey, SumValue) {
        let cell = |column: usize| row.get(column).and_then(Option::as_deref);
        let value = cell(self.column);
        let unit = self
            .unit
            .and_then(cell)
            .map(str::trim)
            .filter(|name| !name.is_empty());
        let (unit_name, rate) = self.rules.unit_rate(unit);
        let key = UnitKey::new(unit_name, currency_mark(value.unwrap_or_default()));
        (key, self.rules.value(value, rate))
    }

    /// 列 `column`・単位の列 `unit`・規則 `rules` の指定（節の読み方 [`SumDraft`] が作る）。
    pub(crate) const fn with_rules(column: usize, unit: Option<usize>, rules: SumRules) -> Self {
        Self {
            column,
            unit,
            rules,
        }
    }

    /// 1 つの節（`sum 4`・`sum 6 by 5` に規則の語が続く）。語の順は問わず、同じ語は 1 度だけ。
    pub(crate) fn clause(clause: &str, width: usize) -> Result<Self, SumRefusal> {
        let words = words(clause)?;
        let [head, number, after @ ..] = words.as_slice() else {
            return Err(SumRefusal::Malformed);
        };
        if *head != "sum" {
            return Err(SumRefusal::Malformed);
        }
        let column = column_at(number, width)?;
        let mut draft = SumDraft::empty();
        let mut rest: &[&str] = after;
        while let [word, tail @ ..] = rest {
            rest = draft.take(word, tail, width)?;
        }
        draft.finish(column)
    }
}

/// `text` を、引用符（`"`）の外にある区切りの字 `separator` で切る。切った片は空のこともある。引用符が閉じて
/// いなければ `None`。引用符の中の `""` は開いて閉じたとみなすので、切る位置は変わらない。
pub(crate) fn split_outside_quotes(text: &str, separator: fn(char) -> bool) -> Option<Vec<&str>> {
    let mut pieces = Vec::new();
    let mut quoted = false;
    let mut start = 0_usize;
    for (index, character) in text.char_indices() {
        if character == '"' {
            quoted = !quoted;
        } else if !quoted && separator(character) {
            pieces.push(text.get(start..index)?);
            start = index.saturating_add(character.len_utf8());
        }
    }
    if quoted {
        return None;
    }
    pieces.push(text.get(start..)?);
    Some(pieces)
}

/// 節の語（引用符の外の空白で切る）。引用符が閉じていなければ断る。
fn words(clause: &str) -> Result<Vec<&str>, SumRefusal> {
    let pieces = split_outside_quotes(clause, |character| character.is_ascii_whitespace())
        .ok_or(SumRefusal::Name)?;
    Ok(pieces.into_iter().filter(|word| !word.is_empty()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_split_command::CheckSplitCommand;
    use nene_ledger_core::decimal::Decimal;

    /// 8 列の表に向けた、命令 `input` の集計の列か断りの理由。
    fn parsed(input: &str) -> Result<Vec<SumColumn>, SumRefusal> {
        CheckSplitCommand::parse(input, 8)
            .unwrap()
            .map(|command| command.sums().to_vec())
    }

    /// 1 つの集計の列の節。
    fn one(clause: &str) -> SumColumn {
        let mut sums = parsed(&alloc::format!(":check-split {clause}")).unwrap();
        assert_eq!(sums.len(), 1, "{clause}");
        sums.remove(0)
    }

    #[test]
    fn rule_words_are_read_in_any_order_and_written_in_a_fixed_order() {
        let sum = one("sum 6 to 個 by 7 rate 箱=12,ケース=240 round 0 half each");
        assert_eq!((sum.column(), sum.unit()), (5, Some(6)));
        assert_eq!(
            sum.text(),
            "sum 6 by 7 round 0 half each rate 箱=12,ケース=240 to 個"
        );
        let rates = sum.rules().rates().unwrap();
        assert_eq!(rates.rate("ケース"), Some(Decimal::new(240, 0)));
        assert_eq!(rates.rate("個"), Some(Decimal::new(1, 0)));
        assert_eq!(rates.rate("袋"), None);
        assert_eq!(
            one(r#"sum 8 blank zero unmeasured ND,"< 0.1""#).text(),
            r#"sum 8 unmeasured ND,"< 0.1" blank zero"#
        );
        // 規則の語の無い節は今までと同じ文。
        assert_eq!(one("sum  4  by 3").text(), "sum 4 by 3");
        assert!(one("sum 4 by 3").rules().is_empty());
    }

    /// 名前に空白・カンマ・`=`・`"` があれば CSV と同じ引用符で囲み、読み戻すと同じ指定になる。
    #[test]
    fn names_with_separators_are_quoted_and_read_back_the_same() {
        let typed = r#"sum 2 by 3 blank zero unmeasured "N D","a""b",x=y,未測定 rate "箱 大=12","c,d=0.5",e=f=2,ケース=0012 to "個 入" round -2 up total"#;
        let sum = one(typed);
        let text = sum.text();
        assert_eq!(
            text,
            r#"sum 2 by 3 round -2 up total rate "箱 大=12","c,d=0.5","e=f=2",ケース=12 to "個 入" unmeasured "N D","a""b","x=y",未測定 blank zero"#
        );
        assert_eq!(one(&text), sum);
        assert_eq!(one(&text).text(), text);
        let rates = sum.rules().rates().unwrap();
        assert_eq!(rates.to(), "個 入");
        assert_eq!(rates.rate("e=f"), Some(Decimal::new(2, 0)));
        assert_eq!(rates.rate("c,d"), Some(Decimal::new(5, 1)));
        // 2 つの節と記録を、引用符の中の `;` で切らずに読む。
        let both = parsed(&alloc::format!(":check-split {text}; record; sum 1")).unwrap();
        assert_eq!(both.len(), 2);
    }

    #[test]
    fn every_bad_rule_is_refused_with_its_reason() {
        for (clause, refusal) in [
            ("sum 5 round 0 half", SumRefusal::Round),
            ("sum 5 round 0 each", SumRefusal::Round),
            ("sum 5 round half each", SumRefusal::Round),
            ("sum 5 round 0 half each_row", SumRefusal::Round),
            ("sum 5 round 11 half each", SumRefusal::Round),
            ("sum 5 round -39 half each", SumRefusal::Round),
            ("sum 5 round 0 half unmeasured ND", SumRefusal::Round),
            (
                "sum 5 round 0 half each round 1 up total",
                SumRefusal::Repeated("round"),
            ),
            ("sum 5 blank zero blank zero", SumRefusal::Repeated("blank")),
            ("sum 6 by 7 by 7", SumRefusal::Repeated("by")),
            (
                "sum 8 unmeasured a unmeasured b",
                SumRefusal::Repeated("unmeasured"),
            ),
            (
                "sum 6 by 7 rate 箱=12 rate 袋=2 to 個",
                SumRefusal::Repeated("rate"),
            ),
            (
                "sum 6 by 7 rate 箱=12 to 個 to 袋",
                SumRefusal::Repeated("to"),
            ),
            ("sum 6 by 7 rate 箱=0 to 個", SumRefusal::Rate),
            ("sum 6 by 7 rate 箱=-1 to 個", SumRefusal::Rate),
            ("sum 6 by 7 rate 箱=x to 個", SumRefusal::Rate),
            ("sum 6 by 7 rate 箱=1e2 to 個", SumRefusal::Rate),
            ("sum 6 by 7 rate 箱 to 個", SumRefusal::Rate),
            ("sum 6 by 7 rate", SumRefusal::Rate),
            ("sum 6 by 7 rate 箱=12 to", SumRefusal::Rate),
            ("sum 6 rate 箱=12 to 個", SumRefusal::Rate),
            ("sum 6 by 7 rate 箱=12", SumRefusal::Rate),
            ("sum 6 by 7 to 個", SumRefusal::Rate),
            (
                "sum 6 by 7 rate 箱=12,箱=24 to 個",
                SumRefusal::RepeatedUnit,
            ),
            ("sum 6 by 7 rate 箱=12,個=1 to 個", SumRefusal::RepeatedUnit),
            (r#"sum 8 unmeasured "a;b""#, SumRefusal::Name),
            (r#"sum 8 unmeasured "ND"#, SumRefusal::Name),
            ("sum 8 unmeasured ND,,x", SumRefusal::Name),
            ("sum 8 unmeasured \"a\tb\"", SumRefusal::Name),
            ("sum 6 by 7 rate 箱=12 to 個,袋", SumRefusal::Name),
            ("sum 6 by 7 rate =12 to 個", SumRefusal::Name),
            ("sum 8 unmeasured", SumRefusal::Malformed),
            ("sum 8 blank", SumRefusal::Malformed),
            ("sum 8 blank one", SumRefusal::Malformed),
            ("sum 8 zero", SumRefusal::Malformed),
            ("sum 8 by 9 round 0 half each", SumRefusal::NoColumn(9)),
        ] {
            assert_eq!(
                parsed(&alloc::format!(":check-split {clause}")),
                Err(refusal),
                "{clause}"
            );
        }
    }

    /// 断りの文は、画面の言語の表の語で書く。
    #[test]
    fn refusals_are_sentences_of_the_wording_table() {
        use nene_ledger_core::language::Language;
        let ja = Language::Japanese;
        assert_eq!(
            SumRefusal::Repeated("round").sentence(ja, 8),
            "round は 1 つの sum の節に 1 度だけ書けます"
        );
        assert_eq!(
            SumRefusal::Round.sentence(Language::English, 8),
            "Write rounding with all three words: round places half|down|up each|total (places -38…10)"
        );
        assert!(SumRefusal::Name.sentence(ja, 8).contains("\"…\""));
    }
}
