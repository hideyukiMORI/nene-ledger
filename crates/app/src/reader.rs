//! 動いた先の範囲を読む。

use core::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nene_ledger_application::file_stamp::FileStamp;
use nene_ledger_application::record_context::RecordContext;
use nene_ledger_application::wakeup::Wakeup;
use nene_ledger_core::dialect_candidate::DialectCandidate;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::line_breaks::count_line_breaks;
use nene_ledger_core::line_ending_counts::LineEndingCounts;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_scan::block_size::BlockSize;
use nene_ledger_scan::index_job::IndexJob;
use nene_ledger_scan::indexed_source::IndexedSource;
use nene_ledger_scan::physical_lines::line_breaks_before;
use nene_ledger_scan::range_job::RangeJob;
use nene_ledger_scan::record_fold::RecordFold;
use nene_ledger_scan::record_range::RecordRange;
use nene_ledger_scan::scan_failure::ScanFailure;
use nene_ledger_scan::source::Source;
use nene_ledger_scan::sparse_index::SparseIndex;
use nene_ledger_scan::split_fold::SplitFold;
use nene_ledger_scan::split_job::{SplitJob, usual_parts};
use nene_ledger_scan::window_record::WindowRecord;
use nene_ledger_store::stamping::stamp_of;

use crate::opening::detect;
use crate::rows::{Rows, read_columns, read_first_window};

/// 動いた先の範囲を読む材料。画面のスレッドが持つ原本と読み方と、作り終えた索引（まだなら作り始める前の索引）と、
/// 裏の仕事が画面のスレッドを起こす口。
pub(crate) struct Reader {
    source: Source,
    format: TextFormat,
    index: SparseIndex,
    wakeup: Arc<dyn Wakeup>,
    /// 原本の道筋（保存と、保存の後の開き直しに使う）。新しい表は `None`（ADR 0028）。
    path: Option<PathBuf>,
    /// 開く前に取った原本の印（保存の前に比べる・FILE-01）。取れなければ `None`（保存できない）。
    opened: Option<FileStamp>,
}

impl core::fmt::Debug for Reader {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("Reader")
            .field("source", &self.source)
            .field("format", &self.format)
            .field("index", &self.index)
            .finish_non_exhaustive()
    }
}

impl Reader {
    /// 作り始める前の索引（先頭から切り進める）で始める。
    pub(crate) fn new(
        (source, path, opened): (Source, Option<PathBuf>, Option<FileStamp>),
        format: TextFormat,
        wakeup: Arc<dyn Wakeup>,
    ) -> Self {
        Self {
            source,
            format,
            index: SparseIndex::empty(),
            wakeup,
            path,
            opened,
        }
    }

    /// 開く前に取った原本の印。
    pub(crate) fn opened(&self) -> Option<FileStamp> {
        self.opened
    }

    /// 原本の道筋。新しい表は `None`。
    pub(crate) fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// 窓を起こす口（裏の仕事に渡す）。
    pub(crate) fn wakeup(&self) -> Arc<dyn Wakeup> {
        Arc::clone(&self.wakeup)
    }

    /// 原本の大きさ（バイト）。
    pub(crate) fn source_length(&self) -> u64 {
        self.source.len()
    }

    /// 原本の別の口（裏の保存が読む）。
    pub(crate) fn source_copy(&self) -> Result<Source, ScanFailure> {
        self.source.try_clone()
    }

    /// 今の索引の写し（裏の保存が計画を作るときに使う・GitHub Issue #130）。
    pub(crate) fn index_copy(&self) -> SparseIndex {
        self.index.clone()
    }

    /// 保存して置き換えた後のファイルを、同じ読み方で開き直して索引を作り直す（ADR 0026 の決定 6）。
    /// 置き換えの前の口（Linux では前のファイルを指したまま）は捨てる。名前を付けて保存なら `saved_as` の道筋を開き、
    /// 開けたときだけ、これからの原本の道筋にする（開けなければ前の原本・道筋・印のまま・ADR 0028 の決定 5）。
    pub(crate) fn reopen_saved(
        &mut self,
        saved_as: Option<PathBuf>,
    ) -> Result<IndexJob, ScanFailure> {
        let path = saved_as
            .or_else(|| self.path.clone())
            .ok_or(ScanFailure::Open(std::io::ErrorKind::NotFound))?;
        // 印は開く前に取る（開いた後の外からの変更を次の保存で見つける）。
        let opened = stamp_of(&path).ok();
        let source = Source::open(&path)?;
        let job = IndexJob::spawn(
            source.try_clone()?,
            self.format,
            BlockSize::MEBIBYTE,
            Arc::clone(&self.wakeup),
        )?;
        self.source = source;
        self.index = SparseIndex::empty();
        self.opened = opened;
        self.path = Some(path);
        Ok(job)
    }

