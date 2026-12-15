//! 保存の計画のために、原本のレコードを scan の範囲の取り出しで引く（application の `RecordLookup` の実装）。

use nene_ledger_application::located_record::LocatedRecord;
use nene_ledger_application::record_lookup::RecordLookup;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_scan::mark::Mark;
use nene_ledger_scan::record_page::RecordPage;
use nene_ledger_scan::record_range::RecordRange;
use nene_ledger_scan::scan_failure::ScanFailure;
use nene_ledger_scan::source::Source;
use nene_ledger_scan::sparse_index::MARK_INTERVAL;
use nene_ledger_scan::sparse_index::SparseIndex;
use nene_ledger_scan::windowing::{
    read_records_after, read_records_prefix, read_records_stoppable,
};
use std::collections::BTreeMap;

/// 原本のレコードを、範囲の取り出しで引く。最近 2 回に引いたレコードの始まりを覚えておき、番号の順に引くときは目印からでなく
/// そこから探す（GitHub Issue #209）。2 つ覚えるのは、保存の計画が区間の終わりを先に引いてから、区間の中の行を順に引くため
/// （1 つだけでは、先の終わりに上書きされて役に立たない）。
pub(crate) struct ScanLookup<'a> {
    source: &'a Source,
    index: &'a SparseIndex,
    format: TextFormat,
    known: [Option<Mark>; 2],
    pages: BTreeMap<u64, Option<RecordPage>>,
    budget: usize,
    stopped: Option<&'a dyn Fn() -> bool>,
}

impl<'a> ScanLookup<'a> {
    /// 原本 `source` を、索引 `index` と読み方 `format` で引く。
    pub(crate) fn new(source: &'a Source, index: &'a SparseIndex, format: TextFormat) -> Self {
        Self {
            source,
            index,
            format,
            known: [None, None],
            pages: BTreeMap::new(),
            budget: 0,
            stopped: None,
        }
    }

    /// 保存・書き出し・検査では長い行の境界を探す間も中止を受ける。
    pub(crate) fn stoppable(
        source: &'a Source,
        (index, format): (&'a SparseIndex, TextFormat),
        stopped: &'a dyn Fn() -> bool,
    ) -> Self {
        Self {
            stopped: Some(stopped),
            ..Self::new(source, index, format)
        }
    }

    /// 表示順か、多数の区間に分かれた保存順で離れた行を引く場合だけ保持する。
    pub(crate) fn for_order(
        self,
        rows: &nene_ledger_core::row_order::RowOrder,
        projected: bool,
    ) -> Self {
        self.with_pages(projected || rows.runs().len() > 64)
    }

    /// 原文と境界を最大16 MiB、512区間まで保持。
    fn with_pages(mut self, enabled: bool) -> Self {
        if enabled {
            self.budget = 16 * 1024 * 1024;
        }
        self
    }

    fn page_record(&mut self, row: u64) -> Result<Option<LocatedRecord>, ScanFailure> {
        let key = row / MARK_INTERVAL;
        if self.budget > 0 && self.pages.len() < 512 && !self.pages.contains_key(&key) {
            let page = RecordPage::read(
                self.source,
                (self.index, self.format),
                row,
                self.stopped.unwrap_or(&|| false),
            )?;
            let page = page.filter(|p| p.storage() <= self.budget);
            if let Some(p) = &page {
                self.budget = self.budget.saturating_sub(p.storage());
            }
            self.pages.insert(key, page);
        }
        Ok(self
            .pages
            .get(&key)
            .and_then(Option::as_ref)
            .and_then(|page| page.record(row))
            .map(located))
    }

    fn read_prefix(
        &mut self,
        (first, count): (u64, usize),
        byte_limit: Option<usize>,
    ) -> Result<Vec<LocatedRecord>, ScanFailure> {
        if count == 1 && (self.budget > 0 || !self.pages.is_empty()) {
            if self.stopped.is_some_and(|stop| stop()) {
                return Ok(Vec::new());
            }
            if let Some(found) = self.page_record(first)? {
                return Ok(vec![found]);
            }
        }
        let best = self
            .known
            .into_iter()
            .flatten()
            .filter(|mark| mark.record() <= first)
            .max_by_key(|mark| mark.record());
        let range = (RecordRange::new(first, count), best);
        let window = match (byte_limit, self.stopped) {
            (Some(limit), stopped) => read_records_prefix(
                self.source,
                (self.index, self.format),
                (range.0, range.1, limit),
                || stopped.is_some_and(|stopped| stopped()),
            )?,
            (None, Some(stopped)) => {
                read_records_stoppable(self.source, (self.index, self.format), range, stopped)?
            }
            (None, None) => read_records_after(self.source, self.index, self.format, range)?,
        };
        if let Some(mark) = window.last_mark() {
            self.known = [self.known[1], Some(mark)];
        }
        if byte_limit.is_some()
            && let Some(next) = window.following_mark()
        {
            self.known = [window.last_mark(), Some(next)];
        }
        Ok(window.into_records().into_iter().map(located).collect())
    }
}

fn located(found: nene_ledger_scan::window_record::WindowRecord) -> LocatedRecord {
    let offset = found.offset();
    let whole = !found.is_truncated();
    let (bytes, record) = found.into_parts();
    LocatedRecord::new(offset, bytes, record, whole)
}

impl RecordLookup for ScanLookup<'_> {
    fn decode_cell(&self, bytes: &[u8]) -> Option<String> {
        let mut text = String::new();
        let malformed =
            nene_ledger_scan::decoding::decode_into(self.format.encoding(), bytes, &mut text);
        (!malformed).then_some(text)
    }

