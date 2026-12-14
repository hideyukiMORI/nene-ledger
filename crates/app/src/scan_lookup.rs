//! 保存の計画のために、原本のレコードを scan の範囲の取り出しで引く（application の `RecordLookup` の実装）。

use nene_ledger_application::located_record::LocatedRecord;
use nene_ledger_application::record_lookup::RecordLookup;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_scan::mark::Mark;
use nene_ledger_scan::record_range::RecordRange;
use nene_ledger_scan::scan_failure::ScanFailure;
use nene_ledger_scan::source::Source;
use nene_ledger_scan::sparse_index::SparseIndex;
use nene_ledger_scan::windowing::{
    read_records_after, read_records_prefix, read_records_stoppable,
};

/// 原本のレコードを、範囲の取り出しで引く。最近 2 回に引いたレコードの始まりを覚えておき、番号の順に引くときは目印からでなく
/// そこから探す（GitHub Issue #209）。2 つ覚えるのは、保存の計画が区間の終わりを先に引いてから、区間の中の行を順に引くため
/// （1 つだけでは、先の終わりに上書きされて役に立たない）。
pub(crate) struct ScanLookup<'a> {
    source: &'a Source,
    index: &'a SparseIndex,
    format: TextFormat,
    known: [Option<Mark>; 2],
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
    fn read_prefix(
        &mut self,
        (first, count): (u64, usize),
        byte_limit: Option<usize>,
    ) -> Result<Vec<LocatedRecord>, ScanFailure> {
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
        Ok(window
            .records()
            .iter()
            .map(|found| {
                LocatedRecord::new(
                    found.offset(),
                    found.bytes().to_vec(),
                    found.record().clone(),
                    !found.is_truncated(),
                )
            })
            .collect())
    }
}

impl RecordLookup for ScanLookup<'_> {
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
