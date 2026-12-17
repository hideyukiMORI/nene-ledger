//! 原本の中のレコードが始まる物理的な行の番号（GitHub Issue #1446）。

use nene_ledger_core::line_breaks::LineBreaks;
use nene_ledger_core::text_units::TextUnits;

use crate::block_size::BlockSize;
use crate::scan_failure::ScanFailure;
use crate::source::Source;

/// 前の改行を数えるために読む、ファイルの先頭からの上限（16 MiB）。これより後ろで始まるレコードは数えない。
pub const LINE_COUNT_LIMIT: u64 = 16_777_216;

/// 原本 `source` の `offset` より前の物理的な改行の数（`units` の単位で・64 KiB ずつ読む）。`offset` が
/// [`LINE_COUNT_LIMIT`] を超えれば、読まずに `None`。
///
/// # Errors
///
/// OS が読み出しを拒んだとき。
pub fn line_breaks_before(
    source: &Source,
    offset: u64,
    units: TextUnits,
) -> Result<Option<u64>, ScanFailure> {
    if offset > LINE_COUNT_LIMIT {
        return Ok(None);
    }
    let mut breaks = LineBreaks::new(units);
    let mut position = 0_u64;
    while position < offset {
        let count = usize::try_from((offset - position).min(65_536))?;
        let Some(size) = BlockSize::new(count) else {
            break;
        };
        let block = source.read_block(position, size)?;
        if block.is_empty() {
            break;
        }
        breaks.feed(&block);
        position = position.saturating_add(u64::try_from(block.len())?);
    }
    Ok(Some(breaks.count()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_record_context_counts_before_an_offset_across_blocks() {
        let mut bytes = vec![b'a'; 65_535];
        bytes.extend_from_slice(b"\r\nb\nc");
        let source = Source::from_bytes(&bytes);
        let at = u64::try_from(bytes.len()).unwrap();
        assert_eq!(
            line_breaks_before(&source, at, TextUnits::SingleByte).unwrap(),
            Some(2)
        );
        assert_eq!(
            line_breaks_before(&source, 3, TextUnits::SingleByte).unwrap(),
            Some(0)
        );
    }

    #[test]
    fn raw_record_context_does_not_read_past_the_bound() {
        let source = Source::from_bytes(b"a\nb\n");
        assert_eq!(
            line_breaks_before(&source, LINE_COUNT_LIMIT + 1, TextUnits::SingleByte).unwrap(),
            None
        );
        assert_eq!(
            line_breaks_before(&source, LINE_COUNT_LIMIT, TextUnits::SingleByte).unwrap(),
            Some(2)
        );
    }
}
