//! 1 つの集計の列の、単位ごと・区分（正常・要確認）ごとの合計（ADR 0053 の追記 2〜6・ADR 0055 の決定 1）。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::currency_mark::CurrencyMark;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_sum_word::PaletteSumWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::run_comparison::wrapped;
use crate::status_line::{decimal_status, group_digits};
use crate::sum_column::SumColumn;
use crate::sum_tally::SumTally;
use crate::unit_key::UnitKey;

/// 1 つの集計の列が持てる単位の種類の数。超えれば列の指定の誤りとみなす（ADR 0053 の追記 4）。
pub const UNIT_LIMIT: usize = 20;

/// 集計の列の合計。単位は表に初めて出た順。区分ごとの [`SumTally`] は、規則に従って数を十進で正確に足し、空欄・
/// 測定不能・数と読めない値を除外として数える（どれかに必ず入るので、足すとその区分のその単位の行数になる）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnTotals {
    sum: SumColumn,
    label: String,
    /// 単位と、正常・要確認の集計。
    groups: Vec<(UnitKey, [SumTally; 2])>,
}

impl ColumnTotals {
    /// 列 `sum` の、まだ何も足していない合計。`label` は画面に出す列の名前。
    #[must_use]
    pub const fn new(sum: SumColumn, label: String) -> Self {
        Self {
            sum,
            label,
            groups: Vec::new(),
        }
    }

    /// 集計する列と単位の列。
    #[must_use]
    pub const fn column(&self) -> &SumColumn {
        &self.sum
    }

    /// 集計の列と単位の列と規則。
    #[must_use]
    pub const fn sum(&self) -> &SumColumn {
        &self.sum
    }

    /// 列の名前。
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// 単位と、正常・要確認の集計（表に初めて出た順）。
    #[must_use]
    pub fn groups(&self) -> &[(UnitKey, [SumTally; 2])] {
        &self.groups
    }

    /// 1 行 `row`（表の列の位置で並ぶ・`None` はセルが無い）を、正常（`flagged` が偽）か要確認の区分に足す。
    /// 単位の種類が [`UNIT_LIMIT`] を超えれば足さずに `false`。
    pub(crate) fn add(&mut self, flagged: bool, row: &[Option<String>]) -> bool {
        let (key, value) = self.sum.read(row);
        let index = match self.groups.iter().position(|(known, _)| *known == key) {
            Some(index) => index,
            None if self.groups.len() >= UNIT_LIMIT => return false,
            None => {
                let empty = SumTally::new(self.sum.rules());
                self.groups.push((key, [empty, empty]));
                self.groups.len().saturating_sub(1)
            }
        };
        if let Some((_, classes)) = self.groups.get_mut(index)
            && let Some(tally) = classes.get_mut(usize::from(flagged))
        {
            tally.add(value);
        }
        true
    }

    /// 確認と完了の画面の行。規則が無ければ単位ごとに 1 行で、正常と要確認のうち行のある区分を並べる。規則があれば
    /// 先に規則の行を置き、単位と区分ごとに 1 行にして、箱の幅で折り返す。
    #[must_use]
    pub fn lines(&self, language: Language) -> Vec<String> {
        if self.sum.rules().is_empty() {
            return self
                .groups
                .iter()
                .map(|(key, classes)| self.line(language, key, classes))
                .collect();
        }
        let rule = fill(
            language,
            PaletteSumWord::Rule,
            &[&self.label, &self.sum.rules().text()],
        );
        let mut lines = wrapped(&rule);
        for (key, classes) in &self.groups {
            for line in self.ruled_lines(language, key, classes) {
                lines.extend(wrapped(&line));
            }
        }
        lines
    }

