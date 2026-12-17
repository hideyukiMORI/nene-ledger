//! 表（固定した見出しの行と本体の見えている行）を描画命令に変える。

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::ops::Range;

use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::char_advances::CharAdvances;
use nene_ledger_core::color::Color;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::draw_command::DrawCommand;
use nene_ledger_core::find_query::FindQuery;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::palette::Palette;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::pixel_size::PixelSize;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::table_layout::TableLayout;
use nene_ledger_core::text_role::TextRole;

use crate::cell_display::{
    fitted, fitted_measured, fitted_spans, mark_spans, shown_spans, single_line,
};
use crate::cell_mark::CellMark;
use crate::cell_position::CellPosition;
use crate::cut_record::CutRecord;
use crate::editing_cell::EditingCell;
use crate::focus_motion::FocusMotion;
use crate::ranges::Ranges;
use crate::row_style::RowStyle;
use crate::selection::Selection;
use crate::table_view::TableView;
use crate::view_row::ViewRow;

/// 1 枚の画面の描画命令を、描く順に積む。
#[derive(Debug)]
pub(crate) struct FramePainter<'view> {
    layout: &'view TableLayout,
    metrics: GlyphMetrics,
    palette: Palette,
    size: PixelSize,
    selection: Option<Ranges<'view>>,
    cut: Option<Selection>,
    /// 枠のドラッグで落とす先の範囲（外周を実線で囲う・EDIT-17・GitHub Issue #498）。
    drop: Option<Selection>,
    order: &'view [usize],
    projection: Option<&'view crate::query_results::QueryResults>,
    revision: u64,
    hovered: Option<crate::hover_target::HoverTarget>,
    column_ids: &'view [ColumnId],
    edits: Option<&'view CellEdits>,
    editing: Option<&'view EditingCell>,
    /// UI が測った字の送り幅（編集の欄のカーソルの棒と選択の地を置く・測る前は `None` で等幅とみなす・GitHub Issue #505）。
    advances: Option<&'view CharAdvances>,
    /// 欄として描くのが見出しのセルなら、その所（上に固定した行の番目・表示の列・EDIT-04・GitHub Issue #496）。
    /// `None` なら、欄はカーソルのセル。
    renaming: Option<(usize, usize)>,
    found: Option<&'view FindQuery>,
    /// 当たりの印を付ける表示の列（検索と置換を列に限ったとき・GitHub Issue #411）。`None` なら全部の列。
    found_within: Option<Range<usize>>,
    /// 当たりの印を付ける本体の行（最初と最後・検索と置換を範囲に限ったとき・GitHub Issue #513）。`None` なら全部の行。
    found_rows: Option<(u64, u64)>,
    /// 本体の行が持つはずのセルの数（見出しの行のセルの数・GitHub Issue #317）。
    expected: Option<usize>,
    cut_records: &'view [CutRecord],
    /// 選んだ行の帯を描くか。列全体を選んだときは、どの行も選んだ行なので帯を描かない（表が一面に染まり、どの列を
    /// 選んだか分からなくなる・GitHub Issue #325）。
    row_bands: bool,
    /// カーソルの枠の太さ（操作していない表では細い・GitHub #1438）。
    cursor_line: u32,
    /// 編集中のセルを右へ広げて描いたなら、その欄（カーソルの枠をその外周に描く・GitHub Issue #321）。
    editing_wide: Option<PixelRect>,
    /// 固定した見出しの行の位置（これより上の本体の行は前書き・OPEN-11）。
    header_line: Option<u64>,
    /// 今描いている行が前書きか（字を薄くする・GitHub Issue #273）。
    preamble: bool,
    /// カーソルの枠の動きの途中（ADR 0045）。
    motion: Option<FocusMotion>,
    /// 動きの途中の枠（窓の画素）。描き始めに `motion` から決める。
    focus: Option<PixelRect>,
    /// 行番号の欄に出す跳び先の印（表示順の行と印・ADR 0044）。
    row_labels: Vec<(u64, String)>,
    /// 列の見出しに出す跳び先の印（表示の列と印・ADR 0044）。
    column_labels: Vec<(usize, String)>,
    commands: Vec<DrawCommand>,
    overlays: Vec<DrawCommand>,
}

/// カーソルの枠の太さ（画素・100% のとき）。
const CURSOR_LINE: u32 = 2;
/// 操作していない表のカーソルの枠の太さ（画素・100% のとき・GitHub #1438）。
const REST_CURSOR_LINE: u32 = 1;
/// 書き換えたセルの左の端の帯の幅（画素・100% のとき・GitHub Issue #323・#331）。
const EDITED_MARK: u32 = 3;
/// 列の数が見出しと違う行の番号の左の帯の幅（画素・100% のとき・GitHub Issue #317）。
const RAGGED_BAR: u32 = 3;
/// 選んだ範囲の外周の枠の太さ（画素・100% のとき）。
const SELECTION_LINE: u32 = 1;
/// 切り取りの点線の枠の太さ（画素・100% のとき・ADR 0029 の決定 5）。
const CUT_LINE: u32 = 2;
/// 切り取りの点線の 1 つの長さと間（画素・100% のとき）。
const CUT_DASH: u32 = 4;
/// 左に固定した列と横に動く列の境の線の太さ（画素・100% のとき・VIEW-01）。
const FROZEN_LINE: u32 = 2;
/// 列の見出しに重ねる跳び先の札の、いちばん狭い幅（画素・100% のとき・列のメニューの矢印と同じ・ADR 0044）。
const BADGE_WIDTH: u32 = 28;
/// 編集の欄のカーソルの棒の太さ（論理の画素）。
const CARET_WIDTH: u32 = 2;
/// 印を付けるセルの値の長さの上限（バイト）。これより長い値は描くたびに照らさない（GitHub Issue #189）。
const FOUND_LIMIT: usize = 64 * 1024;
/// 確定前の文字列の下線の太さ（論理の画素）。
const UNDERLINE: u32 = 1;

impl<'view> FramePainter<'view> {
    /// 配置・字の寸法・色・窓の大きさから始める。
    pub(crate) fn new(
        layout: &'view TableLayout,
        metrics: GlyphMetrics,
        palette: Palette,
        size: PixelSize,
    ) -> Self {
        Self {
            layout,
            metrics,
            palette,
            size,
            selection: None,
            cut: None,
            order: &[],
            projection: None,
            revision: 0,
            hovered: None,
            column_ids: &[],
            edits: None,
            editing: None,
            advances: None,
            renaming: None,
            drop: None,
            found: None,
            found_within: None,
            found_rows: None,
            expected: None,
            cut_records: &[],
            editing_wide: None,
            row_bands: true,
            cursor_line: CURSOR_LINE,
            header_line: None,
            preamble: false,
            motion: None,
            focus: None,
            row_labels: Vec::new(),
            column_labels: Vec::new(),
            commands: Vec::new(),
            overlays: Vec::new(),
        }
    }

    /// 1 つの範囲の選択を描く（選んだセルの背景とカーソルの枠）。
    #[cfg(test)]
    pub(crate) fn with_selection(self, selection: Selection) -> Self {
        self.with_ranges(Ranges::new(selection, &[]))
    }

    /// 列の表示の順 `order`（表示の位置 → 元の列）で描く（入れ替えは表示だけ・Issue #49）。
    /// 切り取った範囲 `cut`（点線の枠で示す・無ければ `None`）。
    pub(crate) fn with_cut(self, cut: Option<Selection>) -> Self {
        Self { cut, ..self }
    }

    /// 枠のドラッグで落とす先の範囲 `drop` の外周を、実線で囲う（EDIT-17）。
    pub(crate) fn with_drop(self, drop: Option<Selection>) -> Self {
        Self { drop, ..self }
    }

    /// 操作していない表（`resting`）では、カーソルの枠を細くする。色の差が小さい配色でも太さで見分ける（GitHub #1438）。
    pub(crate) fn at_rest(self, resting: bool) -> Self {
        Self {
            cursor_line: if resting {
                REST_CURSOR_LINE
            } else {
                CURSOR_LINE
            },
            ..self
        }
    }

    /// カーソルの枠の動きの途中を描く（動いていなければ `None`・ADR 0045）。
    pub(crate) fn with_focus(self, motion: Option<FocusMotion>) -> Self {
        Self { motion, ..self }
    }

    /// 跳び先の印を、行番号の欄と列の見出しに描く（イージーモーション・ADR 0044）。
    pub(crate) fn with_easy(self, easy: Option<&crate::easy_motion::EasyMotion>) -> Self {
        Self {
            row_labels: easy
                .map(crate::easy_motion::EasyMotion::row_labels)
                .unwrap_or_default(),
            column_labels: easy
                .map(crate::easy_motion::EasyMotion::column_labels)
                .unwrap_or_default(),
            ..self
        }
    }

    pub(crate) fn with_order(self, order: &'view [usize]) -> Self {
        Self { order, ..self }
    }

    /// 表の列の同一性（表の列の順・列を足し消しした表・ADR 0027）。書き換えをこの同一性で引く。空なら原本の列の順。
    pub(crate) fn with_column_ids(self, column_ids: &'view [ColumnId]) -> Self {
        Self { column_ids, ..self }
    }

    /// 選んだ範囲の並びを描く（範囲ごとの背景と外周の枠・今の範囲のカーソルの枠）。
    /// 書き換えたセル（ADR 0024 の層 2）を、原本の値の代わりに描く。
    pub(crate) fn with_edits(self, edits: &'view CellEdits) -> Self {
        Self {
            edits: Some(edits),
            ..self
        }
    }

    /// カーソルのセルを、編集の欄として描く（ADR 0026）。
    pub(crate) fn with_editing(self, editing: Option<&'view EditingCell>) -> Self {
        Self { editing, ..self }
    }

    /// 編集の欄の字の位置を、UI が測った字の送り幅 `advances` で決める（`None` なら等幅とみなす）。
    pub(crate) fn with_advances(self, advances: Option<&'view CharAdvances>) -> Self {
        Self { advances, ..self }
    }

    /// 編集の欄を、カーソルのセルでなく見出しのセル（上に固定した行の番目・表示の列）に描く（EDIT-04）。
    pub(crate) fn with_renaming(self, renaming: Option<(usize, usize)>) -> Self {
        Self { renaming, ..self }
    }

    /// 問い `found` に当たる本体のセルと字に印を付ける（検索と置換の欄が開いている間・GitHub Issue #189）。
    /// 選んだ行の帯を描くか（列全体を選んだときは描かない・GitHub Issue #325）。
    pub(crate) fn with_row_bands(self, row_bands: bool) -> Self {
        Self { row_bands, ..self }
    }

    /// 本体の行が持つはずのセルの数（見出しの行のセルの数）。違う行の番号に注意の印を付ける（GitHub Issue #317）。
    pub(crate) fn with_expected(self, expected: Option<usize>) -> Self {
        Self { expected, ..self }
    }

    /// 表示用に切り詰めた行。部分の幅で不一致や欠損を断定しない。
    pub(crate) fn with_cut_records(self, cut_records: &'view [CutRecord]) -> Self {
        Self {
            cut_records,
            ..self
        }
    }

    fn row_is_cut(&self, row: &ViewRow) -> bool {
        self.cut_records
            .iter()
            .any(|cut| cut.record() == row.line())
    }

    pub(crate) fn with_found(self, found: Option<&'view FindQuery>) -> Self {
        Self { found, ..self }
    }

    /// 当たりの印を表示の列 `within` に限る（照らす列と同じ・GitHub Issue #411）。
    pub(crate) fn with_found_within(self, found_within: Option<Range<usize>>) -> Self {
        Self {
            found_within,
            ..self
        }
    }

    /// 当たりの印を付ける本体の行を `found_rows`（最初と最後）に限る（`None` なら全部・GitHub Issue #513）。
    pub(crate) fn with_found_rows(self, found_rows: Option<(u64, u64)>) -> Self {
        Self { found_rows, ..self }
    }

    pub(crate) fn with_ranges(self, ranges: Ranges<'view>) -> Self {
        Self {
            selection: Some(ranges),
            ..self
        }
    }

