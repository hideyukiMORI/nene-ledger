//! 式のファイルの列順と、各行での評価順（ADR 0046）。
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use nene_ledger_core::formula::Formula;
use nene_ledger_core::formula_fault::FormulaFault;
use nene_ledger_core::formula_scanner::FormulaScanner;
use nene_ledger_core::formula_sheet;
use nene_ledger_core::formula_token::FormulaToken;

use crate::sheet_notice::SheetNotice;

type Failure = (SheetNotice, String);
type Entry = (usize, String, String, Formula);

/// 列と式はファイル順のまま、評価だけ参照先を先にする。全行で順序を共有する。
#[derive(Debug)]
pub(crate) struct SheetPlan {
    entries: Vec<Entry>,
    order: Vec<usize>,
}

impl SheetPlan {
    pub(crate) fn parse(sheet: &str, mut headers: Vec<String>) -> Result<Self, Failure> {
        let input =
            formula_sheet::parse(sheet).map_err(|n| (SheetNotice::Form(n), String::new()))?;
        if input.is_empty() {
            return Err((SheetNotice::Empty, String::new()));
        }
        let width = headers.len();
        let existing: BTreeSet<_> = headers.iter().map(String::as_str).collect();
        let mut added = BTreeMap::new();
        for ((line, name, _), column) in input.iter().zip(width..) {
            if existing.contains(name.as_str()) || added.insert(name.clone(), column).is_some() {
                return Err((SheetNotice::Name(*line), String::new()));
            }
        }
        let mut entries = Vec::with_capacity(input.len());
        for ((line, name, body), column) in input.into_iter().zip(width..) {
            let formula =
                Formula::parse_in_sheet(&body, &headers, &added, column).map_err(|error| {
                    let detail = reference_at(&body, error.at(), error.fault());
                    (SheetNotice::Formula(line, error.fault()), detail)
                })?;
            entries.push((line, name, body, formula));
        }
        let order = evaluation_order(&entries, width)?;
        headers.extend(entries.iter().map(|(_, name, _, _)| name.clone()));
        for (_, _, body, _) in &mut entries {
            *body = formula_sheet::name_references(body, &headers);
        }
        Ok(Self { entries, order })
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn columns(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .map(|(_, name, body, _)| (name.as_str(), body.as_str()))
    }

    pub(crate) fn evaluation(&self) -> impl Iterator<Item = (usize, &Formula)> {
        self.order
            .iter()
            .filter_map(|&index| Some((index, &self.entries.get(index)?.3)))
    }
}

fn reference_at(body: &str, at: usize, fault: FormulaFault) -> String {
    if !matches!(
        fault,
        FormulaFault::UnknownColumn | FormulaFault::AmbiguousColumn
    ) {
        return String::new();
    }
    if let Ok(tokens) = FormulaScanner::scan(body)
        && let Some((_, FormulaToken::Column(name))) =
            tokens.into_iter().find(|(position, _)| *position == at)
    {
        return name;
    }
    String::new()
}

/// 帰りがけに列を積む深さ優先探索。式の本数が増えても呼び出しスタックを深くしない。
fn evaluation_order(entries: &[Entry], width: usize) -> Result<Vec<usize>, Failure> {
    let mut done = vec![false; entries.len()];
    let mut active = vec![false; entries.len()];
    let mut order = Vec::with_capacity(entries.len());
    let mut pending = Vec::new();
    for start in 0..entries.len() {
        pending.push((start, false));
        while let Some((index, leaving)) = pending.pop() {
            let Some((line, name, _, formula)) = entries.get(index) else {
                continue;
            };
            let Some(finished) = done.get_mut(index) else {
                continue;
            };
            let Some(visiting) = active.get_mut(index) else {
                continue;
            };
            if *finished {
                continue;
            }
            if leaving {
                *visiting = false;
                *finished = true;
                order.push(index);
                continue;
            }
            if *visiting {
                return Err((SheetNotice::Cycle(*line), name.clone()));
            }
            *visiting = true;
            pending.push((index, true));
            pending.extend(
                formula
                    .columns()
                    .into_iter()
                    .rev()
                    .filter_map(|column| Some((column.checked_sub(width)?, false))),
            );
        }
    }
    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::fmt::Write;

    #[test]
    fn a_long_reverse_chain_uses_an_explicit_stack() {
        let mut text = String::new();
        for i in 0..8192_usize {
            writeln!(text, "X{i} = [X{}]", i + 1).unwrap();
        }
        text.push_str("X8192 = 1");
        let plan = SheetPlan::parse(&text, Vec::new()).unwrap();
        assert!(plan.evaluation().map(|(i, _)| i).eq((0..=8192_usize).rev()));
    }
}
