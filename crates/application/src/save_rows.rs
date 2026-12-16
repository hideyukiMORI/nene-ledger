//! 保存前の行構成。表示用の並べ替えは通常保存に含めない（DIFF-04・SAVE-04）。

use crate::table_changes::TableChanges;
use core::ops::ControlFlow;
use nene_ledger_core::order_run::OrderRun;

/// 保存対象のレコード数は出力する見出しを含む。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveRows {
    /// 原本の索引が未完成。
    Pending,
    /// 全行を保存する。
    All {
        /// 保存後の行数。
        output: u64,
        /// 現在残る追加行。
        added: u64,
        /// 現在残っていない原本行。
        removed: u64,
        /// 残る原本行の相対順が変わった。
        reordered: bool,
    },
    /// 表示順の書き出し。対象外の行は削除に数えない。
    View {
        /// 出力する行数。
        output: u64,
    },
}

impl SaveRows {
    /// 索引が完成した場合だけ原本の行数を渡す。区間ごとに中止できる。
    pub fn summarize(
        changes: TableChanges<'_>,
        source_records: Option<u64>,
        stopped: &dyn Fn() -> bool,
    ) -> ControlFlow<(), Self> {
        if stopped() {
            return ControlFlow::Break(());
        }
        if let Some(view) = changes.export_view() {
            return ControlFlow::Continue(Self::View {
                output: view.lines(),
            });
        }
        let Some(total) = source_records else {
            return ControlFlow::Continue(Self::Pending);
        };
        let mut added = 0_u64;
        let mut kept = 0_u64;
        let mut end = 0_u64;
        let mut reordered = false;
        for run in changes.order().runs() {
            if stopped() {
                return ControlFlow::Break(());
            }
            let length = run.len(total);
            if length == 0 {
                continue;
            }
            match run {
                OrderRun::Added(_) => added = added.saturating_add(length),
                OrderRun::Source { first, .. } => {
                    reordered |= *first < end;
                    end = first.saturating_add(length);
                    kept = kept.saturating_add(length);
                }
            }
        }
        ControlFlow::Continue(Self::All {
            output: kept.saturating_add(added),
            added,
            removed: total.saturating_sub(kept),
            reordered,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{added_row_shape::AddedRowShape, export_view::ExportView};
    use nene_ledger_core::{
        cell_edits::CellEdits, column_order::ColumnOrder, header_rows::HeaderRows,
        line_ending::LineEnding, row_order::RowOrder,
    };

    fn summarize(
        rows: &RowOrder,
        total: Option<u64>,
        view: Option<&ExportView>,
        stopped: &dyn Fn() -> bool,
    ) -> ControlFlow<(), SaveRows> {
        let columns = ColumnOrder::whole();
        let edits = CellEdits::empty();
        let changes = TableChanges::new(
            (rows, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::Lf),
        )
        .with_export_view(view);
        SaveRows::summarize(changes, total, stopped)
    }

    #[test]
    fn save_rows_counts_only_surviving_runs_and_relative_order() {
        let mut rows = RowOrder::whole();
        rows.insert(1, 3);
        rows.remove(1, 2);
        rows.remove(4, 2);
        let total = 10_000_000_000;
        for reordered in [false, true] {
            assert_eq!(
                summarize(&rows, Some(total), None, &|| false),
                ControlFlow::Continue(SaveRows::All {
                    output: total - 1,
                    added: 1,
                    removed: 2,
                    reordered,
                })
            );
            let moved = rows.remove(2, 1);
            rows.restore(0, moved);
        }
    }

    #[test]
    fn save_rows_distinguishes_pending_cancel_and_view_headers() {
        let mut rows = RowOrder::whole();
        rows.insert(0, 2);
        rows.remove(0, 2);
        assert_eq!(
            summarize(&rows, None, None, &|| false),
            ControlFlow::Continue(SaveRows::Pending)
        );
        assert_eq!(
            summarize(&rows, Some(0), None, &|| false),
            ControlFlow::Continue(SaveRows::All {
                output: 0,
                added: 0,
                removed: 0,
                reordered: false
            })
        );
        assert_eq!(
            summarize(&rows, Some(8), None, &|| true),
            ControlFlow::Break(())
        );
        for include in [true, false] {
            let view = ExportView::selected(
                None,
                (Some(HeaderRows::single(0)), include),
                (1, 2),
                alloc::vec![0],
            );
            assert_eq!(
                summarize(&rows, Some(8), Some(&view), &|| false),
                ControlFlow::Continue(SaveRows::View {
                    output: 2 + u64::from(include)
                })
            );
        }
    }
}