    /// 背景と、上に固定した見出しの行（上から・無ければ列の番号の行 `numbers`）と、その下に本体の見えている行の命令。
    pub(crate) fn paint(
        mut self,
        header: &[ViewRow],
        numbers: Option<&ViewRow>,
        view: &TableView,
    ) -> Vec<DrawCommand> {
        self.fill(
            PixelRect::new(PixelPoint::new(0, 0), self.size),
            self.palette.background(),
        );
        self.header_line = header.first().map(ViewRow::line);
        let visible = self.layout.rows_in(self.size.height());
        // 見出しの行を全部上に固定する（ADR 0034）。無ければ列の番号の行。
        let numbers = numbers.filter(|_| header.is_empty());
        let fixed_rows = header.len().saturating_add(usize::from(numbers.is_some()));
        self.focus = self.focus_frame(fixed_rows, view.first_body(), visible);
        let fixed = header
            .iter()
            .map(|row| (row, RowStyle::Header))
            .chain(numbers.map(|row| (row, RowStyle::Numbers)));
        let styled = fixed.chain(
            view.rows()
                .iter()
                .zip(view.first_body()..)
                .map(|(row, body)| (row, RowStyle::Body(body))),
        );
        let mut painted = 0_usize;
        for (slot, (row, style)) in styled.take(visible).enumerate() {
            self.paint_row(slot, row, style);
            painted = slot.saturating_add(1);
        }
        self.frozen_edge(painted);
        // 選んだ範囲の外周とカーソルの枠は、隣の行の塗りに隠されないよう最後に重ねる。
        let mut commands = self.commands;
        commands.append(&mut self.overlays);
        commands
    }

    /// 動きの途中のカーソルの枠（窓の画素・ADR 0045）。動いていないか、セルを編集しているか、カーソルのセルが見えて
    /// いなければ `None`（いつもの枠を描く）。上に固定した行は `fixed` 行、本体の表示は `first_body` 番目から。
    fn focus_frame(&self, fixed: usize, first_body: u64, visible: usize) -> Option<PixelRect> {
        let motion = self.motion.filter(|_| self.editing.is_none())?;
        let cursor = self.selection?.active().cursor();
        let slot = slot_of(cursor.body(), fixed, first_body).filter(|slot| *slot < visible)?;
        let to = self
            .layout
            .cell_rect(slot, cursor.column())
            .filter(|rect| rect.origin().x() < self.size.width())?;
        let from = self.focus_start(motion.from(), (cursor, to), (fixed, first_body));
        Some(nene_ledger_core::focus_motion::frame(
            from,
            to,
            motion.elapsed(),
            motion.duration(),
        ))
    }

    /// 動き始めたセル `from` の枠。見えていない行は本体の最初の行か窓の下端から、置いていない列は横に動く列の左端か窓の
    /// 右端から始める（遠くへ跳んでも、来た向きが分かる）。大きさは着く先 `to` に合わせる。
    fn focus_start(
        &self,
        from: CellPosition,
        (cursor, to): (CellPosition, PixelRect),
        (fixed, first_body): (usize, u64),
    ) -> PixelRect {
        let (width, height) = (to.size().width(), to.size().height());
        let top = slot_of(from.body(), fixed, first_body)
            .map(|slot| self.layout.gutter_rect(slot).origin().y())
            .filter(|top| *top < self.size.height())
            .unwrap_or_else(|| {
                if from.body() < cursor.body() {
                    self.layout.gutter_rect(fixed).origin().y()
                } else {
                    self.size.height().saturating_sub(height)
                }
            });
        let shown = self
            .layout
            .cell_rect(fixed, from.column())
            .filter(|rect| rect.origin().x() < self.size.width());
        let (left, width) = match shown {
            Some(rect) => (rect.origin().x(), rect.size().width()),
            None if from.column() < cursor.column() => (
                self.layout
                    .gutter_width()
                    .saturating_add(self.layout.frozen_width()),
                width,
            ),
            None => (self.size.width().saturating_sub(width), width),
        };
        PixelRect::new(PixelPoint::new(left, top), PixelSize::new(width, height))
    }

    /// 動きの途中は、行番号の強調を枠と同じ高さで滑らせる（ADR 0045）。行番号の欄を塗った後、字を書く前に呼ぶ。
    fn gutter_slide(&mut self, gutter: PixelRect, style: RowStyle) {
        let (Some(focus), RowStyle::Body(_)) = (self.focus, style) else {
            return;
        };
        let Some((top, bottom)) = shared(down(gutter), down(focus)) else {
            return;
        };
        let piece = PixelRect::new(
            PixelPoint::new(gutter.origin().x(), top),
            PixelSize::new(gutter.size().width(), bottom.saturating_sub(top)),
        );
        self.fill(piece, self.palette.selection());
    }

    /// 動きの途中は、列の見出しの強調を枠と同じ幅で滑らせる（ADR 0045）。見出しのセルを塗った後、字を書く前に呼ぶ。
    fn header_slide(&mut self, rect: PixelRect, mark: CellMark) {
        let (Some(focus), CellMark::Header) = (self.focus, mark) else {
            return;
        };
        let Some((left, right)) = shared(across(rect), across(focus)) else {
            return;
        };
        let piece = PixelRect::new(
            PixelPoint::new(left, rect.origin().y()),
            PixelSize::new(right.saturating_sub(left), rect.size().height()),
        );
        self.fill(piece, self.palette.selection());
    }

    /// 左に固定した列の右の境に、描いた `rows` 行ぶんの縦の線（固定が無ければ何も描かない・VIEW-01）。
    fn frozen_edge(&mut self, rows: usize) {
        if self.layout.frozen() == 0 {
            return;
        }
        let line = self.metrics.px(FROZEN_LINE);
        let right = self
            .layout
            .gutter_width()
            .saturating_add(self.layout.frozen_width());
        let height = self
            .layout
            .row_height()
            .saturating_mul(u32::try_from(rows).unwrap_or(u32::MAX))
            .min(self.size.height());
        self.fill(
            PixelRect::new(
                PixelPoint::new(right.saturating_sub(line), 0),
                PixelSize::new(line, height),
            ),
            self.palette.border(),
        );
    }

    pub(crate) fn with_projection(
        self,
        projection: Option<&'view crate::query_results::QueryResults>,
        revision: u64,
        hovered: Option<crate::hover_target::HoverTarget>,
    ) -> Self {
        Self {
            projection,
            revision,
            hovered,
            ..self
        }
    }

    fn paint_with_menu(
        &mut self,
        rect: PixelRect,
        cell: (&ViewRow, RowStyle, usize),
        mark: CellMark,
    ) {
        let Some(left) = crate::column_menu::button_left(rect, self.metrics)
            .filter(|_| matches!(cell.1, RowStyle::Header | RowStyle::Numbers))
        else {
            self.paint_shown_cell(rect, cell, mark);
            return;
        };
        let width = left.saturating_sub(rect.origin().x());
        let height = rect.size().height();
        self.paint_shown_cell(rect, cell, mark);
        let column = cell.2.saturating_add(1);
        let hover = self.hovered == Some(crate::hover_target::HoverTarget::ColumnMenu(column));
        let area = rect.size().width().saturating_sub(width);
        let hit = area.saturating_sub(self.metrics.px(4));
        if hover {
            self.fill(
                PixelRect::new(
                    PixelPoint::new(left, rect.origin().y()),
                    PixelSize::new(hit, height),
                ),
                self.palette.button_hover(),
            );
        }
        let center = PixelPoint::new(
            left.saturating_add(hit / 2),
            rect.origin().y().saturating_add(height / 2),
        );
        let direction = self.projection.and_then(|view| view.direction(cell.2));
        let filtered = self
            .projection
            .is_some_and(|view| view.filters_column(column));
        self.column_icon(center, hit, (direction, filtered));
    }

    fn funnel(&mut self, cx: u32, y: u32, r: u32) {
        let stroke = self.metrics.px(2).max(1);
        let accent = self.palette.cursor();
        for offset in 0..r {
            let half = r.saturating_sub(offset);
            self.fill(
                PixelRect::new(
                    PixelPoint::new(cx.saturating_sub(half), y.saturating_sub(half)),
                    PixelSize::new(half.saturating_mul(2), 1),
                ),
                accent,
            );
        }
        self.fill(
            PixelRect::new(
                PixelPoint::new(cx.saturating_sub(stroke / 2), y),
                PixelSize::new(stroke, r),
            ),
            accent,
        );
    }
    fn column_icon(
        &mut self,
        center: PixelPoint,
        width: u32,
        (direction, filtered): (Option<bool>, bool),
    ) {
        let radius = self.metrics.px(5).min(width / 2);
        let mut x = center.x();
        let y = center.y();
        let both = filtered && direction.is_some();
        if filtered {
            let cx = if both { x.saturating_add(width / 4) } else { x };
            let r = radius.min(if both { width / 4 } else { width / 2 });
            self.funnel(cx, y, r);
            if !both {
                return;
            }
            x = x.saturating_sub(width / 4);
        }
        let r = radius.min(if both { width / 4 } else { width / 2 });
        self.column_arrow(PixelPoint::new(x, y), r, direction);
    }

    fn column_arrow(&mut self, center: PixelPoint, r: u32, direction: Option<bool>) {
        let (x, y) = (center.x(), center.y());
        let stroke = self.metrics.px(2).max(1);
        let accent = self.palette.cursor();
        let color = if direction.is_some() {
            accent
        } else {
            self.palette.gutter_text()
        };
        let top = if direction.is_some() {
            y.saturating_sub(r)
        } else {
            y.saturating_sub(r / 2)
        };
        if direction.is_some() {
            self.fill(
                PixelRect::new(
                    PixelPoint::new(x.saturating_sub(stroke / 2), top),
                    PixelSize::new(stroke, r.saturating_mul(2)),
                ),
                color,
            );
        }
        for offset in 0..r {
            let line = match direction {
                Some(false) => top.saturating_add(offset),
                Some(true) => y
                    .saturating_add(r)
                    .saturating_sub(offset)
                    .saturating_sub(stroke),
                None => top
                    .saturating_add(r)
                    .saturating_sub(offset)
                    .saturating_sub(1),
            };
            for pixel in [
                x.saturating_sub(offset).saturating_sub(1),
                x.saturating_add(offset),
            ] {
                self.fill(
                    PixelRect::new(PixelPoint::new(pixel, line), PixelSize::new(1, stroke)),
                    color,
                );
            }
        }
    }

    /// 行 `row`（`style`）の行番号の欄 `gutter`。選んだ行は選択の色、足した行の番号は強調の色、前書きの行の番号は薄く。
    fn paint_gutter(&mut self, gutter: PixelRect, row: &ViewRow, style: RowStyle) {
        // 選んだ行の行番号は選択の色にする（色以外の位置の手がかり）。
        let (gutter_fill, gutter_ink) = match style {
            // 動きの途中は、強調を枠と一緒に滑らせる（`gutter_slide`・ADR 0045）。
            RowStyle::Body(body) if self.focus.is_none() && self.covers_row(body) => {
                (self.palette.selection(), self.palette.text())
            }
            RowStyle::Header | RowStyle::Numbers | RowStyle::Body(_) => {
                (self.palette.gutter(), self.palette.gutter_text())
            }
        };
        // 足した行の番号は強調の色にする（ADR 0027 の決定 1）。前書きの行の番号は薄く。列の数が見出しと違う原本の行は注意の
        // 色にし、左に注意の色の帯を置く（色だけに頼らない・GitHub Issue #317）。
        let ragged = matches!(style, RowStyle::Body(_))
            && !self.preamble
            && matches!(row.row(), RowId::Source(_))
            && self
                .expected
                .zip(self.width_of_row(row))
                .is_some_and(|(expected, width)| width != expected);
        let gutter_ink = match row.row() {
            RowId::Added(_) => self.added_ink(),
            RowId::Source(_) if self.preamble => gutter_ink.mixed(gutter_fill, MARK_FADE),
            RowId::Source(_) if ragged => self.palette.danger(),
            RowId::Source(_) => gutter_ink,
        };
        self.fill(gutter, gutter_fill);
        self.gutter_slide(gutter, style);
        if ragged {
            self.fill(
                PixelRect::new(
                    gutter.origin(),
                    PixelSize::new(self.metrics.px(RAGGED_BAR), gutter.size().height()),
                ),
                self.palette.danger(),
            );
        }
        // 行番号はファイルの中のレコードの番号で、1 始まりで見せる（レコードの番号は 0 始まり）。
        if style != RowStyle::Numbers {
            let shown = row.number().saturating_add(1).to_string();
            self.text(gutter, &shown, gutter_ink);
        }
    }

    /// 行 `row` のセルの数。後ろの余計なセルを消した分は数えない（GitHub Issue #413）。
    fn width_of_row(&self, row: &ViewRow) -> Option<usize> {
        if self.row_is_cut(row) {
            return None;
        }
        let width = row.cells().len();
        Some(
            self.edits
                .map_or(width, |edits| edits.kept_width(row.row(), width)),
        )
    }

