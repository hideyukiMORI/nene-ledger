//! 分割中の窓が持つもう一方の表示（ADR 0050）。

use crate::other_pane::OtherPane;
use nene_ledger_application::window_view::WindowView;
use nene_ledger_core::pane_split::PaneSplit;
use nene_ledger_core::pixel_rect::PixelRect;

/// 操作中の表は Viewer が保持し、隣に表示する範囲をここに置く。
#[derive(Debug)]
pub(crate) struct PanePair {
    pub(crate) split: PaneSplit,
    pub(crate) other: OtherPane,
    pub(crate) second: bool,
    pub(crate) sync: bool,
    pub(crate) dirty: bool,
    pub(crate) close_window: bool,
}

impl PanePair {
    /// 操作中、区切り、隣の順で返す。
    pub(crate) fn views(&self, window: WindowView) -> (WindowView, PixelRect, WindowView) {
        let (first, gap, second) = window.split(self.split);
        if self.second {
            (second, gap, first)
        } else {
            (first, gap, second)
        }
    }
}
