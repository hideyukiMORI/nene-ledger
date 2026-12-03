//! 原本の検索結果と追加行の照合を、同じ表の写しで一度だけ仕上げる。

use crate::find_scope::FindScope;
use crate::found_cell::FoundCell;
use crate::search_stamp::SearchStamp;
use alloc::vec::Vec;
use core::ops::{ControlFlow, Range};
use nene_ledger_core::row_id::RowId;

/// 追加行の表示位置・同一性・今回照らす列。値そのものはFindScopeと共有する。
pub type AddedFindRows = Vec<(u64, u64, Range<usize>)>;

/// 1回分の向き・追加行範囲・要求の印。前後・折返しの範囲はDocumentが決める。
#[derive(Debug, Clone)]
pub struct FindCompletion {
    stamp: SearchStamp,
    forward: bool,
    rows: AddedFindRows,
}

impl FindCompletion {
    /// 同じ要求の追加行を `rows` の範囲で照らす。
    #[must_use]
    pub const fn new(stamp: SearchStamp, forward: bool, rows: AddedFindRows) -> Self {
        Self {
            stamp,
            forward,
            rows,
        }
    }

    /// 原本の当たり `source`（表示位置）と比べ、向きに沿って近い当たりを返す。
    pub fn finish<F: FnMut() -> bool>(
        self,
        scope: &FindScope,
        source: Option<(u64, usize)>,
        stopped: &mut F,
    ) -> ControlFlow<(), FoundCell> {
        if stopped() {
            return ControlFlow::Break(());
        }
        let mut best = source;
        for (line, id, columns) in self.rows {
            let row = RowId::Added(id);
            let found = if self.forward {
                scope.in_row_checked((row, columns), |_| None, stopped)?
            } else {
                scope.in_row_checked((row, columns.rev()), |_| None, stopped)?
            };
            if let Some(column) = found {
                let added = (line, column);
                best = Some(match best {
                    Some(current) if self.forward => current.min(added),
                    Some(current) => current.max(added),
                    None => added,
                });
            }
        }
        if stopped() {
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(FoundCell::new(self.stamp, best))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::{string::String, vec};
    use nene_ledger_core::{
        cell_edits::CellEdits, cell_value::CellValue, column_id::ColumnId,
        find_options::FindOptions, find_query::FindQuery,
    };

    fn scope(value: &str) -> FindScope {
        let mut edits = CellEdits::empty();
        let _previous = edits.set(
            RowId::Added(7),
            ColumnId::Source(0),
            CellValue::Text(String::from(value)),
        );
        FindScope::new(
            FindQuery::new("needle", FindOptions::standard()),
            vec![ColumnId::Source(0)],
            edits,
        )
    }

    #[test]
    fn added_only_and_source_matches_use_display_order_in_both_directions() {
        let scope = scope("needle");
        for (forward, source, expected) in [
            (true, None, Some((3, 0))),
            (true, Some((2, 0)), Some((2, 0))),
            (true, Some((4, 0)), Some((3, 0))),
            (false, Some((4, 0)), Some((4, 0))),
            (false, Some((2, 0)), Some((3, 0))),
        ] {
            let completion =
                FindCompletion::new(SearchStamp::new(1, 0), forward, vec![(3, 7, 0..1)]);
            let ControlFlow::Continue(found) = completion.finish(&scope, source, &mut || false)
            else {
                panic!("unexpected cancellation");
            };
            assert_eq!(found.cell(), expected);
        }
    }

    #[test]
    fn cancelling_inside_a_large_added_cell_does_not_return_the_source_hit() {
        let scope = scope(&"漢".repeat(8192));
        let completion = FindCompletion::new(SearchStamp::new(1, 0), true, vec![(3, 7, 0..1)]);
        let mut checks = 0_usize;
        let flow = completion.finish(&scope, Some((4, 0)), &mut || {
            checks += 1;
            checks == 8
        });
        assert!(flow.is_break());
        assert_eq!(checks, 8);
    }
}