    /// 1 行。罫線の色で行の帯（表の幅まで）を塗り、その上にセルを塗って、残った 1 画素を罫線にする。
    fn paint_row(&mut self, index: usize, row: &ViewRow, style: RowStyle) {
        // 見出しの行より上の本体の行は前書き：字と行番号を薄くする（OPEN-11・GitHub Issue #273）。
        self.preamble = matches!(style, RowStyle::Body(_))
            && self.header_line.is_some_and(|header| row.line() < header);
        let gutter = self.layout.gutter_rect(index);
        let band = PixelRect::new(
            PixelPoint::new(0, gutter.origin().y()),
            PixelSize::new(
                self.layout.table_width().min(self.size.width()),
                self.layout.row_height(),
            ),
        );
        self.fill(band, self.palette.grid());
        self.gutter(gutter, row, style);
        let mut cursor = None;
        for column in self.layout.visible_columns() {
            let Some(rect) = self.layout.cell_rect(index, column) else {
                break;
            };
            if rect.origin().x() >= self.size.width() {
                break;
            }
            let mark = self.mark(style, column);
            let source = self.order.get(column).copied().unwrap_or(column);
            // 照らさない列と行には当たりの印を付けない（問いを外して描き、戻す）。
            let found = self.found;
            if !self.marks_found(style, column) {
                self.found = None;
            }
            let field = self.field_at(index, column, mark);
            if let Some(editing) = field {
                self.paint_editing_cell(rect, editing);
            } else {
                self.paint_with_menu(rect, (row, style, source), mark);
            }
            self.found = found;
            if let RowStyle::Body(body) = style {
                self.body_edges(rect, body, column);
            }
            if mark == CellMark::Cursor || field.is_some() {
                cursor = Some(rect);
            }
            self.column_badge(rect, (index, style), column);
        }
        if let Some(rect) = cursor {
            let outlined = self.editing_wide.take().unwrap_or(rect);
            self.outline(self.focus.unwrap_or(outlined));
        }
    }

    /// 行（`style`）の表示の列 `column` のセルに、当たりの印を付けるか（検索と置換を列か範囲に限っていれば、その中だけ）。
    fn marks_found(&self, style: RowStyle, column: usize) -> bool {
        let body = match style {
            RowStyle::Body(body) => Some(body),
            RowStyle::Header | RowStyle::Numbers => None,
        };
        crate::find_area::FindArea::includes(
            self.found_within.as_ref(),
            self.found_rows,
            (body, column),
        )
    }

