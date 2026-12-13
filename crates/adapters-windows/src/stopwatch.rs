//! 画面の動きの時間を測る時計（`MotionClock` の実装・ADR 0045）。

use std::cell::Cell;
use std::time::Instant;

use nene_ledger_application::motion_clock::MotionClock;
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};
use windows::core::BOOL;

/// 測り始めてからの時間を、単調な時計（`Instant`）で測る（ARC-007 が時刻を読んでよいとするアダプタ）。画面のスレッドだけが
/// 使う。Windows の設定の「アニメーション効果」がオフなら、動きを見せない。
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
        if !client_area_animation() {
            return false;
        }
        self.started.set(Some(Instant::now()));
        true
    }

    fn elapsed(&self) -> u64 {
        self.started.get().map_or(0, |started| {
            u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
        })
    }
}

/// 窓の中の動きを見せてよいか（設定の「アニメーション効果」・`SPI_GETCLIENTAREAANIMATION`）。読めなければ見せる。
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 の SystemParametersInfoW を呼ぶ（ADR 0002 の 4）"
)]
fn client_area_animation() -> bool {
    let mut enabled = BOOL(1);
    // SAFETY: SPI_GETCLIENTAREAANIMATION は pvParam の BOOL に書くだけ。enabled はこの関数の局所で、呼び出しの間は生きている。
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(core::ptr::from_mut(&mut enabled).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    read.is_err() || enabled.as_bool()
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
