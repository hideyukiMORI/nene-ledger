//! 検査の 1 行の判定（ADR 0053 の決定 1・4）。

use alloc::vec::Vec;
use nene_ledger_core::cell_fault::CellFault;

/// 検査の 1 行の判定。画面の件数（`check_tally`）と同じ規則で分ける。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckVerdict {
    /// 検査のほかの条件に当たらない（対象外）。どちらのファイルにも書かない。
    Outside,
    /// どの規則にも違反しない（正常）。
    Passed,
    /// 違反のある列（表の列の位置・0 始まり）と理由。規則を書いた順に並ぶ。1 つ以上。
    Flagged(Vec<(usize, CellFault)>),
}