    /// 原本の先頭の標本から数えた改行の内訳（名前を付けて保存して開き直した後に数え直す・ADR 0028）。読めなければ `None`。
    pub(crate) fn line_endings(&self) -> Option<LineEndingCounts> {
        crate::opening::guess_format(&self.source)
            .ok()
            .map(crate::guessed::Guessed::line_endings)
    }

    /// 読み方。
    pub(crate) fn format(&self) -> TextFormat {
        self.format
    }

    /// 読み方 `format`・見出しのレコード `header` で、先頭からの窓の分の行を読む（開き直す前に試す・Issue #52）。索引は
    /// 使わない。開くときと同じ読み（`read_first_window`）。
    pub(crate) fn read_trial(
        &self,
        format: TextFormat,
        header: Option<HeaderRows>,
    ) -> Result<Rows, ScanFailure> {
        read_first_window(&self.source, format, header)
    }

    /// 文字コード `encoding` で先頭の標本から方言を推し量った候補（点数の順）。判別の候補を選ぶ段で見せる（Issue #3）。
    pub(crate) fn candidates(
        &self,
        encoding: TextEncoding,
    ) -> Result<Vec<DialectCandidate>, ScanFailure> {
        Ok(detect(&self.source, encoding)?.candidates().to_vec())
    }

    /// 読み方 `format` で開き直す。索引は作り始める前に戻し、裏で作り直す仕事を始めて返す。
    pub(crate) fn reopen(&mut self, format: TextFormat) -> Result<IndexJob, ScanFailure> {
        let job = IndexJob::spawn(
            self.source.try_clone()?,
            format,
            BlockSize::MEBIBYTE,
            Arc::clone(&self.wakeup),
        )?;
        self.format = format;
        self.index = SparseIndex::empty();
        Ok(job)
    }

    /// 作り終えた索引に替える。以後は近い目印から読む（BIG-02）。
    pub(crate) fn use_index(&mut self, index: SparseIndex) {
        self.index = index;
    }

    /// `first` からの `count` 個の行を読み、復号した値にする（表示の窓・コピー・集計。行の並びの区間ごとに呼ぶ）。
    /// 復号するのは元の列の範囲 `columns` だけ（`None` なら全部・表示の窓は見えている列の範囲・ADR 0033 の決定 1）。
    pub(crate) fn read_count(
        &self,
        first: u64,
        count: usize,
        columns: Option<&[Range<usize>]>,
    ) -> Result<Rows, ScanFailure> {
        read_columns(
            &self.source,
            (&self.index, self.format),
            (RecordRange::new(first, count), columns),
        )
    }

    /// 原本の1レコードを、終端の改行を除いて復号する。切り詰めや不正バイトを黙って直さない。
    #[cfg(test)]
    pub(crate) fn record_text(
        &self,
        record: u64,
    ) -> Result<String, nene_ledger_application::record_notice::RecordNotice> {
        self.record_with_context(record).0
    }

    /// 原本の1レコードを終端の改行を除いて復号し、前後のレコードとファイルの物理的な行の番号を添える。読むのは前後を
    /// 含む 1 つの範囲の 1 回だけ（GitHub Issue #1446）。隣が読めなくても、直すレコードの結果は変えない。
    pub(crate) fn record_with_context(
        &self,
        record: u64,
    ) -> (
        Result<String, nene_ledger_application::record_notice::RecordNotice>,
        RecordContext,
    ) {
        use nene_ledger_application::record_notice::RecordNotice;
        let first = record.saturating_sub(1);
        let count = if record == 0 { 2 } else { 3 };
        let empty = RecordContext::new(record, (None, None), None);
        let Ok(window) = nene_ledger_scan::windowing::read_records(
            &self.source,
            &self.index,
            self.format,
            RecordRange::new(first, count),
        ) else {
            return (Err(RecordNotice::Unread), empty);
        };
        let rows = window.records();
        let at = usize::from(record > 0);
        let Some(edited) = rows.get(at) else {
            return (Err(RecordNotice::Unread), empty);
        };
        let previous = (record > 0)
            .then(|| rows.first().map(|row| self.decoded(row)))
            .flatten();
        let next = rows.get(at.saturating_add(1)).map(|row| self.decoded(row));
        let lines = self.file_lines(edited);
        (
            self.decoded(edited),
            RecordContext::new(record, (previous, next), lines),
        )
    }

