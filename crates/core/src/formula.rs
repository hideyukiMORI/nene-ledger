//! 式で列を作るための式（ADR 0046）。読むことと、1 行で評価することの入口。
//!
//! 式は保存しない。評価の結果は文字列の値で、呼ぶ側が新しい列に書く（ADR 0022）。段の見本と書く値は、どちらも
//! [`Formula::evaluate_with`] を通る。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::formula_error::FormulaError;
use crate::formula_eval::{evaluate_with, written};
use crate::formula_expr::FormulaExpr;
use crate::formula_outcome::FormulaOutcome;
use crate::formula_parser::FormulaParser;
use crate::formula_scanner::FormulaScanner;

/// 読んだ式。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Formula {
    expr: FormulaExpr,
}

impl Formula {
    /// 打った式 `text` を、列の名前 `headers`（見出しが無ければ空の名前を列の数だけ）で読む。
    ///
    /// # Errors
    ///
    /// 読めなければ、その位置（0 始まりの文字の番号）と理由。
    pub fn parse(text: &str, headers: &[String]) -> Result<Self, FormulaError> {
        let tokens = FormulaScanner::scan(text)?;
        let (expr, _) = FormulaParser::parse(&tokens, headers, text.chars().count())?;
        Ok(Self { expr })
    }

    /// 式ファイルの追加列も参照できるように読む。既存列と先行する追加列の解決を優先する。
    /// `added` は追加列の名前と表での列番号、`before` は今回の式の列番号（ともに 0 始まり）。
    ///
    /// # Errors
    ///
    /// 読めなければ式の中の位置と理由。
    pub fn parse_in_sheet(
        text: &str,
        headers: &[String],
        added: &BTreeMap<String, usize>,
        before: usize,
    ) -> Result<Self, FormulaError> {
        let tokens = FormulaScanner::scan(text)?;
        let (expr, _) = FormulaParser::parse_with_columns(
            &tokens,
            headers,
            text.chars().count(),
            Some((added, before)),
        )?;
        Ok(Self { expr })
    }

    /// 列参照だけの式か。ひな形を後ろに付けても、元の式の演算順が変わらない。
    #[must_use]
    pub fn is_column(&self) -> bool {
        matches!(self.expr, FormulaExpr::Column(_))
    }

    /// 行 `row`（「セルが無い」所は `None`）で評価する。
    #[must_use]
    pub fn evaluate(&self, row: &[Option<&str>]) -> FormulaOutcome {
        self.evaluate_with(&|index| row.get(index).copied().flatten())
    }

