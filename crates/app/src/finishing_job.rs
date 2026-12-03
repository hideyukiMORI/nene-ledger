//! 分割した原本の結果を合わせた後、追加行と確認文を一度だけ背景で完成させる。

use core::fmt;
use core::ops::ControlFlow;
use nene_ledger_application::wakeup::Wakeup;
use nene_ledger_scan::job_control::JobControl;
use nene_ledger_scan::progress::Progress;
use nene_ledger_scan::range_job::RangeJob;
use nene_ledger_scan::range_outcome::RangeOutcome;
use nene_ledger_scan::scan_failure::ScanFailure;
use nene_ledger_scan::split_fold::SplitFold;
use nene_ledger_scan::split_job::SplitJob;
use std::sync::Arc;

type Prepare<F, T> = Box<dyn FnOnce(F, &JobControl) -> ControlFlow<(), T> + Send>;
type Outcome<T> = Result<RangeOutcome<T>, ScanFailure>;

/// 原本の分割処理と仕上げを同じ取消・回収の所有者で管理する。
pub(crate) struct FinishingJob<F: SplitFold, T: Send + 'static> {
    source: Option<SplitJob<F>>,
    finish: Option<RangeJob<T>>,
    prepare: Option<Prepare<F, T>>,
    wakeup: Arc<dyn Wakeup>,
    cancelled: bool,
}

impl<F: SplitFold, T: Send + 'static> fmt::Debug for FinishingJob<F, T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("FinishingJob")
            .field("finishing", &self.finish.is_some())
            .field("cancelled", &self.cancelled)
            .finish_non_exhaustive()
    }
}

impl<F: SplitFold, T: Send + 'static> FinishingJob<F, T> {
    pub(crate) fn new<P>(source: SplitJob<F>, prepare: P, wakeup: Arc<dyn Wakeup>) -> Self
    where
        P: FnOnce(F, &JobControl) -> ControlFlow<(), T> + Send + 'static,
    {
        Self {
            source: Some(source),
            finish: None,
            prepare: Some(Box::new(prepare)),
            wakeup,
            cancelled: false,
        }
    }

    pub(crate) fn progress(&self) -> Progress {
        if let Some(source) = &self.source {
            return source.progress();
        }
        self.finish
            .as_ref()
            .map_or(Progress::new(0, 0, None), RangeJob::progress)
    }

    pub(crate) fn cancel(&mut self) {
        self.cancelled = true;
        if let Some(source) = &self.source {
            source.cancel();
        }
        if let Some(finish) = &self.finish {
            finish.cancel();
        }
    }

    pub(crate) fn take_result(&mut self) -> Option<Outcome<T>> {
        if let Some(source) = self.source.as_mut() {
            let result = source.take_result()?;
            self.source = None;
            if self.cancelled {
                return Some(Ok(RangeOutcome::Cancelled));
            }
            match result {
                Ok(RangeOutcome::Finished(fold)) => {
                    let prepare = self.prepare.take()?;
                    match RangeJob::spawn_completion(
                        move |control| prepare(fold, control),
                        Arc::clone(&self.wakeup),
                    ) {
                        Ok(finish) => self.finish = Some(finish),
                        Err(failure) => return Some(Err(failure)),
                    }
                }
                Ok(RangeOutcome::Cancelled) => return Some(Ok(RangeOutcome::Cancelled)),
                Err(failure) => return Some(Err(failure)),
            }
        }
        let result = self.finish.as_mut()?.take_result()?;
        Some(if self.cancelled {
            Ok(RangeOutcome::Cancelled)
        } else {
            result
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opening::guess_format;
    use nene_ledger_scan::indexed_source::IndexedSource;
    use nene_ledger_scan::record_fold::RecordFold;
    use nene_ledger_scan::record_range::RecordRange;
    use nene_ledger_scan::source::Source;
    use nene_ledger_scan::sparse_index::SparseIndex;
    use nene_ledger_scan::window_record::WindowRecord;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    #[derive(Clone)]
    struct Empty;
    impl RecordFold for Empty {
        fn record(&mut self, _number: u64, _record: &WindowRecord) {
            panic!("empty range must not read a record");
        }
    }
    impl SplitFold for Empty {
        fn merged(self, _later: Self) -> Self {
            self
        }
    }
    struct Silent;
    impl Wakeup for Silent {
        fn wake(&self) {}
    }

    fn empty_job() -> SplitJob<Empty> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/shift-jis-pipe.csv");
        let source = Source::open(&path).unwrap();
        let format = guess_format(&source).unwrap().format();
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let wakeup: Arc<dyn Wakeup> = Arc::new(Silent);
        SplitJob::spawn(&from, RecordRange::new(0, 0), (Empty, 8), &wakeup).unwrap()
    }

    fn receive(job: &mut FinishingJob<Empty, u64>) -> RangeOutcome<u64> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(result) = job.take_result() {
                return result.unwrap();
            }
            assert!(Instant::now() < deadline, "worker did not finish");
            std::thread::yield_now();
        }
    }

    #[test]
    fn an_empty_source_still_finishes_exactly_once() {
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        let mut job = FinishingJob::new(
            empty_job(),
            move |_fold, _control| {
                counted.fetch_add(1, Ordering::Relaxed);
                ControlFlow::Continue(42_u64)
            },
            Arc::new(Silent),
        );
        assert!(matches!(receive(&mut job), RangeOutcome::Finished(42)));
        assert!(job.take_result().is_none());
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn cancellation_before_handoff_never_starts_the_completion() {
        let mut job = FinishingJob::new(
            empty_job(),
            |_fold, _control| -> ControlFlow<(), u64> {
                panic!("cancelled source must not start completion");
            },
            Arc::new(Silent),
        );
        job.cancel();
        assert!(matches!(receive(&mut job), RangeOutcome::Cancelled));
    }

    struct Signal(std::sync::mpsc::Sender<()>);
    impl Wakeup for Signal {
        fn wake(&self) {
            self.0.send(()).unwrap();
        }
    }

    #[test]
    fn cancellation_after_completion_discards_the_finished_value() {
        let (sent, received) = std::sync::mpsc::channel();
        let finish = RangeJob::spawn_completion(
            |_control| ControlFlow::Continue(42_u64),
            Arc::new(Signal(sent)),
        )
        .unwrap();
        received.recv_timeout(Duration::from_secs(5)).unwrap();
        let mut job = FinishingJob::<Empty, u64> {
            source: None,
            finish: Some(finish),
            prepare: None,
            wakeup: Arc::new(Silent),
            cancelled: false,
        };
        job.cancel();
        assert!(matches!(receive(&mut job), RangeOutcome::Cancelled));
    }
}
