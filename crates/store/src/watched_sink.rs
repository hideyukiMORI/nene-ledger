//! 進み具合を数え、中止を見る書き先（SAVE-02）。

use std::sync::Arc;

use nene_ledger_application::wakeup::Wakeup;
use nene_ledger_core::plan_sink::PlanSink;

use crate::save_control::SaveControl;

/// 大きな写す区間を分ける大きさ。分けるごとに中止を見て、画面を起こす（進み具合を描き直させる）。
const PIECE: u64 = 16 << 20;

/// 書き先 `inner` に歩を渡しながら、書いたバイト数を数え、中止を求められたら以後の歩を捨てる。
pub(crate) struct WatchedSink<'inner> {
    inner: &'inner mut dyn PlanSink,
    control: Arc<SaveControl>,
    wakeup: Arc<dyn Wakeup>,
    since_wake: u64,
}

impl<'inner> WatchedSink<'inner> {
    pub(crate) fn new(
        inner: &'inner mut dyn PlanSink,
        control: Arc<SaveControl>,
        wakeup: Arc<dyn Wakeup>,
    ) -> Self {
        Self {
            inner,
            control,
            wakeup,
            since_wake: 0,
        }
    }

    /// `bytes` を書いたと数え、[`PIECE`] ごとに画面を起こす。
    fn count(&mut self, bytes: u64) {
        self.control.add(bytes);
        self.since_wake = self.since_wake.saturating_add(bytes);
        if self.since_wake >= PIECE {
            self.since_wake = 0;
            self.wakeup.wake();
        }
    }
}

impl PlanSink for WatchedSink<'_> {
    fn copy(&mut self, mut offset: u64, mut length: u64) {
        while length > 0 && !self.stopped() {
            let piece = length.min(PIECE);
            self.inner.copy(offset, piece);
            self.count(piece);
            offset = offset.saturating_add(piece);
            length = length.saturating_sub(piece);
        }
    }

    fn text(&mut self, text: &str) {
        for part in nene_ledger_core::text_chunks::chunks(text) {
            if self.stopped() {
                return;
            }
            self.inner.text(part);
            self.count(u64::try_from(part.len()).unwrap_or(u64::MAX));
        }
    }

    fn stopped(&self) -> bool {
        self.control.is_cancelled() || self.inner.stopped()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Quiet;
    impl Wakeup for Quiet {
        fn wake(&self) {}
    }

    struct Capturing {
        text: String,
        control: Arc<SaveControl>,
        cancel: bool,
        stop: bool,
    }
    impl PlanSink for Capturing {
        fn copy(&mut self, _offset: u64, _length: u64) {}
        fn text(&mut self, text: &str) {
            self.text.push_str(text);
            if self.cancel {
                self.control.cancel();
            }
        }
        fn stopped(&self) -> bool {
            self.stop && !self.text.is_empty()
        }
    }

    #[test]
    fn text_chunks_keep_multibyte_values_and_stop_after_failure_or_cancellation() {
        let value = format!("{}漢😀end", "a".repeat(16 * 1024 - 1)).repeat(4);
        for (cancel, stop) in [(false, false), (true, false), (false, true)] {
            let control = Arc::new(SaveControl::new());
            let mut inner = Capturing {
                text: String::new(),
                control: Arc::clone(&control),
                cancel,
                stop,
            };
            let mut sink = WatchedSink::new(&mut inner, Arc::clone(&control), Arc::new(Quiet));
            sink.text(&value);
            if cancel || stop {
                assert_eq!(inner.text.len(), 16 * 1024 - 1);
                assert!(value.starts_with(&inner.text));
            } else {
                assert_eq!(inner.text, value);
            }
            assert_eq!(control.written(), u64::try_from(inner.text.len()).unwrap());
            assert_eq!(control.is_cancelled(), cancel);
        }
    }
}
