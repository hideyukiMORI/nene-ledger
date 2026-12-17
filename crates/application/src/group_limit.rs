//! グループ集計を途中でやめる上限（ADR 0055 の決定 2 の 4）。

use alloc::string::String;

/// 上限を超えた理由。閉じた集合。超えたら途中までの結果を出さない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupLimit {
    /// 組が [`crate::group_tally::GROUP_LIMIT`] を超えた。
    Groups,
    /// 1 つの組の集計の列で単位が [`crate::column_totals::UNIT_LIMIT`] を超えた（列の名前）。
    Units(String),
}
