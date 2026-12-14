//! 裏のスレッドで保存する仕事（ADR 0026 の決定 6・ADR 0014）。
//!
//! 計画（`SavePlan`）は呼ぶ側が作って渡す。ここは書いて置き換える手順（`saving::save`）を裏で回すだけ。

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread::{Builder, JoinHandle};

use nene_ledger_application::replacing::Replacing;
use nene_ledger_application::save_target::SaveTarget;
use nene_ledger_application::source_bytes::SourceBytes;
use nene_ledger_application::wakeup::Wakeup;
use nene_ledger_core::plan_sink::PlanSink;
use nene_ledger_core::save_plan::SavePlan;
use nene_ledger_core::text_encoding::TextEncoding;

use crate::save_control::SaveControl;
use crate::save_failure::SaveFailure;
use crate::save_output::SaveOutput;
use crate::saving::{encodable, save_streamed_checked};
use crate::watched_sink::WatchedSink;
use nene_ledger_core::cell_edits::CellEdits;

/// 裏のスレッドの名前。
const THREAD_NAME: &str = "nene-ledger-save";

type Outcome = Result<SaveOutput, SaveFailure>;

/// 裏で回っている保存。
///
/// 🔴 途中で止めない。捨てるとき（窓を閉じたとき）は、終わるまで待つ（置き換えの途中で手を離さない）。
#[derive(Debug)]
pub struct SaveJob {
    worker: Option<JoinHandle<Outcome>>,
    control: Arc<SaveControl>,
}

impl SaveJob {
    /// `target` へ、計画 `plan` を文字コード `encoding` で書き、保存先が書く前の様子 `expected` のままか確かめてから
    /// 置き換える（まだ無ければ作る）仕事を始める。
    /// 原本は `source` で読み、置き換えは `replacing`。終わったら `wakeup` で窓を起こす。
    ///
    /// # Errors
    ///
    /// スレッドを作れないとき（`SaveFailure::Spawn`）。
    pub fn spawn<S, R>(
        target: PathBuf,
        (plan, encoding, expected): (SavePlan, TextEncoding, SaveTarget),
        (source, replacing): (S, R),
        wakeup: Arc<dyn Wakeup>,
    ) -> Result<Self, SaveFailure>
    where
        S: SourceBytes<Failure = ErrorKind> + Send + 'static,
        R: Replacing<Location = Path> + Send + 'static,
    {
        let prepare = move |stopped: &dyn Fn() -> bool| {
            encodable(&plan, encoding, stopped)?;
            Ok(move |sink: &mut dyn PlanSink, _: &dyn Fn() -> bool| {
                plan.replay(sink);
                Ok(CellEdits::empty())
            })
        };
        Self::spawn_prepared(
            target,
            (encoding, expected),
            (source, replacing, prepare),
            wakeup,
        )
    }

    /// 計画を記憶に持たずに書く仕事を始める（GitHub Issue #130）。計画を作ること（`produce`）も裏のスレッドで行い、
    /// `produce` の第2引数は独立した中止照会で、原本を読む間にも使える。
    /// 歩は一時ファイルに直に書く（`saving::save_streamed`）。画面のスレッドは止まらない。
    ///
    /// # Errors
    ///
    /// スレッドを作れないとき（`SaveFailure::Spawn`）。
    pub fn spawn_streamed<S, R, P>(
        target: PathBuf,
        (encoding, expected): (TextEncoding, SaveTarget),
        (source, replacing, produce): (S, R, P),
        wakeup: Arc<dyn Wakeup>,
    ) -> Result<Self, SaveFailure>
    where
        S: SourceBytes<Failure = ErrorKind> + Send + 'static,
        R: Replacing<Location = Path> + Send + 'static,
        P: FnOnce(&mut dyn PlanSink, &dyn Fn() -> bool) -> Result<CellEdits, SaveFailure>
            + Send
            + 'static,
    {
        Self::spawn_prepared(
            target,
            (encoding, expected),
            (source, replacing, move |_stopped: &dyn Fn() -> bool| {
                Ok(produce)
            }),
            wakeup,
        )
    }

