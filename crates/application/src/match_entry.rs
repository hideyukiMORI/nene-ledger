//! 確定した照合結果の一つ。

use crate::{match_group::MatchGroup, match_kind::MatchKind};
use alloc::{string::String, vec::Vec};

/// キーと対応する両表の候補。
#[derive(Debug, PartialEq, Eq)]
pub struct MatchEntry {
    /// 複合キーの各要素。欠落と空欄を区別する。
    pub key: Vec<Option<String>>,
    /// 左右の候補。
    pub group: MatchGroup,
    /// 確定した分類。
    pub kind: MatchKind,
}
