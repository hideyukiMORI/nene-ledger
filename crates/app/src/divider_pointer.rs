//! 指と2ペインの区切りの関係（GitHub #1425）。

use nene_ledger_core::pane_ratio::PaneRatio;

/// 指と区切りの関係（GitHub #1425）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DividerPointer {
    /// 区切りの外。
    Away,
    /// 区切りに乗っている。
    Over,
    /// ドラッグ中。始める前の割合を持つ（Esc で戻す）。
    Dragging(PaneRatio),
}
