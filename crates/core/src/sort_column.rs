//! 並べ替えのキー 1 つ分の指定（ADR 0040 の決定 3・6）。

use crate::column_id::ColumnId;
use crate::comparison::Comparison;
use crate::sort_direction::SortDirection;

/// 並べ替えのキー 1 つ分: どの列を、どの方法で、どの向きに比べるか。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SortColumn {
    /// 比べる列。
    pub column: ColumnId,
    /// 比較の方法。
    pub comparison: Comparison,
    /// 並べる向き。
    pub direction: SortDirection,
}
