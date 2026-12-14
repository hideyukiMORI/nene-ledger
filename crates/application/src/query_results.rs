//! 保存順の位置を表示順に持つ。見出しは固定領域に置き、位置の列には含めない。
use alloc::string::String;
use alloc::vec::Vec;

/// 照合した時点の行の位置。セルを直しても再実行まで動かさない（ADR 0040）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryResults {
    distinct: Option<crate::column_values::ColumnValues>,
    input: String,
    positions: Vec<u64>,
    unreadable: u64,
}

impl QueryResults {
    pub(crate) fn new(
        input: String,
        positions: Vec<u64>,
        unreadable: u64,
        distinct: Option<crate::column_values::ColumnValues>,
    ) -> Self {
        Self {
            distinct,
            input,
            positions,
            unreadable,
        }
    }

    pub(crate) fn into_values(self) -> Option<crate::column_values::ColumnValues> {
        self.distinct
    }

    /// 見出しで選んだ並べ方は既存の並べ方を、絞り込みは同じ列の条件を置き換える。
    pub(crate) fn combined(&self, command: &str) -> String {
        let mut clauses = Vec::new();
        if !Self::clearing(command) {
            clauses.push(command.trim_start_matches(':'));
        }
        let filter = command
            .strip_prefix(":filter ")
            .and_then(|part| part.split_once(' '));
        for clause in self.clauses() {
            let keep = match filter {
                Some((column, _)) => clause
                    .strip_prefix("filter ")
                    .is_none_or(|part| part.split(' ').next() != Some(column)),
                None => !clause.starts_with("sort "),
            };
            if keep {
                clauses.push(clause);
            }
        }
        if clauses.is_empty() {
            String::from(":clear")
        } else {
            alloc::format!(":{}", clauses.join("; "))
        }
    }

    pub(crate) fn clearing(command: &str) -> bool {
        command
            .strip_prefix(":filter ")
            .and_then(|tail| tail.split_once(' '))
            .is_some_and(|(_, op)| op == "clear")
    }

    pub(crate) fn filter_on(&self, column: usize) -> Option<&str> {
        self.clauses().find_map(|clause| {
            let (index, test) = clause.strip_prefix("filter ")?.split_once(' ')?;
            (index.parse::<usize>().ok()? == column).then_some(test)
        })
    }

    fn clauses(&self) -> impl Iterator<Item = &str> {
        self.input
            .trim_start_matches(':')
            .split(';')
            .map(str::trim_start)
    }

    pub(crate) fn direction(&self, column: usize) -> Option<bool> {
        self.clauses().find_map(|clause| {
            let mut parts = clause.strip_prefix("sort ")?.split(' ');
            let index = parts.next()?.parse::<usize>().ok()?.checked_sub(1)?;
            (index == column).then(|| clause.ends_with(" desc"))
        })
    }

    pub(crate) fn len(&self) -> u64 {
        u64::try_from(self.positions.len()).unwrap_or(u64::MAX)
    }

    /// 表示範囲の位置を保存順に写す。表示の並びは動かさない。
    pub(crate) fn source_lines(
        &self,
        rows: core::ops::RangeInclusive<u64>,
    ) -> Option<crate::projected_rows::ProjectedRows> {
        let first = usize::try_from(*rows.start()).ok()?;
        let last = usize::try_from(*rows.end()).ok()?;
        crate::projected_rows::ProjectedRows::new(self.positions.get(first..=last)?)
    }

    pub(crate) fn original(&self, body: u64) -> Option<u64> {
        self.positions.get(usize::try_from(body).ok()?).copied()
    }

    pub(crate) fn body(&self, original: u64) -> Option<u64> {
        let index = self.positions.iter().position(|&line| line == original)?;
        u64::try_from(index).ok()
    }

    pub(crate) fn unreadable(&self) -> u64 {
        self.unreadable
    }
}