    /// 書込み先を調べたり一時ファイルを作る前に、同じ背景仕事で取消可能な検査を行う。
    /// 検査は成功したときだけ既存の書込みproducerを返す。
    ///
    /// # Errors
    /// スレッドを作れないとき。背景の検査失敗は通常の結果として取り出す。
    pub fn spawn_prepared<S, R, P, F>(
        target: PathBuf,
        (encoding, expected): (TextEncoding, SaveTarget),
        (mut source, replacing, prepare): (S, R, F),
        wakeup: Arc<dyn Wakeup>,
    ) -> Result<Self, SaveFailure>
    where
        S: SourceBytes<Failure = ErrorKind> + Send + 'static,
        R: Replacing<Location = Path> + Send + 'static,
        P: FnOnce(&mut dyn PlanSink, &dyn Fn() -> bool) -> Result<CellEdits, SaveFailure>
            + Send
            + 'static,
        F: FnOnce(&dyn Fn() -> bool) -> Result<P, SaveFailure> + Send + 'static,
    {
        let control = Arc::new(SaveControl::new());
        let watched = Arc::clone(&control);
        let worker = Builder::new()
            .name(String::from(THREAD_NAME))
            .spawn(move || {
                let outcome = checked_prepare(&watched, prepare).and_then(|produce| {
                    prepared_write(
                        (&target, encoding, expected),
                        (&mut source, &replacing),
                        (&watched, Arc::clone(&wakeup)),
                        produce,
                    )
                });
                wakeup.wake();
                outcome
            })
            .map_err(|error| SaveFailure::Spawn(error.kind()))?;
        Ok(Self {
            worker: Some(worker),
            control,
        })
    }

    /// 保存をやめるよう求める（書いている途中なら一時ファイルを消して `SaveFailure::Cancelled`。置き換えの後は効かない）。
    pub fn cancel(&self) {
        self.control.cancel();
    }

    /// ここまでに書いたバイト数（目安・進み具合を出す）。
    #[must_use]
    pub fn written(&self) -> u64 {
        self.control.written()
    }

    /// 終わっていれば結果（1 度だけ）。まだなら `None`。
    pub fn take_result(&mut self) -> Option<Outcome> {
        let finished = self.worker.as_ref().is_some_and(JoinHandle::is_finished);
        if !finished {
            return None;
        }
        self.worker
            .take()
            .map(|worker| delivered(join(worker), &self.control))
    }

    /// 終わるまで待って結果を返す。
    ///
    /// # Errors
    ///
    /// 保存できなかったとき。
    pub fn wait(mut self) -> Outcome {
        let result = self.worker.take().map_or(Err(SaveFailure::Panicked), join);
        delivered(result, &self.control)
    }
}

impl Drop for SaveJob {
    fn drop(&mut self) {
        if let Some(worker) = self.worker.take() {
            // 結果は捨てるが、置き換えが終わるまでは待つ。
            let _finished = join(worker);
        }
    }
}

/// 書き先 `sink` を、進み具合を数えて中止を見る書き先で包み、`produce` に計画を流させる。中止を求められていたら、
/// 計画の結果に依らず中止とする（一時ファイルは消える）。
fn watched_produce<P, T>(
    sink: &mut dyn PlanSink,
    (control, wakeup): (&Arc<SaveControl>, Arc<dyn Wakeup>),
    produce: P,
) -> Result<T, SaveFailure>
where
    P: FnOnce(&mut dyn PlanSink, &dyn Fn() -> bool) -> Result<T, SaveFailure>,
{
    let mut watched = WatchedSink::new(sink, Arc::clone(control), wakeup);
    let planned = produce(&mut watched, &|| control.is_cancelled());
    if control.is_cancelled() {
        return Err(SaveFailure::Cancelled);
    }
    planned
}