    /// 規則のない列の、単位 `key` の 1 行。
    fn line(&self, language: Language, key: &UnitKey, classes: &[SumTally; 2]) -> String {
        let [passed, flagged] = classes;
        let parts: Vec<String> = [
            (
                passed,
                PaletteSumWord::Passed,
                PaletteSumWord::PassedExcluded,
            ),
            (
                flagged,
                PaletteSumWord::Flagged,
                PaletteSumWord::FlaggedExcluded,
            ),
        ]
        .into_iter()
        .filter_map(|(tally, plain, excluded)| class_part(language, tally, [plain, excluded]))
        .collect();
        let shown = match parts.as_slice() {
            [first, second] => fill(language, PaletteSumWord::Both, &[first, second]),
            [only] => only.clone(),
            _ => String::new(),
        };
        self.unit_line(language, key, &shown)
    }

    /// 規則のある列の、単位 `key` の行（行のある区分ごとに 1 行）。
    fn ruled_lines(
        &self,
        language: Language,
        key: &UnitKey,
        classes: &[SumTally; 2],
    ) -> Vec<String> {
        [PaletteSumWord::OkClass, PaletteSumWord::ReviewClass]
            .into_iter()
            .zip(classes)
            .filter(|(_, tally)| tally.rows() > 0)
            .map(|(class, tally)| {
                let shown = ruled_part(language, class, tally);
                self.unit_line(language, key, &shown)
            })
            .collect()
    }

    /// 列の名前と単位 `key` を頭に付けた、区分の見え `shown` の行。
    pub(crate) fn unit_line(&self, language: Language, key: &UnitKey, shown: &str) -> String {
        match self.unit_text(language, key) {
            Some(unit) => fill(language, PaletteSumWord::Line, &[&self.label, &unit, shown]),
            None => fill(language, PaletteSumWord::LineBare, &[&self.label, shown]),
        }
    }

    /// 単位の見え。`by` があれば値か「単位なし」に印を添え、無ければ印だけ（印なしは `None`）。
    fn unit_text(&self, language: Language, key: &UnitKey) -> Option<String> {
        let symbol = key.mark().symbol();
        let value = match (self.sum.unit(), key.unit()) {
            (None, _) => None,
            (Some(_), Some(unit)) => Some(String::from(unit)),
            (Some(_), None) => Some(fill(language, PaletteSumWord::NoUnit, &[])),
        };
        match (value, key.mark()) {
            (Some(value), CurrencyMark::Unmarked) => Some(value),
            (Some(value), CurrencyMark::Yen | CurrencyMark::Dollar) => Some(fill(
                language,
                PaletteSumWord::UnitMarked,
                &[&value, symbol],
            )),
            (None, CurrencyMark::Unmarked) => None,
            (None, CurrencyMark::Yen | CurrencyMark::Dollar) => Some(String::from(symbol)),
        }
    }
}

/// 合計の見え。収まらなければ「計算できない」。
fn total_text(language: Language, tally: &SumTally) -> String {
    tally.total().map_or_else(
        || fill(language, PaletteSumWord::Uncountable, &[]),
        decimal_status,
    )
}

/// 規則のない列の 1 つの区分の見え（合計・集計した件数・除外した件数）。その区分に行が無ければ `None`。
fn class_part(
    language: Language,
    tally: &SumTally,
    [plain, excluded]: [PaletteSumWord; 2],
) -> Option<String> {
    if tally.rows() == 0 {
        return None;
    }
    let total = total_text(language, tally);
    let summed = group_digits(tally.used());
    Some(if tally.excluded() == 0 {
        fill(language, plain, &[&total, &summed])
    } else {
        fill(
            language,
            excluded,
            &[&total, &summed, &group_digits(tally.excluded())],
        )
    })
}

