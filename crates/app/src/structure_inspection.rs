//! 既存の参照実装と復号で、1レコードの構造上の問題を調べる（ADR 0038）。

use nene_ledger_core::row_shape::RowShape;
use nene_ledger_core::scanning::trails_closing_quote;
use nene_ledger_core::structure_problem::StructureProblem;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_scan::decoding::decode;
use nene_ledger_scan::window_record::WindowRecord;

/// 部分だけを読んだ行は呼び出し側で除外する。数える時と探す時で判定を共有する。
pub(crate) fn has_problem(
    record: &WindowRecord,
    format: TextFormat,
    kind: StructureProblem,
    expected: Option<usize>,
) -> bool {
    if record.is_truncated() {
        return false;
    }
    match kind {
        StructureProblem::Columns => {
            expected.is_some_and(|count| record.record().fields().len() != count)
        }
        StructureProblem::UnclosedQuote => matches!(
            record.record().shape(),
            RowShape::UnclosedQuote | RowShape::LiteralQuote
        ),
        StructureProblem::InvalidEncoding => decode(format.encoding(), record.bytes()).malformed(),
        StructureProblem::TrailingQuote => record
            .record()
            .fields()
            .iter()
            .any(|&field| trails_closing_quote(record.bytes(), field, &format.dialect())),
    }
}
