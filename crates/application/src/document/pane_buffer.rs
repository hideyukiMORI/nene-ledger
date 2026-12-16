//! 同じ表を分割したときに片側ごとに保持する表示状態（ADR 0050）。

use crate::cell_editor::CellEditor;
use crate::cell_position::CellPosition;
use crate::cut_record::CutRecord;
use crate::focus_track::FocusTrack;
use crate::hover_target::HoverTarget;
use crate::notice::Notice;
use crate::pointer_hold::PointerHold;
use crate::selection::Selection;
use crate::selection_totals::SelectionTotals;
use crate::table_view::TableView;
use crate::window_view::WindowView;
use alloc::vec::Vec;

/// 画面に読み込んだ行と操作位置。原本、編集、履歴、投影は Document に一つだけ置く。
#[derive(Debug)]
pub struct PaneBuffer {
    view: TableView,
    first_column: usize,
    selection: Selection,
    others: Vec<Selection>,
    cuts: Vec<CutRecord>,
    totals: SelectionTotals,
    detail_scroll: Option<(CellPosition, usize)>,
    hovered: Option<HoverTarget>,
    hold: Option<PointerHold>,
    editor: Option<CellEditor>,
    focus: FocusTrack,
    window: Option<WindowView>,
    notice: Option<Notice>,
    record_reread: bool,
}

impl PaneBuffer {
    /// 分割時に今見えている行と選択を出発点にする。編集中の入力は複製しない。
    #[must_use]
    pub(super) fn capture(doc: &super::Document) -> Self {
        Self {
            view: doc.view.clone(),
            first_column: doc.first_column,
            selection: doc.selection,
            others: doc.others.clone(),
            cuts: doc.cuts.clone(),
            totals: SelectionTotals::Hidden,
            detail_scroll: doc.detail_scroll,
            hovered: None,
            hold: None,
            editor: None,
            focus: FocusTrack::still(),
            window: None,
            notice: None,
            record_reread: false,
        }
    }

    /// 同じ原本の別領域と表示状態だけを交換する。再描画時は描き終えてから元に戻す。
    pub(super) fn exchange_pane(doc: &mut super::Document, other: &mut PaneBuffer) {
        use core::mem::swap;
        swap(&mut doc.view, &mut other.view);
        swap(&mut doc.first_column, &mut other.first_column);
        swap(&mut doc.selection, &mut other.selection);
        swap(&mut doc.others, &mut other.others);
        swap(&mut doc.cuts, &mut other.cuts);
        swap(&mut doc.totals, &mut other.totals);
        swap(&mut doc.detail_scroll, &mut other.detail_scroll);
        swap(&mut doc.hovered, &mut other.hovered);
        swap(&mut doc.hold, &mut other.hold);
        swap(&mut doc.editor, &mut other.editor);
        swap(&mut doc.focus, &mut other.focus);
        swap(&mut doc.window, &mut other.window);
        swap(&mut doc.notice, &mut other.notice);
        swap(&mut doc.record_reread, &mut other.record_reread);
    }
}
