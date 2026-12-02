//! 既存の参照実装と復号で、1レコードの構造上の問題を調べる（ADR 0038）。

use nene_ledger_core::structure_problem::StructureProblem;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_scan::structure_inspection::summary;
use nene_ledger_scan::window_record::WindowRecord;

/// 数える時と探す時で全体の要約と判定を共有する。未検査の部分は診断しない。
pub(crate) fn has_problem(
    record: &WindowRecord,
    format: TextFormat,
    kind: StructureProblem,
    expected: Option<usize>,
) -> bool {
    summary(record, format).is_some_and(|summary| summary.has_problem(kind, expected))
}