    /// 上から `index` 番目の行の表示の列 `column` のセル（印 `mark`）が編集の欄なら、その描き方。欄は、見出しの名前を
    /// 直していればその見出しのセル、そうでなければカーソルのセル。
    fn field_at(&self, index: usize, column: usize, mark: CellMark) -> Option<&'view EditingCell> {
        let here = match self.renaming {
            Some(place) => place == (index, column),
            None => mark == CellMark::Cursor,
        };
        self.editing.filter(|_| here)
    }

    /// 行 `row`（`style`）の元の列 `source` のセル。書き換えたセルは書き換えた値で描く（編集の欄は `paint_row` が先に描く）。
    fn paint_shown_cell(
        &mut self,
        rect: PixelRect,
        (row, style, source): (&ViewRow, RowStyle, usize),
        mark: CellMark,
    ) {
        let mut scratch = None;
        let edited = self.edited(style, (row, source), &mut scratch);
        // 原本の行の書き換えたセルは、保存するまで左の端に帯を付ける（足した行は行の番号の色で分かる・GitHub Issue #323）。
        if edited.is_some() && matches!(row.row(), RowId::Source(_)) {
            self.edited_mark(rect);
        }
        match edited {
            Some(CellValue::Text(value)) => {
                let shown = single_line(value);
                let found = self.found_in(style, value);
                let marks = marks_in(value);
                self.paint_cell(rect, Some(shown.as_str()), (mark, &found, &marks));
            }
            Some(CellValue::Absent) => {
                self.paint_cell(rect, None, (mark, &[], &[]));
                self.missing_mark(rect, mark, source);
            }
            // 窓の行がまだ読んでいない列（横に動いて読み直す前）は、「セルが無い」色でなく空のセルとして描く（ADR 0033 の
            // 決定 1・読み直したら描き直す）。
            None if !row.values().holds(source)
                || (self.row_is_cut(row) && source >= row.values().len()) =>
            {
                self.paint_cell(rect, Some(""), (mark, &[], &[]));
            }
            None => {
                let value = row.values().get(source);
                let found = value
                    .map(|value| self.found_in(style, value))
                    .unwrap_or_default();
                let marks = value.map(marks_in).unwrap_or_default();
                let cell = row.cells().get(source);
                self.paint_cell(rect, cell, (mark, &found, &marks));
                if cell.is_none() {
                    self.missing_mark(rect, mark, source);
                }
            }
        }
        if matches!(style, RowStyle::Body(_))
            && let Some(check) = self
                .projection
                .and_then(|view| view.check_for(source, self.revision))
            && matches!(
                check.current(row, edited, self.row_is_cut(row)),
                Some(Err(_))
            )
        {
            self.violation_mark(rect);
        }
    }

    /// カーソル枠と左の編集印の内側。色だけに頼らず、下辺の短い破線で区別する。
    fn violation_mark(&mut self, rect: PixelRect) {
        let height = self.metrics.px(2).max(1);
        let bottom = self.metrics.px(5);
        if rect.size().height() <= bottom {
            return;
        }
        let y = rect
            .origin()
            .y()
            .saturating_add(rect.size().height().saturating_sub(bottom));
        let width = self.metrics.px(5).max(1);
        for offset in [6, 14, 22] {
            let start = self.metrics.px(offset);
            if start
                .saturating_add(width)
                .saturating_add(self.metrics.px(2))
                > rect.size().width()
            {
                break;
            }
            let origin = PixelPoint::new(rect.origin().x().saturating_add(start), y);
            self.fill(
                PixelRect::new(origin, PixelSize::new(width, height)),
                self.palette.danger(),
            );
        }
    }

    /// 本体の行のセルの値 `value` の中で、問いに当たった字の範囲（表示の 1 行の中のバイト）。見出しの行は探さないので空。
    fn found_in(&self, style: RowStyle, value: &str) -> Vec<Range<usize>> {
        // 長い値は描くたびに全体を照らさない（描く手間を画面の大きさに比例させる・cell_display の約束）。印は付けない。
        if value.len() > FOUND_LIMIT {
            return Vec::new();
        }
        match (style, self.found) {
            (RowStyle::Body(_), Some(query)) => shown_spans(value, &query.spans(value)),
            (RowStyle::Header | RowStyle::Numbers | RowStyle::Body(_), _) => Vec::new(),
        }
    }

    /// 本体と見出しの行のセル（行 `row` の元の列 `source`）の書き換え。見出しの行の書き換えは、直した名前（EDIT-04・GitHub
    /// Issue #496）と、列の複製で写した名前（保存と同じに見せる・GitHub Issue #488）。列の番号の行は書き換えない。
    fn edited<'a>(
        &self,
        style: RowStyle,
        (row, source): (&ViewRow, usize),
        scratch: &'a mut Option<CellValue>,
    ) -> Option<&'a CellValue>
    where
        'view: 'a,
    {
        match style {
            RowStyle::Body(_) | RowStyle::Header => {
                let column = self
                    .column_ids
                    .get(source)
                    .copied()
                    .unwrap_or(ColumnId::Source(source));
                let value = if self.row_is_cut(row) {
                    None
                } else {
                    row.values().get(source)
                };
                self.edits?.shown_edit((row.row(), column), value, scratch)
            }
            RowStyle::Numbers => None,
        }
    }

    /// 書き換えたセルの左の端の縦の帯（済んだの色＝緑・カーソルの橙と分ける・VS Code の変更の帯と同じ考え方・セルを
    /// 塗った後に重ねる・GitHub Issue #323・#331）。
    fn edited_mark(&mut self, rect: PixelRect) {
        let width = self.metrics.px(EDITED_MARK).min(rect.size().width());
        self.overlays.push(DrawCommand::Fill {
            rect: PixelRect::new(rect.origin(), PixelSize::new(width, rect.size().height())),
            color: self.palette.success(),
        });
    }

    /// 編集中のセル。セルより長い文字列は、右の表の端までセルを広げ、隣のセルの上に重ねて全体を見せる（Excel と同じ・
    /// GitHub Issue #321・専門家ペルソナの 4 巡目「0012999 が 2999 に見える」）。広げたときは外周をカーソルの色で囲う。
    fn paint_editing_cell(&mut self, rect: PixelRect, editing: &EditingCell) {
        let half = self.metrics.half_width().max(1);
        let needed = self
            .field_advances()
            .width(editing.text())
            .saturating_add(half)
            .saturating_add(self.layout.padding().saturating_mul(2));
        let room = self.size.width().saturating_sub(rect.origin().x());
        // 隣の値の端がのぞかないよう、広げた右端は列の境（その列の右の罫線）にそろえる（GitHub Issue #331）。
        let target = rect.origin().x().saturating_add(needed.min(room));
        let boundary = self
            .layout
            .visible_columns()
            .filter_map(|column| self.layout.cell_rect(0, column))
            .map(|cell| cell.origin().x().saturating_add(cell.size().width()))
            .filter(|&right| right >= target)
            .min()
            .unwrap_or(target);
        let width = boundary
            .saturating_sub(rect.origin().x())
            .min(room)
            .max(rect.size().width());
        if width == rect.size().width() {
            self.paint_editing(rect, editing);
            return;
        }
        let wide = PixelRect::new(rect.origin(), PixelSize::new(width, rect.size().height()));
        // 隣のセルは後から塗るので、広げた欄は重ねる命令（`overlays`）へ回す（カーソルの棒はその上に残す）。カーソルの枠は
        // 行の終わりに、広げた欄の外周に描く（`paint_row`）。
        let start = self.commands.len();
        self.paint_editing(wide, editing);
        let drawn: Vec<DrawCommand> = self.commands.drain(start..).collect();
        let caret = if editing.caret_shown() {
            self.overlays.pop()
        } else {
            None
        };
        self.overlays.extend(drawn);
        self.overlays.extend(caret);
        self.editing_wide = Some(wide);
    }

    /// 欄の中の横の範囲 `from..to`（画素）を、縦の帯 `band`（上端と高さ）で塗る（選んだ字の地・確定前の文字列の下線）。
    fn span_fill(&mut self, (from, to): (u32, u32), (top, height): (u32, u32), color: Color) {
        self.fill(
            PixelRect::new(
                PixelPoint::new(from, top),
                PixelSize::new(to.saturating_sub(from), height),
            ),
            color,
        );
    }

    /// 編集中の欄 `rect`。地の色で塗り、欄の文字列とカーソルの棒と、確定前の文字列の下線を描く。
    /// 欄より長い文字列は、カーソルが右端に見えるまで頭の字を飛ばして描く（`…` は付けない）。
    fn paint_editing(&mut self, rect: PixelRect, editing: &EditingCell) {
        self.fill(rect, self.palette.background());
        let advances = self.field_advances();
        let caret_width = self.metrics.px(CARET_WIDTH);
        let left = rect.origin().x().saturating_add(self.layout.padding());
        let right = rect.origin().x().saturating_add(rect.size().width());
        // 欄の中身の幅から、カーソルの棒の分として半角 1 字を空ける。
        let room = rect
            .size()
            .width()
            .saturating_sub(self.layout.padding().saturating_mul(2))
            .saturating_sub(self.metrics.half_width().max(1));
        let (shown, skipped) =
            scrolled_to_caret(editing.text(), editing.caret(), (&advances, room));
        let spare = rect
            .size()
            .height()
            .saturating_sub(self.metrics.line_height());
        let top = rect.origin().y().saturating_add(spare / 2);
        // 描く文字列の `index` 字目の左の端（飛ばした頭の字は欄の左の端）。
        let at = |index: u32| {
            let count = usize::try_from(index.saturating_sub(skipped)).unwrap_or(usize::MAX);
            let head: String = shown.chars().take(count).collect();
            left.saturating_add(advances.width(&head))
                .min(right.saturating_sub(caret_width))
        };
        let span = |(start, end): (u32, u32)| (at(start), at(end));
        // 選んだ字の地（字より先に塗る）。
        if let Some(selection) = editing.selection().map(span) {
            let band = (top, self.metrics.line_height());
            self.span_fill(selection, band, self.palette.selection());
        }
        if !shown.is_empty() {
            self.text(rect, &shown, self.palette.text());
        }
        if let Some(underline) = editing.underline().map(span) {
            let line = self.metrics.px(UNDERLINE);
            let bottom = top.saturating_add(self.metrics.line_height());
            let band = (bottom.saturating_sub(line), line);
            self.span_fill(underline, band, self.palette.text());
        }
        if editing.caret_shown() {
            self.overlays.push(DrawCommand::Fill {
                rect: PixelRect::new(
                    PixelPoint::new(at(editing.caret()), top),
                    PixelSize::new(caret_width, self.metrics.line_height()),
                ),
                color: self.palette.cursor(),
            });
        }
    }

    /// 編集の欄の字の送り幅。UI が測っていなければ、半角の幅から等幅とみなす。
    fn field_advances(&self) -> CharAdvances {
        self.advances.map_or_else(
            || CharAdvances::uniform(self.metrics.half_width().max(1)),
            CharAdvances::clone,
        )
    }

    /// 選択が本体の `body` 番目の行を覆うか。
    fn covers_row(&self, body: u64) -> bool {
        self.selection.is_some_and(|ranges| ranges.covers_row(body))
    }

    /// 選択が `column` 列目を覆うか。
    fn covers_column(&self, column: usize) -> bool {
        self.selection
            .is_some_and(|ranges| ranges.covers_column(column))
    }

    /// 本体のセルの辺の線（選んだ範囲の外周と、切り取った範囲の破線）。カーソルの枠が動いている途中は、選んだ範囲（1 つの
    /// セル）の外周を描かない（枠が着いてから描く・ADR 0045）。
    fn body_edges(&mut self, rect: PixelRect, body: u64, column: usize) {
        if self.focus.is_none() {
            self.edges(rect, body, column);
        }
        self.cut_edges(rect, body, column);
    }

    /// 選んだ範囲の外周に当たるセルの辺に、`SELECTION_LINE` の線を後から重ねる（見えている部分だけ）。
    fn edges(&mut self, rect: PixelRect, body: u64, column: usize) {
        let Some(ranges) = self.selection else {
            return;
        };
        for selection in ranges.all().filter(|range| range.contains(body, column)) {
            self.range_edges(rect, (body, column), selection);
        }
    }

    /// 範囲 `selection` の外周に当たる、セル `at`（本体の行・列）の辺。
    fn range_edges(&mut self, rect: PixelRect, at: (u64, usize), selection: Selection) {
        let (body, column) = at;
        let (top_left, bottom_right) = (selection.top_left(), selection.bottom_right());
        let (left, top) = (rect.origin().x(), rect.origin().y());
        let (width, height) = (rect.size().width(), rect.size().height());
        let line = self.metrics.px(SELECTION_LINE).min(width).min(height);
        let right = left.saturating_add(width).saturating_sub(line);
        let bottom = top.saturating_add(height).saturating_sub(line);
        if body == top_left.body() {
            self.overlay(PixelRect::new(
                PixelPoint::new(left, top),
                PixelSize::new(width, line),
            ));
        }
        if body == bottom_right.body() {
            self.overlay(PixelRect::new(
                PixelPoint::new(left, bottom),
                PixelSize::new(width, line),
            ));
        }
        if column == top_left.column() {
            self.overlay(PixelRect::new(
                PixelPoint::new(left, top),
                PixelSize::new(line, height),
            ));
        }
        if column == bottom_right.column() {
            self.overlay(PixelRect::new(
                PixelPoint::new(right, top),
                PixelSize::new(line, height),
            ));
        }
    }

    /// 切り取った範囲の外周に当たる、セル（本体の `body` 行・`column` 列）の辺を点線で描く。枠のドラッグで落とす先の
    /// 範囲の外周は実線で描く（EDIT-17・GitHub Issue #498）。
    fn cut_edges(&mut self, rect: PixelRect, body: u64, column: usize) {
        if let Some(cut) = self.cut.filter(|cut| cut.contains(body, column)) {
            self.frame_edges(rect, (body, column), (cut, true));
        }
        if let Some(drop) = self.drop.filter(|drop| drop.contains(body, column)) {
            self.frame_edges(rect, (body, column), (drop, false));
        }
    }

    /// 範囲 `range` の外周に当たる、セル（矩形 `rect`・本体の `body` 行・`column` 列）の辺を、点線（`dashed`）か実線で描く。
    fn frame_edges(
        &mut self,
        rect: PixelRect,
        (body, column): (u64, usize),
        (range, dashed): (Selection, bool),
    ) {
        let (top_left, bottom_right) = (range.top_left(), range.bottom_right());
        let (left, top) = (rect.origin().x(), rect.origin().y());
        let (width, height) = (rect.size().width(), rect.size().height());
        let line = self.metrics.px(CUT_LINE).min(width).min(height);
        let right = left.saturating_add(width).saturating_sub(line);
        let bottom = top.saturating_add(height).saturating_sub(line);
        let mut edges = Vec::new();
        if body == top_left.body() {
            edges.push((PixelPoint::new(left, top), (width, line), true));
        }
        if body == bottom_right.body() {
            edges.push((PixelPoint::new(left, bottom), (width, line), true));
        }
        if column == top_left.column() {
            edges.push((PixelPoint::new(left, top), (line, height), false));
        }
        if column == bottom_right.column() {
            edges.push((PixelPoint::new(right, top), (line, height), false));
        }
        for (from, size, across) in edges {
            if dashed {
                self.dashed(from, size, across);
            } else {
                self.overlay(PixelRect::new(from, PixelSize::new(size.0, size.1)));
            }
        }
    }

    /// `from` から幅 × 高さ `size` の帯を、横（`across`）か縦に点線で描く。
    fn dashed(&mut self, from: PixelPoint, (width, height): (u32, u32), across: bool) {
        let dash = self.metrics.px(CUT_DASH).max(1);
        let length = if across { width } else { height };
        let mut offset = 0_u32;
        while offset < length {
            let piece = dash.min(length.saturating_sub(offset));
            let (origin, size) = if across {
                (
                    PixelPoint::new(from.x().saturating_add(offset), from.y()),
                    PixelSize::new(piece, height),
                )
            } else {
                (
                    PixelPoint::new(from.x(), from.y().saturating_add(offset)),
                    PixelSize::new(width, piece),
                )
            };
            self.overlay(PixelRect::new(origin, size));
            offset = offset.saturating_add(dash.saturating_mul(2));
        }
    }

    /// 行番号の欄。跳び先の印があれば印を、無ければ行番号を描く。
    fn gutter(&mut self, gutter: PixelRect, row: &ViewRow, style: RowStyle) {
        if !self.gutter_label(gutter, style) {
            self.paint_gutter(gutter, row, style);
            self.reveal_button(gutter, style);
        }
    }

    fn reveal_button(&mut self, gutter: PixelRect, style: RowStyle) {
        let Some(view) = self.projection else {
            return;
        };
        let body = match style {
            RowStyle::Body(body) => Some(body),
            RowStyle::Header | RowStyle::Numbers if gutter.origin().y() == 0 => None,
            RowStyle::Header | RowStyle::Numbers => return,
        };
        let width = view.button_width(self.metrics.half_width());
        let slots = view
            .reveal_width(self.metrics.half_width())
            .checked_div(width)
            .unwrap_or(0);
        for slot in 0..slots {
            let Some((count, symbol, _)) = view.reveal(body, slot) else {
                continue;
            };
            let left = gutter
                .size()
                .width()
                .saturating_sub(width.saturating_mul(slot.saturating_add(1)));
            let rect = PixelRect::new(
                PixelPoint::new(left, gutter.origin().y()),
                PixelSize::new(width, gutter.size().height()),
            );
            self.fill(rect, self.palette.selection());
            self.text(
                rect,
                &alloc::format!("{symbol}{count}"),
                self.palette.text(),
            );
        }
    }

    /// `style` の行に跳び先の印があれば、行番号の代わりに、欄 `gutter` の全体を強調の色にして印を出す（番号は跳ぶ間だけ
    /// 隠れる・ADR 0044）。出したら真。
    fn gutter_label(&mut self, gutter: PixelRect, style: RowStyle) -> bool {
        let RowStyle::Body(body) = style else {
            return false;
        };
        let Some(label) = label_of(&self.row_labels, body).map(String::from) else {
            return false;
        };
        self.fill(gutter, self.palette.cursor());
        self.text(gutter, &label, self.palette.background());
        true
    }

    /// いちばん上の固定の行のセル `rect`（表示の列 `column`）の右端に、跳び先の印を札として重ねる（ADR 0044）。
    fn column_badge(&mut self, rect: PixelRect, (index, style): (usize, RowStyle), column: usize) {
        if index != 0 || matches!(style, RowStyle::Body(_)) {
            return;
        }
        let Some(label) = label_of(&self.column_labels, column) else {
            return;
        };
        let text = String::from(label);
        let letters = u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
        // 札は見出しの右端（列のメニューの矢印の所）に置く。列の名前は隠さない。字は省略せず、札の中ほどに書く。
        let (left, top) = (rect.origin().x(), rect.origin().y());
        // 窓の右にはみ出す列は、見えている所の右端に札を置く（札が窓の外に出ないように）。
        let wide = rect
            .size()
            .width()
            .min(self.size.width().saturating_sub(left));
        let height = rect.size().height();
        let ink = self.metrics.half_width().saturating_mul(letters);
        let width = ink
            .saturating_add(self.layout.padding().saturating_mul(2))
            .max(self.metrics.px(BADGE_WIDTH))
            .min(wide);
        let badge = PixelRect::new(
            PixelPoint::new(left.saturating_add(wide.saturating_sub(width)), top),
            PixelSize::new(width, height),
        );
        let baseline = PixelPoint::new(
            badge
                .origin()
                .x()
                .saturating_add(width.saturating_sub(ink) / 2),
            top.saturating_add(height.saturating_sub(self.metrics.line_height()) / 2)
                .saturating_add(self.metrics.ascent()),
        );
        self.overlay(badge);
        self.overlays.push(DrawCommand::Text {
            baseline,
            text,
            color: self.palette.background(),
            clip: badge,
            role: TextRole::Content,
        });
    }

    /// カーソルの色の矩形を、後から重ねる命令に積む。
    fn overlay(&mut self, rect: PixelRect) {
        let color = self.palette.cursor();
        self.overlays.push(DrawCommand::Fill { rect, color });
    }

    /// `style` の行の `column` 列目のセルの印。見出しの行は選ばない。
    fn mark(&self, style: RowStyle, column: usize) -> CellMark {
        let body = match style {
            RowStyle::Header | RowStyle::Numbers
                if self.focus.is_none() && self.covers_column(column) =>
            {
                return CellMark::SelectedHeader;
            }
            RowStyle::Header | RowStyle::Numbers => return CellMark::Header,
            RowStyle::Body(body) => body,
        };
        let Some(ranges) = self.selection else {
            return CellMark::Unselected;
        };
        let cursor = ranges.active().cursor();
        if cursor.body() == body && cursor.column() == column {
            CellMark::Cursor
        } else if ranges.contains(body, column) {
            CellMark::Selected
        } else if (self.row_bands && self.covers_row(body)) || self.covers_column(column) {
            CellMark::Band
        } else {
            CellMark::Unselected
        }
    }

    /// 足した行の番号の色。操作していない表では強調の色が補助の字と同じになるので、本文の字の色で見分ける。
    fn added_ink(&self) -> nene_ledger_core::color::Color {
        if self.cursor_line == REST_CURSOR_LINE {
            self.palette.text()
        } else {
            self.palette.cursor()
        }
    }

    /// カーソルのセルの枠（セルの内側に 4 辺）。
    fn outline(&mut self, rect: PixelRect) {
        let (left, top) = (rect.origin().x(), rect.origin().y());
        let (width, height) = (rect.size().width(), rect.size().height());
        let line = self.metrics.px(self.cursor_line).min(width).min(height);
        let right = left.saturating_add(width).saturating_sub(line);
        let bottom = top.saturating_add(height).saturating_sub(line);
        for edge in [
            PixelRect::new(PixelPoint::new(left, top), PixelSize::new(width, line)),
            PixelRect::new(PixelPoint::new(left, bottom), PixelSize::new(width, line)),
            PixelRect::new(PixelPoint::new(left, top), PixelSize::new(line, height)),
            PixelRect::new(PixelPoint::new(right, top), PixelSize::new(line, height)),
        ] {
            self.overlay(edge);
        }
    }

    fn header_label(&self, rect: PixelRect, mark: CellMark) -> PixelRect {
        if self.advances.is_none() || !matches!(mark, CellMark::Header | CellMark::SelectedHeader) {
            return rect;
        }
        let Some(left) = crate::column_menu::button_left(rect, self.metrics) else {
            return rect;
        };
        let width = left
            .saturating_sub(rect.origin().x())
            .saturating_add(self.layout.padding());
        PixelRect::new(rect.origin(), PixelSize::new(width, rect.size().height()))
    }

    /// 1 つのセル。列の足りない行（セルが無い）は、空のセルと区別できるよう行番号の列の色で塗る（KEEP-05）。
    /// 見出しの行のセルは行番号の列の色、選んだセルは選択の色を背景にする。
    /// 問いに当たったセル（`found` は当たった字の範囲）は、選んでいなければ当たったセルの色を背景にし、字に印を付ける。
    fn paint_cell(
        &mut self,
        rect: PixelRect,
        cell: Option<&str>,
        (mark, found, marks): (CellMark, &[Range<usize>], &[Range<usize>]),
    ) {
        let (background, missing) = match mark {
            CellMark::Header => (self.palette.gutter(), self.palette.gutter()),
            CellMark::SelectedHeader => (self.palette.selection(), self.palette.selection()),
            CellMark::Unselected => (self.palette.background(), self.palette.gutter()),
            // 帯の中でも、セルが無い所は「セルが無い」色のまま（KEEP-05）。
            CellMark::Band => (self.palette.band(), self.palette.gutter()),
            CellMark::Selected | CellMark::Cursor => {
                (self.palette.selection(), self.palette.selection())
            }
        };
        let Some(text) = cell else {
            self.fill(rect, missing);
            return;
        };
        let background = match mark {
            CellMark::Unselected | CellMark::Band if !found.is_empty() => self.palette.found(),
            CellMark::Header
            | CellMark::SelectedHeader
            | CellMark::Unselected
            | CellMark::Band
            | CellMark::Selected
            | CellMark::Cursor => background,
        };
        self.fill(rect, background);
        self.header_slide(rect, mark);
        if !text.is_empty() {
            // 収めた文字列と基準線は 1 度だけ決め、字と印の両方に使う。
            let rect = self.header_label(rect, mark);
            let (shown, baseline) = self.placed(rect, text);
            // 見えない字の印は控えめな色で（背景はセルのまま・VIEW-05）。`…` で切った後ろの印は描かない。当たった字の
            // 印はその後に重ねる（当たりが優先）。
            let invisible = self.span_marks(
                (rect, &shown, baseline),
                &visible_marks(text, &shown, marks),
                // 字の色とセルの背景の中間の灰色（施主の判断・GitHub Issue #269）。
                (background, self.palette.text().mixed(background, MARK_FADE)),
            );
            let found = self.span_marks(
                (rect, &shown, baseline),
                &fitted_spans(text, &shown, found),
                (self.palette.found_text(), self.palette.found_ink()),
            );
            // 前書きの行の字は、字の色と背景の中間（OPEN-11・GitHub Issue #273）。
            let ink = if self.preamble {
                self.palette.text().mixed(background, MARK_FADE)
            } else {
                self.palette.text()
            };
            self.commands.push(DrawCommand::Text {
                baseline,
                text: shown,
                color: ink,
                clip: rect,
                role: TextRole::Content,
            });
            self.commands.extend(invisible);
            self.commands.extend(found);
        }
    }

    /// 矩形 `rect` に基準線 `baseline` から書いた文字列 `shown` の、範囲 `spans`（`shown` の中）の字を、背景 `color`・字 `ink` で
    /// 書き直す命令（検索で当たった字・見えない字の印）。字の命令の後に置く。
    fn span_marks(
        &self,
        (rect, shown, baseline): (PixelRect, &str, PixelPoint),
        spans: &[Range<usize>],
        (color, ink): (Color, Color),
    ) -> Vec<DrawCommand> {
        if spans.is_empty() {
            return Vec::new();
        }
        let spare = rect
            .size()
            .height()
            .saturating_sub(self.metrics.line_height());
        let band = PixelRect::new(
            PixelPoint::new(
                rect.origin().x(),
                rect.origin().y().saturating_add(spare / 2),
            ),
            PixelSize::new(
                rect.size().width(),
                self.metrics.line_height().min(rect.size().height()),
            ),
        );
        spans
            .iter()
            .map(|span| DrawCommand::TextSpan {
                baseline,
                text: String::from(shown),
                start: span.start,
                end: span.end,
                band,
                color,
                ink,
                role: TextRole::Content,
            })
            .collect()
    }

    /// 矩形を塗る。
    fn fill(&mut self, rect: PixelRect, color: Color) {
        self.commands.push(DrawCommand::Fill { rect, color });
    }

    /// 本体の「セルが無い」所（元の列 `source`）に、空のセルと見分けられるよう斜めの線を 1 本引く（色だけに頼らない・
    /// RS-004・GitHub Issue #401）。見出しより後ろの列（ほかの行が長くて増えた列）には引かない。そこはどの行にも無いのが
    /// 普通で、線を並べると本当に欠けたセルが埋もれる（データエンジニアのペルソナの 2 巡目・GitHub Issue #405）。
    fn missing_mark(&mut self, rect: PixelRect, mark: CellMark, source: usize) {
        let within = self.expected.is_none_or(|expected| source < expected);
        if within && matches!(mark, CellMark::Unselected | CellMark::Band) {
            let missing = self.palette.gutter();
            self.checker(
                rect,
                self.palette.gutter_text().mixed(missing, CHECKER_FADE),
            );
        }
    }

    /// `rect` の面全体に、市松模様（画像の編集の道具の「透明」・「セルが無い」の印）。升目は窓の格子にそろえるので、
    /// 隣り合う「セルが無い」所の模様がつながる。軸にそった塗りだけなので、斜めの線よりにじまず軽い（施主・GitHub Issue
    /// #436・#438）。
    fn checker(&mut self, rect: PixelRect, color: Color) {
        let size = self.metrics.px(CHECKER).max(2);
        for square in checker_squares(rect, size) {
            self.fill(square, color);
        }
    }

    /// `rect` の中に、左の余白を空けて縦の真ん中に文字を書く。左右の余白の内に収まらなければ `…` で省略し
    /// （GitHub Issue #7）、`rect` の外は切り取る（幅は近似なので）。
    fn text(&mut self, rect: PixelRect, text: &str, color: Color) {
        let (text, baseline) = self.placed(rect, text);
        self.commands.push(DrawCommand::Text {
            baseline,
            text,
            color,
            clip: rect,
            role: TextRole::Content,
        });
    }

    /// `rect` の中に書く文字列（左右の余白の内に収めて `…` で省略したもの）と、その基準線の左端（左の余白・縦の真ん中）。
    fn placed(&self, rect: PixelRect, text: &str) -> (String, PixelPoint) {
        let room = rect
            .size()
            .width()
            .saturating_sub(self.layout.padding().saturating_mul(2));
        let columns = room / self.metrics.half_width().max(1);
        let spare = rect
            .size()
            .height()
            .saturating_sub(self.metrics.line_height());
        let baseline = PixelPoint::new(
            rect.origin().x().saturating_add(self.layout.padding()),
            rect.origin()
                .y()
                .saturating_add(spare / 2)
                .saturating_add(self.metrics.ascent()),
        );
        // UI が字の送り幅を測っていれば、その幅で省略の位置を決める（測る前は半角 1・全角 2 の見積もり・GitHub Issue #532）。
        let shown = match self.advances {
            Some(advances) => fitted_measured(text, room, advances),
            None => fitted(text, columns),
        };
        (shown, baseline)
    }
}

