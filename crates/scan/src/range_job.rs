//! 裏のスレッドで範囲のレコードを畳み込む仕事。

use core::ops::ControlFlow;
use std::sync::Arc;
use std::thread::{Builder, JoinHandle};

use nene_ledger_application::wakeup::Wakeup;

use crate::indexed_source::IndexedSource;
use crate::job_control::JobControl;
use crate::progress::Progress;
use crate::range_folding::fold_range;
use crate::range_outcome::RangeOutcome;
use crate::record_fold::RecordFold;
use crate::record_range::RecordRange;
use crate::scan_failure::ScanFailure;

/// 作業のスレッドの名前。
const THREAD_NAME: &str = "nene-ledger-range";
/// 一度に読むレコードの数。中止はこの塊の終わりで効く。
const CHUNK_RECORDS: u16 = 4_096;

/// 作業のスレッドの結果。
type Outcome<F> = Result<RangeOutcome<F>, ScanFailure>;

/// 裏のスレッドで範囲のレコードを畳み込む仕事（ADR 0014）。塊ごとに進み具合（畳み込んだレコードの数）を残し、
/// `Wakeup` で画面のスレッドを起こす。手放すと中止して合流する（`IndexJob` と同じ）。
#[derive(Debug)]
pub struct RangeJob<F: Send + 'static> {
    control: Arc<JobControl>,
    worker: Option<JoinHandle<Outcome<F>>>,
}

impl<F: Send + 'static> RangeJob<F> {
    /// `from` の `range` を `fold` に畳み込む仕事を、裏のスレッドで始める。
    ///
    /// # Errors
    ///
    /// 作業のスレッドを作れないとき。
    pub fn spawn(
        from: IndexedSource,
        range: RecordRange,
        mut fold: F,
        wakeup: Arc<dyn Wakeup>,
    ) -> Result<Self, ScanFailure>
    where
        F: RecordFold,
    {
        let total = u64::try_from(range.count())?;
        Self::spawn_work(total, wakeup, move |control, wake| {
            let mut last_reported = None;
            let flow = fold_range(
                &from,
                range.chunks(usize::from(CHUNK_RECORDS)),
                &mut fold,
                |done| report_progress(control, wake, (done, total), &mut last_reported),
            )?;
            if flow.is_break() || control.check().is_break() {
                return Ok(RangeOutcome::Cancelled);
            }
            fold.finish_range();
            if control.check().is_break() {
                return Ok(RangeOutcome::Cancelled);
            }
            Ok(RangeOutcome::Finished(fold))
        })
    }

    /// 原本の部分結果を合わせた後の処理を、一度だけ裏で実行する。原本レコードは読まない。
    ///
    /// # Errors
    /// 作業のスレッドを作れないとき。
    pub fn spawn_completion<W>(finish: W, wakeup: Arc<dyn Wakeup>) -> Result<Self, ScanFailure>
    where
        W: FnOnce(&JobControl) -> ControlFlow<(), F> + Send + 'static,
    {
        Self::spawn_work(0, wakeup, move |control, _wake| {
            if control.check().is_break() {
                return Ok(RangeOutcome::Cancelled);
            }
            let flow = finish(control);
            if control.check().is_break() {
                return Ok(RangeOutcome::Cancelled);
            }
            Ok(match flow {
                ControlFlow::Continue(result) => RangeOutcome::Finished(result),
                ControlFlow::Break(()) => RangeOutcome::Cancelled,
            })
        })
    }

    /// スレッド生成・起床・回収の経路は範囲読み取りと仕上げで共通。
    fn spawn_work<W>(total: u64, wakeup: Arc<dyn Wakeup>, work: W) -> Result<Self, ScanFailure>
    where
        W: FnOnce(&JobControl, &dyn Wakeup) -> Outcome<F> + Send + 'static,
    {
        let control = Arc::new(JobControl::new(total));
        let shared = Arc::clone(&control);
        let worker = Builder::new()
            .name(String::from(THREAD_NAME))
            .spawn(move || {
                let result = work(&shared, wakeup.as_ref());
                wakeup.wake();
                result
            })
            .map_err(|error| ScanFailure::Spawn(error.kind()))?;
        Ok(Self {
            control,
            worker: Some(worker),
        })
    }

    /// 最後に知らされた進み具合（畳み込んだレコードの数 / 範囲のレコードの数）。
    #[must_use]
    pub fn progress(&self) -> Progress {
        self.control.progress()
    }

    /// 中止を求める。作業のスレッドは次の塊の終わりで止まる。
    pub fn cancel(&self) {
        self.control.cancel();
    }

    /// 終わっていれば結果を受け取る（1 度だけ）。まだ走っていれば `None`。待たない。
    pub fn take_result(&mut self) -> Option<Outcome<F>> {
        let finished = self.worker.as_ref().is_some_and(JoinHandle::is_finished);
        if !finished {
            return None;
        }
        self.worker.take().map(join)
    }

    /// 終わるまで待って結果を受け取る。
    ///
    /// # Errors
    ///
    /// 読み出しの失敗・作業のスレッドが落ちた・結果を受け取り済み。
    pub fn wait(mut self) -> Outcome<F> {
        self.worker
            .take()
            .map_or(Err(ScanFailure::WorkerPanicked), join)
    }
}

