//! カーソルの枠が前のセルから今のセルへ動いている途中（ADR 0045）。

use crate::cell_position::CellPosition;

/// 動きの時間の既定（ミリ秒）。
pub const FOCUS_TIME: u32 = 120;
/// 動きの時間の下限（ミリ秒）。
pub const MIN_FOCUS_TIME: u32 = 40;
/// 動きの時間の上限（ミリ秒）。
pub const MAX_FOCUS_TIME: u32 = 300;

/// カーソルの枠が、前のセル `from` から今のカーソルのセルへ動いている途中。経った時間は UI が時計の口で測って渡す
/// （ここは時刻を読まない・ARC-007）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FocusMotion {
    from: CellPosition,
    elapsed: u32,
    duration: u32,
}

impl FocusMotion {
    /// `from` から `duration` ミリ秒で動き始める。
    pub(crate) fn new(from: CellPosition, duration: u32) -> Self {
        Self {
            from,
            elapsed: 0,
            duration,
        }
    }

    /// 動き始めたセル。
    pub(crate) fn from(self) -> CellPosition {
        self.from
    }

    /// 経った時間（ミリ秒）。
    pub(crate) fn elapsed(self) -> u32 {
        self.elapsed
    }

    /// 動きの時間（ミリ秒）。
    pub(crate) fn duration(self) -> u32 {
        self.duration
    }

    /// `elapsed` ミリ秒が経った途中。着いていれば `None`。
    pub(crate) fn at(self, elapsed: u64) -> Option<Self> {
        let elapsed = u32::try_from(elapsed).unwrap_or(u32::MAX);
        (elapsed < self.duration).then_some(Self { elapsed, ..self })
    }
}
