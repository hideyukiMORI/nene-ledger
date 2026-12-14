//! カーソルの移動履歴。枠の動き（ADR 0045）と連続入力の起点は独立に記録する。

use crate::cell_position::CellPosition;
use crate::focus_motion::FocusMotion;

/// カーソルの枠の動きの状態。設定の時間、途中の動き、動き始めたことを合成ルートへ伝える印を持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FocusTrack {
    /// 動きの時間（ミリ秒）。見せない設定なら `None`。
    time: Option<u32>,
    /// 途中の動き。動いていなければ `None`。
    motion: Option<FocusMotion>,
    /// 動き始めたことを、合成ルートがまだ受け取っていない（時計を測り始めさせる）。
    fresh: bool,
    /// 同じ行で横に入力中の起点と、直近の Tab 移動先。枠の動きの設定とは独立。
    entry: Option<(usize, CellPosition)>,
}

impl FocusTrack {
    /// 動きを見せない状態。
    pub(crate) fn still() -> Self {
        Self {
            time: None,
            motion: None,
            fresh: false,
            entry: None,
        }
    }

    pub(crate) fn end_entry(&mut self) {
        self.entry = None;
    }

    pub(crate) fn entry_column(&self, at: CellPosition) -> Option<usize> {
        let (column, last) = self.entry?;
        (at == last).then_some(column)
    }

    /// 実際に横へ進んだときだけ起点を作る。Shift+Tab だけでは開始しない。
    pub(crate) fn tabbed(&mut self, from: CellPosition, to: CellPosition) {
        let start = self
            .entry_column(from)
            .or_else(|| (to.column() > from.column()).then_some(from.column()));
        self.entry = start
            .filter(|&column| from.body() == to.body() && to.column() > column)
            .map(|column| (column, to));
    }

    /// 動きの時間を決める（`None` は見せない）。見せなくするなら、途中の動きもやめる。
    pub(crate) fn set_time(&mut self, time: Option<u32>) {
        self.time = time;
        if time.is_none() {
            self.stop();
        }
    }

    /// 途中の動き。
    pub(crate) fn motion(self) -> Option<FocusMotion> {
        self.motion
    }

    /// 前に尋ねてから動き始めたか（1 度だけ `true`）。
    pub(crate) fn take_started(&mut self) -> bool {
        core::mem::take(&mut self.fresh)
    }

    /// 動き始めてから `elapsed` ミリ秒が経った。動きの時間を過ぎていれば動きを終える。
    pub(crate) fn elapsed(&mut self, elapsed: u64) {
        self.motion = self.motion.and_then(|motion| motion.at(elapsed));
    }

    /// 動きをやめる（着いた形で描く）。
    pub(crate) fn stop(&mut self) {
        self.motion = None;
        self.fresh = false;
    }

    /// 操作の前に 1 つだけ選んでいたセル `before` と、後に 1 つだけ選んでいるセル `after`（範囲なら `None`）から、枠を
    /// 動かし始めるかを決める。別のセルへ動いていて `movable`（セルを編集していない）なら動かし始める。範囲を選んだ
    /// ときと、範囲から戻ったときは動きをやめる。変わっていなければ、途中の動きを続ける。
    pub(crate) fn follow(
        &mut self,
        before: Option<CellPosition>,
        after: Option<CellPosition>,
        movable: bool,
    ) {
        let Some(duration) = self.time else {
            return;
        };
        if before == after {
            return;
        }
        match before.zip(after) {
            Some((from, _)) if movable => {
                self.motion = Some(FocusMotion::new(from, duration));
                self.fresh = true;
            }
            Some(_) | None => self.stop(),
        }
    }
}
