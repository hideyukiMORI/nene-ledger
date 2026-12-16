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
    pub(crate) view: TableView,
    pub(crate) first_column: usize,
    pub(crate) selection: Selection,
    pub(crate) others: Vec<Selection>,
    pub(crate) cuts: Vec<CutRecord>,
    pub(crate) totals: SelectionTotals,
    pub(crate) detail_scroll: Option<(CellPosition, usize)>,
    pub(crate) hovered: Option<HoverTarget>,
    pub(crate) hold: Option<PointerHold>,
    pub(crate) editor: Option<CellEditor>,
    pub(crate) focus: FocusTrack,
    pub(crate) window: Option<WindowView>,
    pub(crate) notice: Option<Notice>,
    pub(crate) record_reread: bool,
}