    /// 評価中に参照した列の値だけを `row` から読む。列番号は 0 始まり。同じ列は複数回読むことがある。
    #[must_use]
    pub fn evaluate_with<'text>(
        &self,
        row: &dyn Fn(usize) -> Option<&'text str>,
    ) -> FormulaOutcome {
        let mut percent = false;
        let value = evaluate_with(&self.expr, row, &mut percent).and_then(written);
        FormulaOutcome::new(value, percent)
    }

    /// 式が読む列の番号（0 始まり・初めて出た順・同じ列は 1 度だけ）。段の見本で、結果の横に元の値を見せるのに使う。
    #[must_use]
    pub fn columns(&self) -> Vec<usize> {
        let mut seen = Vec::new();
        self.expr.columns_into(&mut seen);
        seen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formula_blank::FormulaBlank;
    use crate::formula_fault::FormulaFault;
    use alloc::borrow::ToOwned;

    const HEADERS: [&str; 8] = [
        "単価",
        "数量",
        "値引き",
        "税率",
        "コード",
        "名前",
        "日付",
        "コード",
    ];
    const ROW: [&str; 8] = ["1,200", "3", "", "10%", "00123", "山田", "2026-12-13", "x"];

    fn headers() -> Vec<String> {
        HEADERS.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn skipped_branches_do_not_read_cells() {
        let formula = Formula::parse("IF(1>0,[#1],[#2])", &headers()).unwrap();
        let result = formula.evaluate_with(&|index| {
            assert_eq!(index, 0);
            Some("hit")
        });
        assert_eq!(result.text(), Some("hit"));
    }

    /// 式 `text` を見本の行（`cells` で頭から差し替える）で評価する。
    fn outcome(text: &str, cells: &[&str]) -> FormulaOutcome {
        let formula = Formula::parse(text, &headers()).unwrap_or_else(|error| {
            panic!("{text}: {:?} at {}", error.fault(), error.at());
        });
        let row: Vec<Option<&str>> = ROW
            .iter()
            .enumerate()
            .map(|(index, cell)| Some(cells.get(index).copied().unwrap_or(cell)))
            .collect();
        formula.evaluate(&row)
    }

    fn value(text: &str) -> String {
        let outcome = outcome(text, &[]);
        match outcome.text() {
            Some(written) => written.to_owned(),
            None => panic!("{text}: {:?}", outcome.blank()),
        }
    }

    fn fault(text: &str) -> (usize, FormulaFault) {
        let error = Formula::parse(text, &headers()).unwrap_err();
        (error.at(), error.fault())
    }

    #[test]
    fn arithmetic_is_exact_and_written_plain() {
        for (text, expected) in [
            ("[単価]*[数量]", "3600"),
            ("=ROUNDDOWN([単価]*110%, 0)", "1320"),
            ("[単価]*[税率]", "120"),
            ("0.1+0.2", "0.3"),
            ("[単価]/3*3", "1200"),
            ("ROUNDDOWN(100/3*3, 0)", "100"),
            ("1/3", "0.3333333333"),
            ("2--3", "5"),
            ("-[数量]*2", "-6"),
            ("1+2*3-4/8", "6.5"),
            ("(1+2)*3", "9"),
            ("ROUND(-0.4, 0)", "0"),
            ("ROUND(1234, -2)", "1200"),
            ("ROUND(1.25, 1.9)", "1.3"),
            ("ROUNDUP(0.001, 2)", "0.01"),
            ("ROUNDDOWN(-1.5, 0)", "-1"),
            ("１＋２×３", "7"),
        ] {
            assert_eq!(value(text), expected, "{text}");
        }
    }

    #[test]
    fn text_keeps_the_cell_as_written() {
        for (text, expected) in [
            (r#"[#5]&"-A""#, "00123-A"),
            (r#"[名前]&" "&[数量]*2"#, "山田 6"),
            ("1&2+3", "15"),
            ("LEFT([日付], 7)", "2026-12"),
            ("LEFT([名前])", "山"),
            ("LEFT([名前], 0)", ""),
            ("LEFT([名前], 99)", "山田"),
            (r#"IF([数量]>=3, "多", "少")"#, "多"),
            (r#"IF([数量]>3, "多", 0)"#, "0"),
            ("[数量]>2", "TRUE"),
            ("NOT([数量]>2)", "FALSE"),
            ("[@単価]", "1,200"),
            (r#""a""b""#, "a\"b"),
        ] {
            assert_eq!(value(text), expected, "{text}");
        }
    }

    #[test]
    fn comparisons_follow_the_form_of_the_formula() {
        for (text, expected) in [
            // 文字列と比べるときは字（先頭の 0 を潰さない）。
            (r#"[#5]="00123""#, "TRUE"),
            (r#"[#5]="123""#, "FALSE"),
            (r#"[#5]<>"123""#, "TRUE"),
            // 数と比べるときは数。
            ("[#5]=123", "TRUE"),
            ("[単価]=1200", "TRUE"),
            ("[税率]=0.1", "TRUE"),
            ("[単価]>[数量]", "TRUE"),
            // 列と列の = は字。数で比べたいときは引いて 0 と比べる。
            ("[単価]=[単価]", "TRUE"),
            ("[数量]=[数量]+0", "TRUE"),
            (r#"[値引き]="""#, "TRUE"),
            (r#"LEFT([日付], 4)="2026""#, "TRUE"),
            ("TRUE=([数量]>1)", "TRUE"),
        ] {
            assert_eq!(value(text), expected, "{text}");
        }
        let apart = outcome("[単価]=[数量]", &["100", "100.0"]);
        assert_eq!(apart.text(), Some("FALSE"));
        let same = outcome("[単価]-[数量]=0", &["100", "100.0"]);
        assert_eq!(same.text(), Some("TRUE"));
        let ordered = outcome("[単価]<=[数量]", &["100", "100.0"]);
        assert_eq!(ordered.text(), Some("TRUE"));
    }

    /// 式 `text` を、頭から `cells` に差し替えた見本の行で評価した結果（値か、空にする理由）。
    fn result(text: &str, cells: &[&str]) -> Result<String, FormulaBlank> {
        let outcome = outcome(text, cells);
        outcome.blank().map_or_else(
            || Ok(outcome.text().unwrap_or("<値も理由も無い>").to_owned()),
            Err,
        )
    }

    #[test]
    fn the_columns_a_formula_reads_come_in_the_order_of_first_use() {
        let formula =
            Formula::parse(r#"IF([数量]>0, [単価]*[数量], -[#3]) & "円""#, &headers()).unwrap();
        assert_eq!(formula.columns(), [1, 0, 2]);
        assert!(
            Formula::parse("1+2", &headers())
                .unwrap()
                .columns()
                .is_empty()
        );
    }

    #[test]
    fn blank_cells_are_not_zero_unless_asked() {
        let cases: [(&str, &[&str], Result<&str, FormulaBlank>); 10] = [
            ("[単価]-[値引き]", &[], Err(FormulaBlank::Empty)),
            ("[単価]-NZ([値引き])", &[], Ok("1200")),
            ("[単価]-NZ([値引き], 100)", &[], Ok("1100")),
            (r#"NZ([値引き], "なし")"#, &[], Ok("なし")),
            ("NZ([名前], 0)", &[], Ok("山田")),
            (r#"IF([値引き]="", 0, [値引き])"#, &[], Ok("0")),
            // 空白だけのセルは NZ では空。= "" では字が違うので偽。
            ("NZ([値引き], 7)", &["1", "1", " \u{3000}"], Ok("7")),
            (r#"[値引き]="""#, &["1", "1", " "], Ok("FALSE")),
            // `-` だけのセルは空とみなさない（読めない値）。
            (
                "[単価]-NZ([値引き])",
                &["1", "1", "-"],
                Err(FormulaBlank::Unreadable),
            ),
            (
                "[単価]-NZ([値引き])",
                &["1", "1", "―"],
                Err(FormulaBlank::Unreadable),
            ),
        ];
        for (text, cells, expected) in cases {
            assert_eq!(
                result(text, cells),
                expected.map(ToOwned::to_owned),
                "{text}"
            );
        }
        // 「セルが無い」所も空。
        let formula = Formula::parse("NZ([値引き])+1", &headers()).unwrap();
        assert_eq!(formula.evaluate(&[Some("1")]).text(), Some("1"));
        assert_eq!(formula.evaluate(&[]).text(), Some("1"));
    }

    #[test]
    fn rows_that_cannot_be_computed_say_why() {
        let big = "99999999999999999999999999999999999999";
        let overflow = alloc::format!("{big}*{big}");
        let cases: [(&str, Result<&str, FormulaBlank>); 11] = [
            ("[名前]*2", Err(FormulaBlank::Unreadable)),
            ("[単価]/0", Err(FormulaBlank::DivideByZero)),
            ("[単価]/([数量]-3)", Err(FormulaBlank::DivideByZero)),
            ("LEFT([名前], -1)", Err(FormulaBlank::Argument)),
            ("[名前]>1", Err(FormulaBlank::Unreadable)),
            (r#"IF([値引き]>0, "有", "無")"#, Err(FormulaBlank::Empty)),
            (&overflow, Err(FormulaBlank::Overflow)),
            // 選ばれなかった側と、止まった後は評価しない。
            (r#"IF([数量]=3, "ok", [名前]*2)"#, Ok("ok")),
            ("AND([数量]<>3, [単価]/([数量]-3)>1)", Ok("FALSE")),
            ("OR([数量]=3, [名前]>1)", Ok("TRUE")),
            ("AND([数量]=3, [名前]>1)", Err(FormulaBlank::Unreadable)),
        ];
        for (text, expected) in cases {
            assert_eq!(result(text, &[]), expected.map(ToOwned::to_owned), "{text}");
        }
        // 列の値の % を読み替えたことが分かる。
        assert!(outcome("[単価]*[税率]", &[]).read_percent());
        assert!(!outcome("[単価]*110%", &[]).read_percent());
    }

    #[test]
    fn formulas_that_cannot_be_read_name_the_place_and_the_reason() {
        for (text, at, expected) in [
            ("", 0, FormulaFault::Empty),
            ("=", 1, FormulaFault::Empty),
            ("1+", 2, FormulaFault::Unexpected),
            ("(1+2", 4, FormulaFault::Unexpected),
            ("1 2", 2, FormulaFault::Unexpected),
            ("[金額]", 0, FormulaFault::UnknownColumn),
            ("[コード]", 0, FormulaFault::AmbiguousColumn),
            ("[#9]", 0, FormulaFault::UnknownColumn),
            ("[#0]", 0, FormulaFault::UnknownColumn),
            ("[]", 0, FormulaFault::UnknownColumn),
            ("SUM(1)", 0, FormulaFault::UnknownFunction),
            ("IF(1=1, 2)", 0, FormulaFault::Arguments),
            ("ROUND(1)", 0, FormulaFault::Arguments),
            ("1.2.3", 0, FormulaFault::BadNumber),
            ("[数量]%", 4, FormulaFault::Percent),
            ("(1+2)%", 5, FormulaFault::Percent),
            ("2^3", 1, FormulaFault::Power),
            ("1<2<3", 3, FormulaFault::Chain),
            ("([数量]>0)*100", 8, FormulaFault::Truth),
            ("IF([数量], 1, 2)", 0, FormulaFault::Truth),
            ("IF(1=1, TRUE, 2)", 0, FormulaFault::Truth),
            ("-TRUE", 0, FormulaFault::Truth),
            (r#"TRUE&"a""#, 4, FormulaFault::Truth),
            (r#""a"=1"#, 3, FormulaFault::Compare),
            (r#"[名前]<"b""#, 4, FormulaFault::Compare),
            ("TRUE=1", 4, FormulaFault::Compare),
            ("TRUE<FALSE", 4, FormulaFault::Compare),
        ] {
            assert_eq!(fault(text), (at, expected), "{text}");
        }
    }

    #[test]
    fn deep_and_random_input_never_panics() {
        let deep = alloc::format!("{}1{}", "(".repeat(40), ")".repeat(40));
        assert_eq!(fault(&deep).1, FormulaFault::TooDeep);
        let minus = alloc::format!("{}1", "-".repeat(40));
        assert_eq!(fault(&minus).1, FormulaFault::TooDeep);
        let nested = alloc::format!("{}1{}", "(".repeat(32), ")".repeat(32));
        assert_eq!(value(&nested), "1");
        // 決まった種から作った乱数の字の並び。読めても読めなくても落ちない。
        let alphabet: Vec<char> = "[]#@単価数量\"()+-*/&=<>,.%^ 0123456789IFANDORNTRUELSZ１＋、"
            .chars()
            .collect();
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let headers = headers();
        for _ in 0_u32..4_000_u32 {
            let mut text = String::new();
            for _ in 0_u32..24_u32 {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let index = usize::try_from(seed >> 33_u32).unwrap() % alphabet.len();
                text.push(alphabet[index]);
            }
            if let Ok(formula) = Formula::parse(&text, &headers) {
                let row: Vec<Option<&str>> = ROW.iter().map(|cell| Some(*cell)).collect();
                let outcome = formula.evaluate(&row);
                assert!(
                    outcome.text().is_some() != outcome.blank().is_some(),
                    "{text}"
                );
            }
        }
    }
}
