//! 照合したキーの候補。欠損だけは行ごとに一組を作る。

use crate::{match_kind::MatchKind, match_record::MatchRecord};
use alloc::vec::Vec;

/// キーごとの両表の候補。重複しても組合せを作らない。
#[derive(Debug, PartialEq, Eq)]
pub struct MatchGroup {
    /// 左の表の候補。
    pub left: Vec<MatchRecord>,
    /// 右の表の候補。
    pub right: Vec<MatchRecord>,
}

impl MatchGroup {
    pub(crate) fn empty() -> Self {
        Self {
            left: Vec::new(),
            right: Vec::new(),
        }
    }
    /// キーが揃っている組だけを判定する。
    pub(crate) fn classify(&self) -> MatchKind {
        match (self.left.as_slice(), self.right.as_slice()) {
            ([a], [b]) if a.values == b.values => MatchKind::Equal,
            ([_], [_]) => MatchKind::Changed,
            ([_], []) => MatchKind::LeftOnly,
            ([], [_]) => MatchKind::RightOnly,
            ([], []) => MatchKind::Missing,
            ([_, _, ..], _) | (_, [_, _, ..]) => MatchKind::Duplicate,
        }
    }
}