/// 規則のある列の 1 つの区分 `class` の見え（合計・使った件数・ゼロ・除外の内訳。`blank zero` なら 0 とみなした
/// 空欄の件数）。
fn ruled_part(language: Language, class: PaletteSumWord, tally: &SumTally) -> String {
    let (word, blank) = if tally.zeroes_blanks() {
        (PaletteSumWord::RuledZeroed, tally.blank_zeros())
    } else {
        (PaletteSumWord::Ruled, tally.blanks())
    };
    let counts = [
        tally.used(),
        tally.zeros(),
        blank,
        tally.unmeasured(),
        tally.not_numbers(),
    ]
    .map(group_digits);
    let [used, zeros, blanks, unmeasured, unreadable] = &counts;
    fill(
        language,
        word,
        &[
            &fill(language, class, &[]),
            &total_text(language, tally),
            used,
            zeros,
            blanks,
            unmeasured,
            unreadable,
        ],
    )
}

/// 集計の文 `word` を `arguments` で埋める。
fn fill(language: Language, word: PaletteSumWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Palette(PaletteWord::Sum(word)), arguments)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_split_command::CheckSplitCommand;
    use crate::run_record::CONTINUED;
    use nene_ledger_core::decimal::Decimal;

    /// 3 列の表の、節 `clause` の 1 つの集計の列（名前は 金額）。
    fn totals(clause: &str) -> ColumnTotals {
        let command = CheckSplitCommand::parse(&alloc::format!(":check-split {clause}"), 3)
            .unwrap()
            .unwrap();
        ColumnTotals::new(command.sums()[0].clone(), String::from("金額"))
    }

    fn row(amount: &str, unit: &str) -> Vec<Option<String>> {
        alloc::vec![
            Some(String::from("1")),
            Some(String::from(amount)),
            Some(String::from(unit))
        ]
    }

    /// 箱の幅で折った行をつなぎ直す（折った行は頭の空きで始まる）。
    fn joined(lines: &[String]) -> Vec<String> {
        let mut whole: Vec<String> = Vec::new();
        for line in lines {
            match (line.strip_prefix(CONTINUED), whole.last_mut()) {
                (Some(rest), Some(last)) => last.push_str(rest),
                (Some(_) | None, _) => whole.push(line.clone()),
            }
        }
        whole
    }

    /// 単位 `unit`（印 `mark`）の正常・要確認の集計。
    fn tallies<'t>(totals: &'t ColumnTotals, unit: &str, mark: CurrencyMark) -> &'t [SumTally; 2] {
        let key = UnitKey::new(Some(String::from(unit)), mark);
        &totals
            .groups()
            .iter()
            .find(|(known, _)| *known == key)
            .unwrap()
            .1
    }

    /// 箱とケースを個に換算し、1 行ずつ 0 桁に丸める集計に、単位の違う行・印の違う行・空欄・収まらない行を足した合計。
    fn converted() -> ColumnTotals {
        let mut sums = totals("sum 2 by 3 rate 箱=2.5,ケース=240 to 個 round 0 half each");
        for (amount, unit) in [
            ("0.3", "箱"),
            ("1", "ケース"),
            ("3", " 個 "),
            ("5", "袋"),
            ("¥100", "箱"),
            ("$2", "箱"),
            ("", "箱"),
        ] {
            assert!(sums.add(false, &row(amount, unit)));
        }
        assert!(sums.add(true, &row(&"9".repeat(38), "箱")));
        sums
    }

    /// 換算は丸めより先。収まらない換算は近い値を出さない。
    #[test]
    fn units_are_converted_before_rounding() {
        let sums = converted();
        let [pieces, overflowed] = tallies(&sums, "個", CurrencyMark::Unmarked);
        // 0.3 箱 = 0.75 個 → 1（先に丸めると 0）。1 ケース = 240 個。3 個はそのまま。
        assert_eq!(pieces.total(), Some(Decimal::new(244, 0)));
        assert_eq!((pieces.used(), pieces.blanks()), (3, 1));
        // 平均は丸める前の 243.75 / 3。
        assert_eq!(pieces.average(), Some(Decimal::new(8_125, 2)));
        // 38 桁 × 2.5 は収まらない。
        assert_eq!((overflowed.total(), overflowed.used()), (None, 1));
    }

    /// 率の無い単位はそのままの単位の合計で、円とドルの印も混ぜない。
    #[test]
    fn units_without_a_rate_and_currency_marks_stay_apart() {
        let sums = converted();
        assert_eq!(sums.groups().len(), 4);
        for (unit, mark, expected) in [
            ("袋", CurrencyMark::Unmarked, 5),
            ("個", CurrencyMark::Yen, 250),
            ("個", CurrencyMark::Dollar, 5),
        ] {
            let [passed, _] = tallies(&sums, unit, mark);
            assert_eq!(passed.total(), Some(Decimal::new(expected, 0)), "{unit}");
        }
    }

    /// 規則のある列は、規則の行と、単位と区分ごとの行を出し、箱の幅で折る。
    #[test]
    fn ruled_lines_show_the_rule_and_the_counts() {
        let sums = converted();
        assert_eq!(
            joined(&sums.lines(Language::Japanese)),
            [
                "金額 の計算の規則: round 0 half each rate 箱=2.5,ケース=240 to 個",
                "金額 [個]  正常 244（使った 3 件・うちゼロ 0・除外: 空欄 1・測定不能 0・数と読めない 0）",
                "金額 [個]  要確認 計算できない（使った 1 件・うちゼロ 0・除外: 空欄 0・測定不能 0・数と読めない 0）",
                "金額 [袋]  正常 5（使った 1 件・うちゼロ 0・除外: 空欄 0・測定不能 0・数と読めない 0）",
                "金額 [個 ¥]  正常 250（使った 1 件・うちゼロ 0・除外: 空欄 0・測定不能 0・数と読めない 0）",
                "金額 [個 $]  正常 5（使った 1 件・うちゼロ 0・除外: 空欄 0・測定不能 0・数と読めない 0）",
            ]
        );
        let widths: Vec<u32> = sums
            .lines(Language::Japanese)
            .iter()
            .map(|line| nene_ledger_core::display_width::display_columns(line))
            .collect();
        assert!(widths.iter().all(|width| *width <= 58), "{widths:?}");
    }

    /// 空欄を 0 とみなす規則は、0 とみなした件数を添え、空欄を除外に数えない。
    #[test]
    fn blank_zero_lines_name_the_blanks_counted_as_zero() {
        let mut sums = totals(r#"sum 2 unmeasured ND,"< 0.1" blank zero"#);
        for amount in ["", "0", "7", "ND", "< 0.1", "x"] {
            assert!(sums.add(false, &row(amount, "")));
        }
        assert!(sums.add(false, &[Some(String::from("9"))]));
        assert_eq!(
            joined(&sums.lines(Language::Japanese)),
            [
                r#"金額 の計算の規則: unmeasured ND,"< 0.1" blank zero"#,
                "金額  正常 7（使った 4 件・うちゼロ 1・うち空欄を 0 とみなした 2・除外: 測定不能 2・数と読めない 1）",
            ]
        );
        assert_eq!(
            joined(&sums.lines(Language::English)),
            [
                r#"Rules for 金額: unmeasured ND,"< 0.1" blank zero"#,
                "金額  OK 7 (used: 4, zero: 1, blank counted as 0: 2; left out: not measured 2, not a number 1)",
            ]
        );
    }

    /// 規則の語の無い列は、今までと同じ 1 行（区分を 1 行に並べ、除外の内訳を出さない）。
    #[test]
    fn a_column_without_rules_keeps_the_old_line() {
        let mut sums = totals("sum 2");
        assert!(sums.add(false, &row("100", "")));
        assert!(sums.add(true, &row("", "")));
        assert!(sums.add(true, &row("ND", "")));
        assert_eq!(
            sums.lines(Language::Japanese),
            ["金額  正常 100（1 件）· 要確認 0（0 件・除外 2）"]
        );
    }
}
