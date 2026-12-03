//! 保存する編集値を、引用の前に符号化後の文字と行終端へ揃える（GitHub Issue #657）。

use crate::scan_lookup::ScanLookup;
use nene_ledger_application::added_row_shape::AddedRowShape;
use nene_ledger_application::record_lookup::RecordLookup;
use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::column_order::ColumnOrder;
use nene_ledger_core::line_ending::LineEnding;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::row_order::RowOrder;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_store::save_failure::SaveFailure;

/// 裏の保存が持つ差分だけを変える。失敗・取消時に画面の編集へ適用しない。
pub(crate) fn prepare(
    edits: &mut CellEdits,
    lookup: &mut ScanLookup<'_>,
    (rows, columns): (&RowOrder, &ColumnOrder),
    (format, shape): (TextFormat, AddedRowShape),
) -> Result<(), SaveFailure> {
    let mut known = None;
    edits.try_map_text(|row, column, value| {
        if rows.position_of(row).is_none() || columns.position_of(column).is_none() {
            return Ok(());
        }
        crate::saving::normalize_saved_value(value, format.encoding());
        if !value.contains(['\r', '\n']) {
            return Ok(());
        }
        let ending = match known {
            Some((previous, ending)) if previous == row => ending,
            Some(_) | None => {
                let ending = ending_of(lookup, row, shape.line_ending())?;
                known = Some((row, ending));
                ending
            }
        };
        let normalized =
            nene_ledger_core::cell_writing::normalized_value(value, &format.dialect(), ending);
        if let std::borrow::Cow::Owned(normalized) = normalized {
            *value = normalized;
        }
        Ok(())
    })
}

fn ending_of(
    lookup: &mut ScanLookup<'_>,
    row: RowId,
    added: LineEnding,
) -> Result<LineEnding, SaveFailure> {
    match row {
        RowId::Added(_) => Ok(added),
        RowId::Source(number) => lookup
            .record(number)
            .map_err(|failure| SaveFailure::Unplannable(format!("{failure:?}")))?
            .map(|record| record.record().terminator())
            .ok_or_else(|| SaveFailure::Unplannable(String::from("保存する行がありません"))),
    }
}