impl<F: Send + 'static> Drop for RangeJob<F> {
    fn drop(&mut self) {
        self.control.cancel();
        if let Some(worker) = self.worker.take() {
            // 結果は捨てる（中止した処理の途中の結果は使わない・ADR 0014 の決定 4）。
            let _discarded = join(worker);
        }
    }
}

/// 作業のスレッドと合流する。panic で落ちていたら失敗として受け止める。
fn join<F>(worker: JoinHandle<Outcome<F>>) -> Outcome<F> {
    worker.join().unwrap_or(Err(ScanFailure::WorkerPanicked))
}

/// セル内では中止のatomicだけを読み、進捗が変わったときだけ更新する。
fn report_progress(
    control: &JobControl,
    wakeup: &dyn Wakeup,
    (done, total): (u64, u64),
    last: &mut Option<u64>,
) -> ControlFlow<()> {
    if *last == Some(done) {
        return control.check();
    }
    *last = Some(done);
    let flow = control.report(Progress::new(done, total, None));
    if done.is_multiple_of(u64::from(CHUNK_RECORDS)) {
        wakeup.wake();
    }
    flow
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Counter(AtomicUsize);
    impl Wakeup for Counter {
        fn wake(&self) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[test]
    fn completion_runs_once_without_a_source_range() {
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        let job = RangeJob::spawn_completion(
            move |control| {
                control.check()?;
                counted.fetch_add(1, Ordering::Relaxed);
                ControlFlow::Continue(42_u64)
            },
            Arc::new(Counter(AtomicUsize::new(0))),
        )
        .unwrap();
        assert_eq!(job.progress().total(), 0);
        assert!(matches!(job.wait().unwrap(), RangeOutcome::Finished(42)));
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn completion_cancelled_before_return_does_not_deliver_a_finished_value() {
        let (entered, arrived) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel();
        let job = RangeJob::spawn_completion(
            move |_control| {
                entered.send(()).unwrap();
                released
                    .recv_timeout(std::time::Duration::from_secs(5))
                    .unwrap();
                ControlFlow::Continue(42_u64)
            },
            Arc::new(Counter(AtomicUsize::new(0))),
        )
        .unwrap();
        arrived
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap();
        job.cancel();
        release.send(()).unwrap();
        assert!(matches!(job.wait().unwrap(), RangeOutcome::Cancelled));
    }

    #[test]
    fn repeated_cell_checks_do_not_repeat_progress_notifications() {
        let control = JobControl::new(8192);
        let wakeup = Counter(AtomicUsize::new(0));
        let mut last = None;
        for done in [0, 0, 1, 1, 4096, 4096] {
            assert_eq!(
                report_progress(&control, &wakeup, (done, 8192), &mut last),
                ControlFlow::Continue(())
            );
        }
        assert_eq!(wakeup.0.load(Ordering::Relaxed), 2);
        assert_eq!(control.progress().done(), 4096);
        control.cancel();
        assert_eq!(
            report_progress(&control, &wakeup, (4096, 8192), &mut last),
            ControlFlow::Break(())
        );
        assert_eq!(wakeup.0.load(Ordering::Relaxed), 2);
    }
}