    /// 読んだレコード `row` を、終端の改行を除いて復号する。切り詰めや不正バイトを黙って直さない。
    fn decoded(
        &self,
        row: &WindowRecord,
    ) -> Result<String, nene_ledger_application::record_notice::RecordNotice> {
        use nene_ledger_application::record_notice::RecordNotice;
        if row.is_truncated() {
            return Err(RecordNotice::Cut);
        }
        let bytes = row
            .record()
            .raw()
            .slice(row.bytes())
            .ok_or(RecordNotice::Unread)?;
        let decoded = nene_ledger_scan::decoding::decode(self.format.encoding(), bytes);
        if decoded.malformed() {
            return Err(RecordNotice::Malformed);
        }
        Ok(String::from(decoded.text()))
    }

    /// レコード `row` が始まり終わるファイルの物理的な行の番号（1 始まり）。先頭から上限より後ろで始まるか、切り詰めて
    /// いるか、読めなければ `None`（数えない）。
    fn file_lines(&self, row: &WindowRecord) -> Option<(u64, u64)> {
        if row.is_truncated() {
            return None;
        }
        let units = self.format.dialect().units();
        let before = line_breaks_before(&self.source, row.offset(), units).ok()??;
        let inside = count_line_breaks(row.record().raw().slice(row.bytes())?, units);
        let start = before.saturating_add(1);
        Some((start, start.saturating_add(inside)))
    }

    /// `first` からの `count` 個の行を、索引の目印で分けて裏のいくつかのスレッドで `fold` の写しに畳み込み始める
    /// （索引を作り終える前は 1 つ・ADR 0030 の決定 4）。
    pub(crate) fn spawn_split<F: SplitFold>(
        &self,
        first: u64,
        count: usize,
        fold: F,
    ) -> Result<SplitJob<F>, ScanFailure> {
        let from = IndexedSource::new(self.source.try_clone()?, self.index.clone(), self.format);
        SplitJob::spawn(
            &from,
            RecordRange::new(first, count),
            (fold, usual_parts()),
            &self.wakeup,
        )
    }

