//! カーソルの枠の動きを、時計に合わせて進める（ADR 0045）。

use nene_ledger_application::document::Document;
use nene_ledger_application::motion_clock::MotionClock;
use nene_ledger_application::ticker::Ticker;

/// カーソルの枠の動きを進める道具。動いている間だけ画面のスレッドを起こす時計 `frames` と、経った時間を測る時計 `clock`。
#[derive(Debug)]
pub(crate) struct FocusFollow {
    frames: Box<dyn Ticker>,
    clock: Box<dyn MotionClock>,
}

impl FocusFollow {
    /// 起こす時計 `frames` と、測る時計 `clock`。
    pub(crate) fn new(frames: Box<dyn Ticker>, clock: Box<dyn MotionClock>) -> Self {
        Self { frames, clock }
    }

    /// X11 の道具。描く刻みはアダプタのスレッドが `wakeup` で起こし、経った時間はアダプタの時計で測る。
    ///
    /// # Errors
    ///
    /// 刻みのスレッドを作れないとき。
    #[cfg(not(windows))]
    pub(crate) fn spawn(
        wakeup: std::sync::Arc<dyn nene_ledger_application::wakeup::Wakeup>,
    ) -> std::io::Result<Self> {
        use nene_ledger_adapters_x11::stopwatch::Stopwatch;
        use nene_ledger_adapters_x11::thread_ticker::ThreadTicker;
        let frames = ThreadTicker::spawn_frames(wakeup)?;
        Ok(Self::new(Box::new(frames), Box::new(Stopwatch::stopped())))
    }

    /// Windows の道具。描く刻みは窓のタイマー `frames`、経った時間はアダプタの時計で測る。
    #[cfg(windows)]
    pub(crate) fn on_timer(frames: Box<dyn Ticker>) -> Self {
        use nene_ledger_adapters_windows::stopwatch::Stopwatch;
        Self::new(frames, Box::new(Stopwatch::stopped()))
    }

    /// 操作の後に呼ぶ。枠が動き始めていれば測り始めて、描く刻みを起こす。OS が動きを止める設定なら、動きをやめる。
    pub(crate) fn started(&self, document: &mut Document) {
        if !document.focus_started() {
            return;
        }
        if self.clock.begin() {
            self.frames.start();
        } else {
            document.stop_focus();
        }
    }

    /// 起こされたときに呼ぶ。経った時間を渡し、枠が着いていれば刻みを止める。
    pub(crate) fn woke(&self, document: &mut Document) {
        if document.focus_moving() {
            document.focus_elapsed(self.clock.elapsed());
        }
        if !document.focus_moving() {
            self.frames.stop();
        }
    }
}
