//! 分割中の窓が持つもう一方の表示（ADR 0050）。

use crate::divider_pointer::DividerPointer;
use crate::other_pane::OtherPane;
use nene_ledger_application::window_view::WindowView;
use nene_ledger_core::pane_ratio::PaneRatio;
use nene_ledger_core::pane_split::PaneSplit;
use nene_ledger_core::pixel_rect::PixelRect;

/// 操作中の表は Viewer が保持し、隣に表示する範囲をここに置く。
#[derive(Debug)]
pub(crate) struct PanePair {
    pub split: PaneSplit,
    pub other: OtherPane,
    pub second: bool,
    pub sync: bool,
    // 内容の版と、同期時に最後に追従した位置。
    pub rendered: Option<(u64, u64, usize)>,
    pub close_window: bool,
    /// 先の表の割合。窓の大きさが変わっても保つ（GitHub #1425）。
    pub ratio: PaneRatio,
    /// 指と区切りの関係。
    pub divider: DividerPointer,
}

impl PanePair {
    /// 操作中、区切り、隣の順で返す。
    pub(crate) fn views(&self, window: WindowView) -> (WindowView, PixelRect, WindowView) {
        let (first, gap, second) = window.split(self.split, self.ratio);
        let (active, other) = if self.second {
            (second, first)
        } else {
            (first, second)
        };
        (
            active.with_pane_state(true, self.sync),
            gap,
            other.with_pane_state(false, self.sync),
        )
    }

    /// ドラッグ中の操作。指を動かせば割合を変え、離せば終え、Esc なら始める前に戻す。
    /// 押している間の他の操作は区切りを離すまで捨てる。配置が変わったなら `true`。
    pub(crate) fn drag(
        &mut self,
        intent: nene_ledger_application::intent::Intent,
        window: WindowView,
    ) -> bool {
        use nene_ledger_application::intent::Intent;
        let DividerPointer::Dragging(before) = self.divider else {
            return false;
        };
        let next = if let Intent::Drag { at } = intent {
            window.split_ratio_at(self.split, at)
        } else if matches!(intent, Intent::Release) {
            self.divider = DividerPointer::Over;
            return true;
        } else if matches!(intent, Intent::Cancel) {
            self.divider = DividerPointer::Over;
            before
        } else {
            return false;
        };
        let moved = next != self.ratio;
        self.ratio = next;
        moved
    }

    /// 区切りの見え方。
    pub(crate) fn divider_state(&self) -> nene_ledger_application::pane_divider::DividerState {
        use nene_ledger_application::pane_divider::DividerState;
        match self.divider {
            DividerPointer::Away => DividerState::Rest,
            DividerPointer::Over => DividerState::Hover,
            DividerPointer::Dragging(_) => DividerState::Drag,
        }
    }

    /// 区切りの上で出す矢印。
    pub(crate) fn resize_shape(&self) -> nene_ledger_application::pointer_shape::PointerShape {
        use nene_ledger_application::pointer_shape::PointerShape;
        match self.split {
            PaneSplit::SideBySide => PointerShape::ColumnResize,
            PaneSplit::Stacked => PointerShape::RowResize,
        }
    }
}
