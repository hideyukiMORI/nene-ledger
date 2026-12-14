//! 範囲の1塊を受け取り、長い行の検査中の中止・失敗も呼び出し側へ返す。

use crate::block_size::BlockSize;
use crate::indexed_source::IndexedSource;
use crate::mark::Mark;
use crate::record_fold::RecordFold;
use crate::record_length::RecordLength;
use crate::record_span::RecordSpan;
use crate::scan_failure::ScanFailure;
use crate::structure_inspection;
use crate::window_record::WindowRecord;
use core::ops::ControlFlow;

pub(crate) struct FoldChunk {
    first: u64,
    read: u64,
    skipped_bytes: u64,
    tail: Option<(u64, RecordLength)>,
    finished: bool,
    outcome: Result<ControlFlow<()>, ScanFailure>,
}

impl FoldChunk {
    pub(crate) const fn new(first: u64) -> Self {
        Self {
            first,
            read: 0,
            skipped_bytes: 0,
            tail: None,
            finished: false,
            outcome: Ok(ControlFlow::Continue(())),
        }
    }

    pub(crate) fn check<R: FnMut() -> ControlFlow<()>>(
        &mut self,
        mut report: R,
    ) -> ControlFlow<()> {
        let flow = report();
        self.outcome = Ok(flow);
        flow
    }

    pub(crate) fn take<F, R>(
        &mut self,
        mut record: WindowRecord,
        (from, fold): (&IndexedSource, &mut F),
        mut report: R,
    ) -> ControlFlow<()>
    where
        F: RecordFold,
        R: FnMut() -> ControlFlow<()>,
    {
        if fold.inspects_structure() {
            self.outcome = structure_inspection::complete(from, &mut record, &mut report);
        }
        if self.outcome != Ok(ControlFlow::Continue(())) {
            return ControlFlow::Break(());
        }
        self.outcome = Ok(fold.record_checked(self.number(), &record, report));
        if self.outcome != Ok(ControlFlow::Continue(())) {
            return ControlFlow::Break(());
        }
        self.advance(record.offset(), record.length());
        self.finished = fold.is_done();
        if self.finished {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    }

    /// 次に受け取る原本の番号。除外した行も数える。
    pub(crate) fn number(&self) -> u64 {
        self.first.saturating_add(self.read)
    }

    /// 除外した行は `record_checked` を通らないので、1 MiB に達した行でも中止を調べる。
    pub(crate) fn skipped<R: FnMut() -> ControlFlow<()>>(
        &mut self,
        span: RecordSpan,
        report: R,
    ) -> ControlFlow<()> {
        self.advance(span.start(), span.length());
        let bytes = match span.length() {
            RecordLength::Exact(bytes) | RecordLength::MoreThan(bytes) => bytes,
        };
        self.skipped_bytes = self.skipped_bytes.saturating_add(bytes);
        if self.skipped_bytes < u64::try_from(BlockSize::MEBIBYTE.get()).unwrap_or(u64::MAX) {
            return ControlFlow::Continue(());
        }
        self.skipped_bytes = 0;
        self.check(report)
    }

    fn advance(&mut self, offset: u64, length: RecordLength) {
        self.read = self.read.saturating_add(1);
        self.tail = Some((offset, length));
    }

    pub(crate) const fn read(&self) -> u64 {
        self.read
    }
    pub(crate) const fn finished(&self) -> bool {
        self.finished
    }
    pub(crate) const fn outcome(&self) -> Result<ControlFlow<()>, ScanFailure> {
        self.outcome
    }

    pub(crate) fn carried(&self) -> Option<Mark> {
        self.tail.and_then(|(offset, length)| match length {
            RecordLength::Exact(length) => Some(Mark::new(
                self.first.saturating_add(self.read),
                offset.saturating_add(length),
            )),
            RecordLength::MoreThan(_) => None,
        })
    }
}