    /// `first` からの `count` 個の行を、裏のスレッドで `fold` に畳み込み始める（原本は別に読む口を作って渡す）。
    pub(crate) fn spawn_fold<F: RecordFold + 'static>(
        &self,
        first: u64,
        count: usize,
        fold: F,
    ) -> Result<RangeJob<F>, ScanFailure> {
        let from = IndexedSource::new(self.source.try_clone()?, self.index.clone(), self.format);
        RangeJob::spawn(
            from,
            RecordRange::new(first, count),
            fold,
            Arc::clone(&self.wakeup),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_application::record_notice::RecordNotice;
    use nene_ledger_core::dialect::Dialect;

    struct Quiet;
    impl Wakeup for Quiet {
        fn wake(&self) {}
    }

    fn reader(bytes: &[u8], encoding: TextEncoding) -> Reader {
        Reader::new(
            (Source::from_bytes(bytes), None, None),
            TextFormat::new(encoding, Dialect::rfc4180()),
            Arc::new(Quiet),
        )
    }

    #[test]
    fn raw_record_read_preserves_quotes_delimiters_and_embedded_newlines() {
        let original = reader(
            b"\xEF\xBB\xBFname,value\r\n\"a\r\nb\",001\r\n",
            TextEncoding::Utf8WithBom,
        );
        assert_eq!(original.record_text(0).unwrap(), "name,value");
        assert_eq!(original.record_text(1).unwrap(), "\"a\r\nb\",001");
        assert_eq!(original.record_text(2), Err(RecordNotice::Unread));
    }

    #[test]
    fn raw_record_read_decodes_utf16_and_shift_jis_before_editing() {
        let utf16: Vec<u8> = "名前,値\r\n\"あ\",001\r\n"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(
            reader(&utf16, TextEncoding::Utf16Le)
                .record_text(1)
                .unwrap(),
            "\"あ\",001"
        );
        assert_eq!(
            reader(b"name,value\n\"\x82\xA0\",001\n", TextEncoding::ShiftJis)
                .record_text(1)
                .unwrap(),
            "\"あ\",001"
        );
    }

    fn context_of(bytes: &[u8], encoding: TextEncoding, record: u64) -> RecordContext {
        reader(bytes, encoding).record_with_context(record).1
    }

    #[test]
    fn raw_record_context_reads_neighbours_at_first_middle_and_last_record() {
        let bytes = b"h\n\"a\nb\"\nmid\nlast";
        let first = context_of(bytes, TextEncoding::Utf8, 0);
        assert_eq!(
            first,
            RecordContext::new(0, (None, Some(Ok(String::from("\"a\nb\"")))), Some((1, 1)))
        );
        let middle = context_of(bytes, TextEncoding::Utf8, 2);
        assert_eq!(
            middle,
            RecordContext::new(
                2,
                (
                    Some(Ok(String::from("\"a\nb\""))),
                    Some(Ok(String::from("last")))
                ),
                Some((4, 4))
            )
        );
        let last = context_of(bytes, TextEncoding::Utf8, 3);
        assert_eq!(
            last,
            RecordContext::new(3, (Some(Ok(String::from("mid"))), None), Some((5, 5)))
        );
    }

    #[test]
    fn raw_record_context_unreadable_neighbours_do_not_block_editing() {
        let mut bytes = b"a,\xff\nok\n".to_vec();
        bytes.extend(vec![b'z'; 1_048_577]);
        let open = reader(&bytes, TextEncoding::Utf8).record_with_context(1);
        assert_eq!(open.0, Ok(String::from("ok")));
        assert_eq!(
            open.1,
            RecordContext::new(
                1,
                (
                    Some(Err(RecordNotice::Malformed)),
                    Some(Err(RecordNotice::Cut))
                ),
                Some((2, 2))
            )
        );
    }

    #[test]
    fn raw_record_context_counts_file_lines_for_lf_crlf_and_utf16() {
        let lf = b"h\n\"a\nb\nc\",1\nx\n";
        assert_eq!(context_of(lf, TextEncoding::Utf8, 1).lines(), Some((2, 4)));
        assert_eq!(context_of(lf, TextEncoding::Utf8, 2).lines(), Some((5, 5)));
        let crlf = b"h\r\n\"a\r\nb\",1\r\nx\r\n";
        assert_eq!(
            context_of(crlf, TextEncoding::Utf8, 1).lines(),
            Some((2, 3))
        );
        assert_eq!(
            context_of(crlf, TextEncoding::Utf8, 2).lines(),
            Some((4, 4))
        );
        let utf16: Vec<u8> = "\u{feff}名前\r\n\"あ\r\nい\",1\r\nx\r\n"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert_eq!(
            context_of(&utf16, TextEncoding::Utf16Le, 1).lines(),
            Some((2, 3))
        );
        assert_eq!(
            context_of(&utf16, TextEncoding::Utf16Le, 2).lines(),
            Some((4, 4))
        );
    }

    #[test]
    fn raw_record_context_does_not_count_lines_past_the_bound() {
        let line = [vec![b'a'; 1_023], vec![b'\n']].concat();
        let lines = 16_400_usize;
        let bytes = line.repeat(lines);
        let last = u64::try_from(lines - 1).unwrap();
        assert_eq!(context_of(&bytes, TextEncoding::Utf8, last).lines(), None);
        assert_eq!(
            context_of(&bytes, TextEncoding::Utf8, 10).lines(),
            Some((11, 11))
        );
    }

    #[test]
    fn raw_record_read_refuses_malformed_bytes_and_truncated_records() {
        assert_eq!(
            reader(b"a,\xff\n", TextEncoding::Utf8).record_text(0),
            Err(RecordNotice::Malformed)
        );
        let long = vec![b'a'; 1_048_577];
        assert_eq!(
            reader(&long, TextEncoding::Utf8).record_text(0),
            Err(RecordNotice::Cut)
        );
    }
}
