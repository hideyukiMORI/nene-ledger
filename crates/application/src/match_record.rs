//! 照合開始時の保存順での位置と値。

use alloc::{string::String, vec::Vec};
use nene_ledger_core::row_id::RowId;

/// 見出しを含む保存順と原本の識別子を両方残す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchRecord {
    /// 保存順の位置（0始まり）。
    pub line: u64,
    /// 原本または新規行の番号。
    pub row: RowId,
    /// 比較列。存在しないセルと空文字を区別する。
    pub values: Vec<Option<String>>,
}