/// 本体の `body` 番目の行が、上から何行目か（上に固定した行は `fixed` 行・本体の表示は `first_body` 番目から）。表示の
/// 最初より上なら `None`。
fn slot_of(body: u64, fixed: usize, first_body: u64) -> Option<usize> {
    let below = usize::try_from(body.checked_sub(first_body)?).ok()?;
    fixed.checked_add(below)
}

/// 矩形の横の範囲（左端と右端）。
fn across(rect: PixelRect) -> (u32, u32) {
    let left = rect.origin().x();
    (left, left.saturating_add(rect.size().width()))
}

/// 矩形の縦の範囲（上端と下端）。
fn down(rect: PixelRect) -> (u32, u32) {
    let top = rect.origin().y();
    (top, top.saturating_add(rect.size().height()))
}

/// 2 つの範囲の重なり（無ければ `None`）。
fn shared(one: (u32, u32), other: (u32, u32)) -> Option<(u32, u32)> {
    let (start, end) = (one.0.max(other.0), one.1.min(other.1));
    (start < end).then_some((start, end))
}

/// 跳び先 `target` の印（無ければ `None`）。
fn label_of<T: Copy + PartialEq>(labels: &[(T, String)], target: T) -> Option<&str> {
    labels
        .iter()
        .find(|(at, _)| *at == target)
        .map(|(_, label)| label.as_str())
}

/// 欄の文字列 `text` を、カーソル（左の字の数 `caret`）が幅 `room` 画素の内に見えるよう、頭の字を飛ばした残りと、
/// 飛ばした字の数。字の幅は送り幅 `advances` で測る。
fn scrolled_to_caret(
    text: &str,
    caret: u32,
    (advances, room): (&CharAdvances, u32),
) -> (String, u32) {
    let upto = usize::try_from(caret).unwrap_or(usize::MAX);
    let skipped = advances.skipped_to_fit(text, upto, room);
    (
        text.chars().skip(skipped).collect(),
        u32::try_from(skipped).unwrap_or(u32::MAX),
    )
}

/// 見えない字の印の字の色を、字の色からセルの背景へ寄せる割合（百分率・GitHub Issue #269）。
pub(crate) const MARK_FADE: u8 = 50;

/// 矩形 `rect` の中の、窓の格子にそろえた大きさ `size` の市松の濃い升目（`rect` で切る）。
fn checker_squares(rect: PixelRect, size: u32) -> Vec<PixelRect> {
    let (left, top) = (rect.origin().x(), rect.origin().y());
    let (right, bottom) = (
        left.saturating_add(rect.size().width()),
        top.saturating_add(rect.size().height()),
    );
    let starts =
        |from: u32, to: u32| (from / size..to.div_ceil(size)).map(move |index| index * size);
    starts(top, bottom)
        .flat_map(|y| starts(left, right).map(move |x| (x, y)))
        .filter(|&(x, y)| (x / size + y / size).is_multiple_of(2))
        .map(|(x, y)| {
            let (from_x, from_y) = (x.max(left), y.max(top));
            let (to_x, to_y) = (
                x.saturating_add(size).min(right),
                y.saturating_add(size).min(bottom),
            );
            PixelRect::new(
                PixelPoint::new(from_x, from_y),
                PixelSize::new(to_x.saturating_sub(from_x), to_y.saturating_sub(from_y)),
            )
        })
        .collect()
}

/// 「セルが無い」の市松の升目の大きさ（論理 px・施主「もう少し細かく」で 8 から 6（#440）、4（#442）を経て 5（#444））と、字の色から塗りの色へ寄せる割合（薄く・88 から 92・GitHub Issue #438・#444）。
const CHECKER: u32 = 5;
const CHECKER_FADE: u8 = 92;

/// 元の値 `value` を表示の 1 行にしたときの、見えない字の印の範囲（長い値は数えない・当たった字と同じ約束）。
fn marks_in(value: &str) -> Vec<Range<usize>> {
    if value.len() > FOUND_LIMIT {
        return Vec::new();
    }
    mark_spans(value)
}

