//! 保存・書き出しの文字コード検査を、書込みをせず裏で実行する（ADR0014・SAVE-04）。

use crate::encoding_check_control::EncodingCheckControl;
use crate::encoding_check_failure::EncodingCheckFailure;
use nene_ledger_application::encoding_page::EncodingPage;
use nene_ledger_application::wakeup::Wakeup;
use std::sync::Arc;
use std::thread::{Builder, JoinHandle};

type Outcome<T> = Result<T, EncodingCheckFailure>;

/// 結果は1度だけ受け取る。手放すと中止し、原本を使う作業を回収する。
#[derive(Debug)]
pub struct EncodingCheckJob<T = EncodingPage> {
    control: Arc<EncodingCheckControl>,
    worker: Option<JoinHandle<Outcome<T>>>,
}

impl<T: Send + 'static> EncodingCheckJob<T> {
    /// 読み方と表の組立ては合成ルートから渡す。storeはscanへ依存しない。
    ///
    /// # Errors
    ///
    /// 作業のスレッドを作れなかった場合。
    pub fn spawn<P>(produce: P, wakeup: Arc<dyn Wakeup>) -> Result<Self, EncodingCheckFailure>
    where
        P: FnOnce(&EncodingCheckControl) -> Outcome<T> + Send + 'static,
    {
        let control = Arc::new(EncodingCheckControl::new(Arc::clone(&wakeup)));
        let shared = Arc::clone(&control);
        let worker = Builder::new()
            .name(String::from("nene-ledger-encoding"))
            .spawn(move || {
                let outcome = produce(&shared);
                wakeup.wake();
                if shared.stopped() {
                    Err(EncodingCheckFailure::Cancelled)
                } else {
                    outcome
                }
            })
            .map_err(|error| EncodingCheckFailure::Spawn(error.kind()))?;
        Ok(Self {
            control,
            worker: Some(worker),
        })
    }

    /// 中止を求める。
    pub fn cancel(&self) {
        self.control.cancel();
    }

    /// 調べ始めたセル数。
    #[must_use]
    pub fn checked(&self) -> u64 {
        self.control.checked()
    }

    /// 終わっていれば1度だけ結果を取り出す。
    pub fn take_result(&mut self) -> Option<Outcome<T>> {
        if !self.worker.as_ref().is_some_and(JoinHandle::is_finished) {
            return None;
        }
        self.worker.take().map(join)
    }

    /// 終了まで待つ。
    ///
    /// # Errors
    ///
    /// 中止・読み取り失敗・原本の変更・異常終了。
    pub fn wait(mut self) -> Outcome<T> {
        self.worker
            .take()
            .map_or(Err(EncodingCheckFailure::Panicked), join)
    }
}

impl<T> Drop for EncodingCheckJob<T> {
    fn drop(&mut self) {
        self.control.cancel();
        if let Some(worker) = self.worker.take() {
            let _outcome = join(worker);
        }
    }
}

fn join<T>(worker: JoinHandle<Outcome<T>>) -> Outcome<T> {
    worker.join().unwrap_or(Err(EncodingCheckFailure::Panicked))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_application::encoding_page_collector::EncodingPageCollector;
    use nene_ledger_application::encoding_page_request::EncodingPageRequest;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;

    struct Quiet;
    impl Wakeup for Quiet {
        fn wake(&self) {}
    }

    fn empty_page() -> EncodingPage {
        EncodingPageCollector::new(EncodingPageRequest::First).finish()
    }

    #[test]
    fn encoding_check_job_returns_complete_results_and_counts_without_writing() {
        let job = EncodingCheckJob::spawn(
            |control| {
                control.examined();
                assert_eq!(control.checked(), 1);
                Ok(empty_page())
            },
            Arc::new(Quiet),
        )
        .unwrap();
        assert_eq!(job.wait().unwrap().total(), 0);
    }

    #[test]
    fn encoding_check_job_discards_a_result_when_cancelled() {
        let (ready, started) = mpsc::channel();
        let job = EncodingCheckJob::spawn(
            move |control| {
                ready.send(()).unwrap();
                while !control.stopped() {
                    std::thread::yield_now();
                }
                Ok(empty_page())
            },
            Arc::new(Quiet),
        )
        .unwrap();
        started.recv().unwrap();
        job.cancel();
        assert_eq!(job.wait(), Err(EncodingCheckFailure::Cancelled));
    }

    #[test]
    fn encoding_check_job_drop_cancels_and_reaps_its_worker() {
        let finished = Arc::new(AtomicBool::new(false));
        let marked = Arc::clone(&finished);
        let job = EncodingCheckJob::spawn(
            move |control| {
                while !control.stopped() {
                    std::thread::yield_now();
                }
                marked.store(true, Ordering::Release);
                Ok(empty_page())
            },
            Arc::new(Quiet),
        )
        .unwrap();
        drop(job);
        assert!(finished.load(Ordering::Acquire));
    }
}
