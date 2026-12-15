//! 原本と追加行の置換、確認用内訳と表示文字列を背景で一度だけ完成させる。

use crate::document::MAX_PASTE_CELLS;
use crate::find_scope::FindScope;
use crate::replace_breakdown::ReplaceBreakdown;
use crate::search_stamp::SearchStamp;
use crate::{prepared_replacement::PreparedReplacement, replacement_outcome::ReplacementOutcome};
use alloc::string::String;
use alloc::vec::Vec;
use core::ops::ControlFlow;
use nene_ledger_core::cell_change::CellChange;
use nene_ledger_core::language::Language;
use nene_ledger_core::row_id::RowId;

/// 書き換えと、そのセルの原本の値。確認後の既存Undo経路へ渡す。
pub type ReplacementCells = Vec<(CellChange, String)>;
/// 原本の数え（書き換え・切り詰め行数）と上限超過。
pub type ReplacementCount = ((ReplacementCells, u64), bool);
/// 完成した確認用の行と注意の印。
pub type ReplacementLines = Vec<(Language, Vec<(String, bool)>)>;

/// 追加行の同一性と要求。値は元のFindScopeを借り、別の写しを作らない。
#[derive(Debug, Clone)]
pub struct ReplaceCompletion {
    stamp: SearchStamp,
    added: Vec<u64>,
}

impl ReplaceCompletion {
    /// 同じ要求の追加行を原本の後に数える。
    #[must_use]
    pub const fn new(stamp: SearchStamp, added: Vec<u64>) -> Self {
        Self { stamp, added }
    }

    fn breakdown<F: FnMut() -> bool>(
        scope: &FindScope,
        replacement: &str,
        changes: &[(CellChange, String)],
        stopped: &mut F,
    ) -> ControlFlow<(), ReplaceBreakdown> {
        let breakdown = if scope.transforms() {
            let mut pairs = Vec::with_capacity(changes.len());
            for (change, _) in changes {
                check(stopped)?;
                pairs.push(scope.preview_pair(change));
            }
            ReplaceBreakdown::pairs(
                pairs
                    .iter()
                    .map(|(before, after)| (before.as_ref(), after.as_ref())),
                (replacement, scope.query()),
                stopped,
            )?
        } else {
            ReplaceBreakdown::of_checked(changes, (replacement, scope.query()), stopped)?
        };
        ControlFlow::Continue(breakdown)
    }

    /// 全体の上限を確認し、置換内訳・短い案内を背景で完成させる。
    pub fn finish<F: FnMut() -> bool>(
        self,
        (scope, replacement): (&FindScope, &str),
        ((mut changes, skipped), too_many): ReplacementCount,
        stopped: &mut F,
    ) -> ControlFlow<(), PreparedReplacement> {
        check(stopped)?;
        if too_many || exceeds_limit(changes.len()) {
            return ControlFlow::Continue(self.complete(ReplacementOutcome::TooMany));
        }
        let cells = self
            .added
            .iter()
            .flat_map(|&id| (0..scope.width()).map(move |display| (id, display)));
        for (id, display) in cells {
            check(stopped)?;
            let Some(change) = scope.replaced_cell_checked(
                (RowId::Added(id), display),
                (&|_| None, replacement),
                stopped,
            )?
            else {
                continue;
            };
            changes.push(change);
            if exceeds_limit(changes.len()) {
                return ControlFlow::Continue(self.complete(ReplacementOutcome::TooMany));
            }
        }
        if changes.is_empty() {
            return ControlFlow::Continue(self.complete(ReplacementOutcome::Nothing(skipped)));
        }
        let breakdown = Self::breakdown(scope, replacement, &changes, stopped)?;
        // 集計は一度だけ。確認中に表示言語が変わっても、UI で原文を読み直さない。
        let mut lines = Vec::with_capacity(Language::ALL.len());
        for language in Language::ALL {
            lines.push((
                language,
                breakdown.lines_checked(language, replacement, stopped)?,
            ));
        }
        check(stopped)?;
        ControlFlow::Continue(self.complete(ReplacementOutcome::Ready {
            changes,
            skipped,
            lines,
        }))
    }

    fn complete(self, outcome: ReplacementOutcome) -> PreparedReplacement {
        PreparedReplacement::new(self.stamp, outcome)
    }
}

fn exceeds_limit(cells: usize) -> bool {
    u128::try_from(cells).unwrap_or(u128::MAX) > MAX_PASTE_CELLS
}

fn check<F: FnMut() -> bool>(stopped: &mut F) -> ControlFlow<()> {
    if stopped() {
        ControlFlow::Break(())
    } else {
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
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
            FindQuery::new("漢", FindOptions::standard()),
            vec![ColumnId::Source(0)],
            edits,
        )
    }

    #[test]
    fn an_added_only_replacement_prepares_values_and_the_same_confirmation_lines() {
        let scope = scope("漢字");
        let completion = ReplaceCompletion::new(SearchStamp::new(1, 0), vec![7]);
        let ControlFlow::Continue(prepared) =
            completion.finish((&scope, "文"), ((Vec::new(), 2), false), &mut || false)
        else {
            panic!("unexpected cancellation");
        };
        let ReplacementOutcome::Ready {
            changes,
            skipped,
            lines,
        } = prepared.into_outcome()
        else {
            panic!("missing replacement");
        };
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].0.after(), "文字");
        assert_eq!(skipped, 2);
        assert_eq!(lines.len(), Language::ALL.len());
        for ((language, detail), expected) in lines.into_iter().zip(Language::ALL) {
            assert_eq!(language, expected);
            assert_eq!(
                detail,
                ReplaceBreakdown::of(&changes, "文", scope.query()).lines(expected, "文")
            );
        }
    }

    #[test]
    fn cancelling_inside_added_replacement_does_not_return_partial_changes() {
        let scope = scope(&"漢".repeat(8192));
        let completion = ReplaceCompletion::new(SearchStamp::new(1, 0), vec![7]);
        let mut checks = 0_usize;
        let flow = completion.finish((&scope, "文"), ((Vec::new(), 0), false), &mut || {
            checks += 1;
            checks == 8
        });
        assert!(flow.is_break());
        assert_eq!(checks, 8);
    }
    #[test]
    fn source_and_added_changes_share_the_one_million_cell_limit() {
        let scope = scope("漢");
        let completion = ReplaceCompletion::new(SearchStamp::new(1, 0), vec![7]);
        let source = (
            CellChange::new(
                RowId::Source(0),
                ColumnId::Source(0),
                String::new(),
                String::new(),
            ),
            String::new(),
        );
        let changes = vec![source; usize::try_from(MAX_PASTE_CELLS).unwrap()];
        let ControlFlow::Continue(prepared) =
            completion.finish((&scope, "字"), ((changes, 0), false), &mut || false)
        else {
            panic!("unexpected cancellation");
        };
        assert!(matches!(
            prepared.into_outcome(),
            ReplacementOutcome::TooMany
        ));
    }
}