/// 表示の 1 行 `text` を幅に収めた `fitted` の中で、見えている印の範囲（`…` で切った後ろの印は落とす）。
fn visible_marks(text: &str, fitted: &str, marks: &[Range<usize>]) -> Vec<Range<usize>> {
    let head = if fitted == text {
        fitted.len()
    } else {
        fitted.len().saturating_sub('…'.len_utf8())
    };
    marks
        .iter()
        .filter(|span| span.end <= head)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell_row::CellRow;
    use alloc::vec;
    use nene_ledger_core::column_widths::ColumnWidths;
    use nene_ledger_core::find_options::FindOptions;
    use nene_ledger_core::table_layout::GRID_LINE;

    #[test]
    fn a_long_field_skips_its_head_so_that_the_caret_stays_visible() {
        // 半角 10 画素・全角 20 画素の等幅。
        let even = CharAdvances::uniform(10);
        let scrolled =
            |text: &str, caret: u32, room: u32| scrolled_to_caret(text, caret, (&even, room));
        assert_eq!(scrolled("abc", 3, 100), (String::from("abc"), 0));
        assert_eq!(scrolled("abcdef", 6, 30), (String::from("def"), 3));
        // 全角は 1 字で 2 字ぶんの幅が空く。
        assert_eq!(scrolled("日本語x", 4, 30), (String::from("語x"), 2));
        assert_eq!(scrolled("", 0, 0), (String::new(), 0));
        // 幅の広い字（測った送り幅）では、同じ字の数でも多く飛ばす。
        let mut wide = CharAdvances::uniform(10);
        wide.set('m', 20 * nene_ledger_core::char_advances::SUBPIXELS);
        assert_eq!(
            scrolled_to_caret("mmmm", 4, (&wide, 40)),
            (String::from("mm"), 2)
        );
    }

    /// 試しの配色（表の先頭のライト `neutral-light` を導いたもの）。
    fn palette() -> Palette {
        crate::theme_state::ThemeState::at(1).palette()
    }

    fn metrics() -> GlyphMetrics {
        GlyphMetrics::new(8, 16, 12)
    }

    fn row(record: u64, cells: &[&str]) -> ViewRow {
        let cells: Vec<String> = cells.iter().map(|&cell| String::from(cell)).collect();
        ViewRow::new(record, &cells)
    }

    /// 本体の続いた行 `rows`（最初のレコードの番号から本体の番目も同じ）。
    fn view(rows: &[ViewRow]) -> TableView {
        let cells: Vec<CellRow> = rows.iter().map(|row| row.cells().clone()).collect();
        TableView::from_records(rows.first().map_or(0, ViewRow::line), cells.clone(), None)
    }

    /// 見出しと本体の行から列の幅を決め、窓の大きさ `size` に描く。
    fn paint(size: PixelSize, header: Option<&ViewRow>, rows: &[ViewRow]) -> Vec<DrawCommand> {
        paint_at(size, header, rows, None)
    }

    /// 窓の大きさ 800 × 600 に、表示の最初の列 `first_column` から、選択 `selection` を付けて描く。
    fn paint_selected(
        header: Option<&ViewRow>,
        rows: &[ViewRow],
        selection: Option<Selection>,
        first_column: usize,
    ) -> Vec<DrawCommand> {
        paint_from(
            PixelSize::new(800, 600),
            header,
            rows,
            selection,
            first_column,
        )
    }

    /// 窓の大きさ `size` に、選択 `selection` を付けて描く。
    fn paint_at(
        size: PixelSize,
        header: Option<&ViewRow>,
        rows: &[ViewRow],
        selection: Option<Selection>,
    ) -> Vec<DrawCommand> {
        paint_from(size, header, rows, selection, 0)
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "RS-011: 試しの描画の組み立てだけ。製品の経路ではない"
    )]
    fn paint_from(
        size: PixelSize,
        header: Option<&ViewRow>,
        rows: &[ViewRow],
        selection: Option<Selection>,
        first_column: usize,
    ) -> Vec<DrawCommand> {
        let owned: Vec<Vec<String>> = header
            .into_iter()
            .chain(rows)
            .map(|row| row.cells().to_strings())
            .collect();
        let cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        let last = rows.last().map_or(0, |row| row.line() + 1);
        let layout = TableLayout::new(&ColumnWidths::fit(&cells), first_column, last, metrics());
        let painter = FramePainter::new(&layout, metrics(), palette(), size);
        let painter = match selection {
            Some(selection) => painter.with_selection(selection),
            None => painter,
        };
        painter.paint(
            Vec::from_iter(header.cloned()).as_slice(),
            None,
            &view(rows),
        )
    }

    /// 列全体を選んだとき（行の帯を描かない）は、選んだ列の外のセルに帯を付けない（表が一面に染まらない・GitHub Issue #325）。
    #[test]
    fn without_row_bands_only_the_column_band_remains() {
        use crate::cell_position::CellPosition;
        let rows = [row(0, &["a", "b", "c"]), row(1, &["d", "e", "f"])];
        let owned: Vec<Vec<String>> = rows.iter().map(|row| row.cells().to_strings()).collect();
        let cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        let layout = TableLayout::new(&ColumnWidths::fit(&cells), 0, 2, metrics());
        let painted = |row_bands: bool| {
            FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
                .with_selection(Selection::at(CellPosition::new(1, 1)))
                .with_row_bands(row_bands)
                .paint(&[], None, &view(&rows))
        };
        // 行の帯あり：同じ行の d・f と同じ列の b。無し：同じ列の b だけ。
        assert_eq!(fills_of(&painted(true), palette().band()).len(), 3);
        assert_eq!(fills_of(&painted(false), palette().band()).len(), 1);
    }

    /// 編集中のセルより長い文字列は、右の表の端までセルを広げて全体を描き、カーソルの枠を広げた欄の外周に描く。収まる
    /// 文字列は広げない（GitHub Issue #321）。
    #[test]
    fn a_long_edit_widens_its_cell_to_show_the_whole_text() {
        let rows = [row(1, &["ab", "cd", "ef"])];
        let owned: Vec<Vec<String>> = rows.iter().map(|row| row.cells().to_strings()).collect();
        let cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        let layout = TableLayout::new(&ColumnWidths::fit(&cells), 0, 2, metrics());
        let cell = layout.cell_rect(0, 0).unwrap();
        let painted = |text: &str| {
            let editing = EditingCell::new(String::from(text), 0, None);
            FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
                .with_selection(Selection::at(crate::cell_position::CellPosition::new(1, 0)))
                .with_editing(Some(&editing))
                .paint(&[], None, &view(&rows))
        };
        let long = "0012999123456";
        let wide = painted(long);
        assert!(texts(&wide).contains(&long), "全体を描く");
        let widest_outline = fills_of(&wide, palette().cursor())
            .into_iter()
            .map(|rect| rect.size().width())
            .max()
            .unwrap();
        assert!(widest_outline > cell.size().width());
        let short = painted("a");
        let outline = fills_of(&short, palette().cursor())
            .into_iter()
            .map(|rect| rect.size().width())
            .max()
            .unwrap();
        assert!(outline <= cell.size().width() + 1);
    }

    /// 広げた編集の欄の右端は列の境にそろえる（隣の値の端がのぞかない・GitHub Issue #331）。
    #[test]
    fn a_widened_edit_ends_on_a_column_boundary() {
        let rows = [row(1, &["ab", "cdefgh", "ijklmnop", "q"])];
        let owned: Vec<Vec<String>> = rows.iter().map(|row| row.cells().to_strings()).collect();
        let cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        let layout = TableLayout::new(&ColumnWidths::fit(&cells), 0, 2, metrics());
        let editing = EditingCell::new(String::from("abcdefghij"), 0, None);
        let commands = FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
            .with_selection(Selection::at(crate::cell_position::CellPosition::new(1, 0)))
            .with_editing(Some(&editing))
            .paint(&[], None, &view(&rows));
        let rights: Vec<u32> = (0..4)
            .filter_map(|column| layout.cell_rect(0, column))
            .map(|cell| cell.origin().x() + cell.size().width())
            .collect();
        let outline_right = fills_of(&commands, palette().cursor())
            .into_iter()
            .map(|rect| rect.origin().x() + rect.size().width())
            .max()
            .unwrap();
        assert!(
            rights.contains(&outline_right),
            "{outline_right} {rights:?}"
        );
        assert!(outline_right > rights[0]);
    }

    /// 欄の中で選んだ字は、選択の色で地を塗る（半角 2 字目から 4 字目の前まで・GitHub Issue #496）。見出しの名前を直して
    /// いるときは、欄を見出しのセルに描く。
    #[test]
    fn the_selected_part_of_the_field_is_filled_and_a_renaming_field_sits_in_the_header() {
        let header = [row(0, &["name", "b"])];
        let rows = [row(1, &["x", "y"])];
        let owned = [header[0].cells().to_strings()];
        let cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        let layout = TableLayout::new(&ColumnWidths::fit(&cells), 0, 2, metrics());
        let editing = EditingCell::new(String::from("name"), 4, None).with_selection(Some((1, 3)));
        let commands = FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
            .with_selection(Selection::at(crate::cell_position::CellPosition::new(1, 0)))
            .with_editing(Some(&editing))
            .with_renaming(Some((0, 0)))
            .paint(&header, None, &view(&rows));
        let cell = layout.cell_rect(0, 0).unwrap();
        let half = metrics().half_width();
        let band = fills_of(&commands, palette().selection())
            .into_iter()
            .find(|rect| rect.size().width() == half * 2)
            .unwrap();
        assert_eq!(
            band.origin().x(),
            cell.origin().x() + layout.padding() + half
        );
        assert!(band.origin().y() < cell.origin().y() + cell.size().height());
        // UI が測った送り幅があれば、その幅で置く（`a` と `m` が半角の 2 倍の幅の字体・GitHub Issue #505）。
        let mut measured = CharAdvances::uniform(half);
        for wide in ['a', 'm'] {
            measured.set(wide, half * 2 * nene_ledger_core::char_advances::SUBPIXELS);
        }
        let placed = FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
            .with_editing(Some(&editing))
            .with_advances(Some(&measured))
            .with_renaming(Some((0, 0)))
            .paint(&header, None, &view(&rows));
        let wide_band = fills_of(&placed, palette().selection())
            .into_iter()
            .find(|rect| rect.size().width() == half * 4)
            .unwrap();
        assert_eq!(
            wide_band.origin().x(),
            cell.origin().x() + layout.padding() + half
        );
        // 本体のカーソルのセルは値のまま（欄にしない）。
        assert!(
            commands
                .iter()
                .any(|command| matches!(command, DrawCommand::Text { text, .. } if text == "x"))
        );
    }

    /// 列の数が見出しと違う本体の行は、番号を注意の色にし、左に注意の色の帯を置く。見出しのセルの数を知らなければ印は無い
    /// （GitHub Issue #317）。
    #[test]
    fn rows_with_another_number_of_cells_are_marked_in_the_gutter() {
        let header = row(0, &["a", "b", "c"]);
        let rows = [
            row(1, &["1", "2", "3"]),
            row(2, &["1", "2"]),
            row(3, &["1", "2", "3", "4"]),
        ];
        let owned: Vec<Vec<String>> = core::iter::once(&header)
            .chain(&rows)
            .map(|row| row.cells().to_strings())
            .collect();
        let cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        let layout = TableLayout::new(&ColumnWidths::fit(&cells), 0, 4, metrics());
        let painted = |expected: Option<usize>| {
            FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
                .with_expected(expected)
                .paint(core::slice::from_ref(&header), None, &view(&rows))
        };
        let marked = painted(Some(3));
        let danger_texts: Vec<&str> = marked
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { text, color, .. } if *color == palette().danger() => {
                    Some(text.as_str())
                }
                DrawCommand::Text { .. }
                | DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect();
        assert_eq!(danger_texts, vec!["3", "4"]);
        assert_eq!(fills_of(&marked, palette().danger()).len(), 2);
        assert!(fills_of(&painted(None), palette().danger()).is_empty());
    }

    /// 「セルが無い」所には、空のセルと見分ける市松を面全体に描く。空のセルには描かない（GitHub Issue #401・#438）。
    /// 見出しのセルの数が分かれば、それより後ろの列には描かない（GitHub Issue #405）。
    #[test]
    fn missing_cells_are_checkered_and_empty_cells_are_not() {
        let rows = [row(1, &["1", "", "3"]), row(2, &["1"])];
        let owned: Vec<Vec<String>> = rows.iter().map(|row| row.cells().to_strings()).collect();
        let cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        let layout = TableLayout::new(&ColumnWidths::fit(&cells), 0, 2, metrics());
        let ink = palette()
            .gutter_text()
            .mixed(palette().gutter(), CHECKER_FADE);
        let in_cell = |line: usize, column: usize, square: &PixelRect| {
            let cell = layout.cell_rect(line, column).unwrap();
            square.origin().x() >= cell.origin().x()
                && square.origin().y() >= cell.origin().y()
                && square.origin().x() + square.size().width()
                    <= cell.origin().x() + cell.size().width()
                && square.origin().y() + square.size().height()
                    <= cell.origin().y() + cell.size().height()
        };
        let all = fills_of(
            &FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600)).paint(
                &[],
                None,
                &view(&rows),
            ),
            ink,
        );
        // 2 行目の 2・3 列目だけ（1 行目の空のセルには描かない）。
        assert!(
            all.iter()
                .all(|square| in_cell(1, 1, square) || in_cell(1, 2, square))
        );
        assert!(all.iter().any(|square| in_cell(1, 1, square)));
        assert!(all.iter().any(|square| in_cell(1, 2, square)));
        assert!(!all.iter().any(|square| in_cell(0, 1, square)));
        let within = fills_of(
            &FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
                .with_expected(Some(2))
                .paint(&[], None, &view(&rows)),
            ink,
        );
        assert!(within.iter().all(|square| in_cell(1, 1, square)) && !within.is_empty());
    }

    /// 市松の升目は窓の格子にそろえ、矩形で切る。隣り合う矩形の模様がつながる（GitHub Issue #438）。
    #[test]
    fn checker_squares_follow_the_window_grid() {
        let rect = |x, y, w, h| PixelRect::new(PixelPoint::new(x, y), PixelSize::new(w, h));
        let squares = checker_squares(rect(5, 3, 12, 6), 4);
        // 升目 (4..8, 0..4) は (1+0) で淡い、(8..12, 0..4) は (2+0) で濃い … を矩形で切る。
        assert!(squares.contains(&rect(8, 3, 4, 1)));
        assert!(squares.contains(&rect(5, 4, 3, 4)));
        assert!(squares.iter().all(|square| {
            square.origin().x() >= 5
                && square.origin().y() >= 3
                && square.origin().x() + square.size().width() <= 17
                && square.origin().y() + square.size().height() <= 9
        }));
        // 隣の矩形に続く升目は、同じ格子の上で同じ濃さ。
        let left = checker_squares(rect(0, 0, 10, 8), 4);
        let right = checker_squares(rect(10, 0, 10, 8), 4);
        assert!(left.contains(&rect(8, 0, 2, 4)) && right.contains(&rect(10, 0, 2, 4)));
    }

    #[test]
    fn frozen_columns_are_painted_left_of_the_scrolled_ones_with_an_edge() {
        let header = row(0, &["aaaaa", "bbbbbbbbbb", "c", "dd"]);
        let body = [row(1, &["x1", "x2", "x3", "x4"])];
        let owned: Vec<Vec<String>> = core::iter::once(&header)
            .chain(&body)
            .map(|row| row.cells().to_strings())
            .collect();
        let cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        // 1 列目を固定し、表示は 3 列目から。2 列目は描かない。
        let layout = TableLayout::new(&ColumnWidths::fit(&cells), 2, 2, metrics()).with_frozen(1);
        let commands = FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
            .paint(core::slice::from_ref(&header), None, &view(&body));
        let shown = texts(&commands);
        assert!(shown.contains(&"aaaaa") && shown.contains(&"c") && shown.contains(&"dd"));
        assert!(shown.contains(&"x1") && shown.contains(&"x3"));
        assert!(!shown.contains(&"bbbbbbbbbb") && !shown.contains(&"x2"));
        // 固定した列の右の境に、描いた 2 行ぶんの縦の線。
        let right = layout.gutter_width() + layout.frozen_width();
        let edge = PixelRect::new(
            PixelPoint::new(right - 2, 0),
            PixelSize::new(2, layout.row_height() * 2),
        );
        assert!(fills_of(&commands, palette().border()).contains(&edge));
        // 固定が無ければ線も無い。
        let plain = TableLayout::new(&ColumnWidths::fit(&cells), 0, 2, metrics());
        let unfrozen = FramePainter::new(&plain, metrics(), palette(), PixelSize::new(800, 600))
            .paint(core::slice::from_ref(&header), None, &view(&body));
        assert!(fills_of(&unfrozen, palette().border()).is_empty());
    }

    fn texts(commands: &[DrawCommand]) -> Vec<&str> {
        commands
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { text, .. } => Some(text.as_str()),
                DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect()
    }

    fn fills_of(commands: &[DrawCommand], wanted: Color) -> Vec<PixelRect> {
        commands
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Fill { rect, color } if *color == wanted => Some(*rect),
                DrawCommand::Fill { .. }
                | DrawCommand::Text { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect()
    }

    #[test]
    fn rows_numbers_and_cells_are_drawn_in_order() {
        let rows = [row(0, &["id", "名前"]), row(1, &["1", "東京\n都"])];
        let commands = paint(PixelSize::new(800, 600), None, &rows);
        assert_eq!(
            texts(&commands),
            vec!["1", "id", "名前", "2", "1", "東京¶都"]
        );
        let Some(DrawCommand::Fill { color, .. }) = commands.first() else {
            panic!("最初は背景");
        };
        assert_eq!(*color, palette().background());
    }

    #[test]
    fn the_header_stays_on_top_with_its_record_number() {
        let header = row(2, &["id", "名前"]);
        let rows = [row(40, &["7", "a"]), row(41, &["8", "b"])];
        let commands = paint(PixelSize::new(800, 600), Some(&header), &rows);
        // 見出しは最初の行に、行番号はレコードの番号（1 始まり）で出す。本体はその下から。
        assert_eq!(
            texts(&commands),
            vec!["3", "id", "名前", "41", "7", "a", "42", "8", "b"]
        );
        // 見出しのセル 2 つは行番号の列の色。行番号の列 3 つも同じ色。
        assert_eq!(fills_of(&commands, palette().gutter()).len(), 5);
    }

    #[test]
    fn text_is_clipped_to_its_cell_and_sits_on_a_baseline() {
        let commands = paint(PixelSize::new(800, 600), None, &[row(0, &["abc"])]);
        let (baseline, clip) = commands
            .iter()
            .find_map(|command| match command {
                DrawCommand::Text {
                    text,
                    baseline,
                    clip,
                    ..
                } if text == "abc" => Some((*baseline, *clip)),
                DrawCommand::Text { .. }
                | DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .unwrap();
        assert_eq!(baseline.x(), clip.origin().x() + 8);
        // 行の高さ 25（罫線を除くと 24）。余り 8 の半分 4 ＋ ascent 12。
        assert_eq!(baseline.y(), 4 + 12);
        assert_eq!(clip.size().height(), 24);
    }

    #[test]
    fn only_rows_and_columns_inside_the_window_are_drawn() {
        let tall: Vec<ViewRow> = (0..100_u64)
            .map(|n| row(41 + n, &[n.to_string().as_str()]))
            .collect();
        // 高さ 60 に行の高さ 25 は 3 行（最後は一部）。見出しがあれば本体は 2 行。
        let bare = paint(PixelSize::new(800, 60), None, &tall);
        assert_eq!(texts(&bare), vec!["42", "0", "43", "1", "44", "2"]);
        let header = row(0, &["n"]);
        let with_header = paint(PixelSize::new(800, 60), Some(&header), &tall);
        assert_eq!(texts(&with_header), vec!["1", "n", "42", "0", "43", "1"]);
        let narrow = paint(
            PixelSize::new(90, 600),
            None,
            &[row(0, &["aaaa", "bbbb", "cccc"])],
        );
        assert_eq!(texts(&narrow), vec!["1", "aaaa"]);
    }

    #[test]
    fn a_missing_cell_differs_from_an_empty_cell() {
        let commands = paint(
            PixelSize::new(800, 600),
            None,
            &[row(0, &["a", ""]), row(1, &["b"])],
        );
        // 行番号の列 2 つ ＋ 2 行目の欠けたセル 1 つ。1 行目の空のセルは背景の色。
        assert_eq!(fills_of(&commands, palette().gutter()).len(), 3);
        assert_eq!(texts(&commands), vec!["1", "a", "2", "b"]);
    }

    #[test]
    fn the_row_band_stops_at_the_table_width() {
        let commands = paint(PixelSize::new(800, 600), None, &[row(0, &["a"])]);
        let band = fills_of(&commands, palette().grid());
        // 行番号の列 41 ＋ 列 1 つ（下限 3 字）41。窓の幅 800 までは塗らない。
        assert_eq!(band.first().map(|rect| rect.size().width()), Some(82));
        assert_eq!(GRID_LINE, 1);
    }

    #[test]
    fn an_empty_table_is_only_the_background() {
        assert_eq!(paint(PixelSize::new(100, 100), None, &[]).len(), 1);
    }

    /// 字の命令の字と基準線の左端（`color` があればその色の字だけ）。
    fn texts_of(commands: &[DrawCommand], color: Option<Color>) -> Vec<(&str, u32, u32)> {
        commands
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text {
                    text,
                    color: ink,
                    baseline,
                    ..
                } if color.is_none_or(|wanted| wanted == *ink) => {
                    Some((text.as_str(), baseline.x(), baseline.y()))
                }
                DrawCommand::Text { .. }
                | DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect()
    }

    /// 跳び先の印は、行番号の欄（番号の代わり）と列の見出しの右端（札）にだけ出る。セルの上には出ない（ADR 0044）。
    #[test]
    fn jump_labels_go_to_the_gutter_and_the_header() {
        use crate::easy_motion::EasyMotion;
        let header = row(0, &["id", "name"]);
        let rows = [
            row(1, &["1", "x"]),
            row(2, &["3", "y"]),
            row(3, &["5", "z"]),
        ];
        let owned: Vec<Vec<String>> = core::iter::once(&header)
            .chain(&rows)
            .map(|row| row.cells().to_strings())
            .collect();
        let cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        let layout = TableLayout::new(&ColumnWidths::fit(&cells), 0, 4, metrics());
        // 行は 2 と 3（近い順）、列は 1 と 0。
        let easy = EasyMotion::new(vec![2, 3], vec![1, 0]);
        let commands = FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
            .with_easy(Some(&easy))
            .paint(core::slice::from_ref(&header), None, &view(&rows));
        let labels = texts_of(&commands, Some(palette().background()));
        let gutter = layout.gutter_width();
        // 行の印 2 つは行番号の欄の中、列の印 2 つは見出しの行（いちばん上）で行番号の欄より右。
        let in_gutter: Vec<&str> = labels
            .iter()
            .filter(|(_, x, _)| *x < gutter)
            .map(|(text, _, _)| *text)
            .collect();
        assert_eq!(in_gutter, ["a", "s"]);
        let row_height = layout.row_height();
        let in_header: Vec<&str> = labels
            .iter()
            .filter(|(_, x, y)| *x >= gutter && *y < row_height)
            .map(|(text, _, _)| *text)
            .collect();
        assert_eq!(in_header, ["s", "a"]);
        assert_eq!(labels.len(), 4);
        // 印の付いた行（レコード 2 と 3）の行番号「3」「4」は描かない。付いていない行の「2」は残る。
        let numbers: Vec<&str> = texts_of(&commands, None)
            .into_iter()
            .filter(|(_, x, y)| *x < gutter && *y > row_height)
            .map(|(text, _, _)| text)
            .collect();
        assert_eq!(numbers, ["2", "a", "s"]);
    }

    /// 窓の右にはみ出す列の札は、窓の中（見えている所の右端）に置く（ADR 0044）。
    #[test]
    fn a_label_of_a_cut_off_column_stays_inside_the_window() {
        use crate::easy_motion::EasyMotion;
        let header = row(0, &["id", "a long name of a column"]);
        let rows = [row(1, &["1", "x"])];
        let owned: Vec<Vec<String>> = core::iter::once(&header)
            .chain(&rows)
            .map(|row| row.cells().to_strings())
            .collect();
        let cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        let layout = TableLayout::new(&ColumnWidths::fit(&cells), 0, 2, metrics());
        // 2 列目の途中で切れる幅の窓。
        let width = layout.column_left(1).unwrap() + 60;
        let easy = EasyMotion::new(Vec::new(), vec![0, 1]);
        let commands = FramePainter::new(&layout, metrics(), palette(), PixelSize::new(width, 200))
            .with_easy(Some(&easy))
            .paint(core::slice::from_ref(&header), None, &view(&rows));
        let badges = fills_of(&commands, palette().cursor());
        assert_eq!(badges.len(), 2);
        assert!(
            badges
                .iter()
                .all(|badge| badge.origin().x() + badge.size().width() <= width)
        );
        assert_eq!(texts_of(&commands, Some(palette().background())).len(), 2);
    }

    /// 矩形の左・上・右・下。
    fn corners(rect: PixelRect) -> (u32, u32, u32, u32) {
        let (left, top) = (rect.origin().x(), rect.origin().y());
        (
            left,
            top,
            left + rect.size().width(),
            top + rect.size().height(),
        )
    }

    /// 矩形の集まりを囲む矩形の左・上・右・下。
    fn hull(rects: &[PixelRect]) -> Option<(u32, u32, u32, u32)> {
        let all = rects.iter().map(|rect| corners(*rect));
        Some((
            all.clone().map(|edges| edges.0).min()?,
            all.clone().map(|edges| edges.1).min()?,
            all.clone().map(|edges| edges.2).max()?,
            all.map(|edges| edges.3).max()?,
        ))
    }

    /// 選択の色の塗り `chosen` のうち、行番号の欄のものは枠 `frame` の高さの中、見出しの行のものは枠の幅の中にある。
    fn slides_inside(chosen: &[PixelRect], frame: PixelRect) {
        let (left, top, right, bottom) = corners(frame);
        let gutter: Vec<_> = chosen
            .iter()
            .filter(|rect| rect.origin().x() == 0)
            .collect();
        let heads: Vec<_> = chosen
            .iter()
            .filter(|rect| rect.origin().y() == 0 && rect.origin().x() > 0)
            .collect();
        assert!(!gutter.is_empty() && !heads.is_empty());
        let tall = |rect: &&PixelRect| corners(**rect).1 >= top && corners(**rect).3 <= bottom;
        let wide = |rect: &&PixelRect| corners(**rect).0 >= left && corners(**rect).2 <= right;
        assert!(gutter.iter().all(tall));
        assert!(heads.iter().all(wide));
    }

    /// カーソルの枠が動いている途中（ADR 0045）は、枠を途中の位置に描き、行番号と列の見出しの強調を枠と同じ位置へ滑らせる。
    #[test]
    fn the_cursor_frame_and_the_highlights_slide_while_moving() {
        use crate::cell_position::CellPosition;
        let header = row(0, &["a", "b", "c"]);
        let rows = [
            row(1, &["1", "2", "3"]),
            row(2, &["4", "5", "6"]),
            row(3, &["7", "8", "9"]),
            row(4, &["x", "y", "z"]),
        ];
        let owned: Vec<Vec<String>> = core::iter::once(&header)
            .chain(&rows)
            .map(|row| row.cells().to_strings())
            .collect();
        let cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        let layout = TableLayout::new(&ColumnWidths::fit(&cells), 0, 5, metrics());
        // 本体の 1 番目の 1 列目から、4 番目の 3 列目へ。120 ミリ秒のうち 60 ミリ秒。
        let moving = FocusMotion::new(CellPosition::new(1, 0), 120).at(60);
        let painted = |motion: Option<FocusMotion>| {
            FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
                .with_selection(Selection::at(CellPosition::new(4, 2)))
                .with_focus(motion)
                .paint(core::slice::from_ref(&header), None, &view(&rows))
        };
        let (from, to) = (
            layout.cell_rect(1, 0).unwrap(),
            layout.cell_rect(4, 2).unwrap(),
        );
        let wanted = nene_ledger_core::focus_motion::frame(from, to, 60, 120);
        assert!(wanted != from && wanted != to);
        let commands = painted(moving);
        // 枠の 4 辺だけ（選んだ範囲の外周は、着くまで描かない）。4 辺を囲む矩形が途中の枠。
        let outline = fills_of(&commands, palette().cursor());
        assert_eq!(outline.len(), 4);
        assert_eq!(hull(&outline), Some(corners(wanted)));
        // 行番号の強調は枠と同じ高さの中、列の見出しの強調は枠と同じ幅の中にだけある。
        slides_inside(&fills_of(&commands, palette().selection()), wanted);
        // 動き始めは前のセルの枠。着いた後（動きが無い）は、いつもの描き方と同じ。
        let start = fills_of(
            &painted(Some(FocusMotion::new(CellPosition::new(1, 0), 120))),
            palette().cursor(),
        );
        assert_eq!(start.first().map(|edge| edge.origin()), Some(from.origin()));
        assert_eq!(fills_of(&painted(None), palette().cursor()).len(), 8);
    }

    #[test]
    fn the_selection_and_the_cursor_are_marked() {
        use crate::cell_position::CellPosition;
        use crate::selection_mode::SelectionMode;
        let header = row(0, &["a", "b"]);
        let rows = [row(1, &["1", "2"]), row(2, &["3", "4"]), row(3, &["5"])];
        // 試しの本体はレコードの番号と同じ番目（1〜3）。その 2 列目を選び、カーソルは 3 番目（欠けたセル）。
        let selection = Selection::at(CellPosition::new(1, 1))
            .moved(CellPosition::new(3, 1), SelectionMode::Extend);
        let commands = paint_selected(Some(&header), &rows, Some(selection), 0);
        // 選んだセル 3 つ（欠けたセルも選択の色）＋ 選んだ行の行番号 3 つ ＋ 選んだ列の見出し 1 つ。
        assert_eq!(fills_of(&commands, palette().selection()).len(), 7);
        // カーソルの枠は太さ 2 の 4 辺。本体の 3 番目の行（表の 4 行目・y = 75）の 2 列目。
        let cursor_color = fills_of(&commands, palette().cursor());
        let outline: Vec<&PixelRect> = cursor_color
            .iter()
            .filter(|edge| edge.size().width().min(edge.size().height()) == 2)
            .collect();
        assert_eq!(outline.len(), 4);
        assert!(
            outline
                .iter()
                .all(|edge| edge.origin().y() >= 75 && edge.origin().y() < 100)
        );
        // 外周の枠は太さ 1。1 列の選択なので 3 つのセルの左右 6 辺 ＋ 上端 1 ＋ 下端 1。
        assert_eq!(cursor_color.len() - outline.len(), 8);
        // 枠はどの塗りよりも後ろに重ねる。
        assert!(matches!(
            commands.last(),
            Some(DrawCommand::Fill { color, .. }) if *color == palette().cursor()
        ));
    }

    #[test]
    fn selected_rows_and_columns_mark_their_numbers_and_headers() {
        use crate::cell_position::CellPosition;
        let header = row(0, &["a", "b"]);
        let rows = [row(1, &["1", "2"]), row(2, &["3", "4"])];
        let selection = Selection::at(CellPosition::new(2, 0));
        let commands = paint_selected(Some(&header), &rows, Some(selection), 0);
        let marked = fills_of(&commands, palette().selection());
        // 選んだセル ＋ その行の行番号（表の 3 行目・y = 50）＋ その列の見出し（y = 0）。
        assert_eq!(marked.len(), 3);
        assert!(
            marked
                .iter()
                .any(|rect| rect.origin() == PixelPoint::new(0, 50))
        );
        assert!(
            marked
                .iter()
                .any(|rect| rect.origin().y() == 0 && rect.origin().x() > 0)
        );
    }

    #[test]
    fn scrolling_right_hides_the_left_columns_but_keeps_row_numbers() {
        let rows = [row(0, &["left", "right"])];
        let commands = paint_selected(None, &rows, None, 1);
        assert_eq!(texts(&commands), vec!["1", "right"]);
    }

    #[test]
    fn the_rows_and_columns_of_the_selection_get_a_faint_band() {
        use crate::cell_position::CellPosition;
        let rows = [
            row(0, &["a", "b", "c"]),
            row(1, &["d", "e", "f"]),
            row(2, &["g", "h"]),
        ];
        // 本体の 1 番目の 2 列目（e）だけを選ぶ。
        let selection = Selection::at(CellPosition::new(1, 1));
        let commands = paint_selected(None, &rows, Some(selection), 0);
        // 同じ行の d・f と、同じ列の b・h が帯。2 行目（g の行）の 3 列目は欠けたセルで帯の外。
        assert_eq!(fills_of(&commands, palette().band()).len(), 4);
        // 帯の中の欠けたセルは「セルが無い」色のまま。
        let tall = [row(0, &["a", "b"]), row(1, &["c"])];
        let column_band =
            paint_selected(None, &tall, Some(Selection::at(CellPosition::new(0, 1))), 0);
        assert_eq!(fills_of(&column_band, palette().band()).len(), 1);
        // 選択が無ければ帯も無い。
        assert!(
            fills_of(
                &paint(PixelSize::new(800, 600), None, &rows),
                palette().band()
            )
            .is_empty()
        );
    }

    /// 問い `found` の印を付けて、本体の `rows`（カーソルは本体の 1 行目の 0 列目）を描く。
    fn paint_found(rows: &[ViewRow], found: &FindQuery, widths: &ColumnWidths) -> Vec<DrawCommand> {
        let header = row(0, &["a", "b"]);
        let layout = TableLayout::new(widths, 0, 10, metrics());
        FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
            .with_selection(Selection::at(crate::cell_position::CellPosition::new(1, 0)))
            .with_found(Some(found))
            .paint(core::slice::from_ref(&header), None, &view(rows))
    }

    /// 字の印の命令（書き直す文字列と範囲）。
    fn spans(commands: &[DrawCommand]) -> Vec<(&str, usize, usize)> {
        commands
            .iter()
            .filter_map(|command| match command {
                DrawCommand::TextSpan {
                    text,
                    start,
                    end,
                    color,
                    ink,
                    ..
                } => {
                    assert_eq!(
                        (*color, *ink),
                        (palette().found_text(), palette().found_ink())
                    );
                    Some((text.as_str(), *start, *end))
                }
                DrawCommand::Fill { .. } | DrawCommand::Text { .. } | DrawCommand::Line { .. } => {
                    None
                }
            })
            .collect()
    }

    /// 当たった字に印を付け、当たったセルは（選んでいなければ）当たったセルの色を背景にする。見出しの行は探さないので
    /// 印を付けない。カーソルのセルは選択の色のまま、字に印を付ける。印は同じ字を書いた後に置く（GitHub Issue #189）。
    #[test]
    fn found_cells_and_characters_are_marked_after_their_text() {
        let rows = [
            row(1, &["Tokyo", "kyoto"]),
            row(2, &["osaka", "TOKYO 東京¶"]),
        ];
        let found = FindQuery::new("tok", FindOptions::standard());
        let header_cells = [String::from("tok"), String::from("tok")];
        let owned: Vec<Vec<String>> = rows.iter().map(|row| row.cells().to_strings()).collect();
        let mut cells: Vec<&[String]> = owned.iter().map(Vec::as_slice).collect();
        cells.push(&header_cells);
        let commands = paint_found(&rows, &found, &ColumnWidths::fit(&cells));
        assert_eq!(
            spans(&commands),
            vec![("Tokyo", 0, 3), ("TOKYO 東京¶", 0, 3)]
        );
        // 当たったセルの背景は、選んでいない「TOKYO 東京¶」だけ（「Tokyo」はカーソルのセルで選択の色）。
        assert_eq!(fills_of(&commands, palette().found()).len(), 1);
        let text_at = |wanted: &str| {
            commands.iter().position(
                |command| matches!(command, DrawCommand::Text { text, .. } if text == wanted),
            )
        };
        let span_at = commands.iter().position(
            |command| matches!(command, DrawCommand::TextSpan { text, .. } if text == "Tokyo"),
        );
        assert!(text_at("Tokyo") < span_at);
        // 改行の後ろの当たりは表示の 1 行の `¶` の後ろの位置。
        let line = FindQuery::new("b", FindOptions::standard());
        let breaks = [row(1, &["a\r\nb", "x"])];
        let shown = breaks[0].cells().to_strings();
        let broken = paint_found(&breaks, &line, &ColumnWidths::fit(&[&shown]));
        assert_eq!(spans(&broken), vec![("a¶b", 3, 4)]);
    }

    /// 64 KiB を超える値は、描くたびに照らさない（印を付けない）。
    #[test]
    fn values_longer_than_the_limit_are_not_marked() {
        let long = alloc::format!("tok{}", "x".repeat(FOUND_LIMIT));
        let rows = [row(1, &["a", long.as_str()])];
        let found = FindQuery::new("tok", FindOptions::standard());
        let narrow = ColumnWidths::fit(&[&[String::from("a"), String::from("abcdef")][..]]);
        let commands = paint_found(&rows, &found, &narrow);
        assert!(spans(&commands).is_empty());
        assert!(fills_of(&commands, palette().found()).is_empty());
    }

    /// セルに収まらず `…` で切った値は、切った後ろの当たりを `…` の印で知らせる。
    #[test]
    fn a_match_past_the_cut_marks_the_ellipsis() {
        let rows = [row(1, &["x", "abcdefghij-tok"])];
        let found = FindQuery::new("tok", FindOptions::standard());
        let narrow = ColumnWidths::fit(&[&[String::from("x"), String::from("abcdef")][..]]);
        let commands = paint_found(&rows, &found, &narrow);
        let marks = spans(&commands);
        let [(text, start, end)] = marks.as_slice() else {
            panic!("印は 1 つ: {marks:?}");
        };
        assert!(text.ends_with('…'), "{text}");
        assert_eq!((*start, *end), (text.len() - '…'.len_utf8(), text.len()));
    }

    /// 見えない字の印は、背景はセルのまま、字は字の色と背景の中間の灰色で書き直す（GitHub Issue #269）。本物の `→` は書き直さない
    /// （VIEW-05・GitHub Issue #261）。
    #[test]
    fn invisible_character_marks_are_muted() {
        let rows = [row(1, &["a\tb", "x→y"])];
        let widths =
            ColumnWidths::fit(&[&[String::from("wide-wide"), String::from("wide-wide")][..]]);
        let layout = TableLayout::new(&widths, 0, 10, metrics());
        let commands = FramePainter::new(&layout, metrics(), palette(), PixelSize::new(800, 600))
            .with_selection(Selection::at(crate::cell_position::CellPosition::new(5, 5)))
            // 元の値（タブ）を持った行のまま（`view` は表示の文字列から作り直すので使わない）。
            .paint(&[], None, &TableView::from_rows(1, rows.to_vec(), None));
        let muted: Vec<(&str, usize, usize, Color)> = commands
            .iter()
            .filter_map(|command| match command {
                DrawCommand::TextSpan {
                    text,
                    start,
                    end,
                    color,
                    ink,
                    ..
                } if *ink == palette().text().mixed(palette().background(), MARK_FADE) => {
                    Some((text.as_str(), *start, *end, *color))
                }
                DrawCommand::Fill { .. }
                | DrawCommand::Text { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect();
        assert_eq!(muted, [("a→b", 1, 4, palette().background())]);
    }
}
