//! 条件名だけを式として読み、既存の絞り込みの木にする（FILT-02・ADR 0040）。
//! 正規表現や検索値の括弧・縦棒は式の対象にしない。
use alloc::{boxed::Box, collections::BTreeMap, vec, vec::Vec};
use nene_ledger_core::filter::Filter;

/// 式1個と、名前ごとに1回定義し1回参照する条件。大きな集合や正規表現を複製しない。
pub(crate) struct FilterExpression<'a> {
    checks: Vec<crate::column_check::ColumnCheck>,
    check_slot: Option<usize>,
    encoder: Option<&'a crate::cp932::Cp932>,
    input: Option<&'a str>,
    terms: BTreeMap<u8, Filter>,
}

impl<'a> FilterExpression<'a> {
    pub(crate) const fn empty(encoder: Option<&'a crate::cp932::Cp932>) -> Self {
        Self {
            checks: Vec::new(),
            encoder,
            check_slot: None,
            input: None,
            terms: BTreeMap::new(),
        }
    }

    /// 比較する列と方法の組を取らない節。check は元の位置に加える。
    pub(crate) fn special(
        &mut self,
        clause: &'a str,
        width: usize,
        conditions: &mut Vec<Filter>,
    ) -> Option<bool> {
        if let Some(formula) = clause.strip_prefix("where ") {
            return self.input.replace(formula).is_none().then_some(true);
        }
        let Some(rule) = crate::column_check::ColumnCheck::parse(clause, self.encoder) else {
            return Some(false);
        };
        (rule.column < width && !self.checks.iter().any(|other| other.column == rule.column))
            .then_some(())?;
        let slot = self.check_slot.get_or_insert_with(|| {
            let next = conditions.len();
            conditions.push(Filter::Any(Vec::new()));
            next
        });
        let Filter::Any(group) = conditions.get_mut(*slot)? else {
            return None;
        };
        group.push(rule.clone().filter());
        self.checks.push(rule);
        Some(true)
    }

    pub(crate) const fn check_slot(&self) -> Option<usize> {
        self.check_slot
    }

    pub(crate) fn take_checks(&mut self) -> Vec<crate::column_check::ColumnCheck> {
        core::mem::take(&mut self.checks)
    }

    pub(crate) fn define(&mut self, name: &str, condition: Filter) -> Option<()> {
        let key = letter(name)?;
        self.terms.insert(key, condition).is_none().then_some(())
    }

    pub(crate) fn append(mut self, conditions: &mut Vec<Filter>) -> Option<()> {
        if let Some(mut input) = self.input {
            let tree = self.group(&mut input, 0)?;
            if !input.trim().is_empty() {
                return None;
            }
            conditions.push(tree);
        }
        self.terms.is_empty().then_some(())
    }

    fn group(&mut self, input: &mut &str, depth: usize) -> Option<Filter> {
        let first = self.conjunction(input, depth)?;
        if !take(input, '|') {
            return Some(first);
        }
        let mut parts = vec![first, self.conjunction(input, depth)?];
        while take(input, '|') {
            parts.push(self.conjunction(input, depth)?);
        }
        Some(Filter::Any(parts))
    }

    fn conjunction(&mut self, input: &mut &str, depth: usize) -> Option<Filter> {
        let first = self.atom(input, depth)?;
        if !take(input, '&') {
            return Some(first);
        }
        let mut parts = vec![first, self.atom(input, depth)?];
        while take(input, '&') {
            parts.push(self.atom(input, depth)?);
        }
        Some(Filter::All(parts))
    }

    fn atom(&mut self, input: &mut &str, depth: usize) -> Option<Filter> {
        // 構築前に再帰を制限。読み終えた木も外側の AND や個別の NOT を含めて検査する。
        let next = depth.checked_add(1)?;
        if take(input, '!') {
            (next <= 32).then_some(())?;
            return Some(Filter::Not(Box::new(self.atom(input, next)?)));
        }
        if take(input, '(') {
            (next <= 32).then_some(())?;
            let inner = self.group(input, next)?;
            return take(input, ')').then_some(inner);
        }
        let (key, rest) = input.trim_start().split_at_checked(1)?;
        *input = rest;
        self.terms.remove(&letter(key)?)
    }
}

pub(crate) fn letter(text: &str) -> Option<u8> {
    let [one] = text.as_bytes() else {
        return None;
    };
    one.is_ascii_lowercase().then_some(*one)
}

fn take(input: &mut &str, token: char) -> bool {
    let Some(rest) = input.trim_start().strip_prefix(token) else {
        return false;
    };
    *input = rest;
    true
}
