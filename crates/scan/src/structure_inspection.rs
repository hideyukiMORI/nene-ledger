//! 表示用の上限と独立した、レコード全体の構造検査（ADR 0038）。

use core::ops::ControlFlow;
use std::io::ErrorKind;

use nene_ledger_core::row_shape::RowShape;
use nene_ledger_core::scanning::trails_closing_quote;
use nene_ledger_core::structure_summary::StructureSummary;
use nene_ledger_core::text_format::TextFormat;

use crate::block_size::BlockSize;
use crate::decoding::decode;
use crate::indexed_source::IndexedSource;
use crate::record_length::RecordLength;
use crate::scan_failure::ScanFailure;
use crate::structure_stream::StructureStream;
use crate::window_record::WindowRecord;

/// 全体の要約。長い行がまだ検査されていなければ `None`。部分の形を全体の結果にしない。
#[must_use]
pub fn summary(record: &WindowRecord, format: TextFormat) -> Option<StructureSummary> {
    if record.is_truncated() {
        return record.inspection();
    }
    Some(StructureSummary::new(
        record.record().fields().len(),
        matches!(
            record.record().shape(),
            RowShape::UnclosedQuote | RowShape::LiteralQuote
        ),
        decode(format.encoding(), record.bytes()).malformed(),
        record
            .record()
            .fields()
            .iter()
            .any(|&field| trails_closing_quote(record.bytes(), field, &format.dialect())),
    ))
}

/// 長いレコードを64 KiBずつ読み、表示用の窓には要約だけを添える。完了していない索引では未検査を保つ。
pub(crate) fn complete<R>(
    from: &IndexedSource,
    record: &mut WindowRecord,
    mut report: R,
) -> Result<ControlFlow<()>, ScanFailure>
where
    R: FnMut() -> ControlFlow<()>,
{
    if !record.is_truncated() || from.index().bytes() != from.source().len() {
        return Ok(ControlFlow::Continue(()));
    }
    let length = match record.length() {
        RecordLength::Exact(length) => length,
        RecordLength::MoreThan(_) => from.source().len().saturating_sub(record.offset()),
    };
    let end = record.offset().saturating_add(length);
    let mut position = record.offset();
    let mut stream = StructureStream::new(from.format(), position, from.index().unclosed_quotes());
    while position < end {
        if report().is_break() {
            return Ok(ControlFlow::Break(()));
        }
        let count = usize::try_from((end - position).min(65_536))?;
        let Some(size) = BlockSize::new(count) else {
            break;
        };
        let block = from.source().read_block(position, size)?;
        if block.len() != count {
            return Err(ScanFailure::Read {
                offset: position,
                kind: ErrorKind::UnexpectedEof,
            });
        }
        stream.feed(&block);
        position = position.saturating_add(u64::try_from(block.len())?);
    }
    record.set_inspection(stream.finish());
    Ok(ControlFlow::Continue(()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index_outcome::IndexOutcome;
    use crate::indexing::build_index;
    use crate::record_range::RecordRange;
    use crate::source::Source;
    use crate::windowing::read_records;
    use nene_ledger_core::dialect::Dialect;
    use nene_ledger_core::text_encoding::TextEncoding;

    #[test]
    fn long_structure_read_failure_never_publishes_a_partial_summary() {
        let path =
            std::env::temp_dir().join(format!("ledger-structure-read-{}.csv", std::process::id()));
        std::fs::write(&path, vec![b'x'; 1_048_592]).unwrap();
        let source = Source::open(&path).unwrap();
        let format = TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180());
        let IndexOutcome::Finished(index) =
            build_index(&source, format, BlockSize::MEBIBYTE, |_| {
                ControlFlow::Continue(())
            })
            .unwrap()
        else {
            panic!("中止していない");
        };
        let window = read_records(&source, &index, format, RecordRange::new(0, 1)).unwrap();
        let mut record = window.records().first().unwrap().clone();
        assert_eq!(record.bytes().len(), 1_048_576);
        let from = IndexedSource::new(source, index, format);
        std::fs::write(&path, b"short").unwrap();
        let outcome = complete(&from, &mut record, || ControlFlow::Continue(()));
        std::fs::remove_file(&path).unwrap();
        assert_eq!(
            outcome,
            Err(ScanFailure::Read {
                offset: 0,
                kind: ErrorKind::UnexpectedEof
            })
        );
        assert_eq!(summary(&record, format), None);
        assert_eq!(record.bytes().len(), 1_048_576);
    }
}