    type Failure = ScanFailure;

    fn record(&mut self, number: u64) -> Result<Option<LocatedRecord>, ScanFailure> {
        Ok(self.records(number, 1)?.into_iter().next())
    }

    fn records(&mut self, first: u64, count: usize) -> Result<Vec<LocatedRecord>, ScanFailure> {
        self.read_prefix((first, count), None)
    }

    fn records_prefix(
        &mut self,
        first: u64,
        count: usize,
        byte_limit: usize,
    ) -> Result<Vec<LocatedRecord>, ScanFailure> {
        self.read_prefix((first, count), Some(byte_limit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_core::dialect::Dialect;
    use nene_ledger_core::text_encoding::TextEncoding;
    use nene_ledger_core::unclosed_quote::UnclosedQuote;

    fn completed_index(source: &Source, format: TextFormat) -> SparseIndex {
        use nene_ledger_scan::{
            block_size::BlockSize, index_outcome::IndexOutcome, indexing::build_index,
        };
        let IndexOutcome::Finished(index) =
            build_index(source, format, BlockSize::SIXTY_FOUR_KIBIBYTES, |_| {
                std::ops::ControlFlow::Continue(())
            })
            .unwrap()
        else {
            panic!("cancelled")
        };
        index
    }

    #[test]
    fn scan_lookup_limits_saved_order_pages_to_fragmented_tables() {
        use nene_ledger_core::{order_run::OrderRun, row_order::RowOrder};
        let source = Source::from_bytes(&b"a\n".repeat(70));
        let format = TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180());
        let index = completed_index(&source, format);
        for n in [63_u64, 64] {
            let mut rows = RowOrder::whole();
            rows.remove(0, n);
            rows.restore(
                0,
                (0..n)
                    .rev()
                    .map(|first| OrderRun::Source {
                        first,
                        count: Some(1),
                    })
                    .collect(),
            );
            for projected in [false, true] {
                let mut lookup =
                    ScanLookup::new(&source, &index, format).for_order(&rows, projected);
                assert_eq!(lookup.record(0).unwrap().unwrap().bytes(), b"a\n");
                assert_eq!(!lookup.pages.is_empty(), projected || n == 64);
            }
        }
    }

    #[test]
    fn scan_lookup_pages_match_uncached_rows_across_marks_and_encodings() {
        for encoding in [
            TextEncoding::Utf8,
            TextEncoding::ShiftJis,
            TextEncoding::Utf16LeWithBom,
            TextEncoding::Utf16BeWithBom,
        ] {
            let text = "表,\"二\n行\"\r\n\n".repeat(1025) + "末尾,\"未閉鎖\n3,終端";
            let bytes = nene_ledger_store::encoding::encoded(&text, encoding).unwrap();
            let source = Source::from_bytes(&bytes);
            let format = TextFormat::new(
                encoding,
                Dialect::rfc4180().with_unclosed_quote(UnclosedQuote::Literal),
            );
            let index = completed_index(&source, format);
            let mut plain = ScanLookup::new(&source, &index, format);
            let mut cached = ScanLookup::new(&source, &index, format).with_pages(true);
            for row in [1024, 0, 1023, 2048, 2051, 2050, 2047, 1024, 1, 2052] {
                assert_eq!(
                    cached.record(row).unwrap(),
                    plain.record(row).unwrap(),
                    "{encoding:?} {row}"
                );
                assert_eq!(
                    cached.records_prefix(row, 1, 1).unwrap(),
                    plain.records_prefix(row, 1, 1).unwrap(),
                    "{encoding:?} {row}"
                );
            }
            assert_eq!(cached.pages.values().flatten().count(), 3);
            assert!(plain.pages.is_empty());
        }
    }

    #[test]
    fn scan_lookup_pages_skip_long_intervals_and_respect_budget_and_cancellation() {
        let format = TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180());
        let text = "x".repeat(65537) + &"\n".repeat(1024) + "last";
        let source = Source::from_bytes(text.as_bytes());
        let index = completed_index(&source, format);
        let stop = std::cell::Cell::new(false);
        let stopped = || stop.get();
        let mut lookup =
            ScanLookup::stoppable(&source, (&index, format), &stopped).with_pages(true);
        assert_eq!(
            lookup.records_prefix(0, 1, 1).unwrap()[0].bytes().len(),
            65538
        );
        assert!(lookup.pages.values().flatten().next().is_none());
        assert_eq!(
            lookup.records_prefix(1024, 1, 1).unwrap()[0].bytes(),
            b"last"
        );
        assert_eq!(lookup.pages.values().flatten().count(), 1);
        stop.set(true);
        assert!(lookup.record(1024).unwrap().is_none());
        assert!(lookup.records_prefix(1024, 1, 1).unwrap().is_empty());
        let mut tiny = ScanLookup::new(&source, &index, format);
        tiny.budget = 1;
        assert_eq!(tiny.records_prefix(1024, 1, 1).unwrap()[0].bytes(), b"last");
        assert_eq!(tiny.budget, 1);
        assert!(tiny.pages.values().flatten().next().is_none());
    }

    #[test]
    fn cancelled_save_lookup_keeps_neither_partial_rows_nor_resume_marks() {
        let input = "1,\"東京\n大阪\"\r\n".repeat(20_000);
        let source = Source::from_bytes(input.as_bytes());
        let index = SparseIndex::empty();
        let format = TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180());
        let calls = std::cell::Cell::new(0_usize);
        let stopped = || {
            calls.set(calls.get().saturating_add(1));
            calls.get() >= 4
        };
        let mut lookup = ScanLookup::stoppable(&source, (&index, format), &stopped);
        assert!(lookup.record(19_999).unwrap().is_none());
        assert_eq!(lookup.known, [None, None]);
        calls.set(0);
        assert!(
            lookup
                .records_prefix(0, 4096, 1024 * 1024)
                .unwrap()
                .is_empty()
        );
        assert_eq!(lookup.known, [None, None]);
        let mut retry = ScanLookup::stoppable(&source, (&index, format), &|| false);
        assert!(retry.record(19_999).unwrap().is_some());
        assert_eq!(
            retry.records_prefix(0, 4096, 1024 * 1024).unwrap().len(),
            4096
        );
    }

