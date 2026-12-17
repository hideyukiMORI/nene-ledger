//! 版付きの手順（レシピ・`.nlrecipe`）の読み書き（ADR 0052 の決定 1〜4）。
//!
//! 1 行目は `NeNe Ledger procedure 1`。続く行は `role main`・`role other` と、`step 種類 …` の段階。列はいつも `"見出し"`
//! （CSV の引用の規則・中の `"` は `""`）で書き、番号・`[#3]`・知らない種類・知らない版は読まずに止める（ARC-009）。
//! 空の行と `#` で始まる行は読み飛ばす。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::palette_procedure_fault_word::PaletteProcedureFaultWord as Word;

use crate::export_format::ExportFormat;
use crate::procedure_refusal::ProcedureRefusal;
use crate::procedure_step::ProcedureStep;

/// 手順のファイルの 1 行目（識別の行と版）。
pub const IDENTITY: &str = "NeNe Ledger procedure 1";

/// 識別の行の、版の前まで。
const PREFIX: &str = "NeNe Ledger procedure ";

/// 手順を読んで確かめ、当てる命令。
pub const LOAD: &str = ":recipe-load";

/// 今の手順を確かめて保存する命令。
pub const SAVE: &str = ":recipe-save";

/// 手順のファイルの拡張子。
pub const EXTENSION: &str = "nlrecipe";

/// 段階を読めなかった理由と、その字。
type Fault = (Word, String);

/// 読んだ手順。段階はファイルの順。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Procedure {
    steps: Vec<ProcedureStep>,
    main: bool,
    other: bool,
}

impl Procedure {
    /// 段階 `steps` の手順（照合の段階があれば `role other` も持つ）。
    #[must_use]
    pub fn from_steps(steps: Vec<ProcedureStep>) -> Self {
        let other = steps
            .iter()
            .any(|step| matches!(step, ProcedureStep::Match(..)));
        Self {
            steps,
            main: true,
            other,
        }
    }

    /// 段階（ファイルの順）。
    #[must_use]
    pub fn steps(&self) -> &[ProcedureStep] {
        &self.steps
    }

    /// 手順のファイルの中身 `text` を読む。
    ///
    /// # Errors
    /// 識別の行が無い・知らない版・知らない行や段階・列の番号・`[#n]`・同じ種類の 2 つ目・役の不足。
    pub fn parse(text: &str) -> Result<Self, ProcedureRefusal> {
        let body = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut lines = body.lines();
        identity(lines.next().unwrap_or_default())?;
        let mut procedure = Self {
            steps: Vec::new(),
            main: false,
            other: false,
        };
        for line in lines {
            procedure.line(line.trim_end())?;
        }
        procedure.finish()
    }

    /// 1 行を読む（役・段階・空の行・注）。
    fn line(&mut self, line: &str) -> Result<(), ProcedureRefusal> {
        if line.trim().is_empty() || line.starts_with('#') {
            return Ok(());
        }
        if let Some(role) = line.strip_prefix("role ") {
            match role.trim() {
                "main" => self.main = true,
                "other" => self.other = true,
                _unknown => return Err(ProcedureRefusal::whole(Word::Unknown, line)),
            }
            return Ok(());
        }
        let number = self.steps.len().saturating_add(1);
        let refuse = |(word, detail): Fault| ProcedureRefusal::at(number, word, &detail);
        let step = line
            .strip_prefix("step ")
            .ok_or_else(|| (Word::Unknown, String::from(line)))
            .and_then(parse_step)
            .map_err(refuse)?;
        if self
            .steps
            .iter()
            .any(|done| once(done) && same_kind(done, &step))
        {
            return Err(ProcedureRefusal::at(number, Word::Repeated, ""));
        }
        self.steps.push(step);
        Ok(())
    }

    /// 読み終えた手順の形を確かめる（段階がある・役がそろう）。
    fn finish(self) -> Result<Self, ProcedureRefusal> {
        if self.steps.is_empty() {
            return Err(ProcedureRefusal::whole(Word::Empty, ""));
        }
        if !self.main {
            return Err(ProcedureRefusal::whole(Word::Unknown, "role main"));
        }
        let matching = self
            .steps
            .iter()
            .position(|step| matches!(step, ProcedureStep::Match(..)));
        if let Some(at) = matching.filter(|_| !self.other) {
            return Err(ProcedureRefusal::at(
                at.saturating_add(1),
                Word::Unknown,
                "role other",
            ));
        }
        Ok(self)
    }

    /// 手順のファイルの中身（[`Self::parse`] で読み戻すと同じ手順になる）。
    #[must_use]
    pub fn render(&self) -> String {
        let mut text = format!("{IDENTITY}\nrole main\n");
        if self.other {
            text.push_str("role other\n");
        }
        for step in &self.steps {
            text.push_str("step ");
            text.push_str(&step_text(step));
            text.push('\n');
        }
        text
    }
}

