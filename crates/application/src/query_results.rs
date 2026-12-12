//! 並べ替えと絞り込みの結果。パレットには 1 ページだけを渡す。
use crate::go_to_target::GoToTarget;
use alloc::string::String;
use alloc::vec::Vec;

const PAGE: usize = 100;

/// 元の位置と表示文。ページの端では前後のページも選べる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryResults {
    rows: Vec<(u64, String)>,
    unreadable: u64,
    first: usize,
}

impl QueryResults {
    pub(crate) fn new(rows: Vec<(u64, String)>, unreadable: u64) -> Self {
        Self {
            rows,
            unreadable,
            first: 0,
        }
    }

    pub(crate) fn summary(&self) -> String {
        let count = self.rows.len();
        if self.unreadable == 0 {
            alloc::format!("{count}")
        } else {
            alloc::format!("{count}  ⚠ {}", self.unreadable)
        }
    }

    pub(crate) fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if self.first > 0 {
            lines.push(String::from("◀ …"));
        }
        lines.extend(
            self.rows
                .iter()
                .skip(self.first)
                .take(PAGE)
                .map(|(_, label)| label.clone()),
        );
        if self.first.saturating_add(PAGE) < self.rows.len() {
            lines.push(String::from("… ▶"));
        }
        if lines.is_empty() {
            lines.push(String::from("∅"));
        }
        lines
    }

    pub(crate) fn choose(&mut self, index: usize) -> Option<GoToTarget> {
        let Some(offset) = index.checked_sub(usize::from(self.first > 0)) else {
            self.first = self.first.saturating_sub(PAGE);
            return None;
        };
        let position = self.first.checked_add(offset)?;
        let (line, _) = self.rows.get(position)?;
        if offset == PAGE {
            self.first = position;
            return None;
        }
        Some(GoToTarget::at_record(*line))
    }
}