    #[test]
    fn bounded_lookup_continues_at_the_next_row_for_multibyte_and_literal_input() {
        for encoding in [
            TextEncoding::Utf8,
            TextEncoding::ShiftJis,
            TextEncoding::Utf16LeWithBom,
            TextEncoding::Utf16BeWithBom,
        ] {
            let text = "表,名前\r\n1,\"二\n行\"\r\n\n末尾,\"未閉鎖\n3,終端";
            let bytes = nene_ledger_store::encoding::encoded(text, encoding).unwrap();
            let source = Source::from_bytes(&bytes);
            let format = TextFormat::new(
                encoding,
                Dialect::rfc4180().with_unclosed_quote(UnclosedQuote::Literal),
            );
            assert_lookup_prefixes(&source, format);
        }
    }

    fn assert_lookup_prefixes(source: &Source, format: TextFormat) {
        let index = SparseIndex::empty();
        let expected = ScanLookup::new(source, &index, format)
            .records(0, 100)
            .unwrap();
        for budget in [0, 1, 7, 20, 1024] {
            let mut lookup = ScanLookup::new(source, &index, format);
            let actual = lookup_all_prefixes(&mut lookup, budget);
            assert_eq!(actual, expected, "budget={budget} format={format:?}");
            assert_eq!(lookup.records(0, 100).unwrap(), expected);
        }
    }

    fn lookup_all_prefixes(lookup: &mut ScanLookup<'_>, budget: usize) -> Vec<LocatedRecord> {
        let mut actual = Vec::new();
        loop {
            let prefix = lookup
                .records_prefix(u64::try_from(actual.len()).unwrap(), 3, budget)
                .unwrap();
            if prefix.is_empty() {
                return actual;
            }
            actual.extend(prefix);
        }
    }
}
