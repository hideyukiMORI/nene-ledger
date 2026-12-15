//! 表示順の書き出しで近くの行を繰り返し読むための、索引の目印一つ分の原文と境界。

use crate::{
    block_size::BlockSize,
    mark::Mark,
    record_length::RecordLength,
    record_range::RecordRange,
    scan_failure::ScanFailure,
    source::Source,
    sparse_index::{MARK_INTERVAL, SparseIndex},
    window_record::WindowRecord,
    windowing::{cut_piece, record_spans},
};
use core::ops::ControlFlow;
use nene_ledger_core::{dialect::Dialect, text_format::TextFormat};

/// 64 KiB 以内に収まる一つの区間。長い行や索引の途中は通常の範囲読み取りへ戻す。
#[derive(Debug)]
pub struct RecordPage {
    start: Mark,
    dialect: Dialect,
    bytes: Vec<u8>,
    ends: Vec<u32>,
}

impl RecordPage {
    /// 同じ原本と読み方で作った索引から、指定の行を含む区間を読む。
    /// 目印の間隔と通常の範囲読み取りの結果が一致しないときも使わない。
    ///
    /// # Errors
    ///
    /// 原本の読み出しに失敗したとき。
    pub fn read(
        source: &Source,
        (index, format): (&SparseIndex, TextFormat),
        row: u64,
        stopped: &dyn Fn() -> bool,
    ) -> Result<Option<Self>, ScanFailure> {
        if stopped() || index.bytes() != source.len() || row >= index.records() {
            return Ok(None);
        }
        let Some(start) = index.mark_at_or_before(row) else {
            return Ok(None);
        };
        let Some((size, count)) = Self::bounds(index, start)? else {
            return Ok(None);
        };
        let range = RecordRange::new(start.record(), count);
        let dialect = format.dialect();
        let Some(spans) =
            record_spans(source, (index, dialect), (start, range, Some(size)), || {
                if stopped() {
                    ControlFlow::Break(())
                } else {
                    ControlFlow::Continue(())
                }
            })?
        else {
            return Ok(None);
        };
        let Some(ends) = Self::relative_ends(start, size, spans)? else {
            return Ok(None);
        };
        if stopped() || ends.len() != count || ends.last().copied().map(u64::from) != Some(size) {
            return Ok(None);
        }
        let Some(block) = BlockSize::new(usize::try_from(size)?) else {
            return Ok(None);
        };
        let bytes = source.read_block(start.offset(), block)?;
        if stopped() || bytes.len() != block.get() {
            return Ok(None);
        }
        Ok(Some(Self {
            start,
            dialect,
            bytes,
            ends,
        }))
    }

    fn relative_ends(
        start: Mark,
        size: u64,
        spans: Vec<crate::record_span::RecordSpan>,
    ) -> Result<Option<Vec<u32>>, ScanFailure> {
        let mut ends = Vec::with_capacity(spans.len());
        for span in spans {
            let RecordLength::Exact(length) = span.length() else {
                return Ok(None);
            };
            let relative = span
                .start()
                .saturating_sub(start.offset())
                .saturating_add(length);
            if relative > size {
                return Ok(None);
            }
            ends.push(u32::try_from(relative)?);
        }
        Ok(Some(ends))
    }

    fn bounds(index: &SparseIndex, start: Mark) -> Result<Option<(u64, usize)>, ScanFailure> {
        let next = start.record().saturating_add(MARK_INTERVAL);
        let end = if next < index.records() {
            let Some(mark) = index.mark_at_or_before(next).filter(|m| m.record() == next) else {
                return Ok(None);
            };
            mark.offset()
        } else {
            index.bytes()
        };
        let size = end.saturating_sub(start.offset());
        if size == 0 || size > u64::try_from(BlockSize::SIXTY_FOUR_KIBIBYTES.get())? {
            return Ok(None);
        }
        let count = usize::try_from(next.min(index.records()).saturating_sub(start.record()))?;
        Ok(Some((size, count)))
    }

    /// 保持した原文と境界の領域（バイト）。
    #[must_use]
    pub fn storage(&self) -> usize {
        self.bytes
            .capacity()
            .saturating_add(self.ends.capacity().saturating_mul(size_of::<u32>()))
    }

    /// 通常の短いレコードと同じ道でセルを切る。
    #[must_use]
    pub fn record(&self, row: u64) -> Option<WindowRecord> {
        let index = usize::try_from(row.checked_sub(self.start.record())?).ok()?;
        let end = usize::try_from(*self.ends.get(index)?).ok()?;
        let first = index
            .checked_sub(1)
            .and_then(|i| self.ends.get(i))
            .copied()
            .unwrap_or(0);
        let bytes = self.bytes.get(usize::try_from(first).ok()?..end)?;
        let offset = self.start.offset().checked_add(u64::from(first))?;
        let span = crate::record_span::RecordSpan::new(
            offset,
            RecordLength::Exact(u64::try_from(bytes.len()).ok()?),
        );
        cut_piece(span, bytes, self.dialect)
    }
}
