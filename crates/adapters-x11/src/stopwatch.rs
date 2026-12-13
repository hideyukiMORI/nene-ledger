//! 画面の動きの時間を測る時計（`MotionClock` の実装・ADR 0045）。

use std::cell::Cell;
use std::time::Instant;

use nene_ledger_application::motion_clock::MotionClock;

/// 測り始めてからの時間を、単調な時計（`Instant`）で測る（ARC-007 が時刻を読んでよいとするアダプタ）。画面のスレッドだけが
/// 使う。X11 には動きを止める共通の設定が無いので、いつも動きを見せてよいと答える。
#[derive(Debug)]
pub struct Stopwatch {
    started: Cell<Option<Instant>>,
}

impl Stopwatch {
    /// まだ測り始めていない時計。
    #[must_use]
    pub fn stopped() -> Self {
        Self {
            started: Cell::new(None),
        }
    }
}

impl MotionClock for Stopwatch {
    fn begin(&self) -> bool {
        self.started.set(Some(Instant::now()));
        true
    }

    fn elapsed(&self) -> u64 {
        self.started.get().map_or(0, |started| {
            u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 測り始める前は 0（時刻を読まない）。
    #[test]
    fn nothing_has_elapsed_before_it_begins() {
        assert_eq!(Stopwatch::stopped().elapsed(), 0);
    }
}