/// 1 行目が識別の行か。版だけ違えば版を示して断る。
fn identity(first: &str) -> Result<(), ProcedureRefusal> {
    let first = first.trim_end();
    if first == IDENTITY {
        return Ok(());
    }
    Err(match first.strip_prefix(PREFIX) {
        Some(version) => ProcedureRefusal::whole(Word::Version, version),
        None => ProcedureRefusal::whole(Word::NotProcedure, ""),
    })
}

/// 1 つの手順に 1 つしか書けない種類か（並べ方と選び方・検査・照合・出力）。
const fn once(step: &ProcedureStep) -> bool {
    match step {
        ProcedureStep::Template(_)
        | ProcedureStep::Checks(_)
        | ProcedureStep::Match(..)
        | ProcedureStep::Export(_)
        | ProcedureStep::Split(..) => true,
        ProcedureStep::Filter(..) | ProcedureStep::Sort(..) | ProcedureStep::Formula(..) => false,
    }
}

/// 同じ種類の段階か（出力の 2 つの形は同じ種類）。
fn same_kind(a: &ProcedureStep, b: &ProcedureStep) -> bool {
    let output =
        |step: &ProcedureStep| matches!(step, ProcedureStep::Export(_) | ProcedureStep::Split(..));
    core::mem::discriminant(a) == core::mem::discriminant(b) || (output(a) && output(b))
}

/// `step` の後の字 `rest` を段階に読む。
fn parse_step(rest: &str) -> Result<ProcedureStep, Fault> {
    let (kind, tail) = rest.split_once(' ').unwrap_or((rest, ""));
    let main = || {
        tail.strip_prefix("main ")
            .ok_or_else(|| (Word::Unknown, String::from(rest)))
    };
    match kind {
        "template" => main().and_then(name_list).map(ProcedureStep::Template),
        "checks" => main().and_then(checks).map(ProcedureStep::Checks),
        "filter" => main()
            .and_then(named)
            .map(|(name, test)| ProcedureStep::Filter(name, test)),
        "sort" => main()
            .and_then(named)
            .map(|(name, order)| ProcedureStep::Sort(name, order)),
        "formula" => main().and_then(formula),
        "match" => matching(tail),
        "output" => output(tail),
        _unknown => Err((Word::Unknown, String::from(rest))),
    }
}

/// 開いた `"` の後の見出し（`""` は `"` 1 字）と、閉じた後の残り。残りは空か、空白・`,`・`=`・`;` で始まる。
/// 見出しは空でなく、制御文字を含まず、4096 バイトまで（検査の規則の `name=` と同じ）。
fn unquote(mut part: &str) -> Option<(String, &str)> {
    let mut name = String::new();
    let rest = loop {
        let (head, tail) = part.split_once('"')?;
        name.push_str(head);
        let Some(next) = tail.strip_prefix('"') else {
            break tail;
        };
        name.push('"');
        part = next;
    };
    let ends = rest.is_empty()
        || rest.starts_with(|c: char| c.is_ascii_whitespace() || matches!(c, ',' | '=' | ';'));
    (ends && !name.is_empty() && name.len() <= 4096 && !name.chars().any(char::is_control))
        .then_some((name, rest))
}

/// 頭の `"見出し"` と、閉じた後の残り。名前でなければ、番号か読めない字かを理由にする。
fn quoted(text: &str) -> Result<(String, &str), Fault> {
    let text = text.trim_start();
    if let Some((name, rest)) = text.strip_prefix('"').and_then(unquote) {
        return Ok((name, rest));
    }
    let first = text.split([' ', ',', '=', ';']).next().unwrap_or_default();
    let number = !first.is_empty()
        && first
            .trim_start_matches('#')
            .bytes()
            .all(|byte| byte.is_ascii_digit());
    Err(if number {
        (Word::Number, String::from(first))
    } else {
        (Word::Unknown, String::from(text))
    })
}

/// `"見出し" 続き`（続きは空か空白で始まり、`;` を含まない）。
fn named(text: &str) -> Result<(String, String), Fault> {
    let (name, rest) = quoted(text)?;
    let rest = rest.trim_end();
    if (!rest.is_empty() && !rest.starts_with(' ')) || rest.contains(';') {
        return Err((Word::Unknown, String::from(text)));
    }
    Ok((name, String::from(rest)))
}