fn prepared_write<S, R, P>(
    (target, encoding, expected): (&Path, TextEncoding, SaveTarget),
    (source, replacing): (&mut S, &R),
    (control, wakeup): (&Arc<SaveControl>, Arc<dyn Wakeup>),
    produce: P,
) -> Result<SaveOutput, SaveFailure>
where
    S: SourceBytes<Failure = ErrorKind>,
    R: Replacing<Location = Path>,
    P: FnOnce(&mut dyn PlanSink, &dyn Fn() -> bool) -> Result<CellEdits, SaveFailure>,
{
    let mut prepared = CellEdits::empty();
    let stamp = save_streamed_checked(
        target,
        (encoding, expected),
        (source, replacing),
        (
            |sink: &mut dyn PlanSink| {
                prepared = watched_produce(sink, (control, wakeup), produce)?;
                Ok(())
            },
            &|| control.is_cancelled(),
        ),
    )?;
    Ok(SaveOutput::new(stamp, prepared))
}

/// 検査が警告や失敗を返すときも、検査中に受けた取消を優先する。
fn checked_prepare<P, F>(control: &SaveControl, prepare: F) -> Result<P, SaveFailure>
where
    F: FnOnce(&dyn Fn() -> bool) -> Result<P, SaveFailure>,
{
    if control.is_cancelled() {
        return Err(SaveFailure::Cancelled);
    }
    let result = prepare(&|| control.is_cancelled());
    if control.is_cancelled() {
        return Err(SaveFailure::Cancelled);
    }
    result
}

/// 完了済みでも、まだ受け取っていない確認はEscで取り消す。成功やI/O失敗は書き換えない。
fn delivered(result: Outcome, control: &SaveControl) -> Outcome {
    if control.is_cancelled() && matches!(result, Err(SaveFailure::RoundtripCells { .. })) {
        return Err(SaveFailure::Cancelled);
    }
    result
}

fn join(worker: JoinHandle<Outcome>) -> Outcome {
    worker.join().unwrap_or(Err(SaveFailure::Panicked))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_inspection_stops_during_a_long_text_or_a_sequence_of_copies() {
        let mut text = SavePlan::empty();
        text.text(&"東".repeat(8192));
        text.text("😀");
        let mut copies = SavePlan::empty();
        for offset in [9, 7, 5, 3, 1] {
            copies.copy(offset, 1);
        }
        for plan in [text, copies] {
            let calls = core::cell::Cell::new(0_usize);
            let result = encodable(&plan, TextEncoding::ShiftJis, &|| {
                calls.set(calls.get() + 1);
                calls.get() >= 3
            });
            assert_eq!(result, Err(SaveFailure::Cancelled));
            assert_eq!(calls.get(), 3);
        }
    }

    fn finished_job(outcome: Outcome) -> SaveJob {
        let worker = std::thread::spawn(move || outcome);
        while !worker.is_finished() {
            std::thread::yield_now();
        }
        SaveJob {
            worker: Some(worker),
            control: Arc::new(SaveControl::new()),
        }
    }

    #[test]
    fn cancellation_after_completion_discards_only_an_undelivered_warning() {
        for poll in [false, true] {
            let warning = SaveFailure::RoundtripCells {
                count: 1,
                row: 0,
                column: 0,
            };
            let mut job = finished_job(Err(warning));
            job.cancel();
            let result = if poll {
                job.take_result().unwrap()
            } else {
                job.wait()
            };
            assert_eq!(result.unwrap_err(), SaveFailure::Cancelled);
        }
        let stamp = nene_ledger_application::file_stamp::FileStamp::new(4, None, None);
        let saved = finished_job(Ok(SaveOutput::new(stamp, CellEdits::empty())));
        saved.cancel();
        assert_eq!(saved.wait().unwrap().stamp(), stamp);
        let failed = finished_job(Err(SaveFailure::Write(ErrorKind::PermissionDenied)));
        failed.cancel();
        assert_eq!(
            failed.wait().unwrap_err(),
            SaveFailure::Write(ErrorKind::PermissionDenied)
        );
    }
}
