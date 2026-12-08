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
    edits.try_map_values(|row, column, value| {
        if stopped() {
            return Err(SaveFailure::Cancelled);
        }
        let nene_ledger_core::cell_value::CellValue::Text(value) = value else {
            return Ok(());
        };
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
    let mut normalized: Option<String> = None;
    let mut copied = 0;
    for part in nene_ledger_core::text_chunks::chunks(value) {
        if stopped() {
            return Err(SaveFailure::Cancelled);
        }
        let mut text = String::from(part);
        let was_changed = crate::saving::normalize_saved_value(&mut text, encoding);
        if normalized.is_none() && was_changed {
            normalized = Some(copy_prefix(value, copied, stopped)?);
        }
        if let Some(changed) = &mut normalized {
            changed.push_str(&text);
        }
        copied += part.len();
    }
    if stopped() {
        return Err(SaveFailure::Cancelled);
    }
    if let Some(changed) = normalized {
        *value = changed;
    }
    Ok(())
}

// 最初の変化が後半でも、前半のコピーで取消を待たせない。
fn copy_prefix(
    value: &str,
    bytes: usize,
    stopped: &dyn Fn() -> bool,
) -> Result<String, SaveFailure> {
    let mut prefix = String::with_capacity(value.len());
    for part in nene_ledger_core::text_chunks::chunks(value.split_at(bytes).0) {
        if stopped() {
            return Err(SaveFailure::Cancelled);
        }
        prefix.push_str(part);
    }
    Ok(prefix)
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
            .ok_or_else(|| SaveFailure::Unplannable(String::from("MissingRecord"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_core::text_encoding::TextEncoding;

    #[test]
    fn normalization_can_stop_in_deleted_or_absent_edits() {
        use nene_ledger_core::{cell_value::CellValue, column_id::ColumnId, dialect::Dialect};
        use nene_ledger_scan::{source::Source, sparse_index::SparseIndex};
        for value in [CellValue::Absent, CellValue::Text(String::from("x"))] {
            let source = Source::from_bytes(b"a,b\n");
            let index = SparseIndex::empty();
            let format = TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180());
            let mut lookup = ScanLookup::new(&source, &index, format);
            let mut rows = RowOrder::whole();
            rows.remove(0, 1);
            let columns = ColumnOrder::whole();
            let mut edits = CellEdits::empty();
            for column in 0..3000 {
                edits.set(RowId::Source(0), ColumnId::Source(column), value.clone());
            }
            let original = edits.clone();
            let calls = core::cell::Cell::new(0_usize);
            let stopped = || {
                calls.set(calls.get() + 1);
                calls.get() == 2
            };
            assert_eq!(
                prepare(
                    &mut edits,
                    &mut lookup,
                    (&rows, &columns),
                    (format, AddedRowShape::new(2, LineEnding::Lf), &stopped)
                ),
                Err(SaveFailure::Cancelled)
            );
            assert_eq!(calls.get(), 2);
            assert_eq!(edits, original);
        }
    }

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
    fn unchanged_legacy_values_keep_the_original_buffer() {
        for (encoding, text) in [
            (TextEncoding::ShiftJis, "ASCII,123"),
            (TextEncoding::EucJp, "漢字かな"),
            (TextEncoding::Windows1252, "é€"),
        ] {
            let mut value = text.repeat(16 * 1024);
            let original = value.clone();
            let buffer = value.as_ptr();
            normalize_encoding(&mut value, encoding, &|| false).unwrap();
            assert_eq!(value, original);
            assert_eq!(value.as_ptr(), buffer);
        }
    }

    #[test]
    fn changes_after_unchanged_chunks_match_the_full_value() {
        for encoding in [TextEncoding::ShiftJis, TextEncoding::EucJp] {
            for prefix in [0, 16 * 1024 - 1, 3 * 16 * 1024] {
                let mut value = format!("{}¥{}", "x".repeat(prefix), "漢".repeat(20 * 1024));
                let mut expected = value.clone();
                crate::saving::normalize_saved_value(&mut expected, encoding);
                normalize_encoding(&mut value, encoding, &|| false).unwrap();
                assert_eq!(value, expected);
            }
        }
    }

    #[test]
    fn cancelling_the_unchanged_prefix_copy_keeps_the_original() {
        let original = format!("{}¥", "x".repeat(3 * 16 * 1024));
        let mut value = original.clone();
        let calls = core::cell::Cell::new(0_u32);
        let stopped = || {
            calls.set(calls.get() + 1);
            calls.get() >= 7
        };
        assert_eq!(
            normalize_encoding(&mut value, TextEncoding::ShiftJis, &stopped),
            Err(SaveFailure::Cancelled)
        );
        assert_eq!(value, original);
        assert_eq!(calls.get(), 7);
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