/// `"a","b","c"`。
fn name_list(text: &str) -> Result<Vec<String>, Fault> {
    split_unquoted(text, ',')
        .into_iter()
        .map(|part| {
            let (name, rest) = quoted(part)?;
            if rest.trim().is_empty() {
                Ok(name)
            } else {
                Err((Word::Unknown, String::from(part)))
            }
        })
        .collect()
}

/// `"a" required; "b" num`。
fn checks(text: &str) -> Result<Vec<(String, String)>, Fault> {
    split_unquoted(text, ';').into_iter().map(named).collect()
}

/// `"税込" = ROUNDDOWN([金額]*110%, 0)`。列の番号の参照（`[#3]`）は書けない。
fn formula(text: &str) -> Result<ProcedureStep, Fault> {
    let (name, rest) = quoted(text)?;
    let body = rest
        .trim_start()
        .strip_prefix('=')
        .map(str::trim)
        .filter(|body| !body.is_empty())
        .ok_or_else(|| (Word::Unknown, String::from(text)))?;
    if body.contains("[#") {
        return Err((Word::Number, String::from(body)));
    }
    Ok(ProcedureStep::Formula(name, String::from(body)))
}

/// `"取引先コード"="得意先CD", "b"="c" | "金額"="金額"`（`|` の後は比べる列）。
fn matching(text: &str) -> Result<ProcedureStep, Fault> {
    let mut groups = split_unquoted(text, '|').into_iter();
    let keys = pairs(groups.next().unwrap_or_default())?;
    let compared = match groups.next() {
        Some(group) => pairs(group)?,
        None => Vec::new(),
    };
    if groups.next().is_some() {
        return Err((Word::Unknown, String::from(text)));
    }
    Ok(ProcedureStep::Match(keys, compared))
}

/// `"a"="b", "c"="d"`。
fn pairs(text: &str) -> Result<Vec<(String, String)>, Fault> {
    split_unquoted(text, ',')
        .into_iter()
        .map(|pair| {
            let (left, rest) = quoted(pair)?;
            let (right, end) = quoted(
                rest.trim_start()
                    .strip_prefix('=')
                    .ok_or_else(|| (Word::Unknown, String::from(pair)))?,
            )?;
            if end.trim().is_empty() {
                Ok((left, right))
            } else {
                Err((Word::Unknown, String::from(pair)))
            }
        })
        .collect()
}

/// `csv utf-8 crlf as-needed all-rows` か `split sum "金額" by "通貨"; record`。
pub(crate) fn output(text: &str) -> Result<ProcedureStep, Fault> {
    let text = text.trim();
    let Some(clauses) = text
        .strip_prefix("split")
        .filter(|rest| rest.is_empty() || rest.starts_with(' '))
    else {
        return if ExportFormat::known_words(text) {
            Ok(ProcedureStep::Export(String::from(text)))
        } else {
            Err((Word::Unknown, String::from(text)))
        };
    };
    let mut sums = Vec::new();
    let mut record = false;
    for clause in split_unquoted(clauses, ';') {
        let clause = clause.trim();
        if clause == "record" && !record {
            record = true;
        } else if !clause.is_empty() || clauses.contains(';') {
            sums.push(sum(clause)?);
        }
    }
    Ok(ProcedureStep::Split(sums, record))
}

/// `sum "金額"` か `sum "金額" by "通貨"`。
fn sum(clause: &str) -> Result<(String, Option<String>), Fault> {
    let rest = clause
        .strip_prefix("sum ")
        .ok_or_else(|| (Word::Unknown, String::from(clause)))?;
    let (column, tail) = quoted(rest)?;
    let tail = tail.trim();
    if tail.is_empty() {
        return Ok((column, None));
    }
    let (unit, end) = quoted(
        tail.strip_prefix("by ")
            .ok_or_else(|| (Word::Unknown, String::from(clause)))?,
    )?;
    if end.trim().is_empty() {
        Ok((column, Some(unit)))
    } else {
        Err((Word::Unknown, String::from(clause)))
    }
}

/// `text` を、引用の外の `separator` で分ける（引用の中の字は分けない）。
fn split_unquoted(text: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut inside = false;
    let mut start = 0_usize;
    for (at, character) in text.char_indices() {
        if character == '"' {
            inside = !inside;
        } else if character == separator && !inside {
            parts.push(text.get(start..at).unwrap_or_default());
            start = at.saturating_add(character.len_utf8());
        }
    }
    parts.push(text.get(start..).unwrap_or_default());
    parts
}

