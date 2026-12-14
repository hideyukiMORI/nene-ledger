//! 進んでいる検索（ADR 0030 の決定 1・4）。

use crate::find_pass::FindPass;
use crate::find_scope::FindScope;
use crate::search_stamp::SearchStamp;
use alloc::sync::Arc;

/// 進んでいる検索。探す問い（`scope`）と向き、始めたセル（行の並びの位置・表示の列）、反対の端から続けているか、
/// 裏で探している 1 回分（合成ルートが取りに来るまで `pending`）、進み具合。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FindRun {
    scope: Arc<FindScope>,
    stamp: SearchStamp,
    forward: bool,
    start: (u64, usize),
    wrapped: bool,
    remaining: u64,
    cycle: Option<((u64, usize), u64)>,
    pending: Option<FindPass>,
    progress: Option<(u64, u64)>,
}

impl FindRun {
    /// `start` のセルから `forward` の向きに `scope` を探し始める。
    pub(crate) fn new(
        scope: FindScope,
        forward: bool,
        start: (u64, usize),
        stamp: SearchStamp,
    ) -> Self {
        Self {
            scope: Arc::new(scope),
            stamp,
            forward,
            start,
            wrapped: false,
            remaining: 0,
            cycle: None,
            pending: None,
            progress: None,
        }
    }

    pub(crate) const fn stamp(&self) -> SearchStamp {
        self.stamp
    }

    pub(crate) const fn scope(&self) -> &Arc<FindScope> {
        &self.scope
    }

    pub(crate) const fn forward(&self) -> bool {
        self.forward
    }

    pub(crate) const fn start(&self) -> (u64, usize) {
        self.start
    }

    pub(crate) const fn wrapped(&self) -> bool {
        self.wrapped
    }

    pub(crate) fn repeat(&mut self, n: u64) {
        self.remaining = n.saturating_sub(1);
    }
    pub(crate) fn repeats(&self) -> bool {
        self.remaining > 0
    }

    /// 回数を付けた検索。最初の一致に戻ったら一周分の件数で残りを縮める。
    pub(crate) fn another(&mut self, at: (u64, usize), stamp: SearchStamp) -> bool {
        let (first, initial) = *self.cycle.get_or_insert((at, self.remaining));
        if first == at && initial > self.remaining {
            self.remaining %= initial.saturating_sub(self.remaining).max(1);
        }
        if self.remaining == 0 {
            return false;
        }
        self.remaining = self.remaining.saturating_sub(1);
        self.start = at;
        self.stamp = stamp;
        self.wrapped = false;
        self.progress = None;
        true
    }

    /// 反対の端から続ける。
    pub(crate) fn wrap(&mut self) {
        self.wrapped = true;
        self.progress = None;
    }

    /// 裏で探す 1 回分を置く。
    pub(crate) fn set_pending(&mut self, pass: FindPass) {
        self.pending = Some(pass);
    }

    /// 裏で探す 1 回分を取り出す（合成ルートが裏の仕事を始める）。
    pub(crate) fn take_pending(&mut self) -> Option<FindPass> {
        self.pending.take()
    }

    /// 進み具合（読んだレコードの数・読む見込み）。
    pub(crate) fn set_progress(&mut self, done: u64, total: u64) {
        self.progress = Some((done, total));
    }

    pub(crate) const fn progress(&self) -> Option<(u64, u64)> {
        self.progress
    }
}
