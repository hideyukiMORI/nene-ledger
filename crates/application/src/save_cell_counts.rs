//! 原本に残るセルの保存前比較（DIFF-04）。

use crate::{
    record_lookup::RecordLookup, save_plan_failure::SavePlanFailure,
    save_planning::visit_cell_changes, table_changes::TableChanges,
};
use nene_ledger_core::dialect::Dialect;

/// 原本の行・列の構成変更とは別に数えた変更。行番号と列番号は原本の0始まり。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveCellCounts {
    /// 値の変わった行。
    pub rows: u64,
    /// そのうち表示対象外の行。
    pub hidden_rows: u64,
    /// 値の変わったセル。
    pub cells: u64,
    /// 先頭3件の原本位置。セルの内容や全件の位置は保持しない。
    pub examples: [Option<(u64, usize)>; 3],
}

impl SaveCellCounts {
    /// 原本行番号から表示対象かを調べる。表示順に関係なく同じ行は一度だけ数える。
    ///
    /// # Errors
    /// 比較できない場合や中止時に部分集計を返さない。
    pub fn summarize<L: RecordLookup, V: FnMut(u64) -> bool>(
        changes: TableChanges<'_>,
        source: (&mut L, Dialect),
        stopped: &dyn Fn() -> bool,
        mut visible: V,
    ) -> Result<Self, SavePlanFailure<L::Failure>> {
        let mut counts = Self {
            rows: 0,
            hidden_rows: 0,
            cells: 0,
            examples: [None; 3],
        };
        let mut last = None;
        visit_cell_changes(changes, source, stopped, |row, col, _, _| {
            if last != Some(row) {
                last = Some(row);
                counts.rows = counts.rows.saturating_add(1);
                counts.hidden_rows = counts.hidden_rows.saturating_add(u64::from(!visible(row)));
            }
            if let Some(slot) = counts
                .examples
                .get_mut(usize::try_from(counts.cells).unwrap_or(usize::MAX))
            {
                *slot = Some((row, col));
            }
            counts.cells = counts.cells.saturating_add(1);
        })?;
        if stopped() {
            return Err(SavePlanFailure::Stopped);
        }
        Ok(counts)
    }
}