/// 見出し `name` を `"…"` で囲んだ字（中の `"` は `""`）。
#[must_use]
pub fn quote(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// 段階 1 つの、`step` の後の字。
fn step_text(step: &ProcedureStep) -> String {
    let pair = |(a, b): &(String, String)| format!("{}={}", quote(a), quote(b));
    let join = |list: &[(String, String)]| list.iter().map(pair).collect::<Vec<_>>().join(", ");
    match step {
        ProcedureStep::Template(names) => {
            let list: Vec<String> = names.iter().map(|name| quote(name)).collect();
            format!("template main {}", list.join(","))
        }
        ProcedureStep::Checks(rules) => {
            let list: Vec<String> = rules
                .iter()
                .map(|(name, rest)| format!("{}{rest}", quote(name)))
                .collect();
            format!("checks main {}", list.join("; "))
        }
        ProcedureStep::Filter(name, rest) => format!("filter main {}{rest}", quote(name)),
        ProcedureStep::Sort(name, rest) => format!("sort main {}{rest}", quote(name)),
        ProcedureStep::Formula(name, body) => format!("formula main {} = {body}", quote(name)),
        ProcedureStep::Match(keys, compared) if compared.is_empty() => {
            format!("match {}", join(keys))
        }
        ProcedureStep::Match(keys, compared) => {
            format!("match {} | {}", join(keys), join(compared))
        }
        ProcedureStep::Export(words) => format!("output {words}"),
        ProcedureStep::Split(sums, record) => format!("output {}", split_text(sums, *record)),
    }
}

/// `split sum "金額" by "通貨"; record`。
fn split_text(sums: &[(String, Option<String>)], record: bool) -> String {
    let mut clauses: Vec<String> = sums
        .iter()
        .map(|(column, unit)| match unit {
            Some(unit) => format!("sum {} by {}", quote(column), quote(unit)),
            None => format!("sum {}", quote(column)),
        })
        .collect();
    if record {
        clauses.push(String::from("record"));
    }
    if clauses.is_empty() {
        String::from("split")
    } else {
        format!("split {}", clauses.join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "NeNe Ledger procedure 1\nrole main\nrole other\n\
        step template main \"取引先コード\",\"請求日\",\"金額\"\n\
        step checks main \"取引先コード\" required; \"金額\" num\n\
        step filter main \"金額\" num >= 1\n\
        step formula main \"税込\" = ROUNDDOWN([金額]*110%, 0)\n\
        step match \"取引先コード\"=\"得意先CD\" | \"金額\"=\"金額\"\n\
        step output csv utf-8-bom crlf as-needed all-rows\n";

    /// 断った段階と理由。
    fn refused(text: &str) -> (usize, Word) {
        let refusal = Procedure::parse(text).unwrap_err();
        (refusal.step(), refusal.word())
    }

    #[test]
    fn example_reads_and_writes_back_the_same_text() {
        let procedure = Procedure::parse(EXAMPLE).unwrap();
        assert_eq!(procedure.steps().len(), 6);
        assert_eq!(procedure.render(), EXAMPLE);
        // BOM と、識別行の後の空の行と `#` の行は読み飛ばす。
        let rest = EXAMPLE.strip_prefix(IDENTITY).unwrap();
        let with_comments = format!("\u{FEFF}{IDENTITY}\n# 月次\n{rest}\n");
        assert_eq!(Procedure::parse(&with_comments).unwrap().render(), EXAMPLE);
        let quoted =
            "NeNe Ledger procedure 1\nrole main\nstep sort main \"a \"\"b\"\", c\" text asc\n";
        assert_eq!(Procedure::parse(quoted).unwrap().render(), quoted);
    }

    #[test]
    fn identity_version_unknown_steps_and_numbers_are_refused() {
        let head = "NeNe Ledger procedure 1\nrole main\n";
        assert_eq!(
            refused("role main\nstep filter main \"a\" filled\n").1,
            Word::NotProcedure
        );
        assert_eq!(
            refused("NeNe Ledger procedure 2\nrole main\n").1,
            Word::Version
        );
        assert_eq!(
            refused(&format!("{head}step delete-filtered main\n")),
            (1, Word::Unknown)
        );
        assert_eq!(
            refused(&format!("{head}step filter main 3 num >= 1\n")),
            (1, Word::Number)
        );
        assert_eq!(
            refused(&format!("{head}step sort main #2 text asc\n")),
            (1, Word::Number)
        );
        assert_eq!(
            refused(&format!(
                "{head}step filter main \"a\" filled\nstep formula main \"x\" = [#1]*2\n"
            )),
            (2, Word::Number)
        );
        assert_eq!(
            refused(&format!(
                "{head}step template main \"a\"\nstep template main \"b\"\n"
            )),
            (2, Word::Repeated)
        );
        assert_eq!(
            refused("NeNe Ledger procedure 1\nrole main\n").1,
            Word::Empty
        );
        assert_eq!(
            refused(&format!("{head}step match \"a\"=\"b\"\n")).1,
            Word::Unknown
        );
    }
}
