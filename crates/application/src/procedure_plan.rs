//! 手順を今の表に読み替え、当てる前に形を確かめた結果（ADR 0052 の決定 5・7・8）。表には触らない。
//!
//! 当てる順は「式 → 行の条件（検査・絞り込み・並べ替え）→ 列の並べ方と選び方 → 照合 → 出力」に決める。式の列は表の右に
//! 足すので前の段階の列番号は変わらず、絞り込みの後では式の列を足せず、行の条件を当てると列の選びが外れるため。名前は
//! ファイルの順に読み替え、後の段階は前の式の段階の列を指せる。

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use nene_ledger_core::formula_sheet;
use nene_ledger_core::group_part::GroupPart;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_procedure_fault_word::PaletteProcedureFaultWord as Reason;
use nene_ledger_core::palette_procedure_word::PaletteProcedureWord as Said;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::check_split_command::CheckSplitCommand;
use crate::cp932::Cp932;
use crate::document::Document;
use crate::match_rule::command_of;
use crate::match_spec::MatchSpec;
use crate::procedure::{Procedure, quote, sum_clause};
use crate::procedure_names::ProcedureNames;
use crate::procedure_refusal::{ProcedureRefusal, fill};
use crate::procedure_step::{NamedSum, ProcedureStep};
use crate::query_results::QueryResults;
use crate::row_query::RowQuery;
use crate::sheet_notice::SheetNotice;

/// 見出しの組（操作中の表・隣の表）の並び。
type Pairs<'s> = &'s [(String, String)];

/// 段階を読み替えられなかった理由と、その字。
type Fault = (Reason, String);

