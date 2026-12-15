//! 検索対象の行の同一性から表示行への対応（GitHub Issue #1101）。

use crate::query_results::QueryResults;
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::ops::Range;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::row_id::RowId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FindProjection {
    /// 手動非表示だけの原本順。全行の位置表を作らず、非表示の区間を使う。
    Natural {
        view: Box<QueryResults>,
        header: Option<HeaderRows>,
        lines: Range<u64>,
    },
    /// 構造変更・順序が変わる並べ替えがあるときの行の同一性順の位置表。
    Indexed(Vec<(RowId, u64)>),
}

impl FindProjection {
    pub(crate) fn line(&self, row: RowId) -> Option<u64> {
        match self {
            Self::Natural {
                view,
                header,
                lines,
            } => {
                let RowId::Source(original) = row else {
                    return None;
                };
                view.visible_line(original, *header)
                    .filter(|line| lines.contains(line))
            }
            Self::Indexed(positions) => {
                let at = positions.binary_search_by_key(&row, |&(id, _)| id).ok()?;
                positions.get(at).map(|&(_, line)| line)
            }
        }
    }
}
