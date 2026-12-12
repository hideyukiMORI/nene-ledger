//! 保存順の位置を表示順に持つ。見出しは固定領域に置き、位置の列には含めない。
use alloc::string::String;
use alloc::vec::Vec;

/// 照合した時点の行の位置。セルを直しても再実行まで動かさない（ADR 0040）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryResults {
    input: String,
    positions: Vec<u64>,
    unreadable: u64,
}

impl QueryResults {
    pub(crate) fn new(input: String, positions: Vec<u64>, unreadable: u64) -> Self {
        Self {
            input,
            positions,
            unreadable,
        }
    }

    /// 見出しで選んだ並べ方は既存の並べ方を、絞り込みは同じ列の条件を置き換える。
    pub(crate) fn combined(&self, command: &str) -> String {
        let mut input = String::from(command);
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
                input.push_str("; ");
                input.push_str(clause);
            }
        }
        input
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