/// 読み替える表（操作中の表と、照合の隣の表・操作中の表が左のペインか）。
pub type Tables<'a> = (&'a Document, Option<(&'a Document, bool)>);

/// 段階 1 つを読み替えるときの相手（名前・隣の表・CP932 の判定）。
type Context<'s, 'a> = (
    &'s mut ProcedureNames<'a>,
    Option<(&'a Document, bool)>,
    &'s Cp932,
);

/// 読み替えた手順。段階ごとの命令と、確かめた結果の行。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcedurePlan {
    formulas: Vec<(String, String)>,
    formula_step: usize,
    checks: Vec<String>,
    clauses: Vec<String>,
    rows_step: usize,
    rows: Option<String>,
    countable: bool,
    template: Option<(usize, String)>,
    matching: Option<(usize, String)>,
    output: Option<String>,
    split_step: Option<usize>,
    /// 書き出しの段階の番号と、行の範囲の語（`visible`・`selection`。全部の行なら無い・#1485）。
    export_scope: Option<(usize, &'static str)>,
    lines: Vec<String>,
    /// 行の条件の件数を差し込む所（行の条件の最後の段階の後・`lines` の中の位置）。
    count_at: usize,
    body_rows: u64,
    language: Language,
}

impl ProcedurePlan {
    /// 手順 `procedure` を表 `tables` に読み替え、形を確かめる。表には触らない。
    ///
    /// # Errors
    /// 見出しの無い表・見つからない列・複数ある列・読めない式や条件・隣の表が無い照合を、段階の番号と理由で断る。
    pub fn new(
        procedure: &Procedure,
        (main, other): Tables<'_>,
        (cp932, language): (&Cp932, Language),
    ) -> Result<Self, ProcedureRefusal> {
        let mut names = ProcedureNames::new(main)
            .map_err(|(word, detail)| ProcedureRefusal::at(1, word, &detail))?;
        let mut plan = Self {
            formulas: Vec::new(),
            formula_step: 0,
            checks: Vec::new(),
            clauses: Vec::new(),
            rows_step: 0,
            rows: None,
            countable: true,
            template: None,
            matching: None,
            output: None,
            split_step: None,
            export_scope: None,
            lines: Vec::new(),
            count_at: 0,
            body_rows: main.body_rows().unwrap_or(0),
            language,
        };
        for (step, number) in procedure.steps().iter().zip(1_usize..) {
            plan.step(step, number, (&mut names, other, cp932))
                .map_err(|(word, detail)| ProcedureRefusal::at(number, word, &detail))?;
        }
        plan.finish(&names, cp932)?;
        Ok(plan)
    }

    /// 段階 1 つを読み替える。
    fn step(
        &mut self,
        step: &ProcedureStep,
        number: usize,
        (names, other, cp932): Context<'_, '_>,
    ) -> Result<(), Fault> {
        match step {
            ProcedureStep::Template(list) => self.template_step(list, number, names),
            ProcedureStep::Checks(rules) => self.checks_step(rules, number, (names, cp932)),
            ProcedureStep::Filter(name, rest) => {
                self.row_step(("filter", name, rest), number, (names, cp932))
            }
            ProcedureStep::Sort(name, rest) => {
                self.row_step(("sort", name, rest), number, (names, cp932))
            }
            ProcedureStep::Formula(name, body) => self.formula_step((name, body), number, names),
            ProcedureStep::Match(keys, compared) => {
                self.match_step((keys, compared), number, (names, other))
            }
            ProcedureStep::Export(words) => {
                self.export_scope = ["visible", "selection"]
                    .into_iter()
                    .find(|scope| words.split(' ').any(|word| word == *scope))
                    .map(|scope| (number, scope));
                self.set_output(format!(":export {words}"), number);
                Ok(())
            }
            ProcedureStep::Split(sums, record) => self.split((sums, *record), number, names),
            ProcedureStep::Group(keys, sums) => self.group((keys, sums), number, names),
        }
    }

    /// 段階の見出しの行（`段階 N: 命令`）。
    fn heading(&mut self, number: usize, command: &str) {
        let line = fill(self.language, Said::Step, &[&number.to_string(), command]);
        self.lines.push(line);
    }

    /// 段階の下の字下げした行。
    fn detail(&mut self, word: Said, arguments: &[&str]) {
        let line = fill(self.language, word, arguments);
        self.lines.push(format!("  {line}"));
    }

    /// 見出しから今の列番号への対応の行。
    fn column_line(&mut self, name: &str, column: usize) {
        self.detail(Said::Column, &[name, &column.saturating_add(1).to_string()]);
    }

    /// `:template` に渡す見出しの並び。
    fn template_step(
        &mut self,
        list: &[String],
        number: usize,
        names: &ProcedureNames<'_>,
    ) -> Result<(), Fault> {
        let columns = names.find_all(list)?;
        let input: Vec<String> = list.iter().map(|name| quote(name)).collect();
        let input = input.join(",");
        self.heading(number, &format!(":template {input}"));
        for (name, &column) in list.iter().zip(&columns) {
            self.column_line(name, column);
        }
        self.template = Some((number, input));
        Ok(())
    }

    /// 検査の規則を `check N 続き` にする。
    fn checks_step(
        &mut self,
        rules: &[(String, String)],
        number: usize,
        (names, cp932): (&ProcedureNames<'_>, &Cp932),
    ) -> Result<(), Fault> {
        let mut found = Vec::new();
        for (name, rest) in rules {
            let column = names.find(name)?;
            let clause = format!("check {}{rest}", column.saturating_add(1));
            self.clause(&clause, (names, column), cp932)?;
            self.checks.push(clause);
            found.push((name, column));
        }
        self.rows_at(number);
        self.heading(number, &format!(":{}", self.checks.join("; ")));
        for (name, column) in found {
            self.column_line(name, column);
        }
        self.count_at = self.lines.len();
        Ok(())
    }

    /// 絞り込みか並べ替えの 1 つを `filter N 続き`・`sort N 続き` にする。
    fn row_step(
        &mut self,
        (operation, name, rest): (&str, &str, &str),
        number: usize,
        (names, cp932): (&ProcedureNames<'_>, &Cp932),
    ) -> Result<(), Fault> {
        let column = names.find(name)?;
        let clause = format!("{operation} {}{rest}", column.saturating_add(1));
        self.clause(&clause, (names, column), cp932)?;
        self.rows_at(number);
        self.heading(number, &format!(":{clause}"));
        self.column_line(name, column);
        self.count_at = self.lines.len();
        self.clauses.push(clause);
        Ok(())
    }

    /// 行の条件 1 つが、打つ命令と同じ読み方で読めるか確かめ、件数を先に数えられるかを覚える。
    fn clause(
        &mut self,
        clause: &str,
        (names, column): (&ProcedureNames<'_>, usize),
        cp932: &Cp932,
    ) -> Result<(), Fault> {
        let input = names.document().resolve_row_query(&format!(":{clause}"));
        RowQuery::parse_with_cp932(&input, names.width(), Some(cp932))
            .ok_or_else(|| (Reason::Unknown, String::from(clause)))?;
        if column >= names.base_width() {
            self.countable = false;
        }
        Ok(())
    }

    /// 行の条件の最初の段階を覚える（当てる途中で止めたときに示す番号）。
    fn rows_at(&mut self, number: usize) {
        if self.rows_step == 0 {
            self.rows_step = number;
        }
    }

    /// 式の列 1 つ。今の見出しと同じ名前は断り、それまでの式とまとめて式のファイルと同じ読み方で確かめる。
    fn formula_step(
        &mut self,
        (name, body): (&str, &str),
        number: usize,
        names: &mut ProcedureNames<'_>,
    ) -> Result<(), Fault> {
        if names.document().is_read_only() {
            return Err((Reason::ReadOnly, String::new()));
        }
        if let Some(lines) = names.document().column_lines_over_limit() {
            let limit = crate::status_line::formula_limit(self.language, lines);
            return Err((Reason::FormulaRows, limit));
        }
        if !names
            .find(name)
            .is_err_and(|(word, _)| word == Reason::Missing)
        {
            return Err((Reason::NameTaken, String::from(name)));
        }
        self.formulas.push((String::from(name), String::from(body)));
        let sheet = formula_sheet::encode(&self.formulas);
        if let Err((notice, detail)) = names.document().sheet_plans(&sheet) {
            return Err(self.sheet_fault(notice, (name, body), &detail));
        }
        names.add(name);
        if self.formula_step == 0 {
            self.formula_step = number;
        }
        self.heading(number, &format!("{} = {body}", quote(name)));
        let rows = self.body_rows.to_string();
        self.detail(Said::AddColumns, &[&rows]);
        Ok(())
    }

    /// 式のファイルの知らせを、段階の理由にする。
    fn sheet_fault(&self, notice: SheetNotice, (name, body): (&str, &str), detail: &str) -> Fault {
        match notice {
            SheetNotice::Formula(_, fault) => {
                let said = wording::text(self.language, Word::Palette(PaletteWord::Fault(fault)));
                let text = format!("{said} {detail}");
                (Reason::Formula, String::from(text.trim_end()))
            }
            SheetNotice::Name(_) => (Reason::NameTaken, String::from(name)),
            SheetNotice::NoFormulas
            | SheetNotice::Empty
            | SheetNotice::Form(_)
            | SheetNotice::Cycle(_)
            | SheetNotice::Read(_)
            | SheetNotice::Written(_)
            | SheetNotice::Unwritable
            | SheetNotice::TooLarge
            | SheetNotice::Unreadable
            | SheetNotice::Source => (Reason::Formula, String::from(body)),
        }
    }

    /// 照合の見出しの組を、左右のペインの列番号の命令（`:match 1=2`）にする。隣の表が無ければ断る。
    fn match_step(
        &mut self,
        (keys, compared): (Pairs<'_>, Pairs<'_>),
        number: usize,
        (names, other): (&ProcedureNames<'_>, Option<(&Document, bool)>),
    ) -> Result<(), Fault> {
        let (other, main_left) = other.ok_or((Reason::NoOther, String::new()))?;
        let others = ProcedureNames::new(other)?;
        let mut pairs = Vec::new();
        let mut shown = Vec::new();
        for (a, b) in keys.iter().chain(compared) {
            let (x, y) = (names.find(a)?, others.find(b)?);
            pairs.push(if main_left { (x, y) } else { (y, x) });
            shown.push((a, x, b, y));
        }
        let command = command_of(keys.len(), &pairs);
        let widths = if main_left {
            (names.width(), others.width())
        } else {
            (others.width(), names.width())
        };
        MatchSpec::parse(&command, widths).ok_or_else(|| (Reason::Unknown, command.clone()))?;
        self.heading(number, &command);
        for (a, x, b, y) in shown {
            let column = |name: &str, at: usize| {
                fill(
                    self.language,
                    Said::Column,
                    &[name, &at.saturating_add(1).to_string()],
                )
            };
            let line = format!("  {} ↔ {}", column(a, x), column(b, y));
            self.lines.push(line);
        }
        self.detail(Said::MatchLater, &[]);
        self.matching = Some((number, command));
        Ok(())
    }

    /// 正常と要確認の 2 つのファイルの命令（`:check-split sum 4 by 3; record`）。
    fn split(
        &mut self,
        (sums, record): (&[NamedSum], bool),
        number: usize,
        names: &ProcedureNames<'_>,
    ) -> Result<(), Fault> {
        let mut clauses = Vec::new();
        let mut found: Vec<(&str, usize)> = Vec::new();
        for (column, unit, rules) in sums {
            let at = names.find(column)?;
            found.push((column, at));
            let by = match unit {
                Some(name) => {
                    let place = names.find(name)?;
                    found.push((name, place));
                    Some(place.saturating_add(1))
                }
                None => None,
            };
            clauses.push(sum_clause(at.saturating_add(1), by, rules));
        }
        if record {
            clauses.push(String::from("record"));
        }
        let command = if clauses.is_empty() {
            String::from(crate::check_split::COMMAND)
        } else {
            format!("{} {}", crate::check_split::COMMAND, clauses.join("; "))
        };
        if !matches!(
            CheckSplitCommand::parse(&command, names.width()),
            Some(Ok(_))
        ) {
            return Err((Reason::Unknown, command));
        }
        self.split_step = Some(number);
        self.set_output(command, number);
        for (name, column) in found {
            self.column_line(name, column);
        }
        Ok(())
    }

    /// グループ集計の命令（`:group by 2, 3 month; sum 4`・#1467）。打った `:group` と同じ読み方で確かめる。
    fn group(
        &mut self,
        (keys, sums): (&[(String, GroupPart)], &[NamedSum]),
        number: usize,
        names: &ProcedureNames<'_>,
    ) -> Result<(), Fault> {
        let mut found: Vec<(&str, usize)> = Vec::new();
        let mut columns = Vec::new();
        for (name, part) in keys {
            let at = names.find(name)?;
            found.push((name, at));
            let column = at.saturating_add(1).to_string();
            columns.push(match part {
                GroupPart::Text => column,
                GroupPart::Year | GroupPart::Month | GroupPart::Day => {
                    format!("{column} {}", part.word())
                }
            });
        }
        let mut clauses = alloc::vec![format!(
            "{} by {}",
            crate::group_command::COMMAND,
            columns.join(", ")
        )];
        for (column, unit, rules) in sums {
            let at = names.find(column)?;
            found.push((column, at));
            let by = match unit {
                Some(name) => {
                    let place = names.find(name)?;
                    found.push((name, place));
                    Some(place.saturating_add(1))
                }
                None => None,
            };
            clauses.push(sum_clause(at.saturating_add(1), by, rules));
        }
        let command = clauses.join("; ");
        if !matches!(
            crate::group_command::GroupCommand::parse(&command, names.width()),
            Some(Ok(_))
        ) {
            return Err((Reason::Unknown, command));
        }
        self.set_output(command, number);
        for (name, column) in found {
            self.column_line(name, column);
        }
        Ok(())
    }

    /// 出力の命令（当て終えたら欄に入れる・ファイルは書かない）。
    fn set_output(&mut self, command: String, number: usize) {
        let planned = fill(self.language, Said::Output, &[&command]);
        self.heading(number, &planned);
        self.output = Some(command);
    }

    /// 行の条件をまとめて確かめる（検査を先に、絞り込みと並べ替えはファイルの順）。
    fn finish(
        &mut self,
        names: &ProcedureNames<'_>,
        cp932: &Cp932,
    ) -> Result<(), ProcedureRefusal> {
        if let Some(step) = self.split_step.filter(|_| self.checks.is_empty()) {
            return Err(ProcedureRefusal::at(step, Reason::NeedsChecks, ""));
        }
        // 表示を戻してから当てる（決定 18）ので、行の範囲の元になる段階が手順に無ければ、書き出しで断られる（#1485）。
        let rows = !self.checks.is_empty() || !self.clauses.is_empty();
        if let Some((step, scope)) = self.export_scope.filter(|(_, scope)| match *scope {
            "visible" => !rows,
            _selection => self.template.is_none(),
        }) {
            return Err(ProcedureRefusal::at(step, Reason::OutputScope, scope));
        }
        let all: Vec<&str> = self
            .checks
            .iter()
            .chain(&self.clauses)
            .map(String::as_str)
            .collect();
        if all.is_empty() {
            return Ok(());
        }
        let query = names
            .document()
            .resolve_row_query(&format!(":{}", all.join("; ")));
        if RowQuery::parse_with_cp932(&query, names.width(), Some(cp932)).is_none() {
            return Err(ProcedureRefusal::at(
                self.rows_step,
                Reason::Unknown,
                &query,
            ));
        }
        self.rows = Some(query);
        Ok(())
    }

    /// 確かめた結果の行（段階ごとの命令・列の対応・件数）。
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// 行の条件の件数の行を差し込む、[`Self::lines`] の中の位置。
    #[must_use]
    pub const fn count_at(&self) -> usize {
        self.count_at
    }

    /// 式の段階の最初の番号と、式のファイルの形にした全部の式。式が無ければ `None`。
    #[must_use]
    pub fn formula_sheet(&self) -> Option<(usize, String)> {
        (!self.formulas.is_empty())
            .then(|| (self.formula_step, formula_sheet::encode(&self.formulas)))
    }

    /// 足す式の列の数。
    #[must_use]
    pub fn formula_count(&self) -> usize {
        self.formulas.len()
    }

    /// 行の条件の最初の段階の番号と、まとめた条件（`:check 1 required; filter 3 num > 0`）。
    #[must_use]
    pub fn rows(&self) -> Option<(usize, &str)> {
        self.rows.as_deref().map(|query| (self.rows_step, query))
    }

    /// 行の条件が今の表の列だけを指し、当てる前に件数を数えられるか。
    #[must_use]
    pub const fn countable(&self) -> bool {
        self.countable
    }

    /// 列の並べ方と選び方の段階の番号と、`:template` に渡す見出しの並び。
    #[must_use]
    pub fn template(&self) -> Option<(usize, &str)> {
        self.template
            .as_ref()
            .map(|(number, input)| (*number, input.as_str()))
    }

    /// 照合の段階の番号と命令。
    #[must_use]
    pub fn matching(&self) -> Option<(usize, &str)> {
        self.matching
            .as_ref()
            .map(|(number, command)| (*number, command.as_str()))
    }

    /// 当て終えたら欄に入れる出力の命令。
    #[must_use]
    pub fn output(&self) -> Option<&str> {
        self.output.as_deref()
    }

    /// 行の条件を数えた結果 `results` の行（表示・除外・全体と、検査の要確認）。
    #[must_use]
    pub fn count_lines(&self, results: &QueryResults) -> Vec<String> {
        let shown = results.len();
        let excluded = self.body_rows.saturating_sub(shown);
        let mut lines = Vec::new();
        let counts = [shown, excluded, self.body_rows].map(|count| count.to_string());
        let line = fill(
            self.language,
            Said::Shown,
            &counts.each_ref().map(String::as_str),
        );
        lines.push(format!("  {line}"));
        if let Some(tally) = results.tally() {
            let flagged = tally.examined().saturating_sub(tally.passed());
            let checked = [tally.examined(), flagged].map(|count| count.to_string());
            let review = fill(
                self.language,
                Said::Checked,
                &checked.each_ref().map(String::as_str),
            );
            lines.push(format!("  {review}"));
        }
        lines
    }
}
