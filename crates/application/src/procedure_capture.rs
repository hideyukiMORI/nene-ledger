//! 今の画面の状態を手順にする（`:recipe-save`・ADR 0052 の決定 9・AUTO-01）。手順に書けない状態（行番号で隠した行・
//! 名前で決まらない列・番号の参照の残る式・書けない条件）があれば、違うものを黙って書かずに断る。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::palette_procedure_fault_word::PaletteProcedureFaultWord as Reason;

use crate::check_split_command::CheckSplitCommand;
use crate::document::Document;
use crate::match_spec::MatchSpec;
use crate::procedure::Procedure;
use crate::procedure_names::ProcedureNames;
use crate::procedure_refusal::ProcedureRefusal;
use crate::procedure_step::ProcedureStep;

/// 照合の結果を出している隣の表（照合の命令・隣の表・操作中の表が左のペインか）。
pub type Matched<'a> = (&'a str, &'a Document, bool);

/// 最後の書き出し（手順の `output` の後の字と、選んだ範囲を書き出したならそのときの列の並べ方と選び方の見出し）。
pub type Output<'a> = (&'a str, Option<&'a [String]>);

/// 表 `main` の式の列・行の条件・列の並べ方と、照合 `matching`・出力の段階 `output`（手順の `output` の後の字）を手順にする。
/// 段階は当てる順（式 → 検査 → 絞り込みと並べ替え → 並べ方 → 照合 → 出力）に書く。
///
/// # Errors
/// 手順に書けない状態があれば、その状態を示して断る。
pub fn capture(
    main: &Document,
    matching: Option<Matched<'_>>,
    output: Option<Output<'_>>,
) -> Result<Procedure, ProcedureRefusal> {
    let names = ProcedureNames::new(main)
        .map_err(|(word, detail)| ProcedureRefusal::whole(word, &detail))?;
    if main.has_hidden_rows() {
        return Err(unsupported(":hide"));
    }
    let mut steps = Vec::new();
    for (name, body) in main.formula_entries() {
        if body.contains("[#") {
            return Err(unsupported(&body));
        }
        steps.push(ProcedureStep::Formula(name, body));
    }
    steps.extend(row_steps(main, &names)?);
    steps.extend(template_step(main, output)?);
    if let Some(matched) = matching {
        steps.push(match_step(matched, main)?);
    }
    if let Some((text, _)) = output {
        let step = crate::procedure::output(text)
            .map_err(|(word, detail)| ProcedureRefusal::whole(word, &detail))?;
        steps.push(step);
    }
    if steps.is_empty() {
        return Err(ProcedureRefusal::whole(Reason::NothingToSave, ""));
    }
    Ok(Procedure::from_steps(steps))
}

/// 書き出しの命令 `command`（`:check-split sum 4 by 3; record`）を、手順の `output` の後の字にする。列は見出しの名前。
/// 命令でないか、名前で決まらない列があれば `None`。
#[must_use]
pub fn split_output(command: &str, main: &Document) -> Option<String> {
    let names = ProcedureNames::new(main).ok()?;
    let parsed = CheckSplitCommand::parse(command, names.width())?.ok()?;
    let mut sums = Vec::new();
    for sum in parsed.sums() {
        let unit = match sum.unit() {
            Some(column) => Some(name_of(&names, column)?),
            None => None,
        };
        sums.push((name_of(&names, sum.column())?, unit, sum.rules().text()));
    }
    Some(crate::procedure::split_text(&sums, parsed.record()))
}

/// グループ集計の命令 `command`（`:group by 2, 3 month; sum 4`）を、手順の `output` の後の字にする（#1467）。列は見出しの
/// 名前。命令でないか、名前で決まらない列があれば `None`。
#[must_use]
pub fn group_output(command: &str, main: &Document) -> Option<String> {
    let names = ProcedureNames::new(main).ok()?;
    let parsed = crate::group_command::GroupCommand::parse(command, names.width())?.ok()?;
    let mut keys = Vec::new();
    for &(column, part) in parsed.keys() {
        keys.push((name_of(&names, column)?, part));
    }
    let mut sums = Vec::new();
    for sum in parsed.sums() {
        let unit = match sum.unit() {
            Some(column) => Some(name_of(&names, column)?),
            None => None,
        };
        sums.push((name_of(&names, sum.column())?, unit, sum.rules().text()));
    }
    Some(crate::procedure::group_text(&keys, &sums))
}

