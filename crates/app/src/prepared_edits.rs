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
    (format, shape, stopped): (TextFormat, AddedRowShape, &dyn Fn() -> bool),
) -> Result<(), SaveFailure> {
    let mut known = None;
    edits.try_map_text(|row, column, value| {
        if rows.position_of(row).is_none() || columns.position_of(column).is_none() {
            return Ok(());
        }
        normalize_encoding(value, format.encoding(), stopped)?;
        let mut has_break = false;
        for part in nene_ledger_core::text_chunks::chunks(value) {
            if stopped() {
                return Err(SaveFailure::Cancelled);
            }
            has_break |= part.contains(['\r', '\n']);
        }
        if !has_break {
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
        let normalized = nene_ledger_core::cell_writing::normalized_value_checked(
            value,
            &format.dialect(),
            ending,
            stopped,
        )
        .map_err(|_failure| SaveFailure::Cancelled)?;
        if let std::borrow::Cow::Owned(normalized) = normalized {
            *value = normalized;
        }
        Ok(())
    })
}

fn normalize_encoding(
    value: &mut String,
    encoding: nene_ledger_core::text_encoding::TextEncoding,
    stopped: &dyn Fn() -> bool,
) -> Result<(), SaveFailure> {
    use nene_ledger_core::text_encoding::TextEncoding;
    if stopped() {
        return Err(SaveFailure::Cancelled);
    }
    match encoding {
        TextEncoding::Utf8
        | TextEncoding::Utf8WithBom
        | TextEncoding::Utf16Le
        | TextEncoding::Utf16LeWithBom
        | TextEncoding::Utf16Be
        | TextEncoding::Utf16BeWithBom => return Ok(()),
        TextEncoding::ShiftJis | TextEncoding::EucJp | TextEncoding::Windows1252 => {}
    }
    let mut normalized = String::with_capacity(value.len());
    for part in nene_ledger_core::text_chunks::chunks(value) {
        if stopped() {
            return Err(SaveFailure::Cancelled);
        }
        let mut text = String::from(part);
        crate::saving::normalize_saved_value(&mut text, encoding);
        normalized.push_str(&text);
    }
    if stopped() {
        return Err(SaveFailure::Cancelled);
    }
    *value = normalized;
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_core::text_encoding::TextEncoding;

    #[test]
    fn chunked_legacy_normalization_matches_the_canonical_full_value() {
        for (encoding, text) in [
            (TextEncoding::ShiftJis, "漢¥‾\\n"),
            (TextEncoding::EucJp, "漢¥\\n"),
            (TextEncoding::Windows1252, "é€\\n"),
        ] {
            let input = text.repeat(16 * 1024);
            let mut expected = input.clone();
            crate::saving::normalize_saved_value(&mut expected, encoding);
            let mut actual = input;
            normalize_encoding(&mut actual, encoding, &|| false).unwrap();
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn cancelled_legacy_normalization_does_not_publish_a_partial_value() {
        let original = "漢¥".repeat(64 * 1024);
        let mut value = original.clone();
        let calls = core::cell::Cell::new(0_u32);
        let stopped = || {
            calls.set(calls.get() + 1);
            calls.get() >= 4
        };
        assert_eq!(
            normalize_encoding(&mut value, TextEncoding::ShiftJis, &stopped),
            Err(SaveFailure::Cancelled)
        );
        assert_eq!(value, original);
        assert_eq!(calls.get(), 4);
    }
}
