//! 表示位置と保存順の対応。並べ替えた一覧か、保存順で一致した行の集合を共有する。
use crate::matching_rows::MatchingRows;
use alloc::sync::Arc;
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum QueryPositions {
    List(Arc<Vec<u64>>),
    Matches(Arc<MatchingRows>),
}

impl QueryPositions {
    pub(crate) fn len(&self) -> usize {
        match self {
            Self::List(lines) => lines.len(),
            Self::Matches(rows) => rows.count(),
        }
    }

    pub(crate) fn list(&self) -> Option<&[u64]> {
        match self {
            Self::List(lines) => Some(lines),
            Self::Matches(_) => None,
        }
    }

    pub(crate) fn original(&self, index: usize) -> Option<u64> {
        match self {
            Self::List(lines) => lines.get(index).copied(),
            Self::Matches(rows) => rows.original(index),
        }
    }

    pub(crate) fn boundary(&self, limit: u64) -> usize {
        match self {
            Self::List(lines) => lines.partition_point(|&n| n < limit),
            Self::Matches(rows) => rows.rank(limit),
        }
    }

    pub(crate) fn position(&self, line: u64, ordered: bool) -> Option<usize> {
        match self {
            Self::List(lines) if ordered => {
                let index = self.boundary(line);
                (lines.get(index) == Some(&line)).then_some(index)
            }
            Self::List(lines) => lines.iter().position(|&n| n == line),
            Self::Matches(rows) => rows.position(line),
        }
    }
}