/// 列の並べ方と選び方の段階。選んだ範囲を書き出したなら、そのときの選び方を書く（無ければ断る）。ほかは、左端から列全体で
/// 選んでいればその列を、選び方が違えば並べ替えた所までの列を書く。
fn template_step(
    main: &Document,
    output: Option<Output<'_>>,
) -> Result<Option<ProcedureStep>, ProcedureRefusal> {
    if let Some((text, chosen)) = output
        && text.split(' ').any(|word| word == "selection")
    {
        let names = chosen.ok_or_else(|| unsupported("selection"))?;
        return Ok(Some(ProcedureStep::Template(names.to_vec())));
    }
    let Some(order) = main.template_names() else {
        return Ok(None);
    };
    let names = match main.template_selection() {
        Some(names) => names,
        None => order
            .into_iter()
            .collect::<Option<Vec<String>>>()
            .ok_or_else(|| unsupported(":template"))?,
    };
    Ok(Some(ProcedureStep::Template(names)))
}

/// 手順に書けない画面の状態 `what`。
fn unsupported(what: &str) -> ProcedureRefusal {
    ProcedureRefusal::whole(Reason::Unsupported, what)
}

/// 列 `column`（0 から）の見出し。同じ見出しがほかの列にもあれば `None`。
fn name_of(names: &ProcedureNames<'_>, column: usize) -> Option<String> {
    let name = names.document().checked_column_name(column)?;
    (names.find(&name).ok() == Some(column)).then_some(name)
}

/// 画面の行の条件を、検査・絞り込み・並べ替えの段階にする（検査を先に）。
fn row_steps(
    main: &Document,
    names: &ProcedureNames<'_>,
) -> Result<Vec<ProcedureStep>, ProcedureRefusal> {
    let Some(text) = main.row_query_text() else {
        return Ok(Vec::new());
    };
    let mut rules = Vec::new();
    let mut steps = Vec::new();
    for clause in text.trim_start_matches(':').split(';').map(str::trim) {
        if clause.is_empty() || clause == "clear" {
            continue;
        }
        let (operation, rest) = clause.split_once(' ').unwrap_or((clause, ""));
        let (number, tail) = rest.split_once(' ').unwrap_or((rest, ""));
        let name = number
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|column| name_of(names, column))
            .ok_or_else(|| unsupported(clause))?;
        let tail = if tail.is_empty() {
            String::new()
        } else {
            format!(" {tail}")
        };
        match operation {
            "check" => rules.push((
                name,
                without_name(&tail).ok_or_else(|| unsupported(clause))?,
            )),
            "filter" => steps.push(ProcedureStep::Filter(name, tail)),
            "sort" => steps.push(ProcedureStep::Sort(name, tail)),
            _other => return Err(unsupported(clause)),
        }
    }
    if !rules.is_empty() {
        steps.insert(0, ProcedureStep::Checks(rules));
    }
    Ok(steps)
}

/// 検査の規則の続き `tail` から、見出しの確かめ（` name=…`）を除いた字。手順は列を名前で持つので要らない。
fn without_name(tail: &str) -> Option<String> {
    let Some(named) = tail.strip_prefix(" name=") else {
        return Some(String::from(tail));
    };
    let (_, rest) = crate::column_check::parse_name(named)?;
    Some(String::from(rest))
}

/// 照合の命令を、操作中の表と隣の表の見出しの組にする。
fn match_step(
    (command, other, main_left): Matched<'_>,
    main: &Document,
) -> Result<ProcedureStep, ProcedureRefusal> {
    let refuse = || unsupported(command);
    let main_names = ProcedureNames::new(main).map_err(|_refusal| refuse())?;
    let other_names = ProcedureNames::new(other).map_err(|_refusal| refuse())?;
    let (left, right) = if main_left {
        (&main_names, &other_names)
    } else {
        (&other_names, &main_names)
    };
    let spec = MatchSpec::parse(command, (left.width(), right.width())).ok_or_else(refuse)?;
    let mut pairs = Vec::new();
    for &(a, b) in spec.columns() {
        let (l, r) = (
            name_of(left, a).ok_or_else(refuse)?,
            name_of(right, b).ok_or_else(refuse)?,
        );
        pairs.push(if main_left { (l, r) } else { (r, l) });
    }
    let compared = pairs.split_off(spec.keys().min(pairs.len()));
    Ok(ProcedureStep::Match(pairs, compared))
}
