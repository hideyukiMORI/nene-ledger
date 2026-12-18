//! 開いたファイルの画面の状態。

pub mod pane_buffer;
use pane_buffer::PaneBuffer;
pub mod pane_position;
use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::ops::{Range, RangeInclusive};
use pane_position::PanePosition;

use crate::access::Access;
use crate::added_row_shape::AddedRowShape;
use crate::applied_recipe::AppliedRecipe;
use crate::bar_hit::BarHit;
use crate::bar_marks::BarMarks;
use crate::body_mapping::{body_count, body_of, record_of};
use crate::cell_display::single_line;
use crate::cell_editor::CellEditor;
use crate::cell_patch::CellPatch;
use crate::cell_position::CellPosition;
use crate::cell_restore::CellRestore;
use crate::cell_row::CellRow;
use crate::chrome_painter::ChromePainter;
use crate::click_count::ClickCount;
use crate::client_bands::{
    ClientBands, DETAIL_LINES, DETAIL_RULE, MAX_DETAIL_LINES, MIN_DETAIL_LINES,
};
use crate::clipboard_text::ClipboardText;
use crate::close_choice::CloseChoice;
use crate::close_prompt::ClosePrompt;
use crate::close_state::CloseState;
use crate::column_change::ColumnChange;
use crate::column_place::ColumnPlace;
use crate::column_shift::ColumnShift;
use crate::columns_notice::ColumnsNotice;
use crate::context_line::ContextLine;
use crate::cursor_moves::step_cursor;
use crate::cursor_step::CursorStep;
use crate::cut_mark::CutMark;
use crate::cut_record::CutRecord;
use crate::detail_content::DetailContent;
use crate::detail_key::DetailKey;
use crate::detail_painter::{
    CheckEncoding, DetailPainter, body_extent, pane_char_at, pane_index_at,
};
use crate::detail_pane::DetailPane;
use crate::detail_place::DetailPlace;
use crate::document_effect::DocumentEffect;
use crate::easy_motion::EasyMotion;
use crate::easy_step::EasyStep;
use crate::edit_commit::EditCommit;
use crate::edit_content::EditContent;
use crate::edit_history::EditHistory;
use crate::edit_mode::EditMode;
use crate::edit_step::EditStep;
use crate::edit_surface::EditSurface;
use crate::edit_target::EditTarget;
use crate::editing_cell::EditingCell;
use crate::export_format::ExportFormat;
use crate::export_notice::ExportNotice;
use crate::find_area::FindArea;
use crate::find_bound::FindBound;
use crate::find_completion::FindCompletion;
use crate::find_notice::FindNotice;
use crate::find_pass::FindPass;
use crate::find_run::FindRun;
use crate::find_scope::FindScope;
use crate::fixed_parts::FixedParts;
use crate::focus_track::FocusTrack;
use crate::format_summary::FormatSummary;
use crate::formula_memory::FormulaMemory;
use crate::formula_place::FormulaPlace;
use crate::formula_tally::FormulaTally;
use crate::found_cell::FoundCell;
use crate::frame_drag::FrameDrag;
use crate::frame_painter::FramePainter;
use crate::go_to_target::GoToTarget;
use crate::hover_target::HoverTarget;
use crate::index_summary::IndexSummary;
use crate::intent::Intent;
use crate::job_progress::JobProgress;
use crate::job_report::JobReport;
use crate::job_state::JobState;
use crate::line_hit::LineHit;
use crate::made_by::MadeBy;
use crate::mode_switch::ModeSwitch;
use crate::note_tone::NoteTone;
use crate::notice::Notice;
use crate::outside_change::OutsideChange;
use crate::outside_notice::OutsideNotice;
use crate::outside_watch::OutsideWatch;
use crate::paste_notice::PasteNotice;
use crate::paste_request::PasteRequest;
use crate::pending_paste::PendingPaste;
use crate::pointer_hold::PointerHold;
use crate::pointer_shape::PointerShape;
use crate::press_kind::PressKind;
use crate::ranges::Ranges;
use crate::read_only_notice::ReadOnlyNotice;
use crate::record_columns::added_display_width;
use crate::record_context_layout::RecordContextLayout;
use crate::record_notice::RecordNotice;
use crate::record_text::record_cells;
use crate::replace_completion::ReplaceCompletion;
use crate::replace_failure::ReplaceFailure;
use crate::replace_notice::ReplaceNotice;
use crate::replace_run::ReplaceRun;
use crate::row_band::RowBand;
use crate::row_change::RowChange;
use crate::row_place::RowPlace;
use crate::rows_notice::RowsNotice;
use crate::save_problem::SaveProblem;
use crate::scroll::Scroll;
use crate::scroll_bar::ScrollBar;
use crate::scroll_orientation::ScrollOrientation;
use crate::scrollbar_painter::ScrollbarPainter;
use crate::scrollbars::Scrollbars;
use crate::scrolling::{clamp_first, reveal_row, reveal_row_below};
use crate::search_stamp::SearchStamp;
use crate::selection::Selection;
use crate::selection_mode::SelectionMode;
use crate::selection_stats::SelectionStats;
use crate::selection_totals::SelectionTotals;
use crate::sheet_notice::SheetNotice;
use crate::sheet_plan::SheetPlan;
use crate::status_line::{
    cursor_status, format_status, formula_counts, formula_status, group_digits, notice_status,
    ragged_totals, reading_index_status, skipped_note, totals_status, width_status,
};
use crate::structure_check::StructureCheck;
use crate::structure_counts::StructureCounts;
use crate::structure_state::StructureState;
use crate::table_changes::TableChanges;
use crate::table_extent::TableExtent;
use crate::table_view::TableView;
use crate::thumb_state::ThumbState;
use crate::totals_request::TotalsRequest;
use crate::track_side::TrackSide;
use crate::tsv::{parse_tsv, tsv_cells};
use crate::unrepresentable_notice::UnrepresentableNotice;
use crate::view_row::ViewRow;
use crate::vim_grid::VimGrid;
use crate::vim_key::VimKey;
use crate::vim_trail::Place;
use crate::window_view::WindowView;
use crate::write_kind::WriteKind;
use crate::{prepared_replacement::PreparedReplacement, replacement_outcome::ReplacementOutcome};
use nene_ledger_core::cell_change::CellChange;
use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::char_advances::CharAdvances;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::column_order::ColumnOrder;
use nene_ledger_core::column_split::{Splitter, joined};
use nene_ledger_core::column_widths::{ColumnWidths, MAX_RESIZED_COLUMNS, MIN_COLUMN_COLUMNS};
use nene_ledger_core::comparison::Comparison;
use nene_ledger_core::display_width::display_columns;
use nene_ledger_core::draw_command::DrawCommand;
use nene_ledger_core::find_query::FindQuery;
use nene_ledger_core::formula::Formula;
use nene_ledger_core::formula_complete::{
    column_candidates, column_reference, function_candidates, open_column,
};
use nene_ledger_core::formula_error::FormulaError;
use nene_ledger_core::formula_fault::FormulaFault;
use nene_ledger_core::formula_outcome::FormulaOutcome;
use nene_ledger_core::formula_sheet;
use nene_ledger_core::frame::Frame;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::language::Language;
use nene_ledger_core::line_ending::LineEnding;
use nene_ledger_core::line_ending_counts::LineEndingCounts;
use nene_ledger_core::order_run::OrderRun;
use nene_ledger_core::palette::Palette;
use nene_ledger_core::palette_formula_word::PaletteFormulaWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::pixel_size::PixelSize;
use nene_ledger_core::pointer_point::PointerPoint;
use nene_ledger_core::preedit::Preedit;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::row_order::RowOrder;
use nene_ledger_core::scroll_axis::ScrollAxis;
use nene_ledger_core::structure_problem::StructureProblem;
use nene_ledger_core::table_detail_word::TableDetailWord;
use nene_ledger_core::table_find_word::TableFindWord;
use nene_ledger_core::table_hint_word::TableHintWord;
use nene_ledger_core::table_layout::{GRID_LINE, TableLayout};
use nene_ledger_core::table_replace_word::TableReplaceWord;
use nene_ledger_core::table_word::TableWord;
use nene_ledger_core::text_role::TextRole;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 開いたファイルの画面の状態。題名・固定した見出しの行・列の幅・本体の見えている行・索引の一括処理の状態。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    title: String,
    format: FormatSummary,
    /// 上に固定した見出しの行（続いた 0〜3 行・ADR 0034）。
    header: Vec<ViewRow>,
    /// 切り詰めた固定見出し。番号は原本の行IDで、本文の窓を差し替えても保持する。
    header_cuts: Vec<CutRecord>,
    widths: ColumnWidths,
    view: TableView,
    first_column: usize,
    /// 左に固定した列の数（表示の位置で数える・VIEW-01）。横の表示はこの次の列から。
    frozen: usize,
    selection: Selection,
    detail: DetailPane,
    /// 表示言語（ADR 0011）。文言と、文言の幅で決まる当たり判定の両方に使う。
    language: Language,
    notice: Option<Notice>,
    /// この表が覚えている式（最後に書いた式と、式で作った列ごとの式・ADR 0046 の補足）。ファイルにも設定にも書かない。
    formula: FormulaMemory,
    /// 見えている行のうち、上限で切り詰めたレコード（GitHub Issue #36）。
    cuts: Vec<CutRecord>,
    totals: SelectionTotals,
    /// 原本の検査結果と選んだ種類（ADR 0038）。
    structure: StructureState,
    /// 検索と置換で照らす所（列全体か矩形の範囲を選んで欄を開いたとき・GitHub Issue #411・#513）。
    find_area: FindArea,
    others: Vec<Selection>,
    order: Vec<usize>,
    totals_cache: crate::totals_cache::TotalsCache,
    hold: Option<PointerHold>,
    /// 指が乗っている、見た目の変わる所（つまみ・タイトルバーの「≡ 操作」・GitHub Issue #448）。
    hovered: Option<HoverTarget>,
    index: JobState,
    column_views: crate::column_views::ColumnViews,
    /// 指が見出しの列の境目の上にあるか（カーソルの形）。
    grip: bool,
    /// 選んだ範囲の枠のドラッグの段（掴めば範囲の値を動かす・EDIT-17・GitHub Issue #498）。
    frame: FrameDrag,
    /// 直している欄の中でコピー・切り取りした字（合成ルートが `field_text` で取る・GitHub Issue #474）。
    field_clip: crate::field_clipboard::FieldClipboard,
    /// 詳細ペインの本文の行の数（境の線で変える・設定に覚える・GitHub Issue #452）。
    detail_lines: u32,
    /// 詳細ペインの本文を見せる最初の行と、そのときのカーソルのセル（カーソルが動けば先頭に戻る・GitHub Issue #454）。
    detail_scroll: Option<(CellPosition, usize)>,
    /// UI が測った中身の字の送り幅（測る前は `None`・半角は `0` の幅・全角はその 2 倍とみなす・GitHub Issue #464）。
    advances: Option<Box<CharAdvances>>,
    /// 行の並び（ADR 0024 の層 1・ADR 0027）。
    rows: RowOrder,
    vim: crate::vim_state::VimState,
    projection: Option<crate::query_results::QueryResults>,
    /// 列の並び（ADR 0024 の層 1・ADR 0027）。表の列は、この並びの順（`t`）で数える。
    columns: ColumnOrder,
    /// 読んだ行の中で最も多い原本のセルの数（表の列の数は、ここから列の並びで数える）。
    source_width: usize,
    /// 元の行を確定して表示の読み直しを待っている（合成ルートの操作経路でも失わない）。
    record_reread: bool,
    /// 見出しの各行の、原本の順のセル（列を足し消ししたら並べ直す）。
    header_source: Vec<Vec<String>>,
    /// 書き換えたセル（ADR 0024 の層 2）。画面の表は原本 ＋ これから作る派生値。
    edits: CellEdits,
    /// 編集中のセル（ADR 0026）。
    editor: Option<CellEditor>,
    /// カーソルの枠の動き（設定の時間と、途中の動き・ADR 0045）。
    focus: FocusTrack,
    /// Ctrl+Enter で書いている間の欄（書けなければ戻す・EDIT-02・GitHub Issue #203）。
    filling: Option<CellEditor>,
    /// 裏で保存か書き出しをしている間は、その種類（直すことと保存を受けない）。していなければ `None`。
    writing: Option<WriteKind>,
    /// 原本が外から変わったか（変わっていれば、読み直すまで表を動かさない）と、書き換えを捨てて読み直す問いの状態
    /// （ADR 0039）。
    outside: OutsideWatch,
    /// 閉じる手順（ADR 0026 の決定 7）。
    closing: CloseState,
    /// 元に戻す・やり直すの履歴（UNDO-01）。保存の後も残す。
    history: EditHistory,
    /// 開いた直後（保存した直後）の行と列の並び。ふだんは原本のまま、新しい表は足した 1 行と 3 列
    /// （未保存かの基準・ADR 0028 の決定 2）。
    baseline: (Vec<OrderRun>, Vec<OrderRun>),
    /// 原本のファイルが無い新しい表か（Ctrl+S が名前を付けて保存になる・ADR 0028 の決定 4）。
    untitled: bool,
    /// 裏の保存の進み具合（書いたバイト数・書く見込みのバイト数・SAVE-02）。
    save_progress: Option<(u64, u64)>,
    /// 原本の行を読むのを待っている貼り付け（ADR 0029・`paste_rows` で書く）。
    pasting: Option<PendingPaste>,
    /// 切り取りの枠（ADR 0029 の決定 5）。表を変える操作・Esc・編集で消える。
    cut: Option<CutMark>,
    /// 古い完成結果を区別する要求番号。
    search_request: u64,
    /// 前に探した問い（F3 で続けて探す・ADR 0030 の決定 1）。
    find_query: Option<FindQuery>,
    /// 進んでいる検索。
    finding: Option<FindRun>,
    /// 見つけたセルが下に入ったら困る、表に重なった面（窓の座標・開いている検索と置換のパレット・GitHub Issue #286）。
    cover: Option<PixelRect>,
    /// 進んでいる全部の置換（数えている間と、件数を見せている間・ADR 0030 の決定 6）。
    replacing: Option<ReplaceRun>,
    /// 求めたコピーが切り取りなら、その範囲（`copy_text` で枠を作る）。
    cutting: Option<Selection>,
    /// 読み取り専用か（表の値・行・列を変える操作を止める・EDIT-13・GitHub Issue #238）。
    access: Access,
    /// 最後に意図を取り込んだときの窓（窓の行が持つ列を決める・ADR 0033 の決定 1）。まだ無ければ `None`。
    window: Option<WindowView>,
}

/// 窓を知る前（開いた直後）に、窓の行が持つ元の列の数（左から・高い解像度の画面に下限の幅の列を並べても足りる数・
/// ADR 0033 の決定 1）。
pub const FIRST_HELD_COLUMNS: usize = 1_024;

/// 一度にコピーする行の上限。
pub const MAX_COPY_ROWS: u64 = 100_000;

/// 全行を読む列操作の行の数 `lines`（見出し・前書き・追加行を含む）が上限を超えるか。
const fn over_column_limit(lines: u64) -> bool {
    lines > MAX_COPY_ROWS
}
/// 見出しの列の境目として押せる、境目の左右の画素（100% のとき・Issue #64）。
const COLUMN_GRIP: u32 = 4;
/// 選んだ範囲の枠として掴める、枠の内と外の画素（100% のとき・EDIT-17・GitHub Issue #498）。広いと、セルの端から範囲を
/// 選び始めたつもりのドラッグが値を動かしてしまうので、枠の線（2 画素）とその外の 2 画素に留める。
const FRAME_GRIP: u32 = 2;
/// 詳細ペインと表の境の線を掴める上下の幅（画素・100% のとき・GitHub Issue #452）。
const PANE_GRIP: u32 = 3;
/// 詳細ペインを広げても表に残す行の数（見出しの行を除く・GitHub Issue #452）。
const MIN_TABLE_ROWS: u32 = 3;
/// 列を移すときの、落とす位置の線の太さ（画素・100% のとき・ほかの帯と同じ 3）。
const DROP_LINE: u32 = 3;

/// 列全体・すべての選択の行の終わり（ファイルの終わりまで・数えるときは本体の最後の行で切る）。
pub const TO_END: u64 = u64::MAX;

/// セルの上で押してからドラッグとみなすまでの指の動き（画素・100% のとき・アクセシビリティ）。
const DRAG_THRESHOLD: u32 = 6;

/// 溝を押し続けたとき、繰り返し始めるまでの時計の刻み（50ms × 10 = 500ms）。
pub const REPEAT_DELAY_TICKS: u64 = 10;

/// その場で集計する行の上限。超えれば裏で集計する（Issue #43）。
pub const MAX_TOTAL_ROWS: u64 = 100_000;
/// 一度にコピーする文字列の上限（バイト）。X11 の 1 つの要求に収める（INCR はまだ）。
pub const MAX_COPY_BYTES: usize = 4 * 1024 * 1024;

/// 1 回の貼り付けで書くセルの上限（ADR 0029 の決定 4）。
pub const MAX_PASTE_CELLS: u128 = 1_000_000;
/// 1 回の貼り付けで書く行の上限（貼る行は全部の列を原本から読むので、コピーと同じ上限・GitHub Issue #153）。
pub const MAX_PASTE_ROWS: u64 = MAX_COPY_ROWS;
/// 1 回の貼り付けで書く列の上限（Excel の列の数と同じ・GitHub Issue #153）。
pub const MAX_PASTE_COLUMNS: usize = 16_384;
/// 貼るクリップボードの文字列の上限（バイト・ADR 0029 の決定 4）。
pub const MAX_PASTE_BYTES: usize = 64 * 1024 * 1024;

/// 足した列の幅（半角の字数・ADR 0027）。
const NEW_COLUMN_WIDTH: u32 = 8;

/// 新しい表の行の数（ADR 0028 の決定 2）。
const BLANK_ROWS: u64 = 1;

/// 新しい表の列の数（ADR 0028 の決定 2）。
const BLANK_COLUMNS: usize = 3;

impl Document {
    /// 題名（タイトルバーに書く）・読み方の要約（状態の行に書く）・見出しのレコードの番号（無ければ `None`）・
    /// 先頭から読んだ行 `rows` から始める。
    /// 列の幅は、見出しと先頭の行から決めて固定する（VIEW-02）。カーソルは左上のセル。詳細ペインは開いておく（初めて使う人が
    /// 開閉のキーに気づけるよう、見出しの行に案内を出す）。索引はまだ知らせが無い。
    #[must_use]
    pub fn open(
        title: String,
        format: FormatSummary,
        header: Option<HeaderRows>,
        rows: Vec<CellRow>,
    ) -> Self {
        let header = header_rows_in(header, &rows);
        let shape = initial_shape(&header, rows);
        Self::open_rows((title, format), header, shape)
    }

    /// 題名と読み方の要約・見出しの行・`initial_shape` が決めた形（原本の幅・初めの選択・見えている行）から始める。
    fn open_rows(
        (title, format): (String, FormatSummary),
        header: Vec<ViewRow>,
        (source_width, selection, view): (usize, Selection, TableView),
    ) -> Self {
        Self {
            title,
            format,
            widths: initial_widths(&header, &view),
            header_cuts: Vec::new(),
            header_source: header.iter().map(|row| row.values().to_strings()).collect(),
            header,
            view,
            first_column: 0,
            frozen: 0,
            // 前書きの行があれば、カーソルはその後ろのデータの 1 行目（本体の「前書きの行の数」番目・OPEN-11・GitHub
            // Issue #273）。表示の先頭は動かさない（前書きも見える）。
            selection,
            detail: DetailPane::Open,
            language: Language::Japanese,
            notice: None,
            formula: FormulaMemory::empty(),
            cuts: Vec::new(),
            totals: SelectionTotals::Hidden,
            structure: StructureState::unasked(),
            find_area: FindArea::whole(),
            others: Vec::new(),
            order: Vec::new(),
            totals_cache: crate::totals_cache::TotalsCache::empty(),
            hold: None,
            hovered: None,
            index: JobState::Waiting,
            column_views: crate::column_views::ColumnViews::empty(),
            grip: false,
            frame: FrameDrag::Idle,
            field_clip: crate::field_clipboard::FieldClipboard::empty(),
            detail_lines: DETAIL_LINES,
            detail_scroll: None,
            advances: None,
            rows: RowOrder::whole(),
            vim: crate::vim_state::VimState::new(),
            projection: None,
            columns: ColumnOrder::whole(),
            source_width,
            record_reread: false,
            edits: CellEdits::empty(),
            editor: None,
            focus: FocusTrack::still(),
            filling: None,
            writing: None,
            outside: OutsideWatch::unchanged(),
            closing: CloseState::Open,
            history: EditHistory::empty(),
            baseline: whole_orders(),
            untitled: false,
            save_progress: None,
            pasting: None,
            cut: None,
            search_request: 0,
            find_query: None,
            finding: None,
            cover: None,
            replacing: None,
            cutting: None,
            access: Access::Writable,
            window: None,
        }
    }

    /// 原本の無い新しい表（ADR 0028 の決定 2）。原本は空で、行の並びに足した 1 行、列の並びに足した 3 列。見出しの行は無い。
    /// この形を開いた直後とする（何も打たなければ未保存でない・Undo で消えない）。
    #[must_use]
    pub fn blank(language: Language, format: FormatSummary) -> Self {
        let mut document = Self::open(String::new(), format, None, Vec::new());
        let _row = document.rows.insert(0, BLANK_ROWS);
        let _columns = document.columns.insert(0, BLANK_COLUMNS);
        document.columns_inserted(0, &[NEW_COLUMN_WIDTH; BLANK_COLUMNS]);
        document.baseline = (
            document.rows.runs().to_vec(),
            document.columns.runs().to_vec(),
        );
        document.untitled = true;
        document.set_language(language);
        document
    }

    /// 書き換えたセル（保存で store に渡す・ADR 0025）。
    #[must_use]
    pub const fn edits(&self) -> &CellEdits {
        &self.edits
    }

    /// 保存に渡す差分の全部（行の並び・セルの書き換え・足した行の書き方・ADR 0027 の決定 5）。
    #[must_use]
    pub fn changes(&self) -> TableChanges<'_> {
        let ending = self
            .format
            .line_endings()
            .dominant()
            .unwrap_or(LineEnding::CrLf);
        let shape = AddedRowShape::new(self.columns.len(self.logical_source_width()), ending);
        TableChanges::new((&self.rows, &self.columns), &self.edits, shape)
    }

    /// 書き出し対象の選択用。全行・表示行とも見出しを含めない。
    #[must_use]
    pub fn export_counts(&self) -> Option<(u64, u64)> {
        let shown = self.projection.as_ref()?.len();
        let all = body_count(self.rows.len(self.records()?), self.file_header());
        Some((all, shown))
    }

    /// 行の表示条件があるときだけ、表示順の書き出しに使う範囲を得る。
    #[must_use]
    pub fn export_view(&self) -> Option<crate::export_view::ExportView> {
        Some(crate::export_view::ExportView::new(
            self.projection.as_ref()?,
            self.file_header(),
        ))
    }

    /// 元の形式を保つ別ファイル用の並び。表示中の見出しと本文を取り、通常保存の順序には触れない。
    #[must_use]
    pub fn visible_copy_order(&self) -> Option<RowOrder> {
        let source = self.records()?;
        let total = self.rows.len(source);
        let view = self.export_view()?;
        if view.records() == 0 || view.records() > MAX_COPY_ROWS {
            return None;
        }
        let mut positions = Vec::with_capacity(usize::try_from(view.lines()).ok()?);
        for line in 0..view.lines() {
            let original = view.original(line)?;
            if original >= total {
                return None;
            }
            positions.push(original);
        }
        let runs = self.sorted_runs(&positions)?;
        positions.sort_unstable();
        positions.dedup();
        if u64::try_from(positions.len()).ok()? != view.lines() {
            return None;
        }
        let mut order = self.rows.clone();
        order.remove(0, total);
        order.restore(0, runs);
        Some(order)
    }

    /// 連続した選択範囲の書き出し。列全体なら見出しを含め、本文の矩形なら選んだセルだけ。
    /// 索引の完成までは最後の行が確定しないので対象にしない。
    #[must_use]
    pub fn export_selection(&self) -> Option<crate::export_view::ExportView> {
        self.records()?;
        if !self.others.is_empty() || self.row_total() == 0 {
            return None;
        }
        let (top, bottom) = (self.selection.top_left(), self.selection.bottom_right());
        let whole = top.body() == 0 && bottom.body() == TO_END;
        let (first, last) = self.row_span();
        let count = last.checked_sub(first)?.checked_add(1)?;
        let width = self.columns.len(self.logical_source_width());
        if bottom.column() >= width {
            return None;
        }
        let columns = (top.column()..=bottom.column())
            .map(|i| self.source_column(i))
            .collect();
        Some(crate::export_view::ExportView::selected(
            self.projection.as_ref(),
            (self.file_header(), whole),
            (first, count),
            columns,
        ))
    }

    /// 保存していない変更があるか（セルの書き換え・行の並び・列の並び）。未保存の印・保存・閉じるときの確認・
    /// 読み方を変えてよいかの判断は、すべてこれで決める（GitHub Issue #107）。編集中のセルは確定するまで数えない。
    #[must_use]
    pub fn has_unsaved(&self) -> bool {
        !self.edits.is_empty()
            || self.rows.runs() != self.baseline.0.as_slice()
            || self.columns.runs() != self.baseline.1.as_slice()
    }

    /// 編集中のセル。
    #[must_use]
    pub const fn editor(&self) -> Option<&CellEditor> {
        self.editor.as_ref()
    }

    /// 裏で保存しているか。
    #[must_use]
    pub const fn is_saving(&self) -> bool {
        self.writing.is_some()
    }

    /// 閉じる手順の状態。`Finished` なら UI が窓を閉じる。
    #[must_use]
    pub const fn close_state(&self) -> CloseState {
        self.closing
    }

    /// 閉じるよう求められた（× のボタン・Alt+F4・窓の管理者）。編集中なら確定する。
    /// 未保存の書き換えが無く、保存もしていなければ `true`（すぐ閉じてよい）。あれば尋ねる画面を出して `false`。
    pub fn ask_close(&mut self) -> bool {
        if self.closing == CloseState::Finished {
            return true;
        }
        self.commit_edit();
        if !self.has_unsaved() && self.writing.is_none() {
            self.closing = CloseState::Finished;
            return true;
        }
        if self.closing == CloseState::Open {
            self.closing = CloseState::Asking;
        }
        false
    }

    /// 尋ねる画面を出している間の意図。尋ねていなければ `None`（ふだんの意図として続ける）。
    fn close_intent(&mut self, intent: Intent, window: WindowView) -> Option<DocumentEffect> {
        match self.closing {
            CloseState::Open => return None,
            // 保存後終了の待機でもEscは今の保存を取り消せる。
            CloseState::AfterSave => {
                return Some(if self.writing.is_some() && intent == Intent::Cancel {
                    DocumentEffect::StopSaving
                } else {
                    DocumentEffect::Stay
                });
            }
            CloseState::Finished => return Some(DocumentEffect::Stay),
            CloseState::Asking => {}
        }
        let choice = ClosePrompt::new(window)
            .in_language(self.language)
            .choice_for(intent);
        Some(choice.map_or(DocumentEffect::Stay, |choice| self.choose_close(choice)))
    }

    /// 尋ねる画面で `choice` を選んだ。
    fn choose_close(&mut self, choice: CloseChoice) -> DocumentEffect {
        match choice {
            CloseChoice::Cancel => {
                self.closing = CloseState::Open;
                DocumentEffect::Stay
            }
            CloseChoice::Discard => {
                self.closing = CloseState::Finished;
                DocumentEffect::Stay
            }
            CloseChoice::Save => {
                self.closing = CloseState::AfterSave;
                if self.writing.is_some() {
                    // 今の保存が終われば閉じる。
                    DocumentEffect::Stay
                } else if self.untitled || self.outside.rescuable() {
                    DocumentEffect::SaveAs
                } else {
                    DocumentEffect::Save
                }
            }
        }
    }

    /// 裏の保存を始めた（`DocumentEffect::Save` を受けて合成ルートが呼ぶ）。
    pub fn begin_saving(&mut self) {
        self.writing = Some(WriteKind::Save);
        self.save_progress = None;
    }

    /// 裏の書き出しを始めた（ADR 0036）。終わるまで直すことと保存を受けない（保存と同じ）。
    pub fn begin_exporting(&mut self) {
        self.writing = Some(WriteKind::Export);
        self.save_progress = None;
    }

    /// 通常保存の背景検査から確認へ移る。保存後終了と編集禁止は保つ。
    /// 終了した窓や保存していない文書には遅れた確認を出さない。
    pub fn await_save_confirmation(&mut self) -> bool {
        if self.writing != Some(WriteKind::Save) {
            return false;
        }
        match self.closing {
            CloseState::Finished => {
                self.writing = None;
                false
            }
            CloseState::Asking => {
                self.closing = CloseState::Open;
                true
            }
            CloseState::Open | CloseState::AfterSave => true,
        }
    }

    /// 往復文字の確認へ移る。走査中の閉じる要求は保留せず解除し、編集は引き続き止める。
    /// 既に閉じると決まった窓は再び開かない。
    pub fn await_export_confirmation(&mut self) -> bool {
        if self.closing == CloseState::Finished {
            self.writing = None;
            return false;
        }
        self.closing = CloseState::Open;
        true
    }

    /// 書き出し前の確認を取り消し、表を再び編集できるようにする。
    pub fn cancel_export(&mut self) {
        self.writing = None;
        if self.closing != CloseState::Finished {
            self.closing = CloseState::Open;
        }
        self.notice = Some(Notice::Export(ExportNotice::Failed(SaveProblem::Cancelled)));
    }

    /// 形式 `format` で書き出した。題名・未保存の印・履歴・書き換えは変えない（ADR 0036 の決定 3）。
    pub fn exported(&mut self, format: ExportFormat) -> DocumentEffect {
        self.writing = None;
        self.notice = Some(Notice::Export(ExportNotice::Written(format)));
        if self.closing != CloseState::AfterSave {
            return DocumentEffect::Stay;
        }
        // 書き出しは原本の保存ではない。閉じる前に、未保存の編集を通常の経路で保存する。
        if self.has_unsaved() {
            self.choose_close(CloseChoice::Save)
        } else {
            self.closing = CloseState::Finished;
            DocumentEffect::Stay
        }
    }

    /// 書き出せなかった。理由 `notice` を知らせる。表せない字のあるセルがあったなら、最初のセル `first`（表の行の位置・
    /// 列の位置）へ移る（ADR 0036 の決定 5）。
    pub fn export_failed(
        &mut self,
        notice: ExportNotice,
        first: Option<(u64, usize)>,
        window: WindowView,
    ) -> DocumentEffect {
        self.writing = None;
        if self.closing == CloseState::AfterSave {
            self.closing = CloseState::Open;
        }
        let effect = match first {
            Some((row, column)) => {
                self.apply(Intent::GoTo(GoToTarget::at_cell(row, column)), window)
            }
            None => DocumentEffect::Stay,
        };
        self.notice = Some(Notice::Export(notice));
        effect
    }

    /// 書き出す先を打ち直したので、「今のファイルと同じ」の知らせを消す（次に尋ねる上書きの問いと食い違わない）。
    pub fn export_retargeted(&mut self) {
        if self.notice == Some(Notice::Export(ExportNotice::SameFile)) {
            self.notice = None;
        }
    }

    /// 窓が前面に来たときに比べた、原本の様子を覚える（`None` は開いたときのまま・ADR 0039 の決定 1）。変わっていれば
    /// 状態の行で知らせ続け、読み直すまで表を動かさない。
    pub fn set_outside(&mut self, change: Option<OutsideChange>) {
        self.set_outside_rescue(change, false);
    }

    /// 読み直しで失われる変更。保存の印とは別に、まだ確定していない入力欄も保護する。
    fn has_reload_edits(&self) -> bool {
        self.has_unsaved() || self.editor.is_some()
    }

    /// 外部変更と、保持した古い原本から別名保存できるかを覚える。
    pub fn set_outside_rescue(&mut self, change: Option<OutsideChange>, rescuable: bool) {
        self.outside
            .observe(change, rescuable, self.has_reload_edits());
    }

    /// 外部変更後の選択を尋ねているか。
    #[must_use]
    pub const fn outside_question(&self) -> bool {
        self.outside.asking() && matches!(self.closing, CloseState::Open)
    }

    /// 原本が外から変わっていれば、その様子。
    #[must_use]
    pub const fn outside(&self) -> Option<OutsideChange> {
        self.outside.change()
    }

    /// 読み直しを求められた。読み直してよければ `true`。書き換えがあれば、捨てることになるので一度尋ね（`false`）、
    /// 続けてもう一度求められたら `true`（ADR 0039 の決定 3 の「書き換えを捨てて読み直す」）。
    pub fn reload_requested(&mut self) -> bool {
        let allowed = self.outside.reload_requested(self.has_reload_edits());
        if !allowed {
            self.notice = Some(Notice::Outside(OutsideNotice::DiscardToReload));
        }
        allowed
    }

    /// 外部変更後の選択。古い索引で行を読ませる効果は返さない。
    fn outside_intent(&mut self, intent: Intent, window: WindowView) -> Option<DocumentEffect> {
        if self.outside.change().is_none() || self.closing != CloseState::Open {
            return None;
        }
        if self.outside.asking() && self.writing.is_some() {
            if intent == Intent::Cancel {
                self.outside.ask(false);
                return Some(DocumentEffect::StopSaving);
            }
            return Some(DocumentEffect::Stay);
        }
        if self.outside.asking() {
            let choice = ClosePrompt::outside(window, self.outside.rescuable())
                .in_language(self.language)
                .choice_for(intent);
            let effect = match choice {
                Some(CloseChoice::Save) => {
                    self.outside.ask(false);
                    self.commit_edit();
                    DocumentEffect::SaveAs
                }
                Some(CloseChoice::Discard) => {
                    self.outside.confirm_reload();
                    DocumentEffect::Reload(window)
                }
                Some(CloseChoice::Cancel) => {
                    self.outside.ask(false);
                    DocumentEffect::Stay
                }
                None => DocumentEffect::Stay,
            };
            return Some(effect);
        }
        if intent == Intent::SaveAs && self.outside.rescuable() && self.writing.is_none() {
            self.commit_edit();
            return Some(DocumentEffect::SaveAs);
        }
        if intent == Intent::Save && self.writing.is_none() && self.has_reload_edits() {
            self.outside.ask(true);
            return Some(DocumentEffect::Stay);
        }
        None
    }

    /// 原本が外から変わった知らせ（書き換えが残っているかを添える）。
    fn stale_notice(&self, change: OutsideChange) -> Notice {
        Notice::Outside(OutsideNotice::Stale {
            change,
            edited: self.has_reload_edits(),
        })
    }

    /// 元の列の番号で言った、今のカーソルのセル（読み直した後に同じ所へ戻るのに使う）。
    #[must_use]
    pub fn cursor_target(&self) -> GoToTarget {
        let cursor = self.selection.cursor();
        GoToTarget::at_cell(
            self.original_line(self.line_of(cursor.body())).unwrap_or(0),
            self.source_column(cursor.column()),
        )
    }

    /// 裏の仕事の途中なので受けない、という知らせ（保存か書き出しか）。
    const fn busy_notice(&self) -> Notice {
        match self.writing {
            Some(WriteKind::Export) => Notice::Export(ExportNotice::Busy),
            Some(WriteKind::Save) | None => Notice::StillSaving,
        }
    }

    /// 保存した後の履歴。ふだんは残し、触ったセルのファイルの値を保存した値に進める（保存の後も元に戻せる）。
    /// 行を足し消しした手があれば、保存の後は原本のレコードの番号が変わるので、履歴を残せない（ADR 0027）。
    /// 規則で変換した原本は保存時に置き換わる。全行の旧値を差分には持たない。履歴を捨てるときは、当てた手順の
    /// 「当てた後の変更」を捨てる前の履歴で決めて引き継ぐ（ADR 0054 の追記 #1410）。
    fn history_after_save(&mut self) {
        if self.history.has_row_steps()
            || !self.rows.is_whole()
            || !self.columns.is_whole()
            || self.edits.transformed_columns().next().is_some()
        {
            let conditions = self.check_query();
            let kept = self.history.take_recipe().and_then(|recipe| {
                let changed = recipe.changed_after(&self.history, conditions.as_deref())?;
                Some((recipe, changed))
            });
            self.history.clear_after_save();
            if let Some((recipe, changed)) = kept {
                let recipe = recipe.after_clear(changed, &mut self.history);
                self.history.set_recipe(recipe);
            }
        } else {
            self.history.saved(&self.edits);
        }
    }

    /// 手順 `recipe` を当て終えた。`before` は当てる前の戻せる手の数（[`Self::undo_depth`]）。当てた直後の履歴と
    /// 検査の条件を印にし、実行の記録に手順と「当てた後の変更」を書けるようにする（ADR 0054 の追記 #1410）。
    pub fn mark_recipe(&mut self, recipe: AppliedRecipe, before: usize) {
        let conditions = self.check_query();
        let marked = recipe.marked(before, &mut self.history, conditions);
        self.history.set_recipe(marked);
    }

    /// 戻せる手の数。
    #[must_use]
    pub fn undo_depth(&self) -> usize {
        self.history.undo_count()
    }

    /// 結果の作り方：当てた手順（当てた手を戻していれば無し）と当てた後の変更の有無、式で作った列の名前と式（作った順）。
    #[must_use]
    pub fn made_by(&self) -> MadeBy {
        let conditions = self.check_query();
        let recipe = self.history.recipe().and_then(|recipe| {
            let changed = recipe.changed_after(&self.history, conditions.as_deref())?;
            Some((recipe.clone(), changed))
        });
        MadeBy::new(recipe, self.formula_entries())
    }

    /// 裏の保存が `written` バイトを書いた（見込みは `total` バイト・SAVE-02）。状態の行に割合を出す。
    pub fn save_progress(&mut self, written: u64, total: u64) {
        if self.writing.is_some() {
            self.save_progress = Some((written, total));
        }
    }

    /// 保存して、置き換えた後のファイルを同じ読み方で開き直した。書き換えを空にし、索引は作り直しを待つ。
    /// カーソルと表示の位置は保ち、今の位置から読み直させる。`written_edits` は保存の計画に使った、符号化と改行統一後の値。
    pub fn saved(&mut self, written_edits: CellEdits) -> DocumentEffect {
        // 保存が成功してから、符号化・復号した実際の値を見出しと履歴の原本基準へ渡す。
        // 過去の入力値（Undo/Redoの手）そのものは変えない。
        self.edits = written_edits;
        self.source_width = self.logical_source_width();
        self.writing = None;
        let written = self
            .edits_in_table()
            .fold(0_u64, |sum, _| sum.saturating_add(1));
        let arranged = self.rows.runs() != self.baseline.0.as_slice()
            || self.columns.runs() != self.baseline.1.as_slice();
        self.history_after_save();
        // 保存したファイルは、今の行と列の並びで書かれている。見出しは新しい位置と列の順に置き直す。見出しのセルの
        // 書き換え（直した名前・複製した列の名前）は保存したファイルの値なので、書き換えを空にする前に写す（写さないと、
        // 保存したとたんに画面の見出しが前の名前に戻る・GitHub Issue #496）。
        self.keep_saved_header();
        self.edits = CellEdits::empty();
        self.source_width = self.columns.len(self.logical_source_width());
        self.rows = RowOrder::whole();
        self.formula
            .saved(&self.columns, self.widths.columns().len());
        self.keep_saved_column_views();
        self.columns = ColumnOrder::whole();
        self.baseline = (self.rows.runs().to_vec(), self.columns.runs().to_vec());
        self.editor = None;
        self.index = JobState::Waiting;
        // 保存したファイルの索引を作り終えたら数え直す（GitHub Issue #391）。
        self.structure.set_check(StructureCheck::Unasked);
        self.notice = Some(Notice::Saved {
            cells: written,
            arranged,
            format: self.format,
        });
        if self.closing == CloseState::AfterSave {
            self.closing = CloseState::Finished;
        }
        DocumentEffect::Read {
            first_body: self.view.first_body(),
        }
    }

    /// 保存の後の見出し（[`Self::saved`] が書き換えを空にする前に呼ぶ）。新しい位置と列の順に置き直し、書き換えた見出しの
    /// セルは書き換えた値にする。名前を直していなければ、読んだ行のまま（窓の行が持つ列の範囲を保つ・ADR 0033 の決定 1）。
    fn keep_saved_header(&mut self) {
        let renamed = self
            .header
            .iter()
            .any(|row| self.edits.touches_row(row.row()));
        if renamed || !self.columns.is_whole() {
            self.header_source = self
                .header
                .iter()
                .zip(&self.header_source)
                .map(|(row, source)| self.saved_header_row(row.row(), source))
                .collect();
        }
        let Some(lines) = self.header_line() else {
            return;
        };
        self.header_cuts = self
            .header_cuts
            .iter()
            .filter_map(|cut| {
                self.rows
                    .position_of(RowId::Source(cut.record()))
                    .map(|line| CutRecord::new(line, cut.total_bytes()))
            })
            .collect();
        let header = core::mem::take(&mut self.header);
        self.header = header
            .into_iter()
            .zip(&self.header_source)
            .zip(lines.lines())
            .map(|((header, cells), line)| {
                let values = if renamed {
                    CellRow::new(cells)
                } else {
                    header.values().clone()
                };
                ViewRow::from_values(line, values).with_row(RowId::Source(line))
            })
            .collect();
    }

    /// 保存したファイルの見出しの行 `row`（原本の順のセル `source`）のセル（表の列の順・書き換えたセルは書き換えた値）。
    fn saved_header_row(&self, row: RowId, source: &[String]) -> Vec<String> {
        let mut cells = self.arranged(&CellRow::new(source));
        for (column, id) in self.table_ids().into_iter().enumerate() {
            let Some(CellValue::Text(name)) = self.edits.get(row, id) else {
                continue;
            };
            if cells.len() <= column {
                cells.resize(column.saturating_add(1), String::new());
            }
            if let Some(cell) = cells.get_mut(column) {
                cell.clone_from(name);
            }
        }
        cells
    }

    /// 名前を付けて保存して、保存先のファイルを同じ読み方で開き直した。題名を `title` に替え、窓は保存先を指す
    /// （ADR 0028 の決定 5）。後は [`Self::saved`] と同じ。
    /// 改行の内訳は保存先の先頭から数え直した `line_endings`（新しい表は、書くまで改行が無い）。
    pub fn saved_as(
        &mut self,
        title: String,
        line_endings: LineEndingCounts,
        written_edits: CellEdits,
    ) -> DocumentEffect {
        self.title = title;
        self.format = FormatSummary::new(self.format.format(), line_endings);
        self.untitled = false;
        self.saved(written_edits)
    }

    /// 名前を付けて保存して書けたが、保存先を開けなかった。窓は前の原本と差分のまま（題名・書き換え・新しい表かは
    /// 変えない）。保存して閉じると選んでいれば、書けたので閉じる。
    pub fn reopen_failed_after_save_as(&mut self) {
        self.writing = None;
        if self.closing == CloseState::AfterSave {
            self.closing = CloseState::Finished;
        }
        self.notice = Some(Notice::ReopenFailed);
    }

    /// 名前を付けて保存の保存先を選ばずにやめた。保存して閉じると選んでいたなら、閉じずに戻る。
    pub fn save_as_cancelled(&mut self) {
        if self.closing == CloseState::AfterSave && self.writing.is_none() {
            self.closing = CloseState::Open;
        }
    }

    /// 原本のファイルが無い新しい表か。
    #[must_use]
    pub const fn is_untitled(&self) -> bool {
        self.untitled
    }

    /// 保存できなかった。書き換えは残す。
    pub fn save_failed(&mut self, problem: SaveProblem) {
        self.writing = None;
        // 保存して閉じると選んでいても、保存できなければ閉じない（書き換えを失わない）。
        if self.closing == CloseState::AfterSave {
            self.closing = CloseState::Open;
        }
        self.notice = Some(match problem {
            SaveProblem::Unrepresentable(character) => self
                .unrepresentable(character)
                .unwrap_or(Notice::SaveFailed(problem)),
            SaveProblem::ChangedOutside
            | SaveProblem::Locked
            | SaveProblem::HardLinked
            | SaveProblem::NoSpace { .. }
            | SaveProblem::Interrupted
            | SaveProblem::Unplannable
            | SaveProblem::Untitled
            | SaveProblem::Cancelled
            | SaveProblem::Other => Notice::SaveFailed(problem),
        });
    }

    /// 文字コードで表せない字 `character` のある、書き換えたセルの最初の位置（表示の行と列）と、そのセルの数（GitHub
    /// Issue #393）。見つからなければ（並びに無い行や列）`None`。
    fn unrepresentable(&self, character: char) -> Option<Notice> {
        let found: Vec<(u64, usize)> = self
            .edits_in_table()
            .filter_map(|(line, column, value)| {
                matches!(value, CellValue::Text(text) if text.contains(character))
                    .then_some((line, column))
            })
            .collect();
        let cells = u64::try_from(found.len()).unwrap_or(u64::MAX);
        let (line, column) = found.into_iter().min()?;
        Some(Notice::Unrepresentable(UnrepresentableNotice {
            character,
            encoding: self.format.format().encoding(),
            line,
            column,
            cells,
        }))
    }

    /// いまの行・列に残る編集と、その表での位置。成功・失敗の通知で同じ範囲を使う。
    fn edits_in_table(&self) -> impl Iterator<Item = (u64, usize, &CellValue)> {
        self.changes().edits_in_table()
    }

    /// Ctrl+S。編集中なら確定してから、書き換えがあれば保存させる。
    fn save_request(&mut self) -> DocumentEffect {
        self.commit_edit();
        if self.untitled {
            return DocumentEffect::SaveAs;
        }
        if !self.has_unsaved() {
            self.notice = Some(Notice::NothingToSave);
            return DocumentEffect::Stay;
        }
        DocumentEffect::Save
    }

    /// 分割時に今見えている行と選択を出発点にする。編集中の入力は複製しない。
    #[must_use]
    pub fn fork_pane(&self) -> PaneBuffer {
        PaneBuffer::capture(self)
    }

    /// 同じ原本の別領域と表示状態だけを交換する。再描画時は描き終えてから元に戻す。
    pub fn exchange_pane(&mut self, other: &mut PaneBuffer) {
        PaneBuffer::exchange_pane(self, other);
    }

    /// 別のペインに移る前に表示位置と選択だけを取り出す（ADR 0050）。
    #[must_use]
    pub fn pane_position(&self) -> PanePosition {
        PanePosition::capture(self)
    }

    /// 表の現在の大きさに合わせて位置を戻し、読み直す本体の先頭を返す。
    #[must_use]
    pub fn restore_pane(&mut self, position: PanePosition, window: WindowView) -> u64 {
        PanePosition::restore_pane(self, position, window)
    }

    /// 題名（タイトルバーに書く）。
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// 窓の名前（自前のタイトルバーと OS の窓の名前）。未保存の書き換えがあれば頭に印を付ける（WIN-01・ADR 0026 の決定 7）。
    #[must_use]
    pub fn window_name(&self) -> String {
        // 読み取り専用の印はファイル名の直後に付ける（「名前 — NeNe Ledger」ならアプリ名の前・EDIT-13）。
        let title = match (self.is_read_only(), self.title.split_once(" — ")) {
            (false, _) => self.title.clone(),
            (true, Some((name, app))) => {
                format!(
                    "{} — {app}",
                    self.hint_text(TableHintWord::ReadOnly, &[name])
                )
            }
            (true, None) => self.hint_text(TableHintWord::ReadOnly, &[&self.title]),
        };
        if self.has_unsaved() {
            format!("● {title}")
        } else {
            title
        }
    }

    /// 読み方の要約（文字コード・方言・改行の内訳）。
    #[must_use]
    pub fn format_summary(&self) -> FormatSummary {
        self.format
    }

    /// 固定した見出しの行（上から・無ければ空・ADR 0034）。
    #[must_use]
    pub fn header(&self) -> &[ViewRow] {
        &self.header
    }

    /// 列 `column`（表示だけの入れ替えの前の列）の名前。見出しの各行のその列の値を上から「 / 」でつなぐ（空の値は飛ばす・ADR 0034 の決定 3）。
    /// 見出しが無いか、どの行にも値が無ければ `None`。
    #[must_use]
    pub fn column_name(&self, column: usize) -> Option<String> {
        self.joined_column_name(column, ViewRow::cells)
    }

    /// 途中までしか読めない見出しは名前の一致判定に使わない。
    pub(crate) fn checked_column_name(&self, column: usize) -> Option<String> {
        if self.header.iter().any(|row| self.header_is_cut(row.row())) {
            return None;
        }
        self.joined_column_name(column, ViewRow::values)
    }

    fn joined_column_name(&self, column: usize, cells: fn(&ViewRow) -> &CellRow) -> Option<String> {
        // 書き換えた見出しのセル（列の複製で写した名前・GitHub Issue #488）は、書き換えた値（表の見出しと同じ）。
        let names: Vec<String> = self
            .header
            .iter()
            .filter_map(|row| {
                // 見出しの行に無いセル（見出しが短い）も、名前を直していればその名前（GitHub Issue #526）。
                match self.edits.get(row.row(), self.column_id(column)) {
                    Some(CellValue::Text(name)) => Some(name.clone()),
                    Some(CellValue::Absent) => None,
                    None => cells(row).get(column).map(String::from),
                }
            })
            .filter(|name| !name.is_empty())
            .collect();
        (!names.is_empty()).then(|| names.join(" / "))
    }

    /// 本体の見えている行。
    #[must_use]
    pub fn view(&self) -> &TableView {
        &self.view
    }

    /// 列の幅（字数）。
    #[must_use]
    pub fn widths(&self) -> &ColumnWidths {
        &self.widths
    }

    /// 索引の状態。
    #[must_use]
    pub fn index(&self) -> JobState {
        self.index
    }

    /// 読んだ原本の行 `rows` のセルの数を覚える（表の列の数を数える元）。
    fn see_source(&mut self, rows: &[CellRow]) {
        let widest = rows.iter().map(CellRow::len).max().unwrap_or(0);
        self.source_width = self.source_width.max(widest);
    }

    /// 原本で観測した幅と、有効な行の書き直しの幅を合わせる。
    fn logical_source_width(&self) -> usize {
        self.source_width.max(self.history.rewritten_width())
    }

    /// 元の行の確定後、表示を読み直す位置。`show` が受け取るまで要求を残す。
    #[must_use]
    pub fn record_reread(&self) -> Option<u64> {
        (self.record_reread && self.outside.change().is_none())
            .then(|| self.line_of(self.view.first_body()))
    }

    /// 表の列の同一性（表の列の順）。
    fn table_ids(&self) -> Vec<ColumnId> {
        self.columns
            .columns(self.columns.len(self.logical_source_width()))
    }

    /// 1始まりの列番号と明示した見方を受け付ける。既定の文字列に戻すと設定を外す。
    pub fn set_column_view(&mut self, input: &str) -> bool {
        let Some((index, method)) =
            crate::row_query::column_view(input, self.widths.columns().len())
        else {
            return false;
        };
        let id = self.column_id(index);
        if method == Comparison::Text {
            self.column_views.comparisons.remove(&id);
        } else {
            self.column_views.comparisons.insert(id, method);
        }
        true
    }

    /// 表の列（0始まり）の既定の比較方法。表示の並びや列幅とは独立。
    #[must_use]
    pub fn column_view(&self, index: usize) -> Comparison {
        self.column_views
            .comparisons
            .get(&self.column_id(index))
            .copied()
            .unwrap_or(Comparison::Text)
    }

    /// 照合を始める時点で省略した比較方法を確定し、再実行でも同じ条件を使える形にする。
    #[must_use]
    pub fn resolve_row_query(&self, input: &str) -> String {
        crate::row_query::resolve_methods(input, |index| self.column_view(index))
    }

    /// 表の `column` 列目の同一性（書き換えの差分を引く鍵）。
    fn column_id(&self, column: usize) -> ColumnId {
        self.columns
            .column_at(column)
            .unwrap_or(ColumnId::Source(column))
    }

    /// 原本の順のセル `cells` を、表の列の順に並べた行（列を足し消ししていなければそのまま）。足した列は空のセル。
    /// 原本に無いセルは、後ろに書くセルが無ければ書かない（「セルが無い」のまま）。セルごとに `String` を作らず 1 本の
    /// 文字列で作る（GitHub Issue #22）。
    fn arranged_row(&self, cells: &CellRow) -> CellRow {
        if self.columns.is_whole() {
            return cells.clone();
        }
        CellRow::collect(self.arranged_columns(cells).iter().map(|id| match id {
            ColumnId::Source(source) => cells.get(*source).unwrap_or(""),
            ColumnId::Added(_) => "",
        }))
    }

    /// 原本または追加セルのある最後の表位置までの列。途中の欠落は空欄になる。
    fn arranged_columns(&self, cells: &CellRow) -> Vec<ColumnId> {
        let mut ids = self.table_ids();
        let width = ids
            .iter()
            .rposition(|id| match id {
                ColumnId::Source(source) => *source < cells.len(),
                ColumnId::Added(_) => true,
            })
            .map_or(0, |last| last.saturating_add(1));
        ids.truncate(width);
        ids
    }

    /// [`Self::arranged_row`] と同じ並びを、読んだ行 `cells` を持ち主ごと受け取って作る（列を足し消ししていなければ写さずに
    /// そのまま使う・窓の行を 2 組持たない・GitHub Issue #22）。
    fn arranged_owned(&self, cells: CellRow) -> CellRow {
        if self.columns.is_whole() {
            cells
        } else {
            self.arranged_row(&cells)
        }
    }

    /// [`Self::arranged_row`] と同じ並びを、セルごとの `String` で（書き換えを重ねるコピーと集計の写し）。
    fn arranged(&self, cells: &CellRow) -> Vec<String> {
        if self.columns.is_whole() {
            return cells.to_strings();
        }
        self.arranged_row(cells).to_strings()
    }

    pub(crate) fn checked_values(
        &self,
        column: usize,
        values: &alloc::collections::BTreeMap<String, u64>,
    ) -> alloc::collections::BTreeSet<String> {
        let Some(test) = self
            .projection
            .as_ref()
            .and_then(|view| view.filter_on(column))
        else {
            return values.keys().cloned().collect();
        };
        let query = crate::row_query::RowQuery::parse(&alloc::format!(":filter 1 {test}"), 1);
        values
            .keys()
            .filter(|value| query.as_ref().is_some_and(|q| q.accepts(value)))
            .cloned()
            .collect()
    }

    /// 画面に出ている検査の結果の条件（`:recheck` で同じ条件を当て直す文字列）。検査の結果が無ければ `None`（ADR 0053）。
    #[must_use]
    pub fn check_query(&self) -> Option<String> {
        self.projection
            .as_ref()
            .and_then(crate::query_results::QueryResults::recheck)
            .map(String::from)
    }

    /// 表の列ごとの名前（見出しの行から・途中までしか読めない見出しや名前の無い列は空）。要確認の行の書き出しに使う（ADR 0053）。
    #[must_use]
    pub fn check_labels(&self) -> Vec<String> {
        (0..self.widths.columns().len())
            .map(|column| self.checked_column_name(column).unwrap_or_default())
            .collect()
    }

    /// 適用中の検査だけを再編集する。値による絞り込みや並べ替えは欄に持ち込まない。
    #[must_use]
    pub fn check_editor(&self) -> Option<String> {
        self.projection.as_ref()?.check_editor()
    }

    /// 見出しから選んだ条件を、適用中のほかの条件と合わせる。
    #[must_use]
    pub fn column_query(&self, input: &str) -> String {
        if input == ":recheck" {
            return String::from(
                self.projection
                    .as_ref()
                    .and_then(crate::query_results::QueryResults::recheck)
                    .unwrap_or(input),
            );
        }
        self.projection
            .as_ref()
            .filter(|view| view.filtered())
            .map_or_else(
                || {
                    if crate::query_results::QueryResults::clearing(input) {
                        String::from(":clear")
                    } else {
                        String::from(input)
                    }
                },
                |view| view.combined(input),
            )
    }

    /// 画面の行の条件の文（並べ替え・絞り込み・検査を `;` でつないだもの）。条件が無ければ `None`（手順の保存・ADR 0052）。
    #[must_use]
    pub fn row_query_text(&self) -> Option<String> {
        self.projection
            .as_ref()
            .map(|view| String::from(view.input()))
    }

    /// 行番号で隠した行があるか（`:hide`・手順には書けない・ADR 0052 の決定 4）。
    #[must_use]
    pub fn has_hidden_rows(&self) -> bool {
        self.hidden_rows().count() > 0
    }

    /// 表示の列の順が表の列の順と違えば、違う最後の所までの見出しを表示の順で返す（`:template` に渡せる形・ADR 0052）。
    /// 見出しを名前で決められない列は `None` の要素にする。同じ順なら `None`。
    #[must_use]
    pub fn template_names(&self) -> Option<Vec<Option<String>>> {
        let count = self.widths.columns().len();
        let last = (0..count).rev().find(|&i| self.source_column(i) != i)?;
        Some(
            (0..=last)
                .map(|i| self.checked_column_name(self.source_column(i)))
                .collect(),
        )
    }

    /// 表示の左端から列全体で選んだ列の見出し（選んでいない列は表の順のまま）。`:template` をその名前で当て直すと今の
    /// 並べ方と選び方になる（手順の保存が並べ方の段階を書くのに使う・ADR 0052）。そうでない選び方なら `None`。
    #[must_use]
    pub fn template_selection(&self) -> Option<Vec<String>> {
        let (top, bottom) = (self.selection.top_left(), self.selection.bottom_right());
        if top.column() != 0 || top.body() != 0 || bottom.body() != TO_END {
            return None;
        }
        let count = self.widths.columns().len();
        let length = bottom.column().checked_add(1)?;
        let picked: alloc::collections::BTreeSet<usize> =
            (0..length).map(|i| self.source_column(i)).collect();
        let rest = (0..count).filter(|id| !picked.contains(id));
        if !rest.eq((length..count).map(|i| self.source_column(i))) {
            return None;
        }
        (0..length)
            .map(|i| self.checked_column_name(self.source_column(i)))
            .collect()
    }

    /// 見出しを除いた本文の行の数。索引を作り終えるまでは `None`（手順の確認で「全 N 行」に使う・ADR 0052）。
    #[must_use]
    pub fn body_rows(&self) -> Option<u64> {
        Some(body_count(
            self.rows.len(self.records()?),
            self.file_header(),
        ))
    }

    /// 表示だけの並べ替え・絞り込みが有効か。
    #[must_use]
    pub const fn projected(&self) -> bool {
        self.projection.is_some()
    }

    /// いまの行の表示条件（絞り込み・並べ替え・`None` は無い）。グループ集計の明細から戻すときのために取っておく
    /// （ADR 0055 の決定 2 の 6）。戻すときは [`Self::project`] に渡す。
    #[must_use]
    pub fn row_view(&self) -> Option<crate::query_results::QueryResults> {
        self.projection.clone()
    }

    /// 表示を切り替える。読み直し前の行や選択を新しい位置に流用しない。
    pub fn project(
        &mut self,
        results: Option<crate::query_results::QueryResults>,
    ) -> DocumentEffect {
        let hidden = self.hidden_rows();
        let results = results.map(|view| view.at_revision(self.content_revision()));
        self.set_projection(results, hidden)
    }

    /// 表示が表のままでないか（絞り込み・並べ替え・隠した行・表示の列の順のどれかがある）。
    #[must_use]
    pub fn display_changed(&self) -> bool {
        self.projection.is_some()
            || (0..self.widths.columns().len()).any(|column| self.source_column(column) != column)
    }

    /// 表示だけを表のままに戻す：絞り込み・並べ替え・隠した行・表示の列の順と選び方を外す（原本と編集は変えない）。
    /// 手順を当てる前に呼び、当てた結果が前の画面の状態に依らないようにする（ADR 0052 の決定 18）。
    pub fn reset_display(&mut self) -> DocumentEffect {
        self.order = Vec::new();
        self.first_column = 0;
        self.set_projection(None, crate::hidden_rows::HiddenRows::empty())
    }

    /// 確認時の列と見出しを固定する。読み取り専用では確認だけできる。
    pub(crate) fn transform_target(
        &self,
        preview: &crate::transform_preview::TransformPreview,
    ) -> Option<nene_ledger_core::column_transform::ColumnTransform> {
        if self.is_read_only()
            || self.outside().is_some()
            || self.editor.is_some()
            || self.writing.is_some()
        {
            return None;
        }
        let index = preview.column.checked_sub(1)?;
        self.widths.columns().get(index)?;
        Some(nene_ledger_core::column_transform::ColumnTransform {
            column: self.column_id(index),
            header: self.header_record(),
            rule: preview.rule.clone(),
        })
    }

    pub(crate) fn apply_transform(
        &mut self,
        rule: nene_ledger_core::column_transform::ColumnTransform,
    ) -> bool {
        if !self.can_change_columns_or_rows() {
            return false;
        }
        self.cut = None;
        self.history.record_transform(rule, &mut self.edits);
        self.totals_cache.invalidate();
        self.notice = None;
        true
    }

    /// 現在の全行の表示順を保存対象にする。原本は保存まで変えず、1回の Undo で元の並びに戻す。
    /// 隠れた行・絞り込み・同じ順・索引の未完成・一括編集の上限超過なら変更しない。
    pub fn apply_sorted_rows(&mut self) -> Option<DocumentEffect> {
        if self.editor.is_some() || self.outside().is_some() || !self.can_change_columns_or_rows() {
            return None;
        }
        let records = self.rows.len(self.records()?);
        let header = self.file_header();
        let count = body_count(records, header);
        if count == 0 || count > MAX_COPY_ROWS || header.is_some_and(|h| h.end() > records) {
            return None;
        }
        let positions = self.projection.as_ref()?.full_sort(records, header)?;
        let split = usize::try_from(header.map_or(0, HeaderRows::first)).ok()?;
        let (before, after) = positions.split_at_checked(split)?;
        let first = self.sorted_runs(before)?;
        let last = self.sorted_runs(after)?;
        // 行の同一性と全位置の検証を終えてから、本文だけを抜き、見出しの両側に戻す。
        let effect = self.project(None);
        let mut steps: Vec<_> = self
            .remove_body_rows(0, count.saturating_sub(1))
            .into_iter()
            .map(EditStep::Rows)
            .collect();
        for (at, runs) in [(0, first), (header.map_or(0, HeaderRows::end), last)] {
            if !runs.is_empty() {
                self.rows.restore(at, runs.clone());
                steps.push(EditStep::Rows(RowChange::Inserted { at, runs }));
            }
        }
        self.history
            .record_batch(steps, Vec::new(), &mut self.edits);
        self.notice = Some(Notice::Rows(RowsNotice::Moved(count)));
        Some(effect)
    }

    /// 確認時の内容と表示を保持。位置の列は共有する。
    #[must_use]
    pub fn filtered_deletion(&self) -> Option<(u64, crate::query_results::QueryResults)> {
        let view = self.projection.as_ref()?;
        self.deletion_mask(view)?;
        Some((self.content_revision(), view.clone()))
    }

    pub(crate) fn stale_duplicates(&self) -> bool {
        self.projection
            .as_ref()
            .is_some_and(|view| view.stale_duplicates(self.content_revision()))
    }

    pub(crate) fn stale_unique_checks(&self) -> bool {
        self.projection.as_ref().is_some_and(|view| {
            view.checks()
                .iter()
                .any(|check| view.stale_unique(self.content_revision(), check))
        })
    }

    fn deletion_mask(&self, view: &crate::query_results::QueryResults) -> Option<Vec<bool>> {
        if self.stale_duplicates() || self.stale_unique_checks() {
            return None;
        }
        let records = self.rows.len(self.records()?);
        let header = self.file_header();
        if body_count(records, header) > MAX_COPY_ROWS || header.is_some_and(|h| h.end() > records)
        {
            return None;
        }
        view.filtered_rows(records, header)
    }

    /// 確認した表示行だけを取り除く。非表示を解除し、残りは保存順のままにする。
    pub fn delete_filtered_rows(
        &mut self,
        revision: u64,
        view: &crate::query_results::QueryResults,
    ) -> Option<DocumentEffect> {
        if self.editor.is_some()
            || self.outside().is_some()
            || !self.can_change_columns_or_rows()
            || revision != self.content_revision()
            || self.projection.as_ref() != Some(view)
        {
            return None;
        }
        let deleted = self.deletion_mask(view)?;
        let records = u64::try_from(deleted.len()).ok()?;
        let kept: Vec<_> = (0_u64..)
            .zip(deleted)
            .filter_map(|(i, remove)| (!remove).then_some(i))
            .collect();
        if records.checked_sub(u64::try_from(kept.len()).ok()?)? != view.len() {
            return None;
        }
        let runs = self.sorted_runs(&kept)?;
        let effect = self.set_projection(None, crate::hidden_rows::HiddenRows::empty());
        let old = self.rows.remove(0, records);
        self.rows.restore(0, runs.clone());
        self.history.record_batch(
            vec![
                EditStep::Rows(RowChange::Removed { at: 0, runs: old }),
                EditStep::Rows(RowChange::Inserted { at: 0, runs }),
            ],
            Vec::new(),
            &mut self.edits,
        );
        self.notice = Some(Notice::Rows(RowsNotice::Removed(view.len())));
        Some(effect)
    }

    fn sorted_runs(&self, positions: &[u64]) -> Option<Vec<OrderRun>> {
        let mut runs = Vec::with_capacity(positions.len());
        for &position in positions {
            runs.push(match self.rows.row_at(position)? {
                RowId::Source(first) => OrderRun::Source {
                    first,
                    count: Some(1),
                },
                RowId::Added(row) => OrderRun::Added(vec![row]),
            });
        }
        Some(runs)
    }

    fn hidden_rows(&self) -> crate::hidden_rows::HiddenRows {
        self.projection
            .as_ref()
            .map_or_else(crate::hidden_rows::HiddenRows::empty, |view| {
                view.hidden().clone()
            })
    }

    /// 操作欄の行番号は保存順。選択だけは現在の見た目から保存位置へ戻す。
    pub fn change_row_visibility(&mut self, input: &str) -> Option<DocumentEffect> {
        let records = self.rows.len(self.records()?);
        self.apply_visibility(crate::row_visibility::RowVisibility::parse(input, records)?)
    }

    fn apply_visibility(
        &mut self,
        action: crate::row_visibility::RowVisibility,
    ) -> Option<DocumentEffect> {
        use crate::row_visibility::RowVisibility;
        let header = self.file_header();
        let mut hidden = self.hidden_rows();
        match action {
            RowVisibility::ShowAll => hidden = crate::hidden_rows::HiddenRows::empty(),
            RowVisibility::Show(range) => hidden.show(range),
            RowVisibility::ShowProjected(range) => {
                hidden.show_positions(self.projection.as_ref()?.projected_gap(range)?);
            }
            RowVisibility::Hide(range) => hidden.hide(core::iter::once(range), header),
            RowVisibility::HideSelection => self.hide_selection(&mut hidden)?,
        }
        let query = self.projection.take();
        Some(self.set_projection(query, hidden))
    }

    fn hide_selection(&self, hidden: &mut crate::hidden_rows::HiddenRows) -> Option<()> {
        let header = self.file_header();
        if self.ranges().is_multiple() || self.row_total() == 0 {
            return None;
        }
        let (first, last) = self.row_span();
        if self
            .projection
            .as_ref()
            .is_some_and(crate::query_results::QueryResults::filtered)
        {
            let ranges = (first..=last).filter_map(|body| {
                let line = self.original_line(self.line_of(body))?;
                Some(line..line.checked_add(1)?)
            });
            hidden.hide(ranges, header);
        } else {
            let start = self.original_line(self.line_of(first))?;
            let end = self.original_line(self.line_of(last))?.checked_add(1)?;
            hidden.hide(core::iter::once(start..end), header);
        }
        Some(())
    }

    fn set_projection(
        &mut self,
        results: Option<crate::query_results::QueryResults>,
        hidden: crate::hidden_rows::HiddenRows,
    ) -> DocumentEffect {
        self.focus.end_entry();
        self.projection = crate::query_results::QueryResults::masked(
            results,
            hidden,
            self.rows.len(self.records().unwrap_or(0)),
            self.file_header(),
        );
        self.totals_cache.select_visible();
        self.others.clear();
        self.view = TableView::from_rows(0, Vec::new(), None);
        let mut column = self.selection.cursor().column();
        if let Some(check) = self
            .projection
            .as_ref()
            .and_then(crate::query_results::QueryResults::check)
        {
            column = self.display_column(check.column);
            if let Some(window) = self.window {
                self.first_column = self.reveal_column(column, window);
            }
        }
        self.selection = Selection::at(CellPosition::new(0, column));
        self.hold = None;
        self.totals_cache.invalidate();
        self.cut = None;
        self.find_area = FindArea::whole();
        self.finding = None;
        self.replacing = None;
        self.notice = None;
        self.cuts.clear();
        DocumentEffect::Read { first_body: 0 }
    }

    fn original_line(&self, line: u64) -> Option<u64> {
        let Some(view) = &self.projection else {
            return Some(line);
        };
        view.original_line(line, self.file_header())
    }

    fn shown_row(&self, line: u64) -> Option<RowId> {
        self.rows.row_at(self.original_line(line)?)
    }

    fn shown_position(&self, row: RowId) -> Option<u64> {
        let original = self.rows.position_of(row)?;
        self.visible_line(original)
    }

    fn visible_line(&self, original: u64) -> Option<u64> {
        let Some(view) = &self.projection else {
            return Some(original);
        };
        view.visible_line(original, self.file_header())
    }

    /// 本体の `body` 番目の行の、行の並びの位置（読み始める所・前書きと見出しも数える）。
    #[must_use]
    pub fn line_of(&self, body: u64) -> u64 {
        record_of(body, self.header_line())
    }

    /// 行の並びの位置 `first_line` から `count` 行の区間（合成ルートが区間ごとに原本を読み、足した行は空の行にして
    /// 位置の順に `show`・`copy_text`・`count_totals` に渡す・ADR 0027）。
    #[must_use]
    pub fn runs_from(&self, first_line: u64, count: u64) -> Vec<OrderRun> {
        if !self.projected() {
            return self.rows.slice(first_line, count);
        }
        let mut runs = Vec::new();
        for line in first_line..first_line.saturating_add(count) {
            let Some(row) = self.shown_row(line) else {
                break;
            };
            Self::push_row(&mut runs, row);
        }
        runs
    }

    fn push_row(runs: &mut Vec<OrderRun>, row: RowId) {
        match row {
            RowId::Source(record) => {
                if let Some(OrderRun::Source {
                    first,
                    count: Some(length),
                }) = runs.last_mut()
                    && first.saturating_add(*length) == record
                {
                    *length = length.saturating_add(1);
                    return;
                }
                runs.push(OrderRun::Source {
                    first: record,
                    count: Some(1),
                });
            }
            RowId::Added(id) => runs.push(OrderRun::Added(alloc::vec![id])),
        }
    }

    /// 位置 `first_line` から読んだ行 `rows` に差し替える（動いた先）。見出しは除き、列が増えていればその列の幅だけを足す。
    /// 足した行は空のセルで表の幅まで埋める。見出しを除いて行が残らなければ差し替えない。
    pub fn show(&mut self, first_line: u64, rows: Vec<CellRow>) {
        self.record_reread = false;
        self.see_source(&rows);
        let mut ids = None;
        let shown: Vec<ViewRow> = rows
            .into_iter()
            .zip(first_line..)
            .map(|(cells, line)| {
                let row = self.shown_row(line).unwrap_or(RowId::Source(line));
                match row {
                    RowId::Source(_) => ViewRow::from_values(line, self.arranged_owned(cells)),
                    RowId::Added(_) => {
                        let columns = ids.get_or_insert_with(|| self.table_ids());
                        let width = added_display_width(&self.edits, row, columns);
                        ViewRow::from_values(
                            line,
                            CellRow::collect(core::iter::repeat_n("", width)),
                        )
                    }
                }
                .with_row(row)
                .numbered(self.original_line(line).unwrap_or(line))
            })
            .collect();
        let view = TableView::from_rows(first_line, shown, self.header_line());
        // 行を全部消した表は、空のまま見せる（前の行を残さない）。
        let emptied = self
            .records()
            .is_some_and(|records| self.body_lines(records) == 0);
        if view.rows().is_empty() && !emptied {
            return;
        }
        // 見出しも渡す（まだ幅を決めていない列の仮の幅と、初めて窓に入った列の幅に見出しの名前を含める・ADR 0033 の決定 3）。
        let fresh: Vec<&ViewRow> = self.header.iter().chain(view.rows()).collect();
        // この読みで初めて幅が決まる列（新しい列・まだ決めていなかった列）は、測った字の幅でも入り切るようにする
        // （GitHub Issue #530。決めてある列の幅は変えない・VIEW-02）。
        let was_open: Vec<bool> = (0..self.widths.columns().len())
            .map(|column| self.widths.is_unsettled(column))
            .collect();
        widen_to(&mut self.widths, &fresh);
        if let Some(advances) = self.advances.as_deref() {
            let settled: Vec<usize> = (0..self.widths.columns().len())
                .filter(|&column| was_open.get(column).copied().unwrap_or(true))
                .filter(|&column| !self.widths.is_unsettled(column))
                .collect();
            widen_measured(
                &mut self.widths,
                advances,
                (&fresh, self.header.len()),
                settled,
            );
        }
        self.view = view;
        self.finish_vim_line();
        self.cuts.clear();
    }

    /// 窓 `view` の本体に全部入る行の数（タイトルバー・縁・見出しの行・詳細ペイン・下の状態の行を除く・少なくとも 1）。1 画面の移動の量。
    #[must_use]
    pub fn page_rows(&self, view: WindowView) -> u64 {
        let row = TableLayout::row_height_for(view.content_metrics()).max(1);
        // 上に固定した行（見出しか、見出しが無ければ列の番号）の分を除く。
        let body = self
            .bars(view)
            .body()
            .size()
            .height()
            .saturating_sub(row.saturating_mul(self.fixed_rows()));
        u64::from((body / row).max(1))
    }

    /// 詳細ペインの開閉。
    #[must_use]
    pub fn detail(&self) -> DetailPane {
        self.detail
    }

    /// 表示言語。
    #[must_use]
    pub fn language(&self) -> Language {
        self.language
    }

    /// 表示言語を `language` にする（開いた直後と、言語を替えたとき）。作ったばかりの表は日本語。
    pub fn set_language(&mut self, language: Language) {
        self.language = language;
        if self.untitled {
            let word = Word::Desktop(nene_ledger_core::desktop_word::DesktopWord::Untitled);
            self.title = format!("{} — NeNe Ledger", wording::text(language, word));
        }
    }

    /// 詳細ペインの開閉を、残した設定のとおりにする（開いた直後）。
    pub fn set_detail(&mut self, detail: DetailPane) {
        self.detail = detail;
    }

    /// 選択。
    #[must_use]
    pub fn selection(&self) -> Selection {
        self.selection
    }

    /// 表示の最初の列（横に動く列の最初。固定した列はその左に残る）。
    #[must_use]
    pub fn first_column(&self) -> usize {
        self.first_column
    }

    /// 左に固定した列の数（表示の位置で数える・VIEW-01）。
    #[must_use]
    pub fn frozen_columns(&self) -> usize {
        self.frozen
    }

    /// 窓 `window` での利用者の意図を取り込み、合成ルートがすることを返す。カーソル・選択・横の表示はすぐ変える。
    /// 縦の表示の先頭（本体の何番目か）が変わるなら、そこから読ませる。末尾は索引を作り終えて行の数が分かってから。
    /// コピーなら選択の行を読ませる（大きすぎれば知らせるだけ）。前の知らせは消す。
    pub fn apply(&mut self, intent: Intent, window: WindowView) -> DocumentEffect {
        let before = self.focus_anchor();
        let tab = self.track_entry(intent);
        let effect = self.apply_guarded(intent, window);
        // カーソルが別のセルへ動いていれば、枠を動かし始める（セルを編集している間は動かさない・ADR 0045）。
        let after = self.focus_anchor();
        if tab && let (Some(from), Some(to)) = (before, after) {
            self.focus.tabbed(from, to);
        }
        self.focus.follow(before, after, self.editor.is_none());
        effect
    }

    /// 連続入力の起点を保てるのは表の単一セルだけ。通常の移動と取り消しでリセットする。
    fn track_entry(&mut self, intent: Intent) -> bool {
        let tab = matches!(
            intent,
            Intent::Advance(CursorStep::Right | CursorStep::Left)
        );
        let in_table = !self.vim.enabled
            && self.focus_anchor().is_some()
            && self.renaming().is_none()
            && self.record_editor().is_none()
            && self
                .editor
                .as_ref()
                .is_none_or(|editor| editor.surface() == EditSurface::Cell);
        if !in_table
            || matches!(
                intent,
                Intent::Move { .. }
                    | Intent::Point { .. }
                    | Intent::DoubleClick { .. }
                    | Intent::Cancel
                    | Intent::Advance(CursorStep::Up)
                    | Intent::GoTo(_)
                    | Intent::Undo
                    | Intent::Redo
                    | Intent::FillSelection
                    | Intent::Detail(_)
                    | Intent::Edit(EditTarget::Header)
                    | Intent::OpenPalette
            )
        {
            self.focus.end_entry();
        }
        tab && in_table
    }

    /// カーソルの枠の動きの時間を決める（`None` は見せない・設定から・ADR 0045）。見せなくするなら、途中の動きもやめる。
    pub fn set_focus_time(&mut self, time: Option<u32>) {
        self.focus.set_time(time);
    }

    /// カーソルの枠が動いている途中か。
    #[must_use]
    pub fn focus_moving(&self) -> bool {
        self.focus.motion().is_some()
    }

    /// 前に尋ねてから、カーソルの枠が動き始めたか（1 度だけ `true`。合成ルートが時計を測り始める）。
    pub fn focus_started(&mut self) -> bool {
        self.focus.take_started()
    }

    /// 動き始めてから `elapsed` ミリ秒が経った（時計の口で測った値）。動きの時間を過ぎていれば動きを終える。
    pub fn focus_elapsed(&mut self, elapsed: u64) {
        self.focus.elapsed(elapsed);
    }

    /// カーソルの枠の動きをやめる（OS が動きを止める設定のとき・着いた形で描く）。
    pub fn stop_focus(&mut self) {
        self.focus.stop();
    }

    /// 1 つのセルだけを選んでいれば、そのセル（カーソルの枠が動くのは、1 つのセルから 1 つのセルへ動いたときだけ）。
    fn focus_anchor(&self) -> Option<CellPosition> {
        let single = self.others.is_empty() && self.selection.anchor() == self.selection.cursor();
        single.then(|| self.selection.cursor())
    }

    /// 原本が外から変わっていないかを見てから、意図を取り込む（`apply` の中身）。
    fn apply_guarded(&mut self, intent: Intent, window: WindowView) -> DocumentEffect {
        self.remember_window(window);
        if self.projected()
            && matches!(
                intent,
                Intent::InsertRows(_)
                    | Intent::RemoveRows
                    | Intent::RemoveHere
                    | Intent::InsertHere
                    | Intent::InsertAfterHere
                    | Intent::InsertColumns(_)
                    | Intent::RemoveColumns
            )
        {
            return DocumentEffect::Stay;
        }
        // 読み直し（合成ルートが受ける）のほかの操作が来たら、捨てて読み直す問いはやめる。
        self.outside.disarm();
        if let Some(effect) = self.outside_intent(intent, window) {
            return effect;
        }
        // 原本が外から変わっていれば、読み直すまで表を動かさない（古い索引で読んだ壊れた行を見せない・ADR 0039 の決定 2）。
        // 閉じるかを尋ねる画面の答えと Esc（編集をやめる）は受ける。
        if let Some(change) = self.outside.change()
            && self.closing == CloseState::Open
            && intent != Intent::Cancel
        {
            self.notice = Some(self.stale_notice(change));
            return DocumentEffect::Stay;
        }
        let raw_revision = self.record_editor().map(|_| self.history.revision());
        let effect = self.apply_intent(intent, window);
        if effect == DocumentEffect::Stay
            && raw_revision.is_some_and(|before| before != self.history.revision())
        {
            return DocumentEffect::Read {
                first_body: self.view.first_body(),
            };
        }
        // カーソルが別のセルへ動いたら、詳細ペインの本文は先頭から（GitHub Issue #454）。
        if self
            .detail_scroll
            .is_some_and(|(cell, _)| cell != self.selection.cursor())
        {
            self.detail_scroll = None;
        }
        // 横に動いて、見えている列を窓の行が持っていなければ、今の位置から読み直させる（ADR 0033 の決定 1）。
        if effect == DocumentEffect::Stay && !self.holds_shown_columns(window) {
            return DocumentEffect::Read {
                first_body: self.view.first_body(),
            };
        }
        effect
    }

    /// 操作を受けたときの窓を覚える。表を動かす前にパレットから行や列を編集する場合にも必要（ADR 0033）。
    pub fn remember_window(&mut self, window: WindowView) {
        self.window = Some(window);
    }

    /// 窓 `window` の大きさに合わせて、表の右の端が窓に収まるのに左へ隠れた列があれば、最初の列を、最後の列が収まる
    /// いちばん左まで戻す（狭い窓で右へ動いた後に広げると、間の列が出なくなった・GitHub Issue #265）。
    pub fn fit_columns(&mut self, window: WindowView) {
        self.remember_window(window);
        let Some(last) = self.widths.columns().len().checked_sub(1) else {
            return;
        };
        if self.first_column <= self.frozen {
            return;
        }
        let width = self.bars(window).body().size().width();
        let fitting = self
            .layout(self.first_column, window.content_metrics())
            .first_column_showing(last, self.frozen, width);
        if fitting < self.first_column {
            self.first_column = fitting;
        }
    }

    /// 窓の行を読んだ後でも、見えている列を窓の行が持っていなければ、読み直す本体の位置（今の表示の先頭）。合成ルートは
    /// `Read` を受けて読んだ後にこれを見る（行の数が分かる前に表の終わりより下を読むと、読んだ行が無く前の窓の行が残る・
    /// ADR 0033 の決定 1）。足りていれば `None`。
    #[must_use]
    pub fn columns_reread(&self) -> Option<u64> {
        let window = self.window?;
        (!self.holds_shown_columns(window)).then(|| self.view.first_body())
    }

    /// 窓の行が読むべき元の列の範囲（見えている列の左右に、見えている列の数だけの余白・左に固定した列・カーソルの列・
    /// ADR 0033 の決定 1）。合成ルートが窓の行を読むときに使う。列を足し消ししていれば `None`（全部の列）。窓をまだ
    /// 知らなければ、左から [`FIRST_HELD_COLUMNS`] 列。
    #[must_use]
    pub fn columns_to_read(&self) -> Option<Vec<Range<usize>>> {
        match self.window {
            Some(window) => self.held_columns(window, true),
            None => self
                .columns
                .is_whole()
                .then(|| alloc::vec![0..FIRST_HELD_COLUMNS]),
        }
    }

    /// 窓の行が持つべき元の列の範囲。`margin` なら左右に余白を足す（読むとき）。偽なら見えている列だけ（足りているかを
    /// 確かめるとき）。列を足し消ししていれば `None`（全部の列・表の列と元の列の対応を窓の行で引くため）。
    fn held_columns(&self, window: WindowView, margin: bool) -> Option<Vec<Range<usize>>> {
        if !self.columns.is_whole() {
            return None;
        }
        let width = self.bars(window).body().size().width();
        let layout = self.layout(self.first_column, window.content_metrics());
        let visible = (self.first_column..layout.column_count())
            .take_while(|&column| layout.column_left(column).is_some_and(|left| left < width))
            .count()
            .max(1);
        let (start, end) = if margin {
            (
                self.first_column.saturating_sub(visible),
                self.first_column.saturating_add(visible.saturating_mul(2)),
            )
        } else {
            (self.first_column, self.first_column.saturating_add(visible))
        };
        let cursor = self.selection.cursor().column();
        let mut sources: Vec<usize> = (0..self.frozen)
            .chain(start..end)
            .chain(core::iter::once(cursor))
            .map(|display| self.source_column(display))
            .collect();
        sources.sort_unstable();
        sources.dedup();
        Some(spans_of(&sources))
    }

    /// 見えている列（固定した列・カーソルの列を含む）を、窓の行がどれも持っているか。列を足し消ししていれば、全部の列を
    /// 持つ行だけが足りる。
    fn holds_shown_columns(&self, window: WindowView) -> bool {
        let rows = self.view.rows();
        match self.held_columns(window, false) {
            None => rows.iter().all(|row| row.values().is_whole()),
            Some(spans) => rows.iter().all(|row| {
                spans
                    .iter()
                    .all(|span| span.clone().all(|column| row.values().holds(column)))
            }),
        }
    }

    /// 意図 `intent` を取り込む前に、前の知らせと切り取りの枠を消す。押したまま動かすことと離すことは、押したときの
    /// 知らせを消さない（ダブルクリックで断った知らせが、離したとたんに消えないように・GitHub Issue #496）。
    fn forget_before(&mut self, intent: Intent) {
        self.field_clip = crate::field_clipboard::FieldClipboard::empty();
        if !matches!(intent, Intent::Drag { .. } | Intent::Release) {
            self.notice = None;
        }
        if !keeps_cut(intent) {
            self.cut = None;
        }
    }

    /// 意図を取り込む（[`Self::apply`] の中身）。
    fn apply_intent(&mut self, intent: Intent, window: WindowView) -> DocumentEffect {
        if let Some(effect) = self.close_intent(intent, window) {
            return effect;
        }
        self.forget_before(intent);
        if let Some(effect) = self.replace_intent(intent) {
            return effect;
        }
        // 探している間の Esc は、探すのをやめる（ADR 0030 の決定 4）。
        if self.finding.is_some() && intent == Intent::Cancel && self.editor.is_none() {
            return DocumentEffect::StopFinding;
        }
        if let Intent::FindAgain { forward } = intent {
            return self.find_again(forward);
        }
        // 保存の途中の Esc は、保存をやめる（SAVE-02・ADR 0025 の施主の判断 4）。
        if self.writing.is_some() && intent == Intent::Cancel && self.editor.is_none() {
            return DocumentEffect::StopSaving;
        }
        if self.writing.is_some() && changes_the_table(intent) {
            self.notice = Some(self.busy_notice());
            return DocumentEffect::Stay;
        }
        if changes_when_writable(intent) && self.refuses_change() {
            return DocumentEffect::Stay;
        }
        if intent == Intent::Save {
            return self.save_request();
        }
        if let Some(effect) = self.press_first(intent, window) {
            return effect;
        }
        if intent == Intent::SaveAs {
            self.commit_edit();
            return DocumentEffect::SaveAs;
        }
        if let Intent::Undo | Intent::Redo = intent {
            return self.undo_or_redo(intent == Intent::Redo, window);
        }
        if intent == Intent::FillSelection && self.record_editor().is_some() {
            self.commit_edit();
            return DocumentEffect::Read {
                first_body: self.view.first_body(),
            };
        }
        if intent == Intent::FillSelection {
            return self.fill_selection();
        }
        match self.edit_intent(intent) {
            Some(action) => self.after_edit(intent, action, window),
            None => self.field_effect(intent),
        }
    }

    /// Enter が通常の下移動になったときだけ、確定済みのセルから入力開始列に戻す。
    fn after_edit(&mut self, intent: Intent, action: Intent, window: WindowView) -> DocumentEffect {
        if intent != Intent::Confirm || action != plain_move(CursorStep::Down) {
            return self.apply_to_table(action, window);
        }
        let current = self.selection.cursor();
        let column = self.focus.entry_column(current);
        self.focus.end_entry();
        let Some(start) = column else {
            return self.apply_to_table(action, window);
        };
        let page = self.page_rows(window);
        let next = step_cursor(current, CursorStep::Down, page, self.extent());
        let to = if next.body() == current.body() {
            next
        } else {
            CellPosition::new(next.body(), start)
        };
        let first = self.move_to(to, SelectionMode::Collapse, (page, window));
        self.go_to(first, page)
    }

    /// 編集の欄が受けなかった意図を、表に取り込む。
    fn apply_to_table(&mut self, intent: Intent, window: WindowView) -> DocumentEffect {
        if let Some(effect) = self.early_effect(intent, window) {
            return effect;
        }
        self.table_navigation(intent, window, self.page_rows(window))
    }

    fn table_navigation(
        &mut self,
        intent: Intent,
        window: WindowView,
        page: u64,
    ) -> DocumentEffect {
        let current = self.view.first_body();
        let target = match intent {
            Intent::Vim(key) => self.vim_target(key, page, window),
            Intent::Copy => return self.copy_request(),
            Intent::Cut => return self.cut_request(),
            // 配色・文字の大きさ・パレット・字の入力・検索の欄は合成ルートが、続けて探すのは `apply` が受ける。
            Intent::OpenFind { .. }
            | Intent::FindAgain { .. }
            | Intent::FindToggle(_)
            | Intent::ReplaceAll
            | Intent::Theme(_)
            | Intent::Zoom(_)
            | Intent::OpenPalette
            | Intent::Type(_)
            | Intent::Erase
            | Intent::Confirm
            | Intent::Cancel
            | Intent::Drag { .. }
            | Intent::DoubleClick { .. }
            | Intent::Release
            | Intent::OpenGoTo
            | Intent::Edit(_)
            | Intent::Delete
            | Intent::BreakLine
            | Intent::FillSelection
            | Intent::Advance(_)
            | Intent::Save
            | Intent::SaveAs
            | Intent::Root(_)
            | Intent::Paste
            | Intent::Undo
            | Intent::Redo
            | Intent::InsertRows(_)
            | Intent::RemoveRows
            | Intent::InsertColumns(_)
            | Intent::RemoveColumns
            | Intent::InsertHere
            | Intent::InsertAfterHere
            | Intent::RemoveHere
            | Intent::TrimExtraCells => current,
            Intent::SelectAll
            | Intent::SelectRows
            | Intent::SelectColumns
            | Intent::MoveColumns(_)
            | Intent::ResetColumns
            | Intent::ResetWidths
            | Intent::FreezeColumns
            | Intent::UnfreezeColumns => self.arrange(intent, window),
            Intent::GoTo(target) => self.jump(target, page, window),
            Intent::Detail(key) => self.detail_key(key, current, page),
            Intent::ToggleReadOnly => self.toggle_read_only(current),
            Intent::Scroll(scroll) => self.wheel(scroll, current, window),
            Intent::Move { step, mode } => self.move_cursor((step, mode), page, window),
            Intent::Point { at, mode } => {
                self.press_cell(at, mode, window);
                current
            }
        };
        self.go_to(target, page)
    }

    /// 詳細ペインを開閉する。ペインの分だけ表が狭まるので、カーソルが見えるように縦の表示を動かす（`current` は今の最初の
    /// 本体の行・`page` は 1 画面の行の数）。動いた先の最初の行を返す。
    /// 読み取り専用にする / 外す。直している途中なら、先に確定する（打った字は失わない）。
    /// 縦の表示の先頭 `current` は動かさない。
    fn toggle_read_only(&mut self, current: u64) -> u64 {
        self.commit_edit();
        self.access = self.access.toggled();
        self.notice = Some(Notice::ReadOnly(match self.access {
            Access::ReadOnly => ReadOnlyNotice::On,
            Access::Writable => ReadOnlyNotice::Off,
        }));
        current
    }

    /// 開いた原本を保存で置き換えられない理由 `blocked` があれば、読み取り専用で始めて理由を知らせる（FILE-04・
    /// GitHub Issue #240）。外せば直せる（保存はもう一度確かめる）。
    pub fn start_read_only_if_blocked(&mut self, blocked: Option<ReplaceFailure>) {
        let notice = match blocked {
            None => return,
            Some(ReplaceFailure::Locked) => ReadOnlyNotice::OpenedLocked,
            Some(
                ReplaceFailure::Denied
                | ReplaceFailure::ChangedOutside
                | ReplaceFailure::HardLinked(_)
                | ReplaceFailure::Interrupted
                | ReplaceFailure::Other,
            ) => ReadOnlyNotice::OpenedDenied,
        };
        self.access = Access::ReadOnly;
        self.notice = Some(Notice::ReadOnly(notice));
    }

    /// 読み取り専用か（EDIT-13）。
    #[must_use]
    pub const fn is_read_only(&self) -> bool {
        matches!(self.access, Access::ReadOnly)
    }

    /// 読み取り専用なら、表を変えようとしたことを知らせて `true`（呼び手は何もしない）。
    fn refuses_change(&mut self) -> bool {
        let read_only = self.is_read_only();
        if read_only {
            self.notice = Some(Notice::ReadOnly(ReadOnlyNotice::Refused));
        }
        read_only
    }

    /// 詳細ペインのキー。開閉（Ctrl+Shift+U）か、打つ先の切り替え（F6・GitHub Issue #478）。縦の表示の先頭を返す。
    fn detail_key(&mut self, key: DetailKey, current: u64, page: u64) -> u64 {
        match key {
            DetailKey::Toggle => self.detail = self.detail.toggled(),
            DetailKey::SwitchTyping => self.switch_typing(),
        }
        reveal_row(current, self.selection.cursor().body(), page)
    }

    /// F6：字を打つ先を表のセルと詳細ペインで切り替える（値・カーソル・選択はそのまま）。直していなければペインで直し
    /// 始める（読み取り専用なら直し始めない）。ペインへ移るときに閉じていれば開く。確定はしない（GitHub Issue #478）。
    fn switch_typing(&mut self) {
        let to_pane = self
            .editor
            .as_ref()
            .is_none_or(|editor| editor.surface() == EditSurface::Cell);
        if to_pane {
            self.detail = DetailPane::Open;
        }
        if self.editor.is_none() && !self.begin_edit(EditMode::Editing) {
            return;
        }
        if let Some(editor) = self.editor.as_mut() {
            if to_pane {
                editor.type_in_pane();
            } else {
                editor.type_in_cell();
            }
        }
    }

    /// Esc：ドラッグの途中ならやめ、選んだ範囲を数えていれば止める。どちらでもなければ `None`。
    fn cancel_effect(&mut self, window: WindowView) -> Option<DocumentEffect> {
        if let Some(effect) = self.cancel_drag(window) {
            return Some(effect);
        }
        if let SelectionTotals::Counting(_) = self.totals {
            // 中止と完了が競合しても遅れて来た結果を受け取らない。
            self.totals = SelectionTotals::Stopped;
            return Some(DocumentEffect::StopTotals);
        }
        if self
            .projection
            .as_ref()
            .is_some_and(crate::query_results::QueryResults::filtered)
            && self.editor.is_none()
        {
            return Some(self.project(None));
        }
        None
    }

    /// 表の意図のうち、先に受けるもの（ドラッグと裏の集計をやめる Esc・スクロールバーの上の指・行と列の足し消し）。
    /// Ctrl++（`after` が偽）と Ctrl+Shift+Insert（真）。列全体を選んでいれば左か右に列、そうでなければ上か下に行（#1497）。
    fn insert_here(&mut self, after: bool, window: WindowView) -> DocumentEffect {
        match (self.columns_chosen(), after) {
            (true, false) => self.insert_columns(ColumnPlace::Left, window),
            (true, true) => self.insert_columns(ColumnPlace::Right, window),
            (false, false) => self.insert_rows(RowPlace::Above, window),
            (false, true) => self.insert_rows(RowPlace::Below, window),
        }
    }

    fn early_effect(&mut self, intent: Intent, window: WindowView) -> Option<DocumentEffect> {
        if intent == Intent::Cancel
            && let Some(effect) = self.cancel_effect(window)
        {
            return Some(effect);
        }
        match intent {
            Intent::InsertRows(place) => Some(self.insert_rows(place, window)),
            Intent::InsertColumns(place) => Some(self.insert_columns(place, window)),
            Intent::RemoveColumns => Some(self.remove_columns(window)),
            Intent::RemoveHere if self.columns_chosen() => Some(self.remove_columns(window)),
            Intent::RemoveRows | Intent::RemoveHere => Some(self.remove_rows(window)),
            Intent::TrimExtraCells => Some(self.trim_extra_cells(window)),
            Intent::InsertHere => Some(self.insert_here(false, window)),
            Intent::InsertAfterHere => Some(self.insert_here(true, window)),
            Intent::Scroll(_)
            | Intent::Move { .. }
            | Intent::Point { .. }
            | Intent::DoubleClick { .. }
            | Intent::Drag { .. }
            | Intent::Release
            | Intent::GoTo(_)
            | Intent::OpenGoTo
            | Intent::SelectAll
            | Intent::SelectRows
            | Intent::SelectColumns
            | Intent::MoveColumns(_)
            | Intent::ResetColumns
            | Intent::ResetWidths
            | Intent::FreezeColumns
            | Intent::UnfreezeColumns
            | Intent::Copy
            | Intent::Cut
            | Intent::OpenFind { .. }
            | Intent::FindAgain { .. }
            | Intent::FindToggle(_)
            | Intent::ReplaceAll
            | Intent::Detail(DetailKey::Toggle | DetailKey::SwitchTyping)
            | Intent::Vim(_)
            | Intent::ToggleReadOnly
            | Intent::Theme(_)
            | Intent::Zoom(_)
            | Intent::OpenPalette
            | Intent::Type(_)
            | Intent::Erase
            | Intent::Confirm
            | Intent::Cancel
            | Intent::Edit(_)
            | Intent::Delete
            | Intent::BreakLine
            | Intent::FillSelection
            | Intent::Advance(_)
            | Intent::Save
            | Intent::SaveAs
            | Intent::Root(_)
            | Intent::Paste
            | Intent::Undo
            | Intent::Redo => self.pointer_intent(intent, window),
        }
    }

    /// 編集中の矢印。欄の中で動ければ `None`、欄の端なら確定して表の動きの意図を返す。
    fn arrow_in_field(&mut self, step: CursorStep, mode: SelectionMode) -> Option<Intent> {
        if let Some(editor) = self.editor.as_mut()
            && editor.arrow(step, mode == SelectionMode::Extend)
        {
            return None;
        }
        // 見出しの名前を直している間は、確定するだけ（本体のカーソルは動かさない・GitHub Issue #496）。
        let renaming = self.renaming().is_some();
        self.commit_edit();
        (!renaming).then_some(Intent::Move { step, mode })
    }

    /// 編集の意図（ADR 0026 の決定 1・2）。欄で受けたら `None`。表の意図として続けるなら、その意図を返す
    /// （確定して動くときは、確定してから動きの意図を返す）。
    fn edit_intent(&mut self, intent: Intent) -> Option<Intent> {
        if self.record_editor().is_some() && intent == Intent::Detail(DetailKey::Toggle) {
            self.commit_edit();
            return Some(intent);
        }
        if self.record_editor().is_some() && intent == Intent::Confirm {
            self.commit_edit();
            return None;
        }
        if self.record_editor().is_some() && intent == Intent::Detail(DetailKey::SwitchTyping) {
            return None;
        }
        if self.header_intent(intent) {
            return None;
        }
        self.field_intent(intent)
    }

    /// 見出しの名前の意図（EDIT-04・GitHub Issue #496）。受けたら `true`。直している途中のパレット「列の名前を変える」は、
    /// 確定してからカーソルの列の名前を直し始める。名前を直している間の Enter は確定するだけ、Tab と Shift+Tab は確定して
    /// 隣の列へ、F6 は受けて何もしない（打つ先は見出しのまま。詳細ペインはカーソルのセルを見せている）。
    fn header_intent(&mut self, intent: Intent) -> bool {
        if intent == Intent::Edit(EditTarget::Header) && self.editor.is_some() {
            self.commit_edit();
            self.rename_cursor_column();
            return true;
        }
        let Some(renaming) = self.renaming() else {
            return false;
        };
        if intent == Intent::Confirm {
            self.committed_rename(renaming, CursorStep::Down);
        } else if let Intent::Advance(step) = intent {
            self.committed_rename(renaming, step);
        } else {
            return intent == Intent::Detail(DetailKey::SwitchTyping);
        }
        true
    }

    fn copy_field(&mut self, intent: Intent) {
        if let Some(editor) = self.editor.as_ref() {
            self.field_clip
                .prepare(editor.selected_text(), intent == Intent::Cut);
        }
    }

    /// 欄が受ける意図（[`Self::edit_intent`] の中身）。
    fn field_intent(&mut self, intent: Intent) -> Option<Intent> {
        let Some(editor) = self.editor.as_mut() else {
            return self.start_edit(intent);
        };
        match intent {
            Intent::Type(character) => editor.type_character(character),
            Intent::Erase => editor.erase_before(),
            Intent::Delete => editor.erase_after(),
            Intent::BreakLine => editor.break_line(),
            // 見出しを直し始める意図は `edit_intent` が先に受ける。
            Intent::Edit(EditTarget::Cell | EditTarget::Header) => editor.toggle_mode(),
            Intent::SelectAll => editor.select_all(),
            Intent::Cancel if self.vim.enabled => self.commit_edit(),
            Intent::Cancel => self.editor = None,
            // 欄の中の選んだ字（改行はクリップボードでは CRLF・表のコピーと同じ・GitHub Issue #474）。
            Intent::Copy | Intent::Cut => self.copy_field(intent),
            Intent::Move { step, mode } => return self.arrow_in_field(step, mode),
            Intent::Confirm => return Some(self.committed_move(CursorStep::Down)),
            Intent::Advance(step) => return Some(self.committed_move(step)),
            // 別のセル・別の行への移動と、表の並びを変える操作と、続けて探すのは、確定してから（保存と元に戻すは `apply` が先に受ける）。
            Intent::FindAgain { .. }
            | Intent::FillSelection
            | Intent::Save
            | Intent::SaveAs
            | Intent::Root(_)
            | Intent::Paste
            | Intent::Undo
            | Intent::Redo
            | Intent::InsertRows(_)
            | Intent::RemoveRows
            | Intent::InsertColumns(_)
            | Intent::RemoveColumns
            | Intent::InsertHere
            | Intent::InsertAfterHere
            | Intent::RemoveHere
            | Intent::TrimExtraCells
            | Intent::Point { .. }
            | Intent::DoubleClick { .. }
            | Intent::GoTo(_)
            | Intent::OpenGoTo
            | Intent::OpenPalette
            | Intent::SelectRows
            | Intent::SelectColumns
            | Intent::MoveColumns(_)
            | Intent::ResetColumns
            | Intent::ResetWidths
            | Intent::FreezeColumns
            | Intent::UnfreezeColumns => {
                self.commit_edit();
                return Some(intent);
            }
            // 表示だけを動かすものは、編集を続けたまま。
            Intent::OpenFind { .. }
            | Intent::FindToggle(_)
            | Intent::ReplaceAll
            | Intent::Scroll(_)
            | Intent::Drag { .. }
            | Intent::Release
            | Intent::Detail(DetailKey::Toggle | DetailKey::SwitchTyping)
            | Intent::Vim(_)
            | Intent::ToggleReadOnly
            | Intent::Theme(_)
            | Intent::Zoom(_) => return Some(intent),
        }
        None
    }

    /// 欄が受けた意図 `intent` の後。欄の字をコピー・切り取りしたなら、合成ルートにクリップボードへ置かせる（GitHub
    /// Issue #474）。
    fn field_effect(&self, intent: Intent) -> DocumentEffect {
        if matches!(intent, Intent::Copy | Intent::Cut) && self.field_clip.has_text() {
            DocumentEffect::CopyField
        } else {
            DocumentEffect::Stay
        }
    }

    /// 直している欄の中でコピー・切り取りした字（`DocumentEffect::CopyField` を受けた合成ルートが 1 度だけ取る・GitHub
    /// Issue #474）。
    pub fn field_text(&mut self) -> Option<ClipboardText> {
        self.field_clip.take()
    }

    /// 編集を確定し、`step` の向きへ動く意図を返す（Enter・Tab・Shift+Tab・Shift+Enter）。
    fn committed_move(&mut self, step: CursorStep) -> Intent {
        self.commit_edit();
        Intent::Move {
            step,
            mode: SelectionMode::Collapse,
        }
    }

    /// 編集していないときの編集の意図。打ち始め・F2 で編集に入り、Delete でカーソルのセルを空にする。
    /// Enter・Tab などは動くだけ。
    /// 2 度目の押し（ADR 0026 の決定 1）。1 度押したのと同じに扱い、押した所がカーソルの本体のセルなら、押して始めた
    /// ドラッグを終えて、そのセルを編集の状態（元の値・カーソルは末尾）で直し始める。保存の途中は直し始めない。
    fn double_click(&mut self, at: PixelPoint, window: WindowView) -> DocumentEffect {
        // 境の線のダブルクリックは、詳細ペインを既定の高さに戻す（GitHub Issue #452）。
        if self.pane_grip(at, window) {
            self.hold = None;
            self.detail_lines = DETAIL_LINES;
            return DocumentEffect::Stay;
        }
        let effect = self.apply(
            Intent::Point {
                at,
                mode: SelectionMode::Collapse,
            },
            window,
        );
        let on_cursor = self.cell_at(at, window) == Some(self.selection.cursor());
        if on_cursor
            && self.editor.is_none()
            && self.writing.is_none()
            && self.closing == CloseState::Open
        {
            let _released = self.release(window);
            self.begin_edit(EditMode::Editing);
        }
        // 見出しのセル（境目でない所）の 2 度目の押しは、その名前をその場で直し始める（EDIT-04・GitHub Issue #496）。
        if let Some((index, display)) = self.header_cell_at(at, window)
            && self.editor.is_none()
        {
            let _released = self.release(window);
            self.begin_rename(index, display);
        }
        effect
    }

    /// 打った字 `character` で入力を始める（セルの値を打った字で置き換える）。
    fn type_into_new_edit(&mut self, character: char) {
        if self.begin_edit(EditMode::Entering)
            && let Some(editor) = self.editor.as_mut()
        {
            editor.type_character(character);
        }
    }

    /// 直し始める操作（字を打つ・F2 などで直す・Delete で空にする）。ほかの操作では何もしない。
    fn begin_from(&mut self, intent: Intent) {
        if let Intent::Type(character) = intent {
            self.type_into_new_edit(character);
        } else if let Intent::Edit(target) = intent {
            self.begin_at(target);
        } else if intent == Intent::Delete {
            self.empty_cursor_cell();
        }
    }

    fn start_edit(&mut self, intent: Intent) -> Option<Intent> {
        match intent {
            Intent::Type(_)
            | Intent::Edit(_)
            | Intent::Delete
            | Intent::BreakLine
            | Intent::FillSelection => {
                self.begin_from(intent);
                None
            }
            Intent::Confirm => Some(plain_move(CursorStep::Down)),
            Intent::Advance(step) => Some(plain_move(step)),
            Intent::Scroll(_)
            | Intent::Move { .. }
            | Intent::Point { .. }
            | Intent::DoubleClick { .. }
            | Intent::Drag { .. }
            | Intent::Release
            | Intent::GoTo(_)
            | Intent::OpenGoTo
            | Intent::SelectAll
            | Intent::SelectRows
            | Intent::SelectColumns
            | Intent::MoveColumns(_)
            | Intent::ResetColumns
            | Intent::ResetWidths
            | Intent::FreezeColumns
            | Intent::UnfreezeColumns
            | Intent::Copy
            | Intent::Cut
            | Intent::OpenFind { .. }
            | Intent::FindAgain { .. }
            | Intent::FindToggle(_)
            | Intent::ReplaceAll
            | Intent::Detail(DetailKey::Toggle | DetailKey::SwitchTyping)
            | Intent::Vim(_)
            | Intent::ToggleReadOnly
            | Intent::Theme(_)
            | Intent::Zoom(_)
            | Intent::OpenPalette
            | Intent::Erase
            | Intent::Cancel
            | Intent::Save
            | Intent::SaveAs
            | Intent::Root(_)
            | Intent::Paste
            | Intent::Undo
            | Intent::Redo
            | Intent::InsertRows(_)
            | Intent::RemoveRows
            | Intent::InsertColumns(_)
            | Intent::RemoveColumns
            | Intent::InsertHere
            | Intent::InsertAfterHere
            | Intent::RemoveHere
            | Intent::TrimExtraCells => Some(intent),
        }
    }

    /// Delete：カーソルのセルを空にする（1 手）。
    /// 🔴 選んだ範囲の全部を空にするのは一括の入力（EDIT-02）の Issue で。今はカーソルのセルだけ。
    fn empty_cursor_cell(&mut self) {
        if self.begin_edit(EditMode::Entering) {
            self.commit_edit();
        }
    }

    /// カーソルのセルの編集を始める。見えていない行・切り詰めたレコード・セルの無い所なら始めない（知らせる）。
    /// 始めたら `true`。
    fn begin_edit(&mut self, mode: EditMode) -> bool {
        // 読み取り専用なら直し始めない（打つ・F2・ダブルクリックのどれでも・EDIT-13）。
        if self.refuses_change() {
            return false;
        }
        // セルを直し始めたら、切り取りの枠は消える（ADR 0029 の決定 5）。
        self.cut = None;
        let cursor = self.selection.cursor();
        let column = self.source_column(cursor.column());
        // 窓の行がカーソルの列を持っていなければ（読み直す前）、始めない（「セルが無い」と取り違えない・ADR 0033 の決定 1）。
        let Some(found) = self
            .view_row(cursor.body())
            .and_then(|row| editable_cell(row, column))
        else {
            return false;
        };
        self.open_editor(found, column, mode)
    }

    /// 行 `row`（原本の行 `line`・原本の値 `source`）の元の列 `column` のセルを欄にする。切り詰めたレコードと、差分で
    /// 消したセルは直さない（知らせる）。始めたら `true`。
    fn open_editor(
        &mut self,
        (line, row, source): (u64, RowId, Option<String>),
        column: usize,
        mode: EditMode,
    ) -> bool {
        let position = self.shown_position(row).unwrap_or(line);
        if self.header_is_cut(row) || self.cuts.iter().any(|cut| cut.record() == position) {
            self.notice = Some(Notice::EditCut);
            return false;
        }
        let cell = (row, self.column_id(column));
        // 原本の行に無いセル（列の数が足りない行）は空として入る。保存では間の列を空のセルで埋めて足す
        // （ADR 0024 の施主の判断 4・5）。差分で消したセル（`Absent`）は直さない。
        let shown = match (self.edits.get(cell.0, cell.1), &source) {
            (Some(CellValue::Text(value)), _) | (None, Some(value)) => value.clone(),
            (None, None) => String::new(),
            (Some(CellValue::Absent), _) => {
                self.notice = Some(Notice::EditMissingCell);
                return false;
            }
        };
        let editor = match mode {
            EditMode::Entering => CellEditor::entering(cell, &shown, source.as_deref()),
            EditMode::Editing => CellEditor::editing(cell, &shown, source.as_deref()),
        };
        self.editor = Some(editor);
        true
    }

    /// 直しているのが見出しのセルなら、その所（上に固定した行の番目・表示の列・EDIT-04・GitHub Issue #496）。
    fn renaming(&self) -> Option<(usize, usize)> {
        let editor = self.editor.as_ref()?;
        let index = self
            .header
            .iter()
            .position(|row| row.row() == editor.row())?;
        let source = self.columns.position_of(editor.column())?;
        Some((index, self.display_column(source)))
    }

    /// 見出しの `index` 番目の行の、表示の列 `display` の名前を直し始める（欄は元の名前・全部を選んである）。見出しが
    /// 無い表・読み取り専用・保存の途中・尋ねる画面では始めない。始めたら `true`。
    fn begin_rename(&mut self, index: usize, display: usize) -> bool {
        if self.writing.is_some() || self.closing != CloseState::Open || self.refuses_change() {
            return false;
        }
        self.cut = None;
        let column = self.source_column(display);
        if self.header.is_empty() {
            self.notice = Some(Notice::NoHeaderToRename);
            return false;
        }
        let Some(found) = self
            .header
            .get(index)
            .and_then(|row| editable_cell(row, column))
        else {
            return false;
        };
        if !self.open_editor(found, column, EditMode::Editing) {
            return false;
        }
        if let Some(editor) = self.editor.as_mut() {
            editor.select_all();
        }
        if let Some(window) = self.window {
            self.first_column = self.reveal_column(display, window);
        }
        true
    }

    /// F2 かパレット「列の名前を変える」で、先 `target` を直し始める。
    fn begin_at(&mut self, target: EditTarget) {
        match target {
            EditTarget::Cell => {
                self.begin_edit(EditMode::Editing);
            }
            EditTarget::Header => self.rename_cursor_column(),
        }
    }

    /// パレット「列の名前を変える」：カーソルの列の見出し（2〜3 行なら一番下の行・ADR 0034）を直し始める。
    fn rename_cursor_column(&mut self) {
        let display = self.selection.cursor().column();
        self.begin_rename(self.header.len().saturating_sub(1), display);
    }

    /// 見出しの名前を直している間の、確定して動くキー（Enter・Tab・Shift+Tab・Shift+Enter）。確定して、Tab と Shift+Tab は
    /// 隣の列の名前を続けて直す。本体のカーソルは動かさない。
    fn committed_rename(&mut self, (index, display): (usize, usize), step: CursorStep) {
        self.commit_edit();
        let next = match step {
            CursorStep::Right => display.checked_add(1),
            CursorStep::Left => display.checked_sub(1),
            CursorStep::Up
            | CursorStep::Down
            | CursorStep::RowStart
            | CursorStep::RowEnd
            | CursorStep::PageUp
            | CursorStep::PageDown
            | CursorStep::Top
            | CursorStep::Bottom => None,
        };
        if let Some(next) =
            next.filter(|&next| next < self.columns.len(self.logical_source_width()))
        {
            self.begin_rename(index, next);
        }
    }

    /// 窓の中の `at` が見出しのセル（境目を除く）の上なら、その所（見出しの行の番目・表示の列）。列の番号の行（見出しが
    /// 無い表）は 0 番目として返す（直し始めるときに断って知らせる）。
    fn header_cell_at(&self, at: PixelPoint, window: WindowView) -> Option<(usize, usize)> {
        if self.column_grip(at, window).is_some() {
            return None;
        }
        let LineHit::Column(display) = self.line_at(at, window)? else {
            return None;
        };
        let bars = self.bars(window);
        let y = at.y().checked_sub(bars.body().origin().y())?;
        let index = usize::try_from(y / bars.fixed().row().max(1)).ok()?;
        Some((index.min(self.fixed_slots().saturating_sub(1)), display))
    }

    /// IME の確定前の文字列を欄に出す（`None` で消す・ADR 0026 の決定 4）。編集していなければ、
    /// 空でない文字列が始まったときに入力の状態で編集に入る。尋ねる画面と保存中は受けない（確定のほうで知らせる）。
    pub fn compose(&mut self, preedit: Option<Preedit>) {
        if self.closing != CloseState::Open || self.writing.is_some() {
            return;
        }
        let starting = preedit
            .as_ref()
            .is_some_and(|preedit| !preedit.text().is_empty());
        if self.editor.is_none() && !(starting && self.begin_edit(EditMode::Entering)) {
            return;
        }
        if let Some(editor) = self.editor.as_mut() {
            editor.compose(preedit);
        }
    }

    /// クリップボードの文字列 `text` を貼る（CLIP-01・ADR 0029）。編集中は、何であれ字のまま欄のカーソルに挿す（最後の
    /// 改行は除く・引用は解かない）。編集していなければ、タブ区切り（Excel の形）として読み、選んだ最初の範囲の左上から
    /// 束のまま書く（束が 1 つのセルで範囲が広ければ範囲の全部）。書く前の値と原本の値を履歴に残すため、貼る行を合成ルート
    /// に読ませる（`PasteRequest::Read` を `paste_rows` に渡す）。値は変えない（型を推し量らない・KEEP-01）。
    pub fn paste(&mut self, text: &str) -> PasteRequest {
        if self.closing != CloseState::Open || text.is_empty() {
            return PasteRequest::Done;
        }
        if self.writing.is_some() {
            self.notice = Some(self.busy_notice());
            return PasteRequest::Done;
        }
        if self.editor.is_none() && self.refuses_change() {
            return PasteRequest::Done;
        }
        self.notice = None;
        self.pasting = None;
        // この窓の切り取りで置いた文字列で、その後に表が変わっていなければ、貼った後に元を空にする（ADR 0029 の決定 5）。
        // 断った貼り付けでは枠を残す（GitHub Issue #153）。
        let revision = self.history.revision();
        let moving = self
            .cut
            .as_ref()
            .is_some_and(|mark| mark.is_current(revision) && mark.placed(text));
        if let Some(editor) = self.editor.as_mut() {
            // 欄には字のまま挿す（引用を解かない・Excel のセルの中の貼り付けと同じ）。最後の改行だけ除く。
            let raw = text
                .strip_suffix("\r\n")
                .or_else(|| text.strip_suffix('\n'))
                .unwrap_or(text);
            editor.insert(raw);
            return PasteRequest::Done;
        }
        // 分ける前に、区切りの数で大きさを見積もる（タブだけの大きな文字列を分けてから断らない・GitHub Issue #153）。
        let separators = text
            .bytes()
            .filter(|&byte| byte == b'\t' || byte == b'\n')
            .count();
        if text.len() > MAX_PASTE_BYTES
            || u128::try_from(separators).unwrap_or(u128::MAX) > MAX_PASTE_CELLS.saturating_mul(2)
        {
            self.notice = Some(Notice::Paste(PasteNotice::TooLarge));
            return PasteRequest::Done;
        }
        let Some(mut plan) = self.paste_plan(parse_tsv(text)) else {
            return PasteRequest::Done;
        };
        let cut = self.cut.take();
        if moving && let Some(mark) = cut {
            plan = plan.moving(mark.into_clears());
        }
        self.request_rows(plan)
    }

    /// Ctrl+Enter（EDIT-02・GitHub Issue #203）：編集中の欄の文字を、今の範囲（カーソルのある範囲）のすべてのセルに書く。
    /// 書く道は貼り付けの「1 つの値は範囲を埋める」（ADR 0029 の決定 1）と同じで、1 手で戻り、上限も同じ。欄の字は引用を
    /// 解かずにそのまま 1 つの値にする（改行やタブを含んでも分けない）。範囲が 1 つのセルなら、動かずに確定するだけ。編集して
    /// いなければ何もしない。欄は書けたときに閉じ、書けなければ（上限・索引を待つ・切り詰めた行・セルが無い・読めない）
    /// 戻して、打った字を失わない。保存の途中は `apply` が先に断る。
    fn fill_selection(&mut self) -> DocumentEffect {
        let Some(editor) = self.editor.as_ref() else {
            return DocumentEffect::Stay;
        };
        let range = self.ranges().active();
        // 見出しの名前を直している間は、確定するだけ（選んだ範囲には書かない・GitHub Issue #496）。
        if range.top_left() == range.bottom_right() || self.renaming().is_some() {
            self.commit_edit();
            return DocumentEffect::Stay;
        }
        // 範囲入力も貼り付けと同じ入力byte上限。複製・原本読み取りより前に断り、欄を残す（ADR 0029 決定 6）。
        if editor.field().text().len() > MAX_PASTE_BYTES {
            self.notice = Some(Notice::Paste(PasteNotice::TooLarge));
            return DocumentEffect::Stay;
        }
        let value = String::from(editor.field().text());
        self.pasting = None;
        let Some(plan) = self.paste_plan_in(range, alloc::vec![alloc::vec![value]]) else {
            return DocumentEffect::Stay;
        };
        self.filling = self.editor.take();
        match self.request_rows(plan) {
            PasteRequest::Read { first_line, count } => {
                DocumentEffect::ReadPasted { first_line, count }
            }
            PasteRequest::Done => {
                self.editor = self.filling.take();
                DocumentEffect::Stay
            }
        }
    }

    /// 待たせる貼り付け `plan` の行を読ませる（表の終わりより下は足す行なので読まない）。
    fn request_rows(&mut self, plan: PendingPaste) -> PasteRequest {
        let first_line = self.line_of(plan.top());
        // 表の終わりより下は足す行なので読まない。
        let (known, _) = self.known_body_rows();
        let count = if plan.top() < known {
            let last = plan.bottom().min(known.saturating_sub(1));
            self.line_of(last)
                .saturating_sub(first_line)
                .saturating_add(1)
        } else {
            0
        };
        self.pasting = Some(plan);
        PasteRequest::Read { first_line, count }
    }

    /// 束 `cells` を、選んだ最初の範囲のどこにどの大きさで貼るか。上限を超える・索引を待つなら知らせて `None`。
    fn paste_plan(&mut self, cells: Vec<Vec<String>>) -> Option<PendingPaste> {
        let range = self.ranges().all().next().unwrap_or(self.selection);
        self.paste_plan_in(range, cells)
    }

    /// 束 `cells` を、範囲 `range` のどこにどの大きさで貼るか。上限を超える・索引を待つなら知らせて `None`。
    fn paste_plan_in(&mut self, range: Selection, cells: Vec<Vec<String>>) -> Option<PendingPaste> {
        let (top_left, bottom_right) = (range.top_left(), range.bottom_right());
        let corner = (top_left.body(), top_left.column());
        let single = match cells.as_slice() {
            [row] => match row.as_slice() {
                [value] => Some(value.clone()),
                _ => None,
            },
            _ => None,
        };
        let plan = match single {
            Some(value) if top_left != bottom_right => {
                if bottom_right.body() == TO_END && self.records().is_none() {
                    self.notice = Some(Notice::Paste(PasteNotice::AwaitIndex));
                    return None;
                }
                let bottom = bottom_right.body().min(self.last_body());
                PendingPaste::filling(
                    value,
                    corner,
                    (
                        bottom.saturating_sub(corner.0).saturating_add(1),
                        bottom_right
                            .column()
                            .saturating_sub(corner.1)
                            .saturating_add(1),
                    ),
                )
            }
            Some(_) | None => PendingPaste::new(cells, corner),
        };
        if plan.cell_count() > MAX_PASTE_CELLS
            || plan.rows() > MAX_PASTE_ROWS
            || plan.columns() > MAX_PASTE_COLUMNS
        {
            self.notice = Some(Notice::Paste(PasteNotice::TooLarge));
            return None;
        }
        if plan.rows() == 0 || plan.columns() == 0 {
            return None;
        }
        let (known, exact) = self.known_body_rows();
        if self.projected()
            && (plan.bottom() >= known
                || plan.left().saturating_add(plan.columns()) > self.widths.columns().len())
        {
            self.notice = Some(Notice::Paste(PasteNotice::TooLarge));
            return None;
        }
        if !exact && plan.bottom() >= known {
            self.notice = Some(Notice::Paste(PasteNotice::AwaitIndex));
            return None;
        }
        Some(plan)
    }

    /// 本体の行の数と、それが表の全部か（索引を作り終えていれば全部・そうでなければ今読める所までで、その先にもあり得る）。
    fn known_body_rows(&self) -> (u64, bool) {
        if let Some(view) = &self.projection {
            return (view.len(), true);
        }
        if let Some(records) = self.records() {
            return (self.body_lines(records), true);
        }
        let seen = self
            .view
            .first_body()
            .saturating_add(u64::try_from(self.view.rows().len()).unwrap_or(u64::MAX));
        (self.reachable_rows().unwrap_or(0).max(seen), false)
    }

    /// `paste` が読ませた行（位置 `first_record` から読んだ `rows`・切り詰めたレコード `cuts`）に、待っている束を書く。
    /// 表の端を越えれば足りない行と列を足し、足した列・足した行・書き換えを 1 手の束として積む（ADR 0029 の決定 2・3）。
    /// 切り詰めた行か「セルが無い」にしたセルにかかれば、何も書かずに知らせる。貼った範囲を選び、カーソルは左上。
    pub fn paste_rows(
        &mut self,
        first_record: u64,
        (rows, cuts): (&[CellRow], &[CutRecord]),
        window: WindowView,
    ) -> DocumentEffect {
        let before = self.history.revision();
        let effect = self.write_pasted(first_record, (rows, cuts), window);
        self.end_filling(self.history.revision() != before);
        effect
    }

    /// Ctrl+Enter の欄を、書けたなら閉じ、書けなかったなら戻す（打った字を失わない・EDIT-02）。
    fn end_filling(&mut self, written: bool) {
        let filling = self.filling.take();
        if !written {
            self.editor = self.editor.take().or(filling);
        }
    }

    /// `paste_rows` の中身：待っている束を、読ませた行に書く。
    fn write_pasted(
        &mut self,
        first_record: u64,
        (rows, cuts): (&[CellRow], &[CutRecord]),
        window: WindowView,
    ) -> DocumentEffect {
        let Some(mut plan) = self.pasting.take() else {
            return DocumentEffect::Stay;
        };
        if self.writing.is_some() || self.editor.is_some() || self.closing != CloseState::Open {
            return DocumentEffect::Stay;
        }
        let read = first_record
            ..first_record.saturating_add(u64::try_from(rows.len()).unwrap_or(u64::MAX));
        if cuts.iter().any(|cut| read.contains(&cut.record())) {
            self.notice = Some(Notice::EditCut);
            return DocumentEffect::Stay;
        }
        self.see_source(rows);
        let mut targets_rows = self.pasted_rows(&plan, first_record, rows);
        let width = self.widths.columns().len();
        let targets = self.paste_targets(&plan, width);
        if self.hits_missing_cell(&plan, &targets_rows, (&targets, width)) {
            self.notice = Some(Notice::EditMissingCell);
            return DocumentEffect::Stay;
        }
        let mut steps = Vec::new();
        let added_columns = plan
            .left()
            .saturating_add(plan.columns())
            .saturating_sub(width);
        if added_columns > 0 {
            steps.push(EditStep::Columns(self.add_columns(width, added_columns)));
        }
        let (known, exact) = self.known_body_rows();
        let written = u64::try_from(targets_rows.len()).unwrap_or(u64::MAX);
        let added_rows = if exact {
            plan.rows().saturating_sub(written)
        } else {
            0
        };
        let empty = CellRow::empty();
        if added_rows > 0 {
            let (ids, change) = self.add_rows(self.line_of(known), added_rows);
            targets_rows.extend(ids.into_iter().map(|id| (id, &empty)));
            steps.push(EditStep::Rows(change));
        }
        let mut cells = self.paste_changes(&plan, &targets_rows, &targets);
        let moved = plan.is_move();
        cells.extend(self.uncovered_clears(&mut plan, &targets_rows, &targets));
        self.history.record_batch(steps, cells, &mut self.edits);
        if added_columns > 0 {
            self.end_columns_added((width, added_columns), plan.left(), window);
        }
        self.notice = Some(Notice::Paste(PasteNotice::Pasted {
            rows: u64::try_from(targets_rows.len()).unwrap_or(u64::MAX),
            columns: plan.columns(),
            added_rows,
            added_columns,
            moved,
        }));
        self.select_pasted(&plan, targets_rows.len(), window)
    }

    /// `paste` が求めた行を合成ルートが読めなかった。待っている束を捨てて知らせる（GitHub Issue #153）。
    pub fn paste_unread(&mut self) {
        if self.pasting.take().is_some() {
            self.notice = Some(Notice::Paste(PasteNotice::Unread));
        }
        self.end_filling(false);
    }

    /// 貼り付けで表の右の端（`width` 列目）に `count` 列を足した後。表示だけの列の入れ替えはそのまま残して後ろに並べ
    /// （入れ替えを外すと、貼った値の並びが見えていた順と変わる・GitHub Issue #153）、表示の `left` 列目へ。
    fn end_columns_added(
        &mut self,
        (width, count): (usize, usize),
        left: usize,
        window: WindowView,
    ) {
        let shown = core::mem::take(&mut self.order);
        let _read = self.after_columns_changed(left, window);
        if !shown.is_empty() {
            self.order = shown
                .into_iter()
                .chain(width..width.saturating_add(count))
                .collect();
        }
    }

    /// 束 `plan` を書く本体の行の同一性と原本。列追加後のIDで必要セルを解決するため借用のまま持つ。
    fn pasted_rows<'rows>(
        &self,
        plan: &PendingPaste,
        first_record: u64,
        rows: &'rows [CellRow],
    ) -> Vec<(RowId, &'rows CellRow)> {
        self.body_cells(first_record, rows)
            .into_iter()
            .zip(plan.top()..)
            .take(usize::try_from(plan.rows()).unwrap_or(usize::MAX))
            .map(|(cells, body)| {
                let line = self.line_of(body);
                let row = self.shown_row(line).unwrap_or(RowId::Source(line));
                (row, cells)
            })
            .collect()
    }

    /// 束 `plan` の各列を書く表の列（表の幅 `width` より右は、これから右の端に足す列）。
    fn paste_targets(&self, plan: &PendingPaste, width: usize) -> Vec<usize> {
        (0..plan.columns())
            .map(|offset| {
                let display = plan.left().saturating_add(offset);
                if display < width {
                    self.source_column(display)
                } else {
                    display
                }
            })
            .collect()
    }

    /// 束 `plan` が、差分で「セルが無い」にしたセルにかかるか（編集と同じく直さない・書く前に確かめて途中で止めない）。
    fn hits_missing_cell(
        &self,
        plan: &PendingPaste,
        rows: &[(RowId, &CellRow)],
        (targets, width): (&[usize], usize),
    ) -> bool {
        let cells = rows.iter().zip(0_u64..).flat_map(|((row, _), offset)| {
            targets
                .iter()
                .enumerate()
                .map(move |(column, &table)| (*row, offset, column, table))
        });
        cells
            .filter(|&(_, offset, column, table)| {
                table < width && plan.value(offset, column).is_some()
            })
            .any(|(row, _, _, table)| {
                matches!(
                    self.edits.get(row, self.column_id(table)),
                    Some(CellValue::Absent)
                )
            })
    }

    /// 行の並びの位置 `at` に、空の行を `count` 行足す。足した行と、足した手を返す（履歴には呼ぶ側が積む）。
    fn add_rows(&mut self, at: u64, count: u64) -> (Vec<RowId>, RowChange) {
        let added = self.rows.insert(at, count);
        let ids = added
            .iter()
            .filter_map(|row| match row {
                RowId::Added(id) => Some(*id),
                RowId::Source(_) => None,
            })
            .collect();
        (
            added,
            RowChange::Inserted {
                at,
                runs: vec![OrderRun::Added(ids)],
            },
        )
    }

    /// 表の `at` 列目の前に、空の列を `count` 列足す（幅は足した列の幅）。足した手を返す（履歴には呼ぶ側が積む）。
    fn add_columns(&mut self, at: usize, count: usize) -> ColumnChange {
        let ids = self
            .columns
            .insert(at, count)
            .into_iter()
            .filter_map(|column| match column {
                ColumnId::Added(id) => Some(id),
                ColumnId::Source(_) => None,
            })
            .collect();
        let widths = vec![NEW_COLUMN_WIDTH; count];
        self.columns_inserted(at, &widths);
        ColumnChange::Inserted {
            at,
            runs: vec![OrderRun::Added(ids)],
            widths,
        }
    }

    /// 束 `plan` を行 `rows`（同一性と借用原本）と表の列 `targets` に書く書き換えと、書いたセルの
    /// ファイルの今の値。見えている値と同じセルは書かない。束の短い行の先のセルも書かない。
    fn paste_changes(
        &self,
        plan: &PendingPaste,
        rows: &[(RowId, &CellRow)],
        targets: &[usize],
    ) -> Vec<(CellChange, String)> {
        rows.iter()
            .zip(0_u64..)
            .flat_map(|((row, cells), offset)| {
                targets
                    .iter()
                    .enumerate()
                    .filter_map(move |(column, &table)| {
                        let value = plan.value(offset, column)?;
                        self.pasted_cell((*row, table), self.source_cell(table, cells), value)
                    })
            })
            .collect()
    }

    /// 切り取りを貼るとき、元を空にする書き換えのうち、貼った所に重ならないもの（重なった所は貼った値・ADR 0029 の決定 5）。
    fn uncovered_clears(
        &self,
        plan: &mut PendingPaste,
        rows: &[(RowId, &CellRow)],
        targets: &[usize],
    ) -> Vec<(CellChange, String)> {
        if !plan.is_move() {
            return Vec::new();
        }
        let pasted: &PendingPaste = plan;
        let covered: BTreeSet<(RowId, ColumnId)> = rows
            .iter()
            .zip(0_u64..)
            .flat_map(|((row, _), offset)| {
                targets
                    .iter()
                    .enumerate()
                    .filter(move |&(column, _)| pasted.value(offset, column).is_some())
                    .map(move |(_, &table)| (*row, self.column_id(table)))
                    .collect::<Vec<_>>()
            })
            .collect();
        plan.take_clears()
            .into_iter()
            .filter(|(change, _)| !covered.contains(&(change.row(), change.column())))
            .collect()
    }

    /// 行 `row` の表の `table` 列目（原本値 `source`）を `value` にする書き換えと、そのセルのファイルの今の値。
    /// 見えている値と同じなら `None`。
    fn pasted_cell(
        &self,
        (row, table): (RowId, usize),
        source: &str,
        value: &str,
    ) -> Option<(CellChange, String)> {
        let id = self.column_id(table);
        let shown = match self.edits.get(row, id) {
            Some(CellValue::Text(text)) => text.as_str(),
            Some(CellValue::Absent) | None => source,
        };
        (shown != value).then(|| {
            (
                CellChange::new(row, id, String::from(shown), String::from(value)),
                String::from(source),
            )
        })
    }

    /// 貼った範囲（本体の `plan.top()` 番目から `rows` 行・表示の `plan.left()` 列目から）を選び、カーソルを左上に置いて
    /// 見えるように動かす。
    fn select_pasted(
        &mut self,
        plan: &PendingPaste,
        rows: usize,
        window: WindowView,
    ) -> DocumentEffect {
        let last_column = self.widths.columns().len().saturating_sub(1);
        let left = plan.left().min(last_column);
        let right = plan
            .left()
            .saturating_add(plan.columns().saturating_sub(1))
            .min(last_column);
        let bottom = plan
            .top()
            .saturating_add(u64::try_from(rows.saturating_sub(1)).unwrap_or(u64::MAX))
            .min(self.last_body());
        self.select(CellPosition::new(bottom, right), SelectionMode::Collapse);
        self.select(CellPosition::new(plan.top(), left), SelectionMode::Extend);
        self.totals_cache.invalidate();
        self.first_column = self.reveal_column(left, window);
        let page = self.page_rows(window);
        let current = self.view.first_body();
        let first = clamp_first(
            current,
            reveal_row(current, plan.top(), page),
            page,
            self.extent().rows(),
        );
        DocumentEffect::Read { first_body: first }
    }

    /// 問い `query` で、カーソルのセルの次（`forward`）か前のセルから探し始める（パレットの Enter / Shift+Enter・ADR 0030
    /// の決定 1）。見えている値（原本 ＋ 書き換え ＋ 列の並び）で照らす。原本の行は合成ルートが裏で探す（`DocumentEffect::Find`）。
    /// 空の問いは何もしない。
    pub fn find(&mut self, query: FindQuery, forward: bool) -> DocumentEffect {
        if query.is_empty() || self.closing != CloseState::Open {
            return DocumentEffect::Stay;
        }
        if query.is_broken() {
            self.notice = Some(Notice::Find(FindNotice::BrokenPattern));
            return DocumentEffect::Stay;
        }
        self.notice = None;
        self.commit_edit();
        let scope = self.find_scope(query.clone());
        self.find_query = Some(query);
        let cursor = self.selection.cursor();
        let mut run = FindRun::new(
            scope,
            forward,
            (self.line_of(cursor.body()), cursor.column()),
            self.next_search_stamp(),
        );
        run.set_pending(self.find_pass(&run));
        self.finding = Some(run);
        DocumentEffect::Find
    }

    /// 問い `query` を、表示の順の列と今の書き換えで照らす範囲。
    /// 列の数が見出しと違う次の（`forward` でなければ前の）原本の行の 1 列目へ探す（GitHub Issue #338・専門家ペルソナの
    /// 4・5 巡目「次の壊れた行へ」）。検索と同じ裏の仕事・端から回る・見つけたセルへ送る・知らせを使う。前に探した値の問い
    /// （F3）は変えない。見出しが無いか列を足し消ししていれば、比べられないと知らせる。
    pub fn find_ragged(&mut self, forward: bool) -> DocumentEffect {
        if self.closing != CloseState::Open {
            return DocumentEffect::Stay;
        }
        if let Some(change) = self.outside.change() {
            self.notice = Some(Notice::Outside(OutsideNotice::Stale {
                change,
                edited: self.has_reload_edits(),
            }));
            return DocumentEffect::Stay;
        }
        self.commit_edit();
        if self.structure_check() == StructureCheck::Edited {
            self.notice = Some(Notice::Find(FindNotice::EditedStructure));
            return DocumentEffect::Stay;
        }
        let expected = self.expected_columns();
        if self.structure.selected() == StructureProblem::Columns && expected.is_none() {
            self.notice = Some(Notice::Find(FindNotice::NoShape));
            return DocumentEffect::Stay;
        }
        let start = match self.notice {
            Some(Notice::Find(FindNotice::HeaderProblem(record))) => record,
            Some(_) | None => self.line_of(self.selection.cursor().body()),
        };
        self.notice = None;
        let columns = (0..self.widths.columns().len())
            .map(|display| self.column_id(self.source_column(display)))
            .collect();
        let cursor = self.selection.cursor();
        let mut scope = FindScope::structure(self.structure.selected(), expected, columns);
        if let Some(view) = &self.projection {
            // 構造検査は検索欄の選択範囲に限らず、固定した見出しも含めて巡る。
            scope = self.project_scope(scope, 0..self.line_of(view.len()));
        }
        let mut run = FindRun::new(
            scope,
            forward,
            (start, cursor.column()),
            self.next_search_stamp(),
        );
        run.set_pending(self.find_pass(&run));
        self.finding = Some(run);
        DocumentEffect::Find
    }

    fn find_scope(&self, query: FindQuery) -> FindScope {
        let columns = (0..self.widths.columns().len())
            .map(|display| self.column_id(self.source_column(display)))
            .collect();
        // 行は、今の行の並びの区間（行の同一性）に直して限る。行の数は、行の並びの位置で数える（範囲が見出しの行を
        // またぐと、本体の番目の差では後ろが足りなくなる・GitHub Issue #526）。
        let scope = FindScope::new(query, columns, self.edits.clone()).within(self.find_columns());
        if let Some(view) = &self.projection {
            let (first, last) = self.find_rows().unwrap_or((0, self.last_body()));
            let end = last.saturating_add(1).min(view.len());
            return self.project_scope(scope, self.line_of(first)..self.line_of(end));
        }
        let rows = self.find_rows().map(|(first, last)| {
            let (from, to) = (self.line_of(first), self.line_of(last));
            self.runs_from(from, to.saturating_sub(from).saturating_add(1))
        });
        scope.rows(rows)
    }

    fn project_scope(&self, scope: FindScope, lines: Range<u64>) -> FindScope {
        if self.rows.is_whole()
            && let Some(view) = self.projection.as_ref().filter(|view| view.in_save_order())
        {
            return scope.natural(view, self.file_header(), lines);
        }
        let positions = lines
            .filter_map(|line| Some((self.shown_row(line)?, line)))
            .collect();
        scope.projected(positions)
    }

    /// 検索か置換の欄を開くとき：列全体を選んでいれば、照らす列をその列に限り、欄に出す名札（「範囲: 販売価格」）を返す
    /// （EC のペルソナの相談「説明文を巻き込まない」・GitHub Issue #411）。1 つの範囲で 2 つ以上のセルを選んでいれば、
    /// 照らす行と列をその範囲に限る（「範囲: 3〜12 行目 × name〜住所」・Excel と同じ・FIND-01・GitHub Issue #513）。
    /// 1 つのセルだけか、離れた範囲なら、全部に戻して `None`。
    pub fn scope_find_to_selection(&mut self) -> Option<String> {
        let (top, bottom) = (self.selection.top_left(), self.selection.bottom_right());
        let single = self.others.is_empty();
        let whole = single && top.body() == 0 && bottom.body() == TO_END;
        let block = single && !whole && top != bottom;
        self.find_area = FindArea::new(
            (whole || block).then(|| top.column()..bottom.column().saturating_add(1)),
            block.then(|| (top.body(), bottom.body().min(self.last_body()))),
            (
                self.rows.runs().to_vec(),
                self.columns.runs().to_vec(),
                self.order.clone(),
            ),
        );
        let within = self.find_area.columns()?;
        let columns = self.find_columns_label(&within);
        Some(match self.find_area.rows() {
            None => self.find_text(TableFindWord::ScopeColumns, &[&columns]),
            Some((first, last)) => {
                let (from, to) = (
                    group_digits(self.line_of(first).saturating_add(1)),
                    group_digits(self.line_of(last).saturating_add(1)),
                );
                if first == last {
                    self.find_text(TableFindWord::ScopeRow, &[&from, &columns])
                } else {
                    self.find_text(TableFindWord::ScopeRows, &[&from, &to, &columns])
                }
            }
        })
    }

    /// 検索と置換の名札の、列の所（1 列なら名前、続いた列なら最初と最後の名前と数）。
    fn find_columns_label(&self, within: &Range<usize>) -> String {
        let name = |display: usize| {
            let source = self.source_column(display);
            self.column_name(source).unwrap_or_else(|| {
                let number = format!("{}", source.saturating_add(1));
                table_text(self.language, TableWord::ColumnNumber, &[&number])
            })
        };
        let first = name(within.start);
        if within.len() == 1 {
            first
        } else {
            let (last, count) = (
                name(within.end.saturating_sub(1)),
                format!("{}", within.len()),
            );
            self.find_text(TableFindWord::ColumnSpan, &[&first, &last, &count])
        }
    }

    /// 置換の段の Enter：カーソルのセルが `query` に当たれば、当たった所を `replacement` に置き換えて（1 手）、次を探す。
    /// 当たらなければ次を探すだけ（ADR 0030 の決定 6）。保存中は置き換えない。
    pub fn replace_one(&mut self, query: FindQuery, replacement: &str) -> DocumentEffect {
        self.replace_current(query, replacement, true)
    }

    /// Vim の :s は今のセルに留まる。:%s は既存の件数確認を必ず経由する。
    pub fn substitute(
        &mut self,
        query: FindQuery,
        replacement: &str,
        table: bool,
    ) -> DocumentEffect {
        self.find_area = FindArea::whole();
        if table {
            self.replace_all(query, replacement)
        } else {
            self.replace_current(query, replacement, false)
        }
    }

    fn replace_current(
        &mut self,
        query: FindQuery,
        replacement: &str,
        advance: bool,
    ) -> DocumentEffect {
        if query.is_empty() || self.closing != CloseState::Open {
            return DocumentEffect::Stay;
        }
        if query.is_broken() {
            self.notice = Some(Notice::Find(FindNotice::BrokenPattern));
            return DocumentEffect::Stay;
        }
        if self.writing.is_some() {
            self.notice = Some(self.busy_notice());
            return DocumentEffect::Stay;
        }
        if self.refuses_change() {
            return DocumentEffect::Stay;
        }
        self.commit_edit();
        if let Some((change, source)) = self.replaced_at_cursor(&query, replacement) {
            self.cut = None;
            self.history.record(change, &source, &mut self.edits);
        }
        if advance {
            self.find(query, true)
        } else {
            self.find_query = Some(query);
            DocumentEffect::Stay
        }
    }

    /// カーソルのセルの当たった所を置き換える書き換えと、そのセルのファイルの今の値。当たらない・置き換えても変わらない・
    /// 見えていない・1 MiB で切り詰めた行・「セルが無い」なら `None`。
    fn replaced_at_cursor(
        &self,
        query: &FindQuery,
        replacement: &str,
    ) -> Option<(CellChange, String)> {
        let cursor = self.selection.cursor();
        if !FindArea::includes(
            self.find_columns().as_ref(),
            self.find_rows(),
            (Some(cursor.body()), cursor.column()),
        ) {
            return None;
        }
        let table = self.source_column(cursor.column());
        let row = self
            .view_row(cursor.body())
            .filter(|row| row.values().holds(table))?;
        if self.cuts.iter().any(|cut| cut.record() == row.line()) {
            return None;
        }
        let id = self.column_id(table);
        let file = row
            .values()
            .get(table)
            .map(String::from)
            .unwrap_or_default();
        let before = self.edits.resolved(row.row(), id, Some(&file))?;
        let change = FindScope::replace_value(
            (&self.edits, row.row(), id),
            before,
            (query, replacement),
            &mut || false,
        )
        .continue_value()
        .flatten()?;
        Some((change, file))
    }

    /// 置換の段の全部（Alt+A）：`query` の当たりを `replacement` に置き換えるセルを、原本の行は裏で、足した行は差分から
    /// 数え始める（ADR 0030 の決定 6）。数え終えたら件数を見せ、Enter で 1 手の束として置き換える。保存中は始めない。
    pub fn replace_all(&mut self, query: FindQuery, replacement: &str) -> DocumentEffect {
        if query.is_empty() || self.closing != CloseState::Open {
            return DocumentEffect::Stay;
        }
        if query.is_broken() {
            self.notice = Some(Notice::Find(FindNotice::BrokenPattern));
            return DocumentEffect::Stay;
        }
        if self.writing.is_some() {
            self.notice = Some(self.busy_notice());
            return DocumentEffect::Stay;
        }
        if self.refuses_change() {
            return DocumentEffect::Stay;
        }
        self.notice = None;
        self.commit_edit();
        self.finding = None;
        let scope = self.find_scope(query.clone());
        self.find_query = Some(query);
        self.replacing = Some(ReplaceRun::new(
            scope,
            String::from(replacement),
            self.next_search_stamp(),
        ));
        DocumentEffect::Replace
    }

    /// 全部の置換で裏で数える問いと置き換える文字（合成ルートが 1 度だけ取りに来る）。無ければ `None`。
    pub fn take_replace_pass(&mut self) -> Option<(FindScope, String, ReplaceCompletion)> {
        let (scope, replacement) = self.replacing.as_mut()?.take()?;
        let run = self.replacing.as_ref()?;
        let added = self.added_rows(&scope).map(|(_, id)| id).collect();
        Some((
            scope,
            replacement,
            ReplaceCompletion::new(run.stamp(), added),
        ))
    }

    /// 裏の数えの進み具合（読んだレコードの数・読む見込み）。
    pub fn replace_progress(&mut self, done: u64, total: u64) {
        if let Some(run) = self.replacing.as_mut() {
            run.set_progress(done, total);
        }
    }

    /// 裏の数えが止まった（やめた・`failed` なら読めなかった）。
    pub fn replace_stopped(&mut self, failed: bool) {
        if self.replacing.take().is_some() {
            self.notice = Some(Notice::Replace(if failed {
                ReplaceNotice::Failed
            } else {
                ReplaceNotice::Stopped
            }));
        }
    }

    /// 背景で原本・追加行・確認文まで仕上げた結果を受け取り、件数を見せる。
    /// 別の要求の結果は捨て、数えている間に表が変わっていれば置き換えない。
    pub fn replace_counted(&mut self, prepared: PreparedReplacement) {
        if self
            .replacing
            .as_ref()
            .is_none_or(|run| run.stamp() != prepared.stamp())
        {
            return;
        }
        let Some(mut run) = self.replacing.take() else {
            return;
        };
        if run.revision() != self.history.revision() {
            self.notice = Some(Notice::Replace(ReplaceNotice::Changed));
            return;
        }
        match prepared.into_outcome() {
            ReplacementOutcome::TooMany => {
                self.notice = Some(Notice::Replace(ReplaceNotice::TooMany));
            }
            ReplacementOutcome::Nothing(skipped) => {
                self.notice = Some(Notice::Replace(ReplaceNotice::NothingToReplace { skipped }));
            }
            ReplacementOutcome::Ready {
                changes,
                skipped,
                lines,
            } => {
                run.set_counted(changes, skipped, lines);
                self.replacing = Some(run);
            }
        }
    }

    /// 全部の置換を数えている間と、件数を見せている間の意図。数えている間の Esc はやめる。件数を見せている間は Enter で
    /// 置き換え、ほかの意図は置き換えをやめる（Esc はそれだけで終わり、ほかの意図はそのまま続ける）。
    fn replace_intent(&mut self, intent: Intent) -> Option<DocumentEffect> {
        let run = self.replacing.as_ref()?;
        if run.counted().is_none() {
            return (intent == Intent::Cancel && self.editor.is_none())
                .then_some(DocumentEffect::StopReplacing);
        }
        if intent == Intent::Confirm {
            return Some(self.apply_replace());
        }
        self.replacing = None;
        self.notice = Some(Notice::Replace(ReplaceNotice::Stopped));
        (intent == Intent::Cancel).then_some(DocumentEffect::Stay)
    }

    /// 置換の欄が開いている間の、全部の置換の確かめの意図（GitHub Issue #189・件数と確かめをパレットの中に出す）。結果と、
    /// 意図をここで使い切ったか。数えている間の Enter は何もせず、Esc はやめる。件数を見せている間の Enter は置き換え、
    /// Esc はやめる（欄は開いたまま）。ほかの意図（欄に打つ・条件を替える）は置き換えをやめ、使い切らない（欄が受け取る）。
    /// 全部の置換が無ければ `None`。
    pub fn replace_prompt_intent(&mut self, intent: Intent) -> Option<(DocumentEffect, bool)> {
        let Some(run) = self.replacing.as_ref() else {
            // 全部の置換が終わった後の、欄への次の意図。置換の知らせ（案内の行にも出す）はここまで。
            self.end_replace_note();
            return None;
        };
        let counted = run.counted().is_some();
        // 表を眺める（スクロール・ドラッグ・離す）は、数えも確かめもやめない（印を見て確かめられる）。
        if matches!(
            intent,
            Intent::Scroll(_) | Intent::Drag { .. } | Intent::Release
        ) {
            return Some((DocumentEffect::Stay, false));
        }
        let consumed = matches!(intent, Intent::Confirm | Intent::Cancel);
        if !counted {
            if intent == Intent::Confirm {
                return Some((DocumentEffect::Stay, true));
            }
            // 数えをやめたら、すぐに手放す（やめる前に数え終えた結果が後から届いても、古い問いの件数を見せない）。
            self.replacing = None;
            self.notice = Some(Notice::Replace(ReplaceNotice::Stopped));
            return Some((DocumentEffect::StopReplacing, consumed));
        }
        if intent == Intent::Confirm {
            return Some((self.apply_replace(), true));
        }
        self.replacing = None;
        self.notice = Some(Notice::Replace(ReplaceNotice::Stopped));
        Some((DocumentEffect::Stay, consumed))
    }

    /// 検索と全部の置換の結果の知らせ（状態の行と欄の案内）を消す。欄に次の意図が来たときと、パレットを開き直したとき
    /// （古い結果で案内のキーを隠さない・GitHub Issue #189。行へ飛ぶ段などに前の「見つかりません」を残さない・#291）。
    pub fn end_replace_note(&mut self) {
        if let Some(Notice::Replace(_) | Notice::Find(_)) = self.notice {
            self.notice = None;
        }
    }

    /// 置換の欄の案内に出す、全部の置換の短い 1 行（GitHub Issue #189）。数えている間は進み具合、件数を見せている間は
    /// 件数と確かめのキー、置き換えた直後は置き換えた数。無ければ `None`（いつものキーの案内）。長い知らせは状態の行に出す。
    #[must_use]
    pub fn replace_guide(&self) -> Option<String> {
        if let Some(run) = &self.replacing {
            return Some(match (run.counted(), run.progress()) {
                (Some((changes, _)), _) => self.replace_text(
                    TableReplaceWord::GuideReady,
                    &[&group_digits(
                        u64::try_from(changes.len()).unwrap_or(u64::MAX),
                    )],
                ),
                (None, Some((done, total))) if total > 0 && total < u64::MAX => {
                    let percent = u128::from(done).saturating_mul(100) / u128::from(total);
                    self.replace_text(
                        TableReplaceWord::GuideCountingPercent,
                        &[&format!("{}", percent.min(99))],
                    )
                }
                (None, Some(_) | None) => self.replace_text(TableReplaceWord::GuideCounting, &[]),
            });
        }
        match self.notice {
            Some(Notice::Replace(ReplaceNotice::Replaced { cells, .. })) => {
                Some(self.replace_text(
                    TableReplaceWord::GuideReplaced,
                    &[&group_digits(u64::try_from(cells).unwrap_or(u64::MAX))],
                ))
            }
            // 置き換えなかった訳は、欄の中でその場に言う（目を状態の行へ送らない・GitHub Issue #291）。
            Some(Notice::Replace(ReplaceNotice::NothingToReplace { .. })) => {
                Some(self.nothing_found(TableWord::Replace(TableReplaceWord::NoMatchingCells)))
            }
            Some(Notice::Replace(ReplaceNotice::TooMany)) => {
                Some(self.replace_text(TableReplaceWord::TooMany, &[]))
            }
            Some(Notice::Replace(ReplaceNotice::Changed)) => {
                Some(self.replace_text(TableReplaceWord::Changed, &[]))
            }
            Some(Notice::Replace(ReplaceNotice::Stopped)) => {
                Some(self.replace_text(TableReplaceWord::Stopped, &[]))
            }
            Some(Notice::Replace(ReplaceNotice::Failed)) => {
                Some(self.replace_text(TableReplaceWord::Failed, &[]))
            }
            Some(Notice::Find(notice)) => Some(self.find_guide(notice)),
            Some(_) | None => None,
        }
    }

    /// 検索の結果の知らせ `notice` の、欄の案内に出す短い 1 行。
    fn find_guide(&self, notice: FindNotice) -> String {
        let word = match notice {
            FindNotice::NotFound => {
                return self.nothing_found(TableWord::Find(TableFindWord::NotFound));
            }
            FindNotice::HeaderProblem(record) => {
                let row = format!("{}", record.saturating_add(1));
                return self.find_text(TableFindWord::HeaderProblem, &[&row]);
            }
            FindNotice::Wrapped => TableFindWord::Wrapped,
            FindNotice::Stopped => TableFindWord::Stopped,
            FindNotice::Failed => TableFindWord::Failed,
            FindNotice::NothingToRepeat => TableFindWord::NothingToRepeat,
            FindNotice::BrokenPattern => TableFindWord::BrokenPattern,
            FindNotice::EditedStructure => TableFindWord::EditedStructure,
            FindNotice::NoRagged => TableFindWord::NoRagged,
            FindNotice::NoShape => TableFindWord::NoShape,
            FindNotice::NoUnclosedQuote => TableFindWord::NoUnclosedQuote,
        };
        self.find_text(word, &[])
    }

    /// 検索の語 `word` を、表示言語の型紙に引数 `arguments` を埋めて文にする。
    fn find_text(&self, word: TableFindWord, arguments: &[&str]) -> String {
        table_text(self.language, TableWord::Find(word), arguments)
    }

    /// 全部の置換の語 `word` を、表示言語の型紙に引数 `arguments` を埋めて文にする。
    fn replace_text(&self, word: TableReplaceWord, arguments: &[&str]) -> String {
        table_text(self.language, TableWord::Replace(word), arguments)
    }

    /// 状態の行の右側と窓の飾りの語 `word` を、表示言語の型紙に引数 `arguments` を埋めて文にする。
    fn hint_text(&self, word: TableHintWord, arguments: &[&str]) -> String {
        table_text(self.language, TableWord::Hint(word), arguments)
    }

    /// 状態の行の右端に出す、操作の一覧の案内（描く側と当たり判定の側が、同じ言語の同じ文言を使う）。
    fn palette_hint(&self) -> String {
        self.hint_text(TableHintWord::PaletteHint, &[])
    }

    /// 全部の置換の件数を見せている間の、内訳の行（何が何に変わるか・残りの組の数・注意。注意は `true`・GitHub Issue #289）。
    /// 件数を見せていなければ空。置換の欄の条件の札の代わりに出す。
    #[must_use]
    pub fn replace_detail(&self) -> &[(String, bool)] {
        self.replacing
            .as_ref()
            .map_or(&[], |run| run.lines(self.language))
    }

    /// 行へ飛ぶ段（Ctrl+G）の知らせ（GitHub Issue #307）。打つ前は表の行と列の範囲（書き方は欄の案内）、範囲の外の番号はどこまでか
    /// （注意・Enter では端へ飛ぶ）。打った番号が範囲の中なら `None`（今までどおり「Enter で n 行目へ」）。
    #[must_use]
    pub fn go_to_note(&self, query: &str) -> Option<(String, NoteTone)> {
        let lines = self.records().map(|records| self.rows.len(records));
        let columns = self.widths.columns().len();
        if query.trim().is_empty() {
            let rows = lines.map_or_else(
                || self.hint_text(TableHintWord::CountingRows, &[]),
                |count| self.hint_text(TableHintWord::RowRange, &[&group_digits(count)]),
            );
            let columns = format!("{columns}");
            return Some((
                self.hint_text(TableHintWord::GoToRange, &[&rows, &columns]),
                NoteTone::Prompt,
            ));
        }
        let target = GoToTarget::parse(query)?;
        if let Some(count) = lines.filter(|&count| target.record() >= count) {
            return Some((
                self.hint_text(TableHintWord::RowsUpTo, &[&group_digits(count)]),
                NoteTone::Problem,
            ));
        }
        target
            .column()
            .filter(|&column| column >= columns)
            .map(|_| {
                (
                    self.hint_text(TableHintWord::ColumnsUpTo, &[&format!("{columns}")]),
                    NoteTone::Problem,
                )
            })
    }

    /// [`Self::replace_guide`] の知らせの種類（色・GitHub Issue #305）。数えている間と件数を見せている間・端から続けた
    /// ことは確かめ（強調）、置き換えたことは済んだ（緑）、見つからない・置き換えなかった・止めた・読めないは注意（赤）。
    #[must_use]
    pub fn replace_guide_tone(&self) -> NoteTone {
        if self.replacing.is_some() {
            return NoteTone::Prompt;
        }
        match self.notice {
            Some(Notice::Replace(ReplaceNotice::Replaced { .. })) => NoteTone::Done,
            Some(Notice::Find(FindNotice::Wrapped)) | None => NoteTone::Prompt,
            Some(_) => NoteTone::Problem,
        }
    }

    /// 見つからなかったときの短い知らせ `head` に、絞り込む条件のうちオンのものを添える（GitHub Issue #291）。かなの区別は
    /// 既定でオンなので添えない。
    fn nothing_found(&self, head: TableWord) -> String {
        let head = table_text(self.language, head, &[]);
        let Some(options) = self.find_query.as_ref().map(FindQuery::options) else {
            return head;
        };
        let on = [
            (options.match_case(), TableFindWord::OptionCase),
            (options.whole_cell(), TableFindWord::OptionWholeCell),
            (options.regex(), TableFindWord::OptionRegex),
            (options.match_width(), TableFindWord::OptionWidth),
        ]
        .into_iter()
        .filter(|&(on, _)| on)
        .map(|(_, name)| self.find_text(name, &[]))
        .reduce(|listed, next| table_text(self.language, TableWord::ListJoin, &[&listed, &next]));
        match on {
            Some(on) => self.find_text(TableFindWord::OptionsOn, &[&head, &on]),
            None => head,
        }
    }

    /// 数え終えた書き換えを 1 手の束として書く（Ctrl+Z 1 回で戻る・ADR 0029 の決定 3 と同じ形）。
    fn apply_replace(&mut self) -> DocumentEffect {
        let Some(mut run) = self.replacing.take() else {
            return DocumentEffect::Stay;
        };
        self.commit_edit();
        if self.refuses_change() {
            return DocumentEffect::Stay;
        }
        if self.writing.is_some() {
            self.notice = Some(self.busy_notice());
            return DocumentEffect::Stay;
        }
        if run.revision() != self.history.revision() {
            self.notice = Some(Notice::Replace(ReplaceNotice::Changed));
            return DocumentEffect::Stay;
        }
        let Some((changes, skipped)) = run.take_counted() else {
            return DocumentEffect::Stay;
        };
        let cells = changes.len();
        self.cut = None;
        self.history
            .record_batch(Vec::new(), changes, &mut self.edits);
        self.notice = Some(Notice::Replace(ReplaceNotice::Replaced { cells, skipped }));
        DocumentEffect::Stay
    }

    /// 表示順で空のレコードを探す。通常の検索履歴と絞り込み範囲は保つ。
    pub fn vim_paragraph(&mut self, forward: bool, n: u64) -> DocumentEffect {
        let area = core::mem::replace(&mut self.find_area, FindArea::whole());
        let query = FindQuery::new("", nene_ledger_core::find_options::FindOptions::standard());
        let scope = self.find_scope(query).blanks();
        self.find_area = area;
        let line = self.line_of(self.selection.cursor().body());
        let mut run = FindRun::new(scope, forward, (line, 0), self.next_search_stamp());
        run.repeat(n);
        run.set_pending(self.find_pass(&run));
        self.finding = Some(run);
        DocumentEffect::Find
    }

    /// Vim の回数は検索ジョブに持たせ、最後の一致だけを表示する。
    pub fn vim_find(&mut self, query: Option<FindQuery>, forward: bool, n: u64) -> DocumentEffect {
        let effect = if let Some(query) = query {
            self.find(query, forward)
        } else {
            self.find_again(forward)
        };
        if matches!(effect, DocumentEffect::Find)
            && let Some(run) = self.finding.as_mut()
        {
            run.repeat(n);
        }
        effect
    }

    /// F3 / Shift+F3：前に探した問いで続けて探す。まだ探していなければ知らせる。
    fn find_again(&mut self, forward: bool) -> DocumentEffect {
        let Some(query) = self.find_query.clone() else {
            self.notice = Some(Notice::Find(FindNotice::NothingToRepeat));
            return DocumentEffect::Stay;
        };
        self.find(query, forward)
    }

    /// 前に探した問い（検索の欄を開くときに入れておく）。
    #[must_use]
    pub const fn find_query(&self) -> Option<&FindQuery> {
        self.find_query.as_ref()
    }

    /// 裏で探す 1 回分と、探す問い・列・書き換えの写し（合成ルートが裏の仕事を始める）。無ければ `None`。
    pub fn take_find_pass(&mut self) -> Option<(Arc<FindScope>, FindPass, FindCompletion)> {
        let pass = self.finding.as_mut()?.take_pending()?;
        let run = self.finding.as_ref()?;
        Some((Arc::clone(run.scope()), pass, self.find_completion(run)))
    }

    fn next_search_stamp(&mut self) -> SearchStamp {
        self.search_request = self.search_request.wrapping_add(1);
        SearchStamp::new(self.search_request, self.history.revision())
    }

    /// 裏の検索の進み具合（読んだレコードの数・読む見込み）。
    pub fn find_progress(&mut self, done: u64, total: u64) {
        if let Some(run) = self.finding.as_mut() {
            run.set_progress(done, total);
        }
    }

    /// 裏の検索が止まった（やめた・`failed` なら読めなかった）。
    pub fn find_stopped(&mut self, failed: bool) {
        if self.finding.take().is_some() {
            self.notice = Some(Notice::Find(if failed {
                FindNotice::Failed
            } else {
                FindNotice::Stopped
            }));
        }
    }

    /// 原本と追加行を背景で比べ終えた1回分の答え（表示位置）へカーソルを動かす。
    /// どちらにも無ければ、反対の端から始めたセルまでを 1 度だけ続けて探す（`DocumentEffect::Find`）。それでも無ければ知らせる。
    pub fn found(&mut self, found: FoundCell, window: WindowView) -> DocumentEffect {
        if self
            .finding
            .as_ref()
            .is_none_or(|run| run.stamp() != found.stamp())
        {
            return DocumentEffect::Stay;
        }
        let Some(mut run) = self.finding.take() else {
            return DocumentEffect::Stay;
        };
        if run.stamp().revision() != self.history.revision() {
            self.notice = Some(Notice::Find(FindNotice::Stopped));
            return DocumentEffect::Stay;
        }
        let best = found.cell();
        if let Some(at) = best
            && run.repeats()
            && run.another(at, self.next_search_stamp())
        {
            run.set_pending(self.find_pass(&run));
            self.finding = Some(run);
            return DocumentEffect::Find;
        }
        if let Some((line, column)) = best {
            if run.wrapped() {
                self.notice = Some(Notice::Find(FindNotice::Wrapped));
            }
            if run.scope().problem_kind().is_some()
                && self
                    .header_line()
                    .is_some_and(|header| header.contains(line))
            {
                self.notice = Some(Notice::Find(FindNotice::HeaderProblem(line)));
                return self.go_to(0, self.page_rows(window));
            }
            self.remember_jump();
            return self.reveal_found(line, column, window);
        }
        if run.scope().seeks_blank() {
            let body = if run.forward() { self.last_body() } else { 0 };
            self.remember_jump();
            return self.reveal_found(self.line_of(body), 0, window);
        }
        if run.wrapped() {
            // 列の数の問いなら、壊れた行が無いと言う（GitHub Issue #338）。
            self.notice = Some(Notice::Find(if run.scope().problem_kind().is_some() {
                FindNotice::NoRagged
            } else {
                FindNotice::NotFound
            }));
            return DocumentEffect::Stay;
        }
        run.wrap();
        run.set_pending(self.find_pass(&run));
        self.finding = Some(run);
        DocumentEffect::Find
    }

    /// 検索の今の 1 回分（向きと、反対の端から続けているか）で、原本のどのレコードをどう探すか。
    fn find_pass(&self, run: &FindRun) -> FindPass {
        let (line, column) = run.start();
        let records = self.records();
        if run.scope().uses_display_order(&self.rows) {
            let at = (!run.wrapped()).then_some((line, column));
            let bound = if run.forward() {
                FindBound::After(at)
            } else {
                FindBound::Before(at)
            };
            let pass = FindPass::new(0, records.unwrap_or(u64::MAX), bound);
            return if run.scope().has_projection() || run.scope().seeks_blank() {
                pass
            } else {
                self.narrowed(pass)
            };
        }
        let rest = |first: u64| records.map_or(u64::MAX, |total| total.saturating_sub(first));
        let here = match self.shown_row(line) {
            Some(RowId::Source(record)) => Some(record),
            Some(RowId::Added(_)) | None => None,
        };
        let after = here.or_else(|| self.nearest_source(line, true));
        let before = here.or_else(|| self.nearest_source(line, false));
        let at_cursor = here.map(|record| (record, column));
        let pass = match (run.forward(), run.wrapped()) {
            (true, false) => after.map_or(FindPass::new(0, 0, FindBound::After(None)), |first| {
                FindPass::new(first, rest(first), FindBound::After(at_cursor))
            }),
            (true, true) => FindPass::new(
                0,
                before.map_or(0, |last| last.saturating_add(1)),
                FindBound::After(None),
            ),
            (false, false) => FindPass::new(
                0,
                before.map_or(0, |last| last.saturating_add(1)),
                FindBound::Before(at_cursor),
            ),
            (false, true) => after.map_or(FindPass::new(0, 0, FindBound::Before(None)), |first| {
                FindPass::new(first, rest(first), FindBound::Before(None))
            }),
        };
        if run.scope().problem_kind().is_some() || run.scope().seeks_blank() {
            pass
        } else {
            self.narrowed(pass)
        }
    }

    /// 検索と置換で照らす表示の列（限っていなければ `None`）。欄を開いた後に行や列の並びが変わっていたら、覚えた番目は
    /// 別の所を指すので、限らない（GitHub Issue #536）。
    fn find_columns(&self) -> Option<Range<usize>> {
        self.find_area_holds()
            .then(|| self.find_area.columns())
            .flatten()
    }

    /// 検索と置換で照らす本体の行（最初と最後・限っていなければ `None`）。[`Self::find_columns`] と同じく、並びが変わって
    /// いたら限らない。
    fn find_rows(&self) -> Option<(u64, u64)> {
        self.find_area_holds()
            .then(|| self.find_area.rows())
            .flatten()
    }

    /// 表の並びが、検索か置換の欄を開いたときのままか。
    fn find_area_holds(&self) -> bool {
        self.find_area
            .holds(self.rows.runs(), self.columns.runs(), &self.order)
    }

    /// 検索と置換を範囲に限っているときの、読む原本のレコードの範囲（最初と数）。限っていなければ `None`。読む量を
    /// 狭めるだけで、照らすかどうかは `FindScope` が決める（GitHub Issue #534）。範囲が足した行だけなら数は 0。
    #[must_use]
    pub fn find_span(&self) -> Option<(u64, u64)> {
        let (top, bottom) = self.find_rows()?;
        let (from, to) = (self.line_of(top), self.line_of(bottom));
        let runs = self.runs_from(from, to.saturating_sub(from).saturating_add(1));
        let spans = runs.iter().filter_map(|run| match run {
            OrderRun::Source { first, count } => Some((
                *first,
                count.map_or(u64::MAX, |length| first.saturating_add(length)),
            )),
            OrderRun::Added(_) => None,
        });
        let (start, end) = spans.fold((u64::MAX, 0_u64), |(start, end), (record, after)| {
            (start.min(record), end.max(after))
        });
        Some((start.min(end), end.saturating_sub(start.min(end))))
    }

    /// 裏の検索の 1 回分 `pass` を、範囲に限っていれば、その範囲のレコードだけに狭める。
    fn narrowed(&self, pass: FindPass) -> FindPass {
        let Some((first, count)) = self.find_span() else {
            return pass;
        };
        let start = pass.first().max(first);
        let end = pass
            .first()
            .saturating_add(pass.count())
            .min(first.saturating_add(count));
        FindPass::new(start, end.saturating_sub(start), pass.bound())
    }

    /// 行の並びの位置 `line` 以降（`after`）か以前で、いちばん近い原本の行のレコード。
    fn nearest_source(&self, line: u64, after: bool) -> Option<u64> {
        let segments = self.source_segments();
        if after {
            return segments.iter().find_map(|&(start, length, first)| {
                (line < start.saturating_add(length))
                    .then(|| first.saturating_add(line.max(start).saturating_sub(start)))
            });
        }
        segments.iter().rev().find_map(|&(start, length, first)| {
            let last = start.saturating_add(length).checked_sub(1)?;
            (start <= line && length > 0)
                .then(|| first.saturating_add(line.min(last).saturating_sub(start)))
        })
    }

    /// 行の並びの区間を、最初の位置・行の数と組にした並び（原本の終わりまでの区間は索引の数か、分からなければ果てまで）。
    fn positioned_runs(&self) -> Vec<(u64, u64, &OrderRun)> {
        let records = self.records().unwrap_or(u64::MAX);
        let mut position = 0_u64;
        self.rows
            .runs()
            .iter()
            .map(|run| {
                let length = run.len(records);
                let start = position;
                position = position.saturating_add(length);
                (start, length, run)
            })
            .collect()
    }

    /// 原本の行の区間（最初の位置・行の数・最初のレコード）。
    fn source_segments(&self) -> Vec<(u64, u64, u64)> {
        self.positioned_runs()
            .into_iter()
            .filter_map(|(start, length, run)| match run {
                OrderRun::Source { first, .. } => Some((start, length, *first)),
                OrderRun::Added(_) => None,
            })
            .collect()
    }

    /// 足した行（位置と通し番号）。
    fn added_rows(&self, scope: &FindScope) -> impl Iterator<Item = (u64, u64)> {
        self.positioned_runs()
            .into_iter()
            .filter_map(|(start, _, run)| match run {
                OrderRun::Added(ids) => Some(ids.iter().zip(start..)),
                OrderRun::Source { .. } => None,
            })
            .flatten()
            .filter_map(|(&id, at)| {
                let line = if scope.has_projection() {
                    scope.projected_line(RowId::Added(id))?
                } else {
                    at
                };
                Some((line, id))
            })
    }

    /// 今の1回分で照らす追加行の表示位置・列範囲を背景処理へ渡す。
    fn find_completion(&self, run: &FindRun) -> FindCompletion {
        let (line, column) = run.start();
        let width = self.widths.columns().len();
        let rows = self
            .added_rows(run.scope())
            .map(|(at, id)| (at, id, find_columns(run, (at, line), (column, width))))
            .collect();
        FindCompletion::new(run.stamp(), run.forward(), rows)
    }

    /// 検査の開始時と受取時に照合する編集履歴の世代。保存・読み直しをまたぐ識別は合成ルートが持つ。
    #[must_use]
    pub const fn content_revision(&self) -> u64 {
        self.history.revision()
    }

    /// 現在表の位置で表された問題が見出しにあるか。
    #[must_use]
    pub fn encoding_issue_is_header(&self, issue: crate::encoding_issue::EncodingIssue) -> bool {
        self.file_header()
            .is_some_and(|rows| rows.contains(issue.position().0))
    }

    /// 検査結果の保存順の行を表示位置に直す。非表示の行は選択しない。
    #[must_use]
    pub fn encoding_issue_line(&self, issue: crate::encoding_issue::EncodingIssue) -> Option<u64> {
        self.visible_line(issue.position().0)
    }

    /// 文字コードの問題を表示する。見出しは列だけを見せ、本体の選択を変えない。
    /// 合成ルートは本体の対象行を先に読み、未表示の幅広い行の列も知らせる。
    pub fn reveal_encoding_issue(
        &mut self,
        issue: crate::encoding_issue::EncodingIssue,
        window: WindowView,
    ) -> DocumentEffect {
        if self.editor().is_some() || self.is_saving() {
            return DocumentEffect::Stay;
        }
        let Some(line) = self.encoding_issue_line(issue) else {
            return DocumentEffect::Stay;
        };
        let column = self.display_column(issue.position().1);
        if self.encoding_issue_is_header(issue) {
            self.first_column = self.reveal_column(column, window);
            return DocumentEffect::Stay;
        }
        self.reveal_found(line, column, window)
    }

    /// 照合の元行へ移る。抽出から外れた場合に限り表示条件を解除し、同じ行IDを引き直す。
    pub fn reveal_match(
        &mut self,
        row: RowId,
        column: usize,
        window: WindowView,
    ) -> DocumentEffect {
        if self.editor().is_some()
            || self.is_saving()
            || self.outside().is_some()
            || self.rows.position_of(row).is_none()
        {
            return DocumentEffect::Stay;
        }
        if self.shown_position(row).is_none() {
            let _refresh = self.set_projection(None, crate::hidden_rows::HiddenRows::empty());
        }
        let Some(line) = self.shown_position(row) else {
            return DocumentEffect::Stay;
        };
        self.reveal_found(line, self.display_column(column), window)
    }

    /// 見つけたセル（行の並びの位置 `line`・表示の列 `column`）へカーソルを動かし、見えるように表示を動かす。
    /// 表に重なった面（`cover`）の下に入るなら、面の下へ出るまで表を送る（GitHub Issue #286）。表の先頭で送れないことは
    /// [`Self::cover_hides_cursor`] で分かる。
    fn reveal_found(&mut self, line: u64, column: usize, window: WindowView) -> DocumentEffect {
        let body = body_of(line, self.header_line());
        let page = self.page_rows(window);
        let current = self.view.first_body();
        self.select(CellPosition::new(body, column), SelectionMode::Collapse);
        self.first_column = self.reveal_column(column, window);
        let (above, below) = self.covered_rows(column, window);
        let room = page.saturating_sub(below).max(1);
        self.go_to(reveal_row_below(current, body, room, above), page)
    }

    /// カーソルのセルが表に重なった面（`cover`）の下にあれば、面の外へ出るまで表を送る（検索と置換の箱を開いたとき・
    /// GitHub Issue #300）。面の下でなければ動かさない。表の端で送れないことは [`Self::cover_hides_cursor`] で分かる。
    pub fn reveal_cursor(&mut self, window: WindowView) -> DocumentEffect {
        let cursor = self.selection.cursor();
        let (above, below) = self.covered_rows(cursor.column(), window);
        if above == 0 && below == 0 {
            return DocumentEffect::Stay;
        }
        let page = self.page_rows(window);
        let room = page.saturating_sub(below).max(1);
        let current = self.view.first_body();
        self.go_to(reveal_row_below(current, cursor.body(), room, above), page)
    }

    /// 表示の列 `column` の本体の行のうち、`cover` の下に入る行の数（上から・下から）。面が本体の行の上の端に掛かれば
    /// 上から、そうでなければ面の上の端より下を下から数える。列が面と横に重ならなければ `(0, 0)`。
    fn covered_rows(&self, column: usize, window: WindowView) -> (u64, u64) {
        let Some(cover) = self.cover else {
            return (0, 0);
        };
        let body = self.bars(window).body();
        let layout = self.layout(self.first_column, window.content_metrics());
        let row = layout.row_height().max(1);
        let Some(cell) = layout.cell_rect(0, column) else {
            return (0, 0);
        };
        let left = body.origin().x().saturating_add(cell.origin().x());
        let right = left.saturating_add(cell.size().width());
        let (cover_left, cover_right) = (
            cover.origin().x(),
            cover.origin().x().saturating_add(cover.size().width()),
        );
        if right <= cover_left || cover_right <= left {
            return (0, 0);
        }
        let rows_top = body
            .origin()
            .y()
            .saturating_add(row.saturating_mul(self.fixed_rows()));
        let rows_bottom = body.origin().y().saturating_add(body.size().height());
        let (cover_top, cover_bottom) = (
            cover.origin().y(),
            cover.origin().y().saturating_add(cover.size().height()),
        );
        if cover_top <= rows_top {
            (
                u64::from(cover_bottom.saturating_sub(rows_top).div_ceil(row)),
                0,
            )
        } else {
            (
                0,
                u64::from(rows_bottom.saturating_sub(cover_top).div_ceil(row)),
            )
        }
    }

    /// 表に重なった面（窓の座標）を知らせる。見つけたセルをその下に隠さない（GitHub Issue #286）。`None` で無し。
    pub fn set_cover(&mut self, cover: Option<PixelRect>) {
        self.cover = cover;
    }

    /// 表をどう送っても、カーソルのセルが面の下に残るか（面が上なら表の先頭の行、面が下なら表の末尾の行）。合成ルートが
    /// 面を反対の端へ寄せる（GitHub Issue #286）。
    #[must_use]
    pub fn cover_hides_cursor(&self, window: WindowView) -> bool {
        let cursor = self.selection.cursor();
        let page = self.page_rows(window);
        let (above, below) = self.covered_rows(cursor.column(), window);
        if cursor.body() < above.min(page.saturating_sub(1)) {
            return true;
        }
        let Some(total) = self.extent().rows() else {
            return false;
        };
        let room = page.saturating_sub(below).max(1);
        below > 0 && cursor.body() >= total.saturating_sub(page).saturating_add(room)
    }

    /// IME の確定（ADR 0026 の決定 4）。欄に挿し、確定前の文字列は消える。編集していなければ入力の状態で編集に入る。
    /// 尋ねる画面では受けない。保存中は知らせるだけ。
    pub fn commit_text(&mut self, text: &str) {
        if self.closing != CloseState::Open || text.is_empty() {
            return;
        }
        if self.writing.is_some() {
            self.notice = Some(self.busy_notice());
            return;
        }
        self.notice = None;
        // 読み取り専用なら `begin_edit` が止めて知らせる（EDIT-13）。
        if self.editor.is_none() && !self.begin_edit(EditMode::Entering) {
            return;
        }
        if let Some(editor) = self.editor.as_mut() {
            editor.insert(text);
        }
    }

    /// 編集中のセルか詳細ペインのカーソルの矩形（IME の候補の窓を置く所）。入力先が見えなければ `None`。
    #[must_use]
    pub fn composition_area(&self, window: WindowView) -> Option<PixelRect> {
        self.editor.as_ref()?;
        self.typing_area(window)
    }

    /// 字を打ち始めるセルの、窓の中の矩形。編集中ならそのセル、編集していなければカーソルのセル（そこで打ち始めると
    /// 編集に入る）。セルが見えていなければ `None`。確定前の文字列を自分の窓に出す入力メソッドに、出す所を先に知らせる
    /// （X11 の XIM・GitHub Issue #749）。
    #[must_use]
    pub fn typing_area(&self, window: WindowView) -> Option<PixelRect> {
        if let Some(editor) = self
            .editor
            .as_ref()
            .filter(|editor| editor.surface() == EditSurface::Pane)
        {
            let metrics = window.content_metrics();
            let (value, caret) = editor.field().display();
            return crate::detail_painter::pane_ime_rect(
                (
                    self.text_pane(window)?,
                    metrics,
                    &self.advances_for(metrics),
                ),
                &value,
                caret.cursor(),
                self.detail_offset(),
            );
        }
        let layout = self.layout(self.first_column, window.content_metrics());
        let cell = if let Some((index, display)) = self.renaming() {
            layout.cell_rect(index, display)?
        } else {
            let cursor = self.selection.cursor();
            let index = usize::try_from(cursor.body().checked_sub(self.view.first_body())?).ok()?;
            self.view.rows().get(index)?;
            // 上の行は上に固定した行（見出しか列の番号）。
            layout.cell_rect(index.checked_add(self.fixed_slots())?, cursor.column())?
        };
        let body = self.bars(window).body();
        let origin = PixelPoint::new(
            body.origin().x().saturating_add(cell.origin().x()),
            body.origin().y().saturating_add(cell.origin().y()),
        );
        let bottom = cell.origin().y().saturating_add(cell.size().height());
        (bottom <= body.size().height()).then_some(PixelRect::new(origin, cell.size()))
    }

    /// 元の行を編集している欄。
    fn record_editor(&self) -> Option<&CellEditor> {
        self.editor
            .as_ref()
            .filter(|editor| editor.content() == EditContent::Record)
    }

    /// 元の行を読む前に、変更を失わない条件を確かめて原本のレコード番号を返す。
    pub fn record_edit_target(&mut self) -> Option<u64> {
        if self.projected() {
            return None;
        }
        if self.writing.is_some() || self.closing != CloseState::Open || self.refuses_change() {
            return None;
        }
        if let Some(change) = self.outside.change() {
            self.notice = Some(self.stale_notice(change));
            return None;
        }
        self.commit_edit();
        let line = self.line_of(self.selection.cursor().body());
        let Some(RowId::Source(record)) = self.shown_row(line) else {
            self.notice = Some(Notice::Record(RecordNotice::NoSource));
            return None;
        };
        if !self.columns.is_whole()
            || !self.order.is_empty()
            || self.edits.touches_row(RowId::Source(record))
        {
            self.notice = Some(Notice::Record(RecordNotice::NeedsSave));
            return None;
        }
        Some(record)
    }

    /// 読んだ原本の文字列を、詳細ペインの既存の欄で開く。
    pub fn edit_record(&mut self, record: u64, text: &str) {
        if self.record_edit_target() != Some(record) {
            return;
        }
        self.editor = Some(CellEditor::record(RowId::Source(record), text));
        self.detail = DetailPane::Open;
        self.detail_scroll = None;
        self.cut = None;
        self.notice = None;
    }

    /// 開いたときに読んだ前後の原本の行とファイルの行番号 `context` を、同じ原本の行を直していれば添える（GitHub Issue
    /// #1446）。読めなかった隣の行があっても、直す操作は止めない。
    pub fn set_record_context(&mut self, context: crate::record_context::RecordContext) {
        if let Some(editor) = self.editor.as_mut().filter(|editor| {
            editor.content() == EditContent::Record
                && editor.row() == RowId::Source(context.record())
        }) {
            editor.set_record_context(context);
        }
    }

    /// 直している原本の行に添えた前後の行とファイルの行番号（別の行を直していれば `None`）。
    fn current_record_context(&self) -> Option<&crate::record_context::RecordContext> {
        let editor = self.record_editor()?;
        editor
            .record_context()
            .filter(|context| editor.row() == RowId::Source(context.record()))
    }

    /// 元の行を直している間に本文の下の端に見せたい行（上からの順）。前後の原本の行と、閉じない引用符なら保存したときの
    /// 動き。原本に次の行が無ければ、次の行について言わない（GitHub Issue #1446）。
    fn context_lines(&self) -> Vec<(ContextLine, String)> {
        let Some(editor) = self.record_editor() else {
            return Vec::new();
        };
        let context = self.current_record_context();
        let mut lines: Vec<(ContextLine, String)> = [ContextLine::Previous, ContextLine::Next]
            .into_iter()
            .filter_map(|line| {
                context
                    .and_then(|context| context.neighbour_line(self.language, line))
                    .map(|text| (line, text))
            })
            .collect();
        let has_next = context.is_none_or(crate::record_context::RecordContext::has_next);
        let effect = crate::record_preview::RecordPreview::new(
            editor.field().text(),
            self.format.format().dialect(),
            self.expected_columns(),
        )
        .quote_text(self.language, has_next)
        .and_then(|(_, effect)| effect);
        lines.extend(effect.map(|text| (ContextLine::Effect, text)));
        lines
    }

    /// 詳細ペイン（矩形 `pane`）の本文と下の端の割り振りと、そこに書く行。元の行を直していなければ `None`
    /// （描くのと押した所を探すのとで同じ・ARC-011）。
    fn record_layout(
        &self,
        pane: PixelRect,
        metrics: GlyphMetrics,
    ) -> Option<(RecordContextLayout, Vec<String>)> {
        self.record_editor()?;
        let lines = self.context_lines();
        let wanted: Vec<ContextLine> = lines.iter().map(|&(line, _)| line).collect();
        let layout = RecordContextLayout::new(pane, metrics, &wanted);
        let texts = lines
            .into_iter()
            .filter(|(line, _)| layout.kept().contains(line))
            .map(|(_, text)| text)
            .collect();
        Some((layout, texts))
    }

    /// 詳細ペインの本文（直している字）の矩形。元の行を直していて下の端に行を見せていれば、その分だけ低い。
    fn text_pane(&self, window: WindowView) -> Option<PixelRect> {
        let pane = self.pane_rect(window)?;
        Some(
            self.record_layout(pane, window.content_metrics())
                .map_or(pane, |(layout, _)| layout.text_pane()),
        )
    }

    /// `at` が、元の行を直している間の本文の下の端の行の上か（そこを押しても何も変えない・GitHub Issue #1446）。
    fn in_context_block(&self, at: PixelPoint, window: WindowView) -> bool {
        self.pane_rect(window).is_some_and(|pane| {
            self.record_layout(pane, window.content_metrics())
                .is_some_and(|(layout, _)| layout.in_block(pane, at))
        })
    }

    /// 確定した行を参照実装で切り直し、セルの差分と追加行を一手にまとめる。
    fn commit_record(&mut self, editor: &CellEditor) {
        if editor.field().text() == editor.shown() {
            return;
        }
        let rows = record_cells(editor.field().text(), self.format.format().dialect());
        let before = record_cells(editor.shown(), self.format.format().dialect());
        let previous_width = before.first().map_or(0, Vec::len);
        let Some(line) = self.rows.position_of(editor.row()) else {
            return;
        };
        let count = u64::try_from(rows.len().saturating_sub(1)).unwrap_or(u64::MAX);
        let shown: Vec<_> = rows
            .iter()
            .enumerate()
            .map(|(index, values)| ViewRow::new(u64::try_from(index).unwrap_or(u64::MAX), values))
            .collect();
        let width_before = self.widths.columns().len();
        widen_to(&mut self.widths, &shown.iter().collect::<Vec<_>>());
        let width_after = self.widths.columns().len();
        let mut targets = vec![editor.row()];
        let mut steps = Vec::new();
        if count > 0 {
            let (added, change) = self.add_rows(line.saturating_add(1), count);
            targets.extend(added);
            steps.push(EditStep::Rows(change));
        }
        for (index, (row, values)) in targets.into_iter().zip(&rows).enumerate() {
            let width = if index == 0 {
                previous_width
            } else {
                values.len().saturating_add(1)
            };
            let mut patch = CellPatch::replaced(row, values, width, &self.edits);
            if index == 0 && width_after > width_before {
                patch = patch.with_widened(width_before, width_after);
            }
            patch.redo(&mut self.edits);
            steps.push(EditStep::Patch(patch));
        }
        self.history
            .record_batch(steps, Vec::new(), &mut self.edits);
        self.record_reread = true;
        self.notice = Some(Notice::Record(RecordNotice::Applied(rows.len())));
    }

    /// 編集を確定して、差分に入れる（見えていた値のままなら何もしない・原本の値に戻ったら差分を消す）。
    fn commit_edit(&mut self) {
        let Some(editor) = self.editor.take() else {
            return;
        };
        if self.vim.enabled
            && let Some(place) = self.vim_place()
        {
            self.vim.trail.mark('^', place);
        }
        if editor.content() == EditContent::Record {
            self.commit_record(&editor);
            return;
        }
        match editor.commit() {
            EditCommit::Keep => {}
            // 差分に入れるか消すかは履歴が決める（ファイルの値と同じなら消す）。どちらも 1 手として積む。
            EditCommit::Restore { row, column } | EditCommit::Set { row, column, .. } => {
                let change = CellChange::new(
                    row,
                    column,
                    String::from(editor.shown()),
                    String::from(editor.field().text()),
                );
                if self.vim.enabled {
                    self.vim.trail.edited((row, column));
                }
                let source = editor.source().unwrap_or_default();
                self.history.record(change, source, &mut self.edits);
            }
        }
    }

    /// Ctrl+Z / Ctrl+Y。編集中の Ctrl+Z は編集をやめるだけ。戻した・やり直したセルへカーソルを動かす。
    fn undo_or_redo(&mut self, redo: bool, window: WindowView) -> DocumentEffect {
        if !redo && self.editor.take().is_some() {
            return DocumentEffect::Stay;
        }
        self.commit_edit();
        let reset = self.projected() && self.history.changes_order_next(redo);
        if reset {
            let _read = self.set_projection(None, crate::hidden_rows::HiddenRows::empty());
        }
        let effect = self.apply_history(redo, window);
        if reset && effect == DocumentEffect::Stay {
            return DocumentEffect::Read { first_body: 0 };
        }
        effect
    }

    fn apply_history(&mut self, redo: bool, window: WindowView) -> DocumentEffect {
        let step = if redo {
            self.history
                .redo((&mut self.edits, &mut self.rows, &mut self.columns))
        } else {
            self.history
                .undo((&mut self.edits, &mut self.rows, &mut self.columns))
        };
        self.history_effect(step, redo, window)
    }

    fn history_effect(
        &mut self,
        step: Option<EditStep>,
        redo: bool,
        window: WindowView,
    ) -> DocumentEffect {
        match step {
            None => {
                self.notice = Some(if redo {
                    Notice::NothingToRedo
                } else {
                    Notice::NothingToUndo
                });
                DocumentEffect::Stay
            }
            Some(EditStep::Cells(changes)) => {
                let Some(first) = changes.first() else {
                    return DocumentEffect::Stay;
                };
                let effect = self.reveal_cell(first.row(), first.column(), window);
                self.notice = Some(if redo {
                    Notice::Redone(changes.len())
                } else {
                    Notice::Undone(changes.len())
                });
                effect
            }
            Some(EditStep::Transform(_)) => {
                self.notice = Some(Notice::Columns(if redo {
                    ColumnsNotice::Redone(1)
                } else {
                    ColumnsNotice::Undone(1)
                }));
                DocumentEffect::Stay
            }
            Some(EditStep::Columns(change)) => {
                self.column_step_taken(&change, redo);
                self.notice = Some(Notice::Columns(if redo {
                    ColumnsNotice::Redone(change.count())
                } else {
                    ColumnsNotice::Undone(change.count())
                }));
                self.after_columns_changed(change.at(), window)
            }
            Some(EditStep::Batch(steps)) => self.batch_undone(&steps, redo, window),
            Some(EditStep::Patch(change)) => {
                self.notice = Some(if redo {
                    Notice::Redone(change.count())
                } else {
                    Notice::Undone(change.count())
                });
                DocumentEffect::Stay
            }
            Some(EditStep::Rows(change)) => {
                let body = body_of(change.at(), self.header_line());
                self.notice = Some(if redo {
                    Notice::Rows(RowsNotice::Redone(change.count()))
                } else {
                    Notice::Rows(RowsNotice::Undone(change.count()))
                });
                self.after_rows_changed(body, window)
            }
        }
    }

    /// 束の 1 手（貼り付け・ADR 0029 の決定 3）を戻した・やり直した後。列の幅を足し消しし、書き換えたセルのうち並びに残る
    /// 左上のセルへカーソルを動かす（残っていなければ、足し消しした行の位置へ）。
    fn batch_undone(
        &mut self,
        steps: &[EditStep],
        redo: bool,
        window: WindowView,
    ) -> DocumentEffect {
        let flat = flattened(steps);
        if let Some(effect) = self
            .record_undone(&flat, redo, window)
            .or_else(|| self.row_removals_undone(&flat, redo, window))
        {
            return effect;
        }
        let cells = flat.iter().map(|step| step.cell_changes().len()).sum();
        // 貼った範囲の左上（並びに残っているセルのうち、いちばん上でいちばん左）へ動く。
        let first_cell = flat
            .iter()
            .flat_map(|step| step.cell_changes())
            .filter_map(|change| {
                let line = self.shown_position(change.row())?;
                let column = self.columns.position_of(change.column())?;
                Some(((line, column), (change.row(), change.column())))
            })
            .min_by_key(|&(place, _)| place)
            .map(|(_, cell)| cell);
        let columns: Vec<&ColumnChange> = flat
            .iter()
            .filter_map(|step| step.column_change())
            .collect();
        for change in &columns {
            self.column_step_taken(change, redo);
        }
        self.notice = Some(batch_history_notice(&flat, cells, redo));
        let mut effect = DocumentEffect::Stay;
        if let Some(change) = columns.first() {
            effect = self.after_columns_changed(change.at(), window);
        }
        // 左上のセルが並びに残っていれば、そこへ（動かなくてよければ `Stay`・GitHub Issue #153）。
        // 列を足し消ししたなら、動かなくても見えている行を読み直す。
        if let Some((row, column)) = first_cell {
            let revealed = self.reveal_cell(row, column, window);
            return if revealed == DocumentEffect::Stay {
                effect
            } else {
                revealed
            };
        }
        if let Some(change) = flat.iter().find_map(|step| step.row_change()) {
            return self.after_rows_changed(body_of(change.at(), self.header_line()), window);
        }
        effect
    }

    /// 複数区間の行削除を戻した・やり直した後は、行数を知らせて最初の区間を読み直す。
    fn row_removals_undone(
        &mut self,
        flat: &[&EditStep],
        redo: bool,
        window: WindowView,
    ) -> Option<DocumentEffect> {
        let changes: Vec<&RowChange> = flat
            .iter()
            .map(|step| step.row_change())
            .collect::<Option<_>>()?;
        if changes
            .iter()
            .any(|change| matches!(change, RowChange::Inserted { .. }))
        {
            return None;
        }
        let first = changes.iter().map(|change| change.at()).min()?;
        let count = changes
            .iter()
            .fold(0_u64, |sum, change| sum.saturating_add(change.count()));
        self.notice = Some(Notice::Rows(if redo {
            RowsNotice::Redone(count)
        } else {
            RowsNotice::Undone(count)
        }));
        Some(self.after_rows_changed(body_of(first, self.header_line()), window))
    }

    /// 元の行の一括編集を戻したときは、その行へ移動して表示も読み直す。
    fn record_undone(
        &mut self,
        flat: &[&EditStep],
        redo: bool,
        window: WindowView,
    ) -> Option<DocumentEffect> {
        let patch = flat.iter().find_map(|step| match step {
            EditStep::Patch(patch) => self.rows.position_of(patch.row()).map(|_| patch),
            EditStep::Transform(_)
            | EditStep::Cells(_)
            | EditStep::Rows(_)
            | EditStep::Columns(_)
            | EditStep::Batch(_) => None,
        })?;
        self.record_reread = true;
        self.record_width_taken(flat, redo);
        let effect = self.reveal_cell(patch.row(), ColumnId::Source(0), window);
        let cells = flat
            .iter()
            .map(|step| match step {
                EditStep::Patch(changed) => changed.count(),
                EditStep::Transform(_)
                | EditStep::Cells(_)
                | EditStep::Rows(_)
                | EditStep::Columns(_)
                | EditStep::Batch(_) => 0,
            })
            .sum();
        self.notice = Some(if redo {
            Notice::Redone(cells)
        } else {
            Notice::Undone(cells)
        });
        Some(effect)
    }

    /// 元の 1 行の直しで増えた列を、戻したら外し、やり直したら足す（#1499）。その後に別の読みで列が増えていれば外さない。
    fn record_width_taken(&mut self, flat: &[&EditStep], redo: bool) {
        let Some((from, to)) = flat.iter().find_map(|step| match step {
            EditStep::Patch(patch) => patch.widened(),
            EditStep::Transform(_)
            | EditStep::Cells(_)
            | EditStep::Rows(_)
            | EditStep::Columns(_)
            | EditStep::Batch(_) => None,
        }) else {
            return;
        };
        let count = to.saturating_sub(from);
        match (redo, self.widths.columns().len()) {
            (false, width) if width == to => {
                let _widths = self.columns_removed(from, count);
            }
            (true, width) if width == from => {
                self.columns_inserted(from, &vec![NEW_COLUMN_WIDTH; count]);
            }
            (false | true, _) => {}
        }
    }

    /// 列の足し消しの手 `change` を戻した（`redo` ならやり直した）。戻すと足した列が消え、消した列が戻る。幅を合わせる。
    fn column_step_taken(&mut self, change: &ColumnChange, redo: bool) {
        if change.adds() == redo {
            self.columns_inserted(change.at(), change.widths());
        } else {
            let _widths = self.columns_removed(change.at(), change.count());
        }
    }

    /// Ctrl++ と Ctrl+- が列に効くか（列全体を選んでいて、行全体ではない・ADR 0027 の決定 2）。すべてを選んでいれば行。
    fn columns_chosen(&self) -> bool {
        let (top, bottom) = (self.selection.top_left(), self.selection.bottom_right());
        let last_column = self.widths.columns().len().saturating_sub(1);
        let whole_columns = top.body() == 0 && bottom.body() == TO_END;
        let whole_rows = top.column() == 0 && bottom.column() == last_column;
        whole_columns && !whole_rows
    }

    /// 足し消しする表の列（最初・最後・数）。列全体を選んでいれば選んだ列、そうでなければカーソルの列。
    /// 表示の上で入れ替えた列が離れていれば `None`。
    fn chosen_columns(&self) -> Option<(usize, usize, usize)> {
        let (top, bottom) = (self.selection.top_left(), self.selection.bottom_right());
        let whole = top.body() == 0 && bottom.body() == TO_END && self.others.is_empty();
        let cursor = self.selection.cursor().column();
        let (from, to) = if whole {
            (top.column(), bottom.column())
        } else {
            (cursor, cursor)
        };
        let mapped: Vec<usize> = (from..=to)
            .map(|column| self.source_column(column))
            .collect();
        let first = mapped.iter().copied().min()?;
        let last = mapped.iter().copied().max()?;
        (last.saturating_sub(first).saturating_add(1) == mapped.len()).then_some((
            first,
            last,
            mapped.len(),
        ))
    }

    /// 空の列を足す（ADR 0027 の決定 2）。足した最初の列へカーソルを動かす。
    fn insert_columns(&mut self, place: ColumnPlace, window: WindowView) -> DocumentEffect {
        let Some((first, last, count)) = self.chosen_columns() else {
            self.notice = Some(Notice::Columns(ColumnsNotice::Reordered));
            return DocumentEffect::Stay;
        };
        let (at, count) = match place {
            ColumnPlace::Left => (first, count),
            ColumnPlace::Right => (last.saturating_add(1), count),
            ColumnPlace::LeftCount(n) => (first, n.get()),
            ColumnPlace::RightCount(n) => (last.saturating_add(1), n.get()),
        };
        let change = self.add_columns(at, count);
        self.history.record_columns(change);
        self.notice = Some(Notice::Columns(ColumnsNotice::Inserted(count)));
        self.after_columns_changed(at, window)
    }

    /// 選んだ範囲にかかる列を消す（尋ねない・ADR 0027 の決定 4）。すべての列は消さない。
    fn remove_columns(&mut self, window: WindowView) -> DocumentEffect {
        let Some((first, _, count)) = self.chosen_columns() else {
            self.notice = Some(Notice::Columns(ColumnsNotice::Reordered));
            return DocumentEffect::Stay;
        };
        if count >= self.widths.columns().len() {
            self.notice = Some(Notice::Columns(ColumnsNotice::KeepOne));
            return DocumentEffect::Stay;
        }
        let runs = self.columns.remove(first, count);
        let widths = self.columns_removed(first, count);
        self.history.record_columns(ColumnChange::Removed {
            at: first,
            runs,
            widths,
        });
        self.notice = Some(Notice::Columns(ColumnsNotice::Removed(count)));
        self.after_columns_changed(first, window)
    }

    /// 表の `at` 列目の前に、幅 `widths` の列が入った。自動幅と固定した列の数をずらす。
    fn columns_inserted(&mut self, at: usize, widths: &[u32]) {
        let count = widths.len();
        self.widths.insert(at, widths);
        if self.frozen > at {
            self.frozen = self.frozen.saturating_add(count);
        }
    }

    /// 表の `at` 列目から `count` 列が抜けた。外した自動幅を返し、固定した列の数をずらす。
    fn columns_removed(&mut self, at: usize, count: usize) -> Vec<u32> {
        let removed = self.widths.remove(at, count);
        if self.frozen > at {
            self.frozen = self
                .frozen
                .saturating_sub(count.min(self.frozen.saturating_sub(at)));
        }
        removed
    }

    /// 列を足し消しした（戻した）後。表示だけの列の入れ替えは元に戻し、見出しを並べ直し、カーソルを表の `column` 列目
    /// （最後の列で止める）に置いて、見えている行を読み直させる。
    fn after_columns_changed(&mut self, column: usize, window: WindowView) -> DocumentEffect {
        self.order.clear();
        self.totals_cache.invalidate();
        self.header = self
            .header
            .iter()
            .zip(&self.header_source)
            .map(|(header, cells)| {
                let cells = self.arranged(&CellRow::new(cells));
                ViewRow::new(header.line(), &cells).with_row(header.row())
            })
            .collect();
        let column = column.min(self.widths.columns().len().saturating_sub(1));
        let body = self.selection.cursor().body();
        self.select(CellPosition::new(body, column), SelectionMode::Collapse);
        self.first_column = self.reveal_column(column, window);
        DocumentEffect::Read {
            first_body: self.view.first_body(),
        }
    }

    /// 選んだ行の数（行全体を選んでいれば選んだ行の数、そうでなければ 1）と、範囲の最初と最後の行（本体の番目）。
    fn chosen_rows(&self) -> (u64, u64, u64) {
        let (top, bottom) = self.row_span();
        let last_column = self.widths.columns().len().saturating_sub(1);
        let whole = self.selection.top_left().column() == 0
            && self.selection.bottom_right().column() == last_column
            && self.others.is_empty();
        let count = if whole {
            bottom.saturating_sub(top).saturating_add(1)
        } else {
            1
        };
        (top, bottom, count)
    }

    /// 空の行を足す（ADR 0027 の決定 2）。足した最初の行へカーソルを動かす。
    fn insert_rows(&mut self, place: RowPlace, window: WindowView) -> DocumentEffect {
        let (top, bottom, count) = self.chosen_rows();
        let (body, count) = match place {
            RowPlace::Above => (top, count),
            RowPlace::Below => (bottom.saturating_add(1), count),
            RowPlace::AboveCount(n) => (top, n.get()),
            RowPlace::BelowCount(n) => (bottom.saturating_add(1), n.get()),
            RowPlace::End => {
                let Some(records) = self.records() else {
                    self.notice = Some(Notice::Rows(RowsNotice::AwaitIndex));
                    return DocumentEffect::Stay;
                };
                (self.body_lines(records), 1)
            }
        };
        let (_added, change) = self.add_rows(self.line_of(body), count);
        self.history.record_rows(change);
        self.notice = Some(Notice::Rows(RowsNotice::Inserted(count)));
        self.after_rows_changed(body, window)
    }

    /// 行の複製（パレット・GitHub Issue #486）の前に、合成ルートに読ませる行（行の並びの位置と数）。選択がかかる行の
    /// すべて。直していれば確定する。読み取り専用・保存の途中・閉じる問いの間・ファイルの終わりまでの選択で索引の前・
    /// コピーの上限を超える行なら、知らせて `None`。
    pub fn duplicate_rows_request(&mut self) -> Option<(u64, u64)> {
        if self.projected() {
            return None;
        }
        if !self.may_duplicate() {
            return None;
        }
        let to_end = self.selection.bottom_right().body() == TO_END;
        if to_end && self.records().is_none() {
            self.notice = Some(Notice::Rows(RowsNotice::AwaitIndex));
            return None;
        }
        let (top, bottom) = self.row_span();
        let count = bottom.saturating_sub(top).saturating_add(1);
        if count > MAX_COPY_ROWS {
            self.notice = Some(Notice::Rows(RowsNotice::TooMany));
            return None;
        }
        let lines = self.selected_line_range();
        Some((lines.start, lines.end.saturating_sub(lines.start)))
    }

    /// 列の複製（パレット・GitHub Issue #488）の前に、合成ルートに読ませる行（表の全部の行・前書きと見出しを含む）。
    /// 足した列に行ごとの書き換えとして値を書くので、索引を作り終えてから、行の数はコピーの上限まで。表示の上で入れ替えた
    /// 列が離れていれば足し消しと同じく断る。直していれば確定する。断るときは知らせて `None`。
    pub fn duplicate_columns_request(&mut self) -> Option<(u64, u64)> {
        if self.projected() {
            return None;
        }
        if !self.may_duplicate() {
            return None;
        }
        self.column_span(false)
    }

    /// 全行を読む列操作（式の列・複製・分割・結合）の行の数が上限を超えていれば、その行の数（見出し・前書き・追加行を
    /// 含む）。索引を作り終える前と、上限に収まるときは `None`。手順の確かめ（ADR 0052 の決定 5・#1476）も同じ判定を使う。
    #[must_use]
    pub fn column_lines_over_limit(&self) -> Option<u64> {
        let lines = self.rows.len(self.records()?);
        over_column_limit(lines).then_some(lines)
    }

    // 全行を読む列操作の上限は見出し・前書き・追加行も含めて判定する。
    fn column_span(&mut self, formula: bool) -> Option<(u64, u64)> {
        if self.chosen_columns().is_none() {
            self.notice = Some(Notice::Columns(ColumnsNotice::Reordered));
            return None;
        }
        let Some(records) = self.records() else {
            self.notice = Some(Notice::Columns(if formula {
                ColumnsNotice::FormulaAwaitIndex
            } else {
                ColumnsNotice::AwaitIndex
            }));
            return None;
        };
        let lines = self.rows.len(records);
        if over_column_limit(lines) {
            self.notice = Some(if formula {
                Notice::Columns(ColumnsNotice::FormulaLimit(lines))
            } else {
                Notice::Rows(RowsNotice::TooMany)
            });
            return None;
        }
        Some((0, lines))
    }

    /// 複製の前に断るか（閉じる問いの間・保存の途中・読み取り専用）。断らなければ、直していた欄を確定する。
    fn may_duplicate(&mut self) -> bool {
        if !self.can_change_columns_or_rows() {
            return false;
        }
        self.commit_edit();
        true
    }

    fn can_change_columns_or_rows(&mut self) -> bool {
        if self.closing != CloseState::Open {
            return false;
        }
        if self.writing.is_some() {
            self.notice = Some(self.busy_notice());
            return false;
        }
        !self.refuses_change()
    }

    /// `duplicate_columns_request` が読ませた全部の行（位置 `first_line` から `rows`・切り詰めたレコード `cuts`）から、
    /// 選んだ列のすぐ右に同じ値（書き換えを重ねた画面の値・見出しの名前も）の列を足す。足した列と書き込みを 1 手の束として
    /// 積み、足した最初の列へカーソルを動かす。読めた行が足りないか切り詰めた行があれば、何も足さない（GitHub Issue #488）。
    pub fn duplicate_columns(
        &mut self,
        first_line: u64,
        (rows, cuts): (&[CellRow], &[CutRecord]),
    ) -> DocumentEffect {
        let (Some(window), Some((first, last, count)), Some(records)) =
            (self.window, self.chosen_columns(), self.records())
        else {
            return DocumentEffect::Stay;
        };
        if !cuts.is_empty() {
            self.notice = Some(Notice::EditCut);
            return DocumentEffect::Stay;
        }
        if u64::try_from(rows.len()).ok() != Some(self.rows.len(records)) {
            return DocumentEffect::Stay;
        }
        self.see_source(rows);
        let at = last.saturating_add(1);
        let change = self.add_columns(at, count);
        let shown: &Self = self;
        let cells: Vec<(CellChange, String)> = rows
            .iter()
            .zip(first_line..)
            .flat_map(|(cells, line)| {
                let row = shown.rows.row_at(line).unwrap_or(RowId::Source(line));
                (0..count).filter_map(move |offset| {
                    // 追加位置は選択元の右なので、元の列位置/同一性は変わらない。
                    let source = first.saturating_add(offset);
                    let value = shown
                        .edits
                        .effective(
                            row,
                            shown.column_id(source),
                            Some(shown.source_cell(source, cells)),
                        )
                        .unwrap_or_default();
                    shown.pasted_cell((row, at.saturating_add(offset)), "", &value)
                })
            })
            .collect();
        self.history
            .record_batch(vec![EditStep::Columns(change)], cells, &mut self.edits);
        self.notice = Some(Notice::Columns(ColumnsNotice::Duplicated(count)));
        self.after_columns_changed(at, window)
    }

    /// 列の分割（パレット・ADR 0037 の決定 1）の前に、合成ルートに読ませる行。断り方は列の複製と同じで、加えて、分ける
    /// のは 1 列だけ。断るときは知らせて `None`。
    pub fn split_column_request(&mut self) -> Option<(u64, u64)> {
        if self.projected() {
            return None;
        }
        let request = self.duplicate_columns_request()?;
        if !matches!(self.chosen_columns(), Some((_, _, 1))) {
            self.notice = Some(Notice::Columns(ColumnsNotice::SplitNeedsOne));
            return None;
        }
        Some(request)
    }

    /// 列の結合（パレット・ADR 0037 の決定 4）の前に、合成ルートに読ませる行。断り方は列の複製と同じで、加えて、つなぐ
    /// のは続いた 2 列以上。断るときは知らせて `None`。
    pub fn join_columns_request(&mut self) -> Option<(u64, u64)> {
        if self.projected() {
            return None;
        }
        let request = self.duplicate_columns_request()?;
        if !matches!(self.chosen_columns(), Some((_, _, count)) if count >= 2) {
            self.notice = Some(Notice::Columns(ColumnsNotice::JoinNeedsTwo));
            return None;
        }
        Some(request)
    }

    /// 分け方 `splitter` で、見えている行の分ける列の値がどう分かれるかの見本（多くて `limit` 行・「値 → a ｜ b」）。
    /// 段の中で先に見せる（ADR 0037 の決定 2）。分ける列が決まらなければ空。
    #[must_use]
    pub fn split_preview(&self, splitter: &Splitter, limit: usize) -> Vec<String> {
        let Some((column, _, 1)) = self.chosen_columns() else {
            return Vec::new();
        };
        self.view
            .rows()
            .iter()
            .filter_map(|row| {
                let value = self.edits.effective(
                    row.row(),
                    self.column_id(column),
                    row.values().get(column),
                )?;
                let parts = splitter.split(&value);
                Some(format!("{value} → {}", parts.join(" ｜ ")))
            })
            .take(limit)
            .collect()
    }

    /// `split_column_request` が読ませた全部の行（位置 `first_line` から `rows`・切り詰めたレコード `cuts`）の、分ける列の
    /// 値を `splitter` で分け、すぐ右に、最も多く分かれた数だけ列を足して書く（ADR 0037 の決定 1〜3）。元の列には触らない。
    /// 見出しの行は分けず、足した列に `元の名前 1`・`元の名前 2`… と書く。足した列と書き込みは 1 手の束。どの値も
    /// 分かれなければ、知らせて何も足さない。
    pub fn split_column(
        &mut self,
        first_line: u64,
        (rows, cuts): (&[CellRow], &[CutRecord]),
        splitter: &Splitter,
    ) -> DocumentEffect {
        let Some((window, column)) = self.column_input((rows, cuts)) else {
            return DocumentEffect::Stay;
        };
        let header = self.header_line();
        let parts: Vec<Vec<String>> = rows
            .iter()
            .zip(first_line..)
            .map(|(cells, line)| {
                let row = self.shown_row(line).unwrap_or(RowId::Source(line));
                let value = self
                    .edits
                    .effective(
                        row,
                        self.column_id(column),
                        Some(self.source_cell(column, cells)),
                    )
                    .unwrap_or_default();
                match header {
                    Some(header) if header.contains(line) => Vec::from([String::from(value)]),
                    // 見出しより前の行（前書き）は表の値でないので、分けない。
                    Some(header) if line < header.first() => Vec::new(),
                    Some(_) | None => splitter.split(&value),
                }
            })
            .collect();
        let widest = parts
            .iter()
            .zip(first_line..)
            .filter(|&(_, line)| !header.is_some_and(|header| header.contains(line)))
            .map(|(parts, _)| parts.len())
            .max()
            .unwrap_or(0);
        if widest < 2 {
            self.notice = Some(Notice::Columns(ColumnsNotice::NothingSplits));
            return DocumentEffect::Stay;
        }
        let named = |pieces: &[String], line: u64, index: usize| -> Option<String> {
            if header.is_some_and(|header| header.contains(line)) {
                let name = pieces.first().filter(|name| !name.is_empty())?;
                return Some(format!("{name} {}", index.saturating_add(1)));
            }
            pieces.get(index).cloned()
        };
        let written: Vec<Vec<Option<String>>> = parts
            .iter()
            .zip(first_line..)
            .map(|(pieces, line)| {
                (0..widest)
                    .map(|index| named(pieces, line, index))
                    .collect()
            })
            .collect();
        let at = column.saturating_add(1);
        self.write_new_columns((at, widest), first_line, &written);
        self.notice = Some(Notice::Columns(ColumnsNotice::Split(widest)));
        self.after_columns_changed(at, window)
    }

    /// `join_columns_request` が読ませた全部の行の、選んだ続いた列の値を、区切り `separator` でつないで、すぐ右の新しい
    /// 1 列に書く（ADR 0037 の決定 4）。「セルが無い」所は飛ばし、空のセルは空の値としてつなぐ。見出しの行は、名前を
    /// ` ＋ ` でつなぐ。元の列には触らない。足した列と書き込みは 1 手の束。
    pub fn join_columns(
        &mut self,
        first_line: u64,
        (rows, cuts): (&[CellRow], &[CutRecord]),
        separator: &str,
    ) -> DocumentEffect {
        let (Some((first, last, count)), Some((window, _))) =
            (self.chosen_columns(), self.column_input((rows, cuts)))
        else {
            return DocumentEffect::Stay;
        };
        let header = self.header_line();
        let written: Vec<Vec<Option<String>>> = rows
            .iter()
            .zip(first_line..)
            .map(|(cells, line)| {
                let present = self.present_cells(line, cells, first..=last);
                let texts = present.iter().map(Option::as_deref);
                let value = match header {
                    Some(header) if header.contains(line) => joined(
                        texts.filter(|name| name.is_some_and(|name| !name.is_empty())),
                        " ＋ ",
                    ),
                    Some(header) if line < header.first() => return Vec::from([None]),
                    Some(_) | None => joined(texts, separator),
                };
                Vec::from([Some(value)])
            })
            .collect();
        let at = last.saturating_add(1);
        self.write_new_columns((at, 1), first_line, &written);
        self.notice = Some(Notice::Columns(ColumnsNotice::Joined(count)));
        self.after_columns_changed(at, window)
    }

    /// 知らせ `notice` の文言。式で列を作った後の知らせには、書いた式を添える（ADR 0046 の決定 5）。
    fn notice_text(&self, notice: Notice) -> String {
        if let Notice::Columns(ColumnsNotice::Formula(tally)) = notice {
            return formula_status(self.language, (tally, false), self.formula.last());
        }
        if let Notice::Columns(ColumnsNotice::Reformula(tally)) = notice {
            return formula_status(self.language, (tally, true), self.formula.last());
        }
        let message = notice_status(self.language, notice);
        if matches!(
            notice,
            Notice::Columns(ColumnsNotice::Sheet(
                SheetNotice::Formula(..) | SheetNotice::Cycle(_)
            ))
        ) && !self.formula.reference().is_empty()
        {
            return format!("{message} [{}]", self.formula.reference());
        }
        message
    }

    /// 式で列を作る段を開くときの、書く先と、欄に初めから入れる式（ADR 0046 の補足）。式で作った列（1 列）にカーソルが
    /// あれば、その列を書き直す段として、作ったときの式を入れて開く。ほかは右の新しい列で、欄は空。
    #[must_use]
    pub fn formula_stage(&self) -> (FormulaPlace, Option<String>) {
        let made = match self.chosen_columns() {
            Some((column, _, 1)) => self.formula.of(self.column_id(column)),
            Some(_) | None => None,
        };
        made.map_or((FormulaPlace::Right, None), |text| {
            (FormulaPlace::Rewrite, Some(String::from(text)))
        })
    }

    /// 式で読む列の名前（表の列の順・見出しが無い列は空の名前・ADR 0046 の決定 2）。
    fn formula_headers(&self) -> Vec<String> {
        (0..self.widths.columns().len())
            .map(|column| self.column_name(column).unwrap_or_default())
            .collect()
    }

    /// 式が読む列の名前。書く先 `place` が「この列を書き直す」なら、その列を除いて数える（`[#3]` が、列を作ったとき
    /// と同じ列を指し、書き直す列そのものを読まない・ADR 0046 の補足）。除いた列も返す。
    fn formula_columns(&self, place: FormulaPlace) -> (Vec<String>, Option<usize>) {
        let skip = match (place, self.chosen_columns()) {
            (FormulaPlace::Rewrite, Some((column, _, 1))) => Some(column),
            (FormulaPlace::Rewrite | FormulaPlace::Right | FormulaPlace::Beside, _) => None,
        };
        (without(self.formula_headers(), skip), skip)
    }

    /// 式で列を作る（パレット・ADR 0046 の決定 1）前に、合成ルートに読ませる行。断り方は列の複製と同じ（索引の前・
    /// 行が多い・入れ替えた列が離れている）。断るときは知らせて `None`。
    pub fn formula_column_request(&mut self) -> Option<(u64, u64)> {
        let span = self.formula_span()?;
        self.commit_edit();
        Some(span)
    }

    fn formula_span(&mut self) -> Option<(u64, u64)> {
        if self.projected() {
            self.notice = Some(Notice::Columns(ColumnsNotice::FormulaView));
            return None;
        }
        if !self.can_change_columns_or_rows() {
            return None;
        }
        self.column_span(true)
    }

    /// ファイル選択を開く前に式の適用条件を調べる。選択を取り消す可能性があるので編集は確定しない。
    pub fn can_import_formulas(&mut self) -> bool {
        self.formula_span().is_some()
    }

    /// 式の入力と書き直しの比較に使う原本列。範囲の管理が割に合わないときは全列を読む。
    #[must_use]
    pub fn formula_sources(&self, text: &str, place: FormulaPlace) -> Option<Vec<Range<usize>>> {
        let (headers, skip) = self.formula_columns(place);
        let formula = Formula::parse(formula_sheet::named(text).1, &headers).ok()?;
        self.input_spans(
            formula
                .columns()
                .into_iter()
                .map(|index| formula_column_index(index, skip))
                .chain(skip),
        )
    }

    /// 式ファイル内の依存先は同じ行で作るので、既存の列だけを原本から読む。
    #[must_use]
    pub fn sheet_sources(&self, sheet: &str) -> Option<Vec<Range<usize>>> {
        let plans = self.sheet_plans(sheet).ok()?;
        let width = self.widths.columns().len();
        self.input_spans(
            plans
                .evaluation()
                .flat_map(|(_, formula)| formula.columns())
                .filter(|&index| index < width),
        )
    }

    fn input_spans(&self, columns: impl Iterator<Item = usize>) -> Option<Vec<Range<usize>>> {
        let mut sources: Vec<_> = columns
            .filter_map(|column| match self.column_id(column) {
                ColumnId::Source(index) => Some(index),
                ColumnId::Added(_) => None,
            })
            .collect();
        sources.sort_unstable();
        sources.dedup();
        let spans = spans_of(&sources);
        // 1区間は usize 2個、1セルの末尾は1個。全列の末尾より小さい場合だけ限定する。
        (spans.len().saturating_mul(2).saturating_add(sources.len()) < self.source_width)
            .then_some(spans)
    }

    /// 打った式 `text` を、書く先 `place` での列の名前で読めるか。読めなければ知らせて `false`（位置と理由は段の見本の所に出ている）。
    pub fn reads_formula(&mut self, text: &str, place: FormulaPlace) -> bool {
        let (name, body) = formula_sheet::named(text);
        let headers = self.formula_columns(place).0;
        let fault = if name.is_some_and(|name| headers.iter().any(|header| header == name)) {
            Some(ColumnsNotice::FormulaNameTaken)
        } else if Formula::parse(body, &headers).is_err() {
            Some(ColumnsNotice::UnreadableFormula)
        } else {
            None
        };
        if let Some(fault) = fault {
            self.notice = Some(Notice::Columns(fault));
        }
        fault.is_none()
    }

    /// 見出しを押して列を式に入れる。書き直す列自身なら式を保ち、見出し以外なら受けない。
    pub(crate) fn formula_header(
        &self,
        (text, place): (&str, FormulaPlace),
        at: PixelPoint,
        window: WindowView,
    ) -> Option<String> {
        let (_, display) = self.header_cell_at(at, window)?;
        let column = self.source_column(display);
        let (headers, skip) = self.formula_columns(place);
        if skip == Some(column) {
            return Some(String::from(text));
        }
        let index = column.saturating_sub(usize::from(skip.is_some_and(|i| i < column)));
        insert_reference(text, open_column(text), index, &headers)
    }

    /// 式の段に出す行と、Tab で入れる式・候補の総数。案内と補完には同じ候補を使う（ADR 0046）。
    pub(crate) fn formula_preview(
        &self,
        (text, place): (&str, FormulaPlace),
        limit: usize,
        (first, selected): (usize, usize),
    ) -> (Vec<String>, Option<(String, usize)>) {
        if text.trim().is_empty() {
            return (Vec::new(), None);
        }
        let (headers, skip) = self.formula_columns(place);
        if let Some(base) = text.strip_suffix(['?', '？'])
            && let Ok((_, formula)) = self.named_formula(base, &headers)
            && formula.is_column()
        {
            return self.formula_templates(base, limit, (first, selected));
        }
        if let Some((start, found)) = open_candidates(text, &headers) {
            let completion = found.get(selected).and_then(|&index| {
                let completed = insert_reference(text, Some(start), index, &headers)?;
                Some((completed, found.len()))
            });
            return (
                self.candidate_lines(found.get(first..).unwrap_or_default(), &headers, limit),
                completion,
            );
        }
        if let Some((prefix, names)) = function_candidates(text) {
            let completion = names
                .get(selected)
                .map(|name| (format!("{prefix}{name}("), names.len()));
            let lines = names
                .iter()
                .skip(first)
                .take(limit)
                .map(|name| format!("{name}("));
            return (lines.collect(), completion);
        }
        (self.formula_lines(text, (&headers, skip), limit), None)
    }

    /// 税率・掛け率・2 列目は決めず、入力を続ける所までを補完する。
    fn formula_templates(
        &self,
        base: &str,
        limit: usize,
        (first, selected): (usize, usize),
    ) -> (Vec<String>, Option<(String, usize)>) {
        let templates = [
            (PaletteFormulaWord::WithTax, "*(1+"),
            (PaletteFormulaWord::Multiply, "*"),
            (PaletteFormulaWord::JoinColumns, "&["),
        ];
        let completion = templates
            .get(selected)
            .map(|(_, suffix)| (format!("{base}{suffix}"), templates.len()));
        let lines = templates
            .into_iter()
            .skip(first)
            .take(limit)
            .map(|(word, suffix)| {
                wording::fill(
                    self.language,
                    Word::Palette(PaletteWord::Formula(word)),
                    &[suffix],
                )
            });
        (lines.collect(), completion)
    }

    /// 式の誤り、または見えている行の評価結果を件数とともに返す。
    fn formula_lines(
        &self,
        text: &str,
        (headers, skip): (&[String], Option<usize>),
        limit: usize,
    ) -> Vec<String> {
        let formula = match self.named_formula(text, headers) {
            Ok((_, formula)) => formula,
            Err(line) => return Vec::from([line]),
        };
        let read = formula.columns();
        let mut tally = FormulaTally::zero();
        let mut lines = Vec::with_capacity(limit.min(self.view.rows().len()));
        for row in self.view.rows() {
            let input = |column| self.seen_cell(row, column);
            let changed = self.formula_changes(&formula, skip, (row.row(), input));
            let cells = |index| {
                let column = formula_column_index(index, skip);
                changed
                    .get(&column)
                    .map(String::as_str)
                    .or_else(|| input(column))
            };
            let outcome = formula.evaluate_with(&cells);
            tally.note(&outcome);
            if lines.len() < limit {
                lines.push(self.formula_line(&read, &cells, &outcome));
            }
        }
        formula_counts(self.language, tally)
            .into_iter()
            .chain(lines)
            .collect()
    }

    /// 段の字 `text`（`名前 = 式` か、式だけ）を、列の名前 `headers` で読む。名前の列が既にあるか、式が読めなければ、
    /// 見本の所に出す 1 行（式の誤りの位置は、欄の字の頭から数える）。
    fn named_formula<'text>(
        &self,
        text: &'text str,
        headers: &[String],
    ) -> Result<(Option<&'text str>, Formula), String> {
        let (name, body) = formula_sheet::named(text);
        if name.is_some_and(|name| headers.iter().any(|header| header == name)) {
            let taken = Notice::Columns(ColumnsNotice::FormulaNameTaken);
            return Err(notice_status(self.language, taken));
        }
        let before = text.chars().count().saturating_sub(body.chars().count());
        Formula::parse(body, headers)
            .map(|formula| (name, formula))
            .map_err(|error| {
                let moved = FormulaError::new(error.at().saturating_add(before), error.fault());
                self.formula_fault(moved)
            })
    }

    /// 列の候補 `found`（列の番号）の、段の見本の所に出す行（多くて `limit` 行）。選択中の行の案内は描画側で付ける。
    /// 番号で入れる列（名前が無い・同じ名前がある）には、名前を添える。当たる列が無ければ、その理由の 1 行。
    fn candidate_lines(&self, found: &[usize], headers: &[String], limit: usize) -> Vec<String> {
        let shown = |&index: &usize| {
            let reference = column_reference(index, headers);
            let name = headers.get(index).map_or("", String::as_str);
            if reference.starts_with('#') && !name.is_empty() {
                format!("[{reference}] {name}")
            } else {
                format!("[{reference}]")
            }
        };
        if found.is_empty() {
            let word = Word::Palette(PaletteWord::Fault(FormulaFault::UnknownColumn));
            return Vec::from([String::from(wording::text(self.language, word))]);
        }
        found.iter().take(limit).map(shown).collect()
    }

    /// 見えている行 `row` の表の列 `column` の、書き換えを重ねた値。「セルが無い」所は `None`。
    fn seen_cell<'cell>(&'cell self, row: &'cell ViewRow, column: usize) -> Option<&'cell str> {
        self.edits
            .resolved(row.row(), self.column_id(column), row.values().get(column))
    }

    /// 式が読めなかった位置と理由 `error` の 1 行（位置は 1 から数える）。
    fn formula_fault(&self, error: FormulaError) -> String {
        wording::fill(
            self.language,
            Word::Palette(PaletteWord::Formula(PaletteFormulaWord::At)),
            &[
                &format!("{}", error.at().saturating_add(1)),
                wording::text(
                    self.language,
                    Word::Palette(PaletteWord::Fault(error.fault())),
                ),
            ],
        )
    }

    /// 段の見本の 1 行。式が読んだ列 `read`（多くて 3 つ）の、行 `cells` の値と、結果 `outcome`（空になる行は理由）。
    fn formula_line<'cell>(
        &self,
        read: &[usize],
        cells: &dyn Fn(usize) -> Option<&'cell str>,
        outcome: &FormulaOutcome,
    ) -> String {
        let result = match (outcome.text(), outcome.blank()) {
            (Some(text), _) => String::from(text),
            (None, Some(reason)) => wording::fill(
                self.language,
                Word::Palette(PaletteWord::Formula(PaletteFormulaWord::Blank)),
                &[wording::text(
                    self.language,
                    Word::Palette(PaletteWord::Blank(reason)),
                )],
            ),
            (None, None) => String::new(),
        };
        let values: Vec<&str> = read
            .iter()
            .take(3)
            .map(|&column| cells(column).unwrap_or(""))
            .collect();
        if values.is_empty() {
            result
        } else {
            format!("{} → {result}", values.join(" ｜ "))
        }
    }

    /// 新しい列の見出し（表示言語の語 ＋ 番号。同じ名前の列があれば次の番号・ADR 0046 の決定 1）。式そのものは見出しに
    /// しない（`=` や `-` で始まる見出しを、表計算ソフトが式として読むため）。
    fn formula_name(&self) -> String {
        let taken = self.formula_headers();
        (1_u32..=u32::MAX)
            .map(|number| self.numbered_name(number))
            .find(|name| !taken.contains(name))
            .unwrap_or_default()
    }

    /// 表示言語の、番号 `number` の付いた式の列の名前（`計算1`）。
    fn numbered_name(&self, number: u32) -> String {
        wording::fill(
            self.language,
            Word::Palette(PaletteWord::Formula(PaletteFormulaWord::Name)),
            &[&format!("{number}")],
        )
    }

    /// `formula_column_request` が読ませた全部の行（位置 `first_line` から `rows`・切り詰めたレコード `cuts`）で式 `text`
    /// を評価し、カーソルの列（列全体を選んでいれば選んだ最後の列）のすぐ右に 1 列を足して結果を書く（ADR 0046 の決定 1）。
    /// 元の列には触らない。見出しの行には `計算1` のような名前を書き、見出しより前の行と、結果が空になる行には書かない。
    /// 足した列と書き込みは 1 手の束。書いた行・空になった行（理由ごと）・`%` を読み替えた行の数を知らせる。
    pub fn formula_column(
        &mut self,
        first_line: u64,
        (rows, cuts): (&[CellRow], &[CutRecord]),
        text: &str,
    ) -> DocumentEffect {
        if !self.reads_formula(text, FormulaPlace::Right) {
            return DocumentEffect::Stay;
        }
        let (given, body) = formula_sheet::named(text);
        let Ok(formula) = Formula::parse(body, &self.formula_headers()) else {
            return DocumentEffect::Stay;
        };
        let (Some((_, last, _)), Some((window, _))) =
            (self.chosen_columns(), self.column_input((rows, cuts)))
        else {
            return DocumentEffect::Stay;
        };
        let name = given.map_or_else(|| self.formula_name(), String::from);
        let kept = formula_sheet::name_references(body.trim(), &self.formula_headers());
        let mut tally = FormulaTally::zero();
        let written: Vec<Vec<Option<String>>> = rows
            .iter()
            .zip(first_line..)
            .map(|(cells, line)| {
                Vec::from([self.formula_cell((&formula, &name), (line, cells), &mut tally)])
            })
            .collect();
        let at = last.saturating_add(1);
        self.write_new_columns((at, 1), first_line, &written);
        self.formula.note_created(self.column_id(at), &kept);
        self.notice = Some(Notice::Columns(ColumnsNotice::Formula(tally)));
        self.after_columns_changed(at, window)
    }

    /// `formula_column_request` が読ませた全部の行で式 `text` を評価し、カーソルの列（式で作った列）を結果で書き直す
    /// （ADR 0046 の補足）。見出しの行と、見出しより前の行には触らない。結果が空になる行は空の値にする。書き換えは 1 手の束
    /// （Ctrl+Z 1 回で前の値に戻る）。ほかの列には触らない。
    pub fn formula_rewrite(
        &mut self,
        first_line: u64,
        (rows, cuts): (&[CellRow], &[CutRecord]),
        text: &str,
    ) -> DocumentEffect {
        if !self.reads_formula(text, FormulaPlace::Rewrite) {
            return DocumentEffect::Stay;
        }
        let (name, body) = formula_sheet::named(text);
        let (headers, skip) = self.formula_columns(FormulaPlace::Rewrite);
        let Ok(formula) = Formula::parse(body, &headers) else {
            return DocumentEffect::Stay;
        };
        let (Some(skipped), Some((_, column))) = (skip, self.column_input((rows, cuts))) else {
            return DocumentEffect::Stay;
        };
        let mut tally = FormulaTally::zero();
        let shown: &Self = self;
        let cells: Vec<(CellChange, String)> = rows
            .iter()
            .zip(first_line..)
            .filter_map(|(cells, line)| {
                let value =
                    shown.rewritten_cell((&formula, skipped, name), (line, cells), &mut tally)?;
                let row = shown.rows.row_at(line).unwrap_or(RowId::Source(line));
                shown.pasted_cell((row, column), shown.source_cell(column, cells), &value)
            })
            .collect();
        self.history
            .record_batch(Vec::new(), cells, &mut self.edits);
        let kept = formula_sheet::name_references(body.trim(), &headers);
        self.formula.note(self.column_id(column), &kept);
        self.totals_cache.invalidate();
        self.notice = Some(Notice::Columns(ColumnsNotice::Reformula(tally)));
        DocumentEffect::Read {
            first_body: self.view.first_body(),
        }
    }

    /// 書き直す列（`skipped`）の、行の並びの位置 `line` の行に書く値。見出しの最初の行は、名前 `name` を打っていればその
    /// 名前（打っていなければ触らない）。見出しの残りの行と前書きには触らない。ほかの行は式の結果（空になる行は空の値）。
    fn rewritten_cell(
        &self,
        (formula, skipped, name): (&Formula, usize, Option<&str>),
        (line, cells): (u64, &CellRow),
        tally: &mut FormulaTally,
    ) -> Option<String> {
        if self
            .header_line()
            .is_some_and(|header| header.first() == line)
        {
            return name.map(String::from);
        }
        if !self.formula_body(line) {
            return None;
        }
        Some(
            self.formula_value((formula, Some(skipped)), (line, cells), tally)
                .unwrap_or_default(),
        )
    }

    /// 式で作った列の名前と式を、式のファイルの形にする（式を作った順・ADR 0046 の補足 3）。計算の順とは別に、
    /// 表の列の順ではなく作った順に並べる。消した列と、取り消して無くなった列は入らない。見出しの無い列は `計算1` のような名前で書く。式の数も返す。式で作った列が無ければ、知らせて `None`。
    pub fn formula_sheet(&mut self) -> Option<(usize, String)> {
        let entries = self.formula_entries();
        if entries.is_empty() {
            self.notice = Some(Notice::Columns(ColumnsNotice::Sheet(
                SheetNotice::NoFormulas,
            )));
            return None;
        }
        Some((entries.len(), formula_sheet::encode(&entries)))
    }

    /// 式で作った列の名前と式（作った順）。式のファイルと手順の保存が同じ組を使う（ADR 0046 の補足 3・ADR 0052）。
    #[must_use]
    pub fn formula_entries(&self) -> Vec<(String, String)> {
        let positions = self
            .formula
            .positions(&self.columns, self.widths.columns().len());
        self.formula
            .made()
            .filter_map(|(made, text)| {
                let column = (*positions.get(&made)?)?;
                Some((
                    self.column_name(column).unwrap_or_default(),
                    String::from(text),
                ))
            })
            .zip(1_u32..=u32::MAX)
            .map(|((name, text), number)| {
                let name = if name.is_empty() {
                    self.numbered_name(number)
                } else {
                    name
                };
                (name, text)
            })
            .collect()
    }

    /// 式のファイルを読み込む前に、合成ルートに読ませる行（断り方は式で列を作るときと同じ）。
    pub fn formula_sheet_request(&mut self) -> Option<(u64, u64)> {
        self.formula_column_request()
    }

    /// 式のファイルの中身 `sheet` の式を参照先から評価し、表の右の端に、式の数だけ列を足す（ADR 0046 の補足 3）。後の式は、
    /// ファイルの前後にある式の列を参照できる。「名前 = 式」の形でない行・既にある名前・読めない式が 1 つでもあれば、行の番号を
    /// 知らせて何も足さない。足した列と書き込みは 1 手の束（Ctrl+Z 1 回で戻る）。元の列には触らない。
    pub fn formula_sheet_columns(
        &mut self,
        first_line: u64,
        (rows, cuts): (&[CellRow], &[CutRecord]),
        sheet: &str,
    ) -> DocumentEffect {
        let plans = match self.sheet_plans(sheet) {
            Ok(plans) => plans,
            Err((notice, reference)) => {
                self.formula.set_reference(reference);
                self.notice = Some(Notice::Columns(ColumnsNotice::Sheet(notice)));
                return DocumentEffect::Stay;
            }
        };
        let Some((window, _)) = self.column_input((rows, cuts)) else {
            return DocumentEffect::Stay;
        };
        let written: Vec<Vec<Option<String>>> = rows
            .iter()
            .zip(first_line..)
            .map(|(cells, line)| self.sheet_cells(&plans, (line, cells)))
            .collect();
        let at = self.widths.columns().len();
        self.write_new_columns((at, plans.len()), first_line, &written);
        for ((_, body), column) in plans.columns().zip(at..) {
            self.formula.note_created(self.column_id(column), body);
        }
        let read = SheetNotice::Read(plans.len());
        self.notice = Some(Notice::Columns(ColumnsNotice::Sheet(read)));
        self.after_columns_changed(at, window)
    }

    /// 全行の処理前に参照を解決し、循環を検出する。
    pub(crate) fn sheet_plans(&self, sheet: &str) -> Result<SheetPlan, (SheetNotice, String)> {
        SheetPlan::parse(sheet, self.formula_headers())
    }

    /// 評価した値はファイルでの列位置に置く。見出し・前書きは通常の式の列と同じ。
    fn sheet_cells(
        &self,
        plans: &SheetPlan,
        (line, cells): (u64, &CellRow),
    ) -> Vec<Option<String>> {
        if self
            .header_line()
            .is_some_and(|header| header.first() == line)
        {
            return plans
                .columns()
                .map(|(name, _)| Some(String::from(name)))
                .collect();
        }
        if !self.formula_body(line) {
            return vec![None; plans.len()];
        }
        let width = self.widths.columns().len();
        let row = self.shown_row(line).unwrap_or(RowId::Source(line));
        let mut made: Vec<Option<String>> = vec![None; plans.len()];
        for (target, formula) in plans.evaluation() {
            let input = |column| (column < width).then(|| self.formula_input(row, column, cells));
            let changed = self.formula_changes(formula, None, (row, input));
            let existing = |column| {
                changed
                    .get(&column)
                    .map(String::as_str)
                    .or_else(|| input(column))
            };
            let outcome = formula.evaluate_with(&|column| match column.checked_sub(width) {
                None => existing(column),
                Some(index) => made.get(index).and_then(Option::as_deref),
            });
            if let Some(slot) = made.get_mut(target) {
                *slot = outcome.into_text();
            }
        }
        made
    }

    /// 式の参照中だけ、値が変わった列の文字列を保持する。
    fn formula_changes<'a, F: Fn(usize) -> Option<&'a str>>(
        &self,
        formula: &Formula,
        skip: Option<usize>,
        (row, input): (RowId, F),
    ) -> alloc::collections::BTreeMap<usize, String> {
        let mut changed = alloc::collections::BTreeMap::new();
        if self.edits.transformed_columns().next().is_none() {
            return changed;
        }
        for index in formula.columns() {
            let column = formula_column_index(index, skip);
            let id = self.column_id(column);
            if self.edits.has_transform(row, id)
                && let Some(value) = input(column)
                && let Some(result) = self.edits.transformed(row, id, value)
            {
                changed.insert(column, result.into_owned());
            }
        }
        changed
    }

    /// 式から見た既存列の値。列の並べ替えと編集を反映し、欠けたセルは空として読む。
    fn formula_input<'cell>(
        &'cell self,
        row: RowId,
        column: usize,
        cells: &'cell CellRow,
    ) -> &'cell str {
        self.overlaid_cell(row, column, self.source_cell(column, cells))
    }

    /// 行の並びの位置 `line` が、式を評価する行か（見出しの行と、見出しより前の行でない）。
    fn formula_body(&self, line: u64) -> bool {
        self.header_line().is_none_or(|header| line >= header.end())
    }

    /// 行の並びの位置 `line` の行（原本の順のセル `cells`）で式 `formula` を評価した値（空になる行は `None`）。`tally` に
    /// 数える。`skip` の列（書き直す列）は、式から見えない。
    fn formula_value(
        &self,
        (formula, skip): (&Formula, Option<usize>),
        (line, cells): (u64, &CellRow),
        tally: &mut FormulaTally,
    ) -> Option<String> {
        let row = self.shown_row(line).unwrap_or(RowId::Source(line));
        let input = |column| Some(self.formula_input(row, column, cells));
        let changed = self.formula_changes(formula, skip, (row, input));
        let outcome = formula.evaluate_with(&|index| {
            let column = formula_column_index(index, skip);
            changed
                .get(&column)
                .map(String::as_str)
                .or_else(|| input(column))
        });
        tally.note(&outcome);
        outcome.into_text()
    }

    /// 行の並びの位置 `line` の行（原本の順のセル `cells`）の、新しい列に書く値。見出しの最初の行は名前 `name`、見出しの
    /// 残りの行と、見出しより前の行（前書き）は書かない。ほかの行は式 `formula` の結果（空になる行は書かない）で、
    /// `tally` に数える。
    fn formula_cell(
        &self,
        (formula, name): (&Formula, &str),
        (line, cells): (u64, &CellRow),
        tally: &mut FormulaTally,
    ) -> Option<String> {
        if self
            .header_line()
            .is_some_and(|header| header.first() == line)
        {
            return Some(String::from(name));
        }
        if !self.formula_body(line) {
            return None;
        }
        self.formula_value((formula, None), (line, cells), tally)
    }

    /// 読ませた全部の行が使えるか（窓・足し消しできる列・索引・切り詰めた行が無い・行の数が合う）を確かめ、窓と、
    /// 選んだ最初の列を返す。原本幅を観測し、値は複製しない。使えなければ `None`。
    fn column_input(
        &mut self,
        (rows, cuts): (&[CellRow], &[CutRecord]),
    ) -> Option<(WindowView, usize)> {
        let (window, (first, _, _), records) =
            (self.window?, self.chosen_columns()?, self.records()?);
        if !cuts.is_empty() {
            self.notice = Some(Notice::EditCut);
            return None;
        }
        if u64::try_from(rows.len()).ok() != Some(self.rows.len(records)) {
            return None;
        }
        self.see_source(rows);
        Some((window, first))
    }

    /// 行の並びの位置 `line` の行（原本の順のセル `cells`）の、表の列 `columns` のセルの値。書き換えを重ね、「セルが無い」
    /// 所は `None`。
    fn present_cells<'cell>(
        &'cell self,
        line: u64,
        cells: &'cell CellRow,
        columns: core::ops::RangeInclusive<usize>,
    ) -> Vec<Option<alloc::borrow::Cow<'cell, str>>> {
        let row = self.shown_row(line).unwrap_or(RowId::Source(line));
        let width = if self.columns.is_whole() {
            cells.len()
        } else {
            self.arranged_columns(cells).len()
        };
        columns
            .map(|column| {
                self.edits.effective(
                    row,
                    self.column_id(column),
                    (column < width).then(|| self.source_cell(column, cells)),
                )
            })
            .collect()
    }

    /// 表の `at` 列目の前に `count` 列を足し、位置 `first_line` からの行ごとの値 `written`（足した列の順・`None` は
    /// 書かない）を書く。足した列と書き込みを 1 手の束として積む（Ctrl+Z 1 回で戻る・ADR 0037）。
    fn write_new_columns(
        &mut self,
        (at, count): (usize, usize),
        first_line: u64,
        written: &[Vec<Option<String>>],
    ) {
        let change = self.add_columns(at, count);
        let shown: &Self = self;
        let cells: Vec<(CellChange, String)> = written
            .iter()
            .zip(first_line..)
            .flat_map(|(values, line)| {
                let row = shown.rows.row_at(line).unwrap_or(RowId::Source(line));
                values
                    .iter()
                    .enumerate()
                    .filter_map(move |(offset, value)| {
                        shown.pasted_cell((row, at.saturating_add(offset)), "", value.as_deref()?)
                    })
            })
            .collect();
        self.history
            .record_batch(vec![EditStep::Columns(change)], cells, &mut self.edits);
    }

    /// `duplicate_request` が読ませた行（位置 `first_line` から読んだ `rows`・切り詰めたレコード `cuts`）を、選択の
    /// すぐ下に同じ値（書き換えた値を重ねた画面の値）で足す。足した行と書き込みを 1 手の束として積み（ADR 0029 の決定 3）、
    /// 足した最初の行へカーソルを動かす。読めた行が足りないか切り詰めた行にかかれば、何も足さない（GitHub Issue #486）。
    pub fn duplicate_rows(
        &mut self,
        first_line: u64,
        (rows, cuts): (&[CellRow], &[CutRecord]),
    ) -> DocumentEffect {
        let Some(window) = self.window else {
            return DocumentEffect::Stay;
        };
        let (top, bottom) = self.row_span();
        let count = bottom.saturating_sub(top).saturating_add(1);
        let read = self.selected_line_range();
        let header = self.header_line();
        if cuts.iter().any(|cut| {
            read.contains(&cut.record())
                && !header.is_some_and(|header| header.contains(cut.record()))
        }) {
            self.notice = Some(Notice::EditCut);
            return DocumentEffect::Stay;
        }
        self.see_source(rows);
        let values = self.overlaid(first_line, rows);
        let body: Vec<&Vec<String>> = self.body_cells(first_line, &values);
        if u64::try_from(body.len()).ok() != Some(count) {
            return DocumentEffect::Stay;
        }
        let below = bottom.saturating_add(1);
        let (added, change) = self.add_rows(self.line_of(below), count);
        let shown: &Self = self;
        let cells: Vec<(CellChange, String)> = added
            .iter()
            .zip(body)
            .flat_map(|(&row, cells)| {
                cells
                    .iter()
                    .enumerate()
                    .filter_map(move |(table, value)| shown.pasted_cell((row, table), "", value))
                    .collect::<Vec<_>>()
            })
            .collect();
        self.history
            .record_batch(vec![EditStep::Rows(change)], cells, &mut self.edits);
        self.notice = Some(Notice::Rows(RowsNotice::Duplicated(count)));
        // 足した行は、表示の行を読み直すまで行の数に入らないので、末尾で押さえずに動かす（`after_rows_changed` は押さえる）。
        let column = self.selection.cursor().column();
        self.select(CellPosition::new(below, column), SelectionMode::Collapse);
        let page = self.page_rows(window);
        let current = self.view.first_body();
        let first = clamp_first(
            current,
            reveal_row(current, below, page),
            page,
            self.extent().rows(),
        );
        DocumentEffect::Read { first_body: first }
    }

    /// カーソルの行の、見出しより後ろの余計なセルを「セルが無い」にする（1 手・Ctrl+Z で戻す・保存で行が短くなる・GitHub
    /// Issue #413）。見出しが無いか列を足し消ししていれば、比べる列の数が無いので消さない。見出しより多くなければ何もしない。
    fn trim_extra_cells(&mut self, _window: WindowView) -> DocumentEffect {
        let Some(expected) = self.expected_columns() else {
            self.notice = Some(Notice::Trim(None));
            return DocumentEffect::Stay;
        };
        let line = self.line_of(self.selection.cursor().body());
        if self.cuts.iter().any(|cut| cut.record() == line) {
            self.notice = Some(Notice::EditCut);
            return DocumentEffect::Stay;
        }
        let cells = self
            .view
            .rows()
            .iter()
            .find(|row| row.line() == line && matches!(row.row(), RowId::Source(_)))
            .map(|row| (row.row(), row.cells().len()));
        let Some((row, width)) = cells.filter(|&(_, width)| width > expected) else {
            self.notice = Some(Notice::Trim(Some(0)));
            return DocumentEffect::Stay;
        };
        let columns: Vec<ColumnId> = (expected..width).map(ColumnId::Source).collect();
        let change = CellPatch::new(row, &columns, &self.edits);
        let count = change.count();
        self.history.record_patch(change, &mut self.edits);
        self.notice = Some(Notice::Trim(Some(count)));
        DocumentEffect::Stay
    }

    /// 選択の行を消す。見出しを挟む前後の区間も、1回の削除をUndoの1手にする。
    fn remove_rows(&mut self, window: WindowView) -> DocumentEffect {
        let to_end = self
            .ranges()
            .all()
            .any(|range| range.bottom_right().body() == TO_END);
        if to_end && self.records().is_none() {
            self.notice = Some(Notice::Rows(RowsNotice::AwaitIndex));
            return DocumentEffect::Stay;
        }
        let (top, bottom, _) = self.chosen_rows();
        let mut changes = self.remove_body_rows(top, bottom);
        let removed = changes
            .iter()
            .fold(0_u64, |sum, change| sum.saturating_add(change.count()));
        if changes.len() == 1 {
            if let Some(change) = changes.pop() {
                self.history.record_rows(change);
            }
        } else {
            self.history.record_batch(
                changes.into_iter().map(EditStep::Rows).collect(),
                Vec::new(),
                &mut self.edits,
            );
        }
        self.notice = Some(Notice::Rows(RowsNotice::Removed(removed)));
        self.after_rows_changed(top, window)
    }

    /// 本体の範囲を後ろから抜く。見出しを挟む場合も見出しそのものを抜かない。
    fn remove_body_rows(&mut self, top: u64, bottom: u64) -> Vec<RowChange> {
        let (first, last) = (self.line_of(top), self.line_of(bottom));
        let spans = match self.header_line() {
            Some(header) if first < header.first() && header.end() <= last => {
                vec![
                    (header.end(), last),
                    (first, header.first().saturating_sub(1)),
                ]
            }
            Some(_) | None => vec![(first, last)],
        };
        let mut changes = Vec::new();
        for (from, to) in spans {
            let count = to.saturating_sub(from).saturating_add(1);
            let runs = self.rows.remove(from, count);
            let change = RowChange::Removed { at: from, runs };
            changes.push(change);
        }
        changes
    }

    /// 行を足し消しした（戻した）後。カーソルを本体の `body` 番目（最後の行で止める）に置き、見えるように読み直させる。
    fn after_rows_changed(&mut self, body: u64, window: WindowView) -> DocumentEffect {
        let body = body.min(self.last_body());
        let column = self.selection.cursor().column();
        self.select(CellPosition::new(body, column), SelectionMode::Collapse);
        let page = self.page_rows(window);
        let current = self.view.first_body();
        let first = clamp_first(
            current,
            reveal_row(current, body, page),
            page,
            self.extent().rows(),
        );
        DocumentEffect::Read { first_body: first }
    }

    /// セル（`row`・`column`）へカーソルを動かし、見えるように表示を動かす。並びに無い行・足した列なら動かない。
    fn reveal_cell(&mut self, row: RowId, column: ColumnId, window: WindowView) -> DocumentEffect {
        // 見出しのセル（名前の変更を戻した・やり直した）なら、本体のカーソルは動かさない（直すときと同じ・GitHub
        // Issue #526）。
        if self.header.iter().any(|header| header.row() == row) {
            return DocumentEffect::Stay;
        }
        let (Some(line), Some(source)) =
            (self.shown_position(row), self.columns.position_of(column))
        else {
            return DocumentEffect::Stay;
        };
        let body = body_of(line, self.header_line());
        let display = self
            .order
            .iter()
            .position(|&shown| shown == source)
            .unwrap_or(source);
        let page = self.page_rows(window);
        let current = self.view.first_body();
        self.select(CellPosition::new(body, display), SelectionMode::Collapse);
        self.first_column = self.reveal_column(display, window);
        self.go_to(reveal_row(current, body, page), page)
    }

    /// 本体の `body` 番目の行（見えていなければ `None`）。
    fn view_row(&self, body: u64) -> Option<&ViewRow> {
        body.checked_sub(self.view.first_body())
            .and_then(|index| usize::try_from(index).ok())
            .and_then(|index| self.view.rows().get(index))
    }

    /// 編集中のセルの描き方（表示の字数に直す）。
    fn editing_cell(&self) -> Option<EditingCell> {
        let editor = self
            .editor
            .as_ref()
            .filter(|editor| editor.content() == EditContent::Cell)?;
        // ペインで変換中の文字と下線は、入力中のペインだけに出す。
        if editor.surface() == EditSurface::Pane && editor.field().preedit().is_some() {
            return Some(
                EditingCell::new(single_line(editor.field().text()), 0, None).without_caret(),
            );
        }
        let (text, caret) = editor.field().display();
        // 描く文字列（改行は印 1 字に直してある）の中の、字の番目。
        let columns = |index: usize| {
            let head: String = text.chars().take(index).collect();
            u32::try_from(single_line(&head).chars().count()).unwrap_or(u32::MAX)
        };
        let underline = caret
            .underline()
            .map(|(start, end)| (columns(start), columns(end)));
        // 選んだ字（欄の中の Shift+矢印・Ctrl+A・名前を直し始めたときの全部）は塗って見せる（GitHub Issue #496）。
        let selection = caret
            .has_selection()
            .then(|| (columns(caret.start()), columns(caret.end())));
        let cell = EditingCell::new(single_line(&text), columns(caret.cursor()), underline)
            .with_selection(selection);
        // 詳細ペインで打っている間は、表のセルには値だけを見せ、カーソルの棒はペインに（GitHub Issue #458）。
        Some(match editor.surface() {
            EditSurface::Cell => cell,
            EditSurface::Pane => cell.without_caret(),
        })
    }

    /// 表の文字キーを操作に使う間だけ入力メソッドを休める。
    #[must_use]
    pub fn vim_normal(&self) -> bool {
        self.vim.enabled && self.editor.is_none() && self.closing == CloseState::Open
    }

    /// 表のキー操作を通常と Vim で切り替える。
    pub fn toggle_vim(&mut self) {
        if self.closing == CloseState::Open {
            self.vim.toggle();
        }
    }

    /// 表に届いたキーを現在のモードで読む。
    pub fn table_key(&mut self, intent: Intent, window: WindowView) -> Option<Intent> {
        if intent == Intent::Vim(VimKey::Toggle) {
            self.toggle_vim();
            return None;
        }
        // 印を出している間は、文字の鍵は印を選び、ほかの操作は印を消してからふつうに扱う（ADR 0044）。
        if let Some(easy) = self.vim.easy.take() {
            if let Intent::Type(key) = intent {
                return self.easy_key(easy, key);
            }
            if intent == Intent::Cancel {
                return None;
            }
        }
        // パレットの「印を出して飛ぶ」は、通常の操作でも Vim でも同じ印を出す（ADR 0044）。
        if let Intent::Vim(VimKey::Motion(crate::vim_state::EASY, key, _)) = intent {
            let grid = self.vim_grid(window);
            return self.easy_start(key, grid, window).map(Intent::Vim);
        }
        if !self.vim_normal() {
            return (!matches!(intent, Intent::Vim(_))).then_some(intent);
        }
        let repeat = matches!(intent, Intent::Type(';' | ',')) && self.vim.prefix.is_none();
        let action = self.vim.input(intent)?;
        let Intent::Vim(VimKey::Motion(first, key, count)) = action else {
            return Some(action);
        };
        self.vim.pending = None;
        let grid = self.vim_grid(window);
        self.vim_motion((first, key, count), grid, (window, repeat))
            .map(Intent::Vim)
    }

    fn vim_target(&mut self, key: VimKey, page: u64, window: WindowView) -> u64 {
        if let VimKey::Scroll(to, top) = key {
            self.move_to(to, SelectionMode::Collapse, (page, window));
            return top;
        }
        if let VimKey::Target(to) = key {
            return self.move_to(to, SelectionMode::Collapse, (page, window));
        }
        self.view.first_body()
    }

    fn vim_grid(&self, window: WindowView) -> VimGrid {
        VimGrid {
            at: self.selection.cursor(),
            last: CellPosition::new(
                self.last_body(),
                self.widths.columns().len().saturating_sub(1),
            ),
            top: self.view.first_body(),
            page: self.page_rows(window),
        }
    }

    fn vim_motion(
        &mut self,
        (first, key, count): (char, char, u64),
        grid: VimGrid,
        (window, repeat): (WindowView, bool),
    ) -> Option<VimKey> {
        let n = count.max(1);
        match (first, key) {
            (' ', '%') if count == 0 => self.vim_pair(grid),
            (' ', 'w' | 'W' | 'e' | 'E' | 'b' | 'B') | ('g', 'e' | 'E') => {
                self.vim_next_cell(grid, n, first == 'g' || matches!(key, 'b' | 'B'))
            }
            ('g', 'g') | (' ', 'G' | 'H' | 'M' | 'L' | '%' | '+' | '-' | '_') => {
                let row = grid.line(key, count)?;
                if !matches!(key, '+' | '-' | '_') {
                    self.remember_jump();
                }
                Some(VimKey::Target(self.vim_line(row, false)))
            }
            (' ', '^') | ('g', '_') => Some(VimKey::Target(
                self.vim_line(grid.line('_', n)?, key == '_'),
            )),
            ('g', 'j' | 'k') | (' ', _) => grid.simple(key, count).map(VimKey::Target),
            ('g', '0' | '$' | '^' | 'm' | 'M') => self.vim_screen(key, count, (grid, window)),
            ('f' | 'F' | 't' | 'T', _) => self.vim_scan((first, key), n, repeat),
            ('m', 'a'..='z') | ('\'' | '`', _) | ('g', ';' | ',') | ('^', 'o' | 'i') => {
                self.vim_mark(first, key, n)
            }
            ('^', 'n' | 'j' | 'p') => grid
                .simple(if key == 'p' { 'k' } else { 'j' }, count)
                .map(VimKey::Target),
            ('z', 'l' | 'h' | 'L' | 'H' | 's' | 'e') => {
                Some(self.vim_horizontal(key, n, (grid, window)))
            }
            ('z' | '^', _) => self.vim_scroll(first, key, (count, grid)),
            (crate::vim_state::EASY, _) => self.easy_start(key, grid, window),
            _ => None,
        }
    }

    /// `\\` の後の動作 `key` で、見えている行と列を跳び先にして印を出す（ADR 0044）。`j` `k` は同じ列の下・上の行、
    /// `w` `b` は同じ行の右・左の列、`l` は見えている行と列の全部（行、列の順に選ぶ）。跳び先が 1 つなら印を出さずに跳ぶ。
    fn easy_start(&mut self, key: char, grid: VimGrid, window: WindowView) -> Option<VimKey> {
        let at = grid.at;
        let bottom = grid
            .top
            .saturating_add(grid.page.saturating_sub(1))
            .min(grid.last.body());
        let (first, last) = self.vim_bounds(window);
        let rows: Vec<u64> = (grid.top..=bottom)
            .filter(|row| match key {
                'j' => *row > at.body(),
                'k' => *row < at.body(),
                _ => key == 'l',
            })
            .collect();
        let columns: Vec<usize> = (0..self.frozen.min(first))
            .chain(first..=last)
            .filter(|column| match key {
                'w' => *column > at.column(),
                'b' => *column < at.column(),
                _ => key == 'l',
            })
            .collect();
        let easy = EasyMotion::new(
            crate::easy_motion::nearest(rows, |row| row.abs_diff(at.body())),
            crate::easy_motion::nearest(columns, |column| column.abs_diff(at.column())),
        );
        if easy.finished() {
            return None;
        }
        self.remember_jump();
        if let Some(step) = easy.only() {
            return self.easy_target(step);
        }
        self.vim.easy = Some(easy);
        None
    }

    /// 印を出している間の文字の鍵。当たれば跳び、まだ選ぶ軸が残っていれば印を残す。
    fn easy_key(&mut self, mut easy: EasyMotion, key: char) -> Option<Intent> {
        let step = easy.key(key);
        if step == EasyStep::Wait || (step != EasyStep::Miss && !easy.finished()) {
            self.vim.easy = Some(easy);
        }
        self.easy_target(step).map(Intent::Vim)
    }

    fn easy_target(&self, step: EasyStep) -> Option<VimKey> {
        let at = self.selection.cursor();
        match step {
            EasyStep::Row(row) => Some(VimKey::Target(CellPosition::new(row, at.column()))),
            EasyStep::Column(column) => Some(VimKey::Target(CellPosition::new(at.body(), column))),
            EasyStep::Wait | EasyStep::Miss => None,
        }
    }

    fn vim_pair(&mut self, grid: VimGrid) -> Option<VimKey> {
        let row = grid.at.body();
        let col = crate::vim_grid::pair(grid.at.column()..=grid.last.column(), |c| {
            self.vim_value(row, c)
        })?;
        self.remember_jump();
        Some(VimKey::Target(CellPosition::new(row, col)))
    }

    fn vim_next_cell(&self, grid: VimGrid, n: u64, back: bool) -> Option<VimKey> {
        let row = grid.at.body();
        let hit = |col: &usize| self.has_text(row, *col);
        let i = usize::try_from(n.saturating_sub(1)).ok()?;
        let col = if back {
            (0..grid.at.column()).rev().filter(hit).nth(i).unwrap_or(0)
        } else {
            (grid.at.column().saturating_add(1)..=grid.last.column())
                .filter(hit)
                .nth(i)
                .unwrap_or(grid.last.column())
        };
        Some(VimKey::Target(CellPosition::new(row, col)))
    }

    fn vim_scroll(
        &mut self,
        first: char,
        key: char,
        (mut count, grid): (u64, VimGrid),
    ) -> Option<VimKey> {
        if first == '^' && matches!(key, 'u' | 'd') {
            if count > 0 {
                self.vim.half = count;
            }
            count = if self.vim.half == 0 {
                (grid.page / 2).max(1)
            } else {
                self.vim.half
            };
        }
        let (row, top) = if first == 'z' {
            grid.align(key, count)?
        } else {
            grid.scroll(key, count)?
        };
        let target = if matches!((first, key), ('z', 't' | 'z' | 'b') | ('^', 'y' | 'e')) {
            CellPosition::new(row, grid.at.column())
        } else {
            self.vim_line(row, false)
        };
        Some(VimKey::Scroll(target, top))
    }

    fn vim_bounds(&self, window: WindowView) -> (usize, usize) {
        let width = self.bars(window).body().size().width();
        let layout = self.layout(self.first_column, window.content_metrics());
        let start = self.first_column.max(self.frozen);
        let end = layout
            .visible_columns()
            .take_while(|&i| layout.column_left(i).is_some_and(|x| x < width))
            .last()
            .unwrap_or(start);
        (start.min(end), end)
    }

    fn vim_horizontal(
        &mut self,
        key: char,
        count: u64,
        (grid, window): (VimGrid, WindowView),
    ) -> VimKey {
        let (start, end) = self.vim_bounds(window);
        let n = usize::try_from(count).unwrap_or(usize::MAX);
        let step = if key.is_uppercase() {
            n.saturating_mul((end.saturating_sub(start).midpoint(1)).max(1))
        } else {
            n
        };
        let left = match key {
            's' => grid.at.column(),
            'e' => self
                .layout(self.frozen, window.content_metrics())
                .first_column_showing(
                    grid.at.column(),
                    self.frozen,
                    self.bars(window).body().size().width(),
                ),
            'h' | 'H' => start.saturating_sub(step),
            _ => start.saturating_add(step),
        };
        self.first_column = left.max(self.frozen).min(grid.last.column());
        let (first, last) = self.vim_bounds(window);
        let col = grid.at.column().clamp(first, last);
        VimKey::Target(CellPosition::new(grid.at.body(), col))
    }

    fn vim_screen(
        &self,
        key: char,
        count: u64,
        (grid, window): (VimGrid, WindowView),
    ) -> Option<VimKey> {
        let (first, last) = self.vim_bounds(window);
        let col = match key {
            '0' => first,
            '^' => (first..=last)
                .find(|&c| self.has_text(grid.at.body(), c))
                .unwrap_or(first),
            '$' => last,
            'm' => first.midpoint(last),
            _ => {
                let n = if count == 0 { 50 } else { count.min(100) };
                usize::try_from(crate::vim_grid::percent(
                    u64::try_from(grid.last.column()).ok()?,
                    n,
                ))
                .ok()?
            }
        };
        let row = if key == '$' {
            grid.line('$', count)?
        } else {
            grid.at.body()
        };
        Some(VimKey::Target(CellPosition::new(row, col)))
    }

    fn vim_value(&self, body: u64, display: usize) -> Option<&str> {
        let column = self.source_column(display);
        let row = self.view_row(body)?;
        self.edits
            .resolved(row.row(), self.column_id(column), row.values().get(column))
    }

    fn has_text(&self, body: u64, column: usize) -> bool {
        self.vim_value(body, column)
            .is_some_and(|text| !text.trim_matches([' ', '\t']).is_empty())
    }

    fn vim_line(&mut self, row: u64, end: bool) -> CellPosition {
        if self.view_row(row).is_none() {
            self.vim.pending = Some((row, end));
            return CellPosition::new(row, 0);
        }
        let mut range = 0..self.widths.columns().len();
        let occupied = |c: &usize| self.has_text(row, *c);
        let col = if end {
            range.rfind(occupied)
        } else {
            range.find(occupied)
        };
        self.vim.pending = None;
        CellPosition::new(row, col.unwrap_or(0))
    }

    fn finish_vim_line(&mut self) {
        if let Some((row, end)) = self.vim.pending.take()
            && self.selection.cursor().body() == row
            && self.view_row(row).is_some()
        {
            let to = self.vim_line(row, end);
            self.select(to, SelectionMode::Collapse);
        }
    }

    fn vim_scan(
        &mut self,
        (direction, target): (char, char),
        n: u64,
        repeat: bool,
    ) -> Option<VimKey> {
        if !repeat {
            self.vim.scan = Some((direction, target));
        }
        let at = self.selection.cursor();
        let till = matches!(direction, 't' | 'T');
        let forward = direction.is_ascii_lowercase();
        let skip = usize::from(till && repeat);
        let matches = |col: &usize| {
            self.vim_value(at.body(), *col)
                .is_some_and(|s| s.contains(target))
        };
        let i = usize::try_from(n.saturating_sub(1)).ok()?;
        let hit = if forward {
            (at.column().saturating_add(1)..self.widths.columns().len())
                .skip(skip)
                .filter(matches)
                .nth(i)?
        } else {
            (0..at.column()).rev().skip(skip).filter(matches).nth(i)?
        };
        let col = if forward {
            hit.saturating_sub(usize::from(till))
        } else {
            hit.saturating_add(usize::from(till))
        };
        Some(VimKey::Target(CellPosition::new(at.body(), col)))
    }

    fn vim_place(&self) -> Option<Place> {
        let at = self.selection.cursor();
        Some((
            self.shown_row(self.line_of(at.body()))?,
            self.column_id(self.source_column(at.column())),
        ))
    }

    fn remember_jump(&mut self) {
        if self.vim.enabled
            && let Some(place) = self.vim_place()
        {
            self.vim.trail.remember(place);
        }
    }

    fn vim_mark(&mut self, first: char, key: char, n: u64) -> Option<VimKey> {
        let at = self.vim_place()?;
        if first == 'm' {
            self.vim.trail.mark(key, at);
            return None;
        }
        let (row, col) = if matches!(first, 'g' | '^') {
            self.vim.trail.travel(key, usize::try_from(n).ok()?, at)?
        } else {
            self.vim.trail.lookup(key)?
        };
        let body = body_of(self.shown_position(row)?, self.header_line());
        let column = self.display_column(self.columns.position_of(col)?);
        if matches!(first, '\'' | '`') {
            self.remember_jump();
        }
        Some(VimKey::Target(if first == '\'' {
            self.vim_line(body, false)
        } else {
            CellPosition::new(body, column)
        }))
    }

    /// Ex の行だけのコマンド。元ファイルの行と列の指定は Ctrl+G が受け持つ。
    pub fn vim_address(&mut self, input: &str) -> Option<Intent> {
        let row = crate::vim_address::destination(
            input,
            self.selection.cursor().body(),
            self.last_body(),
            |c| {
                let (row, _) = self.vim.trail.lookup(c)?;
                Some(body_of(self.shown_position(row)?, self.header_line()))
            },
        )?;
        Some(Intent::Vim(VimKey::Target(self.vim_line(row, false))))
    }

    /// 次の n は最後に確定した検索の方向を引き継ぐ。
    pub fn vim_direction(&mut self, forward: bool) {
        self.vim.forward = forward;
    }

    /// 既存の F2 経路で開始した後に入力位置を決める。
    pub fn vim_insert(&mut self, key: char) {
        if let Some(edit) = self.editor.as_mut() {
            match key {
                's' => edit.select_all(),
                'i' | 'I' => edit.place_caret(0, false),
                _ => {}
            }
        }
    }

    /// 表示しているセルの確定値。検索の * と # が使う。
    #[must_use]
    pub fn vim_word(&self) -> Option<String> {
        let cursor = self.selection.cursor();
        self.vim_value(cursor.body(), cursor.column())
            .map(String::from)
    }

    /// カーソルを `step` で動かし（`mode` で畳む・広げる）、見えるように横を動かして、縦の表示の先頭を返す（1 画面 `page` 行）。
    fn move_cursor(
        &mut self,
        (step, mode): (CursorStep, SelectionMode),
        page: u64,
        window: WindowView,
    ) -> u64 {
        let to = step_cursor(self.selection.cursor(), step, page, self.extent());
        self.move_to(to, mode, (page, window))
    }

    fn move_to(
        &mut self,
        to: CellPosition,
        mode: SelectionMode,
        (page, window): (u64, WindowView),
    ) -> u64 {
        let current = self.view.first_body();
        self.select(to, mode);
        self.first_column = self.reveal_column(to.column(), window);
        reveal_row(current, to.body(), page)
    }

    /// ホイール。横はその場で動かし、縦は動いた先の本体の先頭を返す。ドラッグ中なら、動いた後の指の下まで選択を広げる。
    fn wheel(&mut self, scroll: Scroll, current: u64, window: WindowView) -> u64 {
        // 指が詳細ペインの上なら、表でなくペインの本文を動かす（GitHub Issue #454）。
        if matches!(
            self.hovered,
            Some(HoverTarget::Pane | HoverTarget::PaneText)
        ) {
            self.scroll_pane(scroll, window);
            return current;
        }
        let target = self.scroll(scroll, current);
        self.follow_wheel(target, self.page_rows(window), window);
        target
    }

    /// 縦の表示を動かさない、すべて・行全体・列全体の選択と、列の並びの意図（Issue #62）。ほかの意図は何もしない。
    /// 縦の表示の先頭（動かない）を返す。
    fn arrange(&mut self, intent: Intent, window: WindowView) -> u64 {
        match intent {
            Intent::SelectAll => self.select_line(LineHit::All, SelectionMode::Collapse),
            Intent::SelectRows => self.select_whole_rows(),
            Intent::SelectColumns => self.select_whole_columns(),
            Intent::MoveColumns(shift) => self.shift_columns(shift, window),
            Intent::ResetColumns => {
                self.order.clear();
                self.totals_cache.invalidate();
            }
            Intent::ResetWidths => self.column_views.widths.clear(),
            Intent::FreezeColumns => {
                self.freeze_columns(self.selection.cursor().column().saturating_add(1), window);
            }
            Intent::UnfreezeColumns => self.freeze_columns(0, window),
            Intent::Scroll(_)
            | Intent::Move { .. }
            | Intent::Point { .. }
            | Intent::DoubleClick { .. }
            | Intent::Drag { .. }
            | Intent::Release
            | Intent::GoTo(_)
            | Intent::OpenGoTo
            | Intent::Copy
            | Intent::Cut
            | Intent::OpenFind { .. }
            | Intent::FindAgain { .. }
            | Intent::FindToggle(_)
            | Intent::ReplaceAll
            | Intent::Detail(DetailKey::Toggle | DetailKey::SwitchTyping)
            | Intent::Vim(_)
            | Intent::ToggleReadOnly
            | Intent::Theme(_)
            | Intent::Zoom(_)
            | Intent::OpenPalette
            | Intent::Type(_)
            | Intent::Erase
            | Intent::Confirm
            | Intent::Cancel
            | Intent::Edit(_)
            | Intent::Delete
            | Intent::BreakLine
            | Intent::FillSelection
            | Intent::Advance(_)
            | Intent::Save
            | Intent::SaveAs
            | Intent::Root(_)
            | Intent::Paste
            | Intent::Undo
            | Intent::Redo
            | Intent::InsertRows(_)
            | Intent::RemoveRows
            | Intent::InsertColumns(_)
            | Intent::RemoveColumns
            | Intent::InsertHere
            | Intent::InsertAfterHere
            | Intent::RemoveHere
            | Intent::TrimExtraCells => {}
        }
        self.view.first_body()
    }

    /// セルの上の `at` を押した。そのセルを選び（`mode` で畳む・広げる・足す）、離すまでドラッグを数える。
    /// 行番号・見出し・左上の角なら、行全体・列全体・すべてを選ぶ（Issue #47）。
    fn press_cell(&mut self, at: PixelPoint, mode: SelectionMode, window: WindowView) {
        let before = CellRestore::new(
            (self.selection, self.others.len()),
            self.view.first_body(),
            self.first_column,
        );
        if self.pane_grip(at, window) {
            self.hold = Some(PointerHold::PaneHeight {
                press_y: at.y(),
                start: self.detail_lines,
            });
            return;
        }
        if let Some(display) = self.column_grip(at, window) {
            self.start_resize(at, display);
            return;
        }
        if mode != SelectionMode::Extend && self.grab_frame(at, mode, window) {
            self.start_hold(at, frame_kind(mode), before);
            return;
        }
        let Some(to) = self.cell_at(at, window) else {
            if let Some(kind) = self.press_line(at, mode, window) {
                self.start_hold(at, kind, before);
            }
            return;
        };
        self.select(to, mode);
        self.start_hold(at, PressKind::Cells, before);
    }

    /// 窓の中の `at` が選んだ範囲の枠の上なら、掴んで `true`（EDIT-17・GitHub Issue #498）。掴んだ所のセルを、範囲の中に
    /// 収めて覚える（落とす先はここからの差）。Ctrl で足した範囲があるときの Ctrl は、範囲を足す押し方のまま。
    fn grab_frame(&mut self, at: PixelPoint, mode: SelectionMode, window: WindowView) -> bool {
        if !self.frame_grip(at, window) || (mode == SelectionMode::Add && !self.others.is_empty()) {
            return false;
        }
        let (first, last) = (self.selection.top_left(), self.selection.bottom_right());
        let Some(cell) = self.cell_at(at, window) else {
            return false;
        };
        self.frame = FrameDrag::Held(CellPosition::new(
            cell.body().clamp(first.body(), last.body()),
            cell.column().clamp(first.column(), last.column()),
        ));
        true
    }

    /// 窓の中の `at` が、選んだ範囲（1 つだけ）の枠の上か（枠の内と外 `FRAME_GRIP` 画素）。直している間・読み取り専用・
    /// 保存の途中・尋ねる画面では掴めない。
    fn frame_grip(&self, at: PixelPoint, window: WindowView) -> bool {
        let busy =
            self.editor.is_some() || self.writing.is_some() || self.closing != CloseState::Open;
        if busy || self.is_read_only() || !self.others.is_empty() {
            return false;
        }
        let Some(cell) = self.cell_at(at, window) else {
            return false;
        };
        let Some(rect) = self.shown_cell_rect(cell, window) else {
            return false;
        };
        let grip = window.metrics().px(FRAME_GRIP);
        let x = at.x().saturating_sub(rect.origin().x());
        let y = at.y().saturating_sub(rect.origin().y());
        let near = (
            x <= grip,
            y <= grip,
            rect.size().width().saturating_sub(x) <= grip,
            rect.size().height().saturating_sub(y) <= grip,
        );
        on_frame(self.selection, cell, near)
    }

    /// 本体の見えているセル `cell` の、窓の中の矩形。
    fn shown_cell_rect(&self, cell: CellPosition, window: WindowView) -> Option<PixelRect> {
        let index = usize::try_from(cell.body().checked_sub(self.view.first_body())?).ok()?;
        let layout = self.layout(self.first_column, window.content_metrics());
        let rect = layout.cell_rect(index.checked_add(self.fixed_slots())?, cell.column())?;
        let body = self.bars(window).body();
        Some(PixelRect::new(
            PixelPoint::new(
                body.origin().x().saturating_add(rect.origin().x()),
                body.origin().y().saturating_add(rect.origin().y()),
            ),
            rect.size(),
        ))
    }

    /// 枠のドラッグで、指 `at` の下に落とす先（範囲の左上）。掴んだセルと指の下のセルの差だけ範囲を動かし、表の中に
    /// 収める。列全体は縦に、行全体は横には動かない（収めると元の位置になる）。
    fn drop_target(&self, at: PointerPoint, window: WindowView) -> CellPosition {
        let (first, last) = (self.selection.top_left(), self.selection.bottom_right());
        let Some(grab) = self.frame.grab() else {
            return first;
        };
        let to = self.cell_toward(at, self.view.first_body(), window);
        let last_body = if last.body() == TO_END {
            TO_END
        } else {
            self.last_body()
        };
        let most_body = last_body.saturating_sub(last.body().saturating_sub(first.body()));
        let last_column = self.widths.columns().len().saturating_sub(1);
        let most_column = last_column.saturating_sub(last.column().saturating_sub(first.column()));
        let body = if to.body() >= grab.body() {
            first.body().saturating_add(to.body() - grab.body())
        } else {
            first.body().saturating_sub(grab.body() - to.body())
        };
        let column = if to.column() >= grab.column() {
            first.column().saturating_add(to.column() - grab.column())
        } else {
            first.column().saturating_sub(grab.column() - to.column())
        };
        CellPosition::new(body.min(most_body), column.min(most_column))
    }

    /// 範囲の枠を掴んでいるか（離すまで・Esc でやめるまで）。
    fn drags_frame(&self) -> bool {
        matches!(
            self.hold,
            Some(PointerHold::Cells {
                kind: PressKind::MoveCells | PressKind::CopyCells,
                ..
            })
        )
    }

    /// 枠をドラッグしている間の、落とす先の範囲（描く枠）。ドラッグしていなければ `None`。
    fn drop_range(&self, window: WindowView) -> Option<Selection> {
        let Some(PointerHold::Cells {
            kind: PressKind::MoveCells | PressKind::CopyCells,
            dragging: true,
            at,
            ..
        }) = self.hold
        else {
            return None;
        };
        Some(self.range_at(self.drop_target(at, window)))
    }

    /// 今の範囲と同じ大きさの、左上が `target` の範囲。
    fn range_at(&self, target: CellPosition) -> Selection {
        let (first, last) = (self.selection.top_left(), self.selection.bottom_right());
        let bottom = target
            .body()
            .saturating_add(last.body().saturating_sub(first.body()));
        let right = target
            .column()
            .saturating_add(last.column().saturating_sub(first.column()));
        Selection::at(CellPosition::new(bottom, right)).moved(target, SelectionMode::Extend)
    }

    /// 枠のドラッグを離した（EDIT-17・GitHub Issue #498）。動かしていれば、落とした先へ値を動かす（`copy` なら写す）
    /// ために、範囲の行を読ませる（切り取り・コピーと同じ 2 段。値は `copy_text` が受け、`take_drop` で貼る）。動かさずに
    /// 離したなら、押したセルを選ぶ（ふつうの押しと同じ）。
    fn release_frame(
        &mut self,
        copy: bool,
        (press, at, dragging): (PointerPoint, PointerPoint, bool),
        window: WindowView,
    ) -> DocumentEffect {
        // ドラッグの途中で字を打って直し始めていたら、落とさない（範囲の値が欄に流れ込む・GitHub Issue #526）。
        if self.editor.is_some() {
            self.frame = FrameDrag::Idle;
            return DocumentEffect::Stay;
        }
        if !dragging {
            self.frame = FrameDrag::Idle;
            let mode = if copy {
                SelectionMode::Add
            } else {
                SelectionMode::Collapse
            };
            let cell = self.cell_toward(press, self.view.first_body(), window);
            self.select(cell, mode);
            return DocumentEffect::Stay;
        }
        let target = self.drop_target(at, window);
        self.frame = FrameDrag::Idle;
        if target == self.selection.top_left() {
            return DocumentEffect::Stay;
        }
        let effect = if copy {
            // 前の切り取りの枠が残っていても、写すだけ（元を空にしない）。
            self.cut = None;
            self.copy_request()
        } else {
            self.cut_request()
        };
        if let DocumentEffect::Copy { .. } = effect {
            self.frame = FrameDrag::Dropping(target);
        }
        effect
    }

    /// 枠のドラッグで落とした値を、落とした先に貼る求め（合成ルートが、範囲の行を読んで `copy_text` に渡した後に呼ぶ）。
    /// 落としていなければ `None`。貼った後（読めなかった後）は [`Self::end_drop`] を呼ぶ。
    pub fn take_drop(&mut self) -> Option<PasteRequest> {
        let (target, text) = self.frame.take_dropped()?;
        self.frame = FrameDrag::Pasting(self.selection, self.history.revision());
        self.others.clear();
        self.selection = Selection::at(target);
        Some(self.paste(&text))
    }

    /// 枠のドラッグの貼り付けが終わった。切り取りの枠は残さず、貼れなかった（上限・セルが無い・読めない）なら、範囲を
    /// 落とす前に戻す（知らせは残す）。
    pub fn end_drop(&mut self) {
        let Some((range, revision)) = self.frame.take_pasting() else {
            return;
        };
        self.cut = None;
        if self.history.revision() == revision {
            self.selection = range;
        }
    }

    /// 行番号・見出し・左上の角の `at` を押した。行全体・列全体・すべてを選び、ドラッグで広げるもの（行か列）を返す。
    fn press_line(
        &mut self,
        at: PixelPoint,
        mode: SelectionMode,
        window: WindowView,
    ) -> Option<PressKind> {
        let hit = self.line_at(at, window)?;
        if let LineHit::Column(column) = hit
            && mode == SelectionMode::Collapse
            && self.whole_columns_selected(column)
        {
            // 選んでいる列の見出しを押した。動かせば移し、動かさずに離せばその列だけを選ぶ（Issue #49）。
            return Some(PressKind::MoveColumns);
        }
        if let LineHit::Row(body) = hit
            && mode == SelectionMode::Collapse
            && self.whole_rows_selected(body)
        {
            // 選んでいる行の行番号を押した。動かせば移し、動かさずに離せばその行だけを選ぶ（GitHub Issue #492）。
            return Some(PressKind::MoveRows);
        }
        self.select_line(hit, mode);
        match hit {
            LineHit::Row(_) => Some(PressKind::Rows),
            LineHit::Column(_) => Some(PressKind::Columns),
            LineHit::All => None,
        }
    }

    /// 見出しの行の、列の右の境目（左右 `COLUMN_GRIP` 画素）の上なら、その表示の列（Issue #64）。
    fn column_grip(&self, at: PixelPoint, window: WindowView) -> Option<usize> {
        let bars = self.bars(window);
        let (body, fixed) = (bars.body(), bars.fixed());
        let x = at.x().checked_sub(body.origin().x())?;
        let y = at.y().checked_sub(body.origin().y())?;
        if y >= fixed.header() || x < fixed.gutter() || x >= body.size().width() {
            return None;
        }
        let grip = window.metrics().px(COLUMN_GRIP);
        let layout = self.layout(self.first_column, window.content_metrics());
        layout
            .visible_columns()
            .filter_map(|column| layout.column_right(column).map(|right| (column, right)))
            .find(|&(_, right)| right.abs_diff(x) <= grip)
            .map(|(column, _)| column)
    }

    /// 詳細ペインの本文の行の数（境の線で変える・GitHub Issue #452）。
    #[must_use]
    pub const fn detail_lines(&self) -> u32 {
        self.detail_lines
    }

    /// 詳細ペインの本文の行の数を `lines` にする（設定から・`MIN_DETAIL_LINES`〜`MAX_DETAIL_LINES` に収める）。
    pub fn set_detail_lines(&mut self, lines: u32) {
        self.detail_lines = lines.clamp(MIN_DETAIL_LINES, MAX_DETAIL_LINES);
    }

    /// 詳細ペインの本文を見せる最初の行（カーソルのセルが前に動かしたときと同じ間だけ・GitHub Issue #454）。
    fn detail_offset(&self) -> usize {
        self.detail_scroll
            .filter(|&(cell, _)| cell == self.selection.cursor())
            .map_or(0, |(_, first)| first)
    }

    /// UI が中身の字体から測った字の送り幅にする（GitHub Issue #464）。列の自動の幅は、半角 1・全角 2 の見積もりで決めて
    /// あるので、測った幅では入り切らない列（`m`・`w` の多い英字の見出しなど）を、見出しと今の窓の行に合わせて広げる
    /// （狭めない・利用者が変えた幅は別に持つのでそのまま・GitHub Issue #528）。
    pub fn set_advances(&mut self, advances: &CharAdvances) {
        let shown: Vec<&ViewRow> = self.header.iter().chain(self.view.rows()).collect();
        let all = 0..self.widths.columns().len();
        widen_measured(&mut self.widths, advances, (&shown, self.header.len()), all);
        self.advances = Some(Box::new(advances.clone()));
    }

    /// UI が測った字の送り幅（測る前は `None`）。読み方を選び直して作り直した表へ、合成ルートが引き継ぐ。
    #[must_use]
    pub fn advances(&self) -> Option<&CharAdvances> {
        self.advances.as_deref()
    }

    /// 中身の字の送り幅（測る前は、字の寸法 `metrics` の半角の幅から等幅とみなした値）。
    fn advances_for(&self, metrics: GlyphMetrics) -> CharAdvances {
        self.advances.as_deref().map_or_else(
            || CharAdvances::uniform(metrics.half_width()),
            CharAdvances::clone,
        )
    }

    /// 窓 `window` の中の詳細ペインの矩形（開いていなければ `None`）。
    fn pane_rect(&self, window: WindowView) -> Option<PixelRect> {
        if self.detail != DetailPane::Open {
            return None;
        }
        let client = window.client();
        let bands = ClientBands::split(
            client.size().height(),
            window,
            self.detail,
            self.detail_lines,
        );
        Some(PixelRect::new(
            PixelPoint::new(
                client.origin().x(),
                client.origin().y().saturating_add(bands.table()),
            ),
            PixelSize::new(client.size().width(), bands.detail()),
        ))
    }

    /// ホイール `scroll` で詳細ペインの本文を動かす。先頭と、最後の行が見える所で止まる（GitHub Issue #454）。
    fn scroll_pane(&mut self, scroll: Scroll, window: WindowView) {
        let Some(pane) = self.text_pane(window) else {
            return;
        };
        let (total, room) = body_extent(
            pane,
            window.content_metrics(),
            self.detail_content(&mut None),
        );
        let most = total.saturating_sub(room);
        let first = self.detail_offset();
        let moved = match scroll {
            Scroll::Up { rows } => {
                first.saturating_sub(usize::try_from(rows).unwrap_or(usize::MAX))
            }
            Scroll::Down { rows } => {
                first.saturating_add(usize::try_from(rows).unwrap_or(usize::MAX))
            }
            Scroll::Left { .. } | Scroll::Right { .. } => first,
        };
        self.detail_scroll = Some((self.selection.cursor(), moved.min(most)));
    }

    /// `at` が、詳細ペインの本文（見出しの行より下）の上か（GitHub Issue #458）。
    fn in_pane_body(&self, at: PixelPoint, window: WindowView) -> bool {
        self.pane_rect(window).is_some_and(|pane| {
            let header = window
                .content_metrics()
                .px(DETAIL_RULE)
                .saturating_add(TableLayout::row_height_for(window.content_metrics()));
            contains_point(pane, at)
                && at.y() >= pane.origin().y().saturating_add(header)
                && !self.in_context_block(at, window)
        })
    }

    /// 直している途中の確定より先に受ける押し。ダブルクリックと、詳細ペインの本文の押し（確定せずにカーソルを置く・
    /// GitHub Issue #460）。どちらでもなければ `None`。
    fn press_first(&mut self, intent: Intent, window: WindowView) -> Option<DocumentEffect> {
        if let Intent::Point {
            at,
            mode: SelectionMode::Collapse,
        } = intent
            && self.editor.is_none()
            && self.writing.is_none()
            && let Some(action) = self.reveal_at(at, window)
        {
            return self.apply_visibility(action);
        }
        self.press_detail_or_repeat(intent, window)
    }

    fn reveal_at(
        &self,
        at: PixelPoint,
        window: WindowView,
    ) -> Option<crate::row_visibility::RowVisibility> {
        let view = self.projection.as_ref()?;
        let metrics = window.content_metrics();
        let width = view.reveal_width(metrics.half_width());
        if width == 0 {
            return None;
        }
        let bars = self.bars(window);
        let x = at.x().checked_sub(bars.body().origin().x())?;
        let end = bars.fixed().gutter().saturating_sub(metrics.px(GRID_LINE));
        if !(end.saturating_sub(width)..end).contains(&x) {
            return None;
        }
        let y = at.y().checked_sub(bars.body().origin().y())?;
        let body = match self.line_at(at, window)? {
            LineHit::Row(body) => Some(body),
            LineHit::All if y < bars.fixed().row() => None,
            LineHit::All | LineHit::Column(_) => return None,
        };
        let slot = end
            .checked_sub(x)?
            .checked_sub(1)?
            .checked_div(view.button_width(metrics.half_width()))?;
        view.reveal(body, slot).map(|(_, _, action)| action)
    }

    fn press_detail_or_repeat(
        &mut self,
        intent: Intent,
        window: WindowView,
    ) -> Option<DocumentEffect> {
        // 本文の下の端の行は読むだけ。押しても字のカーソルも選択も動かさない（GitHub Issue #1446）。
        if let Intent::Point { at, .. } | Intent::DoubleClick { at, .. } = intent
            && self.in_context_block(at, window)
        {
            return Some(DocumentEffect::Stay);
        }
        if let Intent::Point { at, mode } = intent
            && self.press_pane_text(at, mode, window)
        {
            return Some(DocumentEffect::Stay);
        }
        if let Intent::DoubleClick { at, count } = intent {
            if self.press_pane_text(at, SelectionMode::Collapse, window) {
                let at = (i64::from(at.x()), i64::from(at.y()));
                match count {
                    ClickCount::Second => self.select_pane_word(at, window),
                    ClickCount::Third => self.select_pane_line(at, window),
                }
                return Some(DocumentEffect::Stay);
            }
            return Some(match count {
                ClickCount::Second => self.double_click(at, window),
                // ペインの本文の外の 3 度目は 1 度押したのと同じ（GitHub Issue #468）。
                ClickCount::Third => self.apply(
                    Intent::Point {
                        at,
                        mode: SelectionMode::Collapse,
                    },
                    window,
                ),
            });
        }
        None
    }

    /// 詳細ペインの本文（境の線を除く）を押したら、そこで直し、押した所にカーソルの棒を置く（Shift なら選択を広げる）。
    /// 押したまま動かせば選択を広げる（Excel の数式バーと同じ・GitHub Issue #458・#460）。本文の外なら `false`。
    fn press_pane_text(&mut self, at: PixelPoint, mode: SelectionMode, window: WindowView) -> bool {
        if self.pane_grip(at, window) || !self.in_pane_body(at, window) {
            return false;
        }
        // 押す前に描いていた本文の見え（直していればカーソルの棒の行まで動かしてある）で探す。
        let shown = (self.detail_offset(), self.pane_caret());
        // 見出しの名前を直していたら、確定してからカーソルのセルを直し始める（GitHub Issue #496）。
        if self.renaming().is_some() {
            self.commit_edit();
        }
        if self.editor.is_none() && !self.begin_edit(EditMode::Editing) {
            return true;
        }
        let extend = mode == SelectionMode::Extend && shown.1.is_some();
        self.place_in_pane(
            (i64::from(at.x()), i64::from(at.y())),
            shown,
            (extend, window),
        );
        self.hold = Some(PointerHold::PaneText);
        true
    }

    /// 詳細ペインで直している間の、欄のカーソルの字の番目（ペインで直していなければ `None`）。
    fn pane_caret(&self) -> Option<usize> {
        self.editor
            .as_ref()
            .filter(|editor| editor.surface() == EditSurface::Pane)
            .map(|editor| editor.field().display().1.cursor())
    }

    /// 打っている所を詳細ペインへ移し、本文を `shown`（最初の行・カーソル）で見せているときの窓の中の `at` に近い字の
    /// 境目へカーソルを置く（`extend` なら選択を広げる）。見せている最初の行は変えない（GitHub Issue #460）。
    fn place_in_pane(
        &mut self,
        at: (i64, i64),
        shown: (usize, Option<usize>),
        (extend, window): (bool, WindowView),
    ) {
        let Some(pane) = self.text_pane(window) else {
            return;
        };
        let metrics = window.content_metrics();
        let advances = self.advances_for(metrics);
        let cursor = self.selection.cursor();
        let Some(editor) = self.editor.as_mut() else {
            return;
        };
        editor.type_in_pane();
        let (text, _) = editor.field().display();
        let (index, first) = pane_index_at((pane, metrics, &advances), &text, shown, at);
        editor.place_caret(index, extend);
        self.detail_scroll = Some((cursor, first));
    }

    /// 詳細ペインで直している間に、窓の中の `at` の字を含む語を選ぶ（ダブルクリック・GitHub Issue #466）。
    /// 見せている最初の行は変えない。
    fn select_pane_word(&mut self, at: (i64, i64), window: WindowView) {
        self.select_pane_span(at, window, CellEditor::select_word);
    }

    /// 詳細ペインで直している間に、窓の中の `at` の字がある行（改行で区切った 1 行）を選ぶ（3 度押し・GitHub Issue
    /// #468）。見せている最初の行は変えない。
    fn select_pane_line(&mut self, at: (i64, i64), window: WindowView) {
        self.select_pane_span(at, window, CellEditor::select_line);
    }

    /// 窓の中の `at` の字の番目を `select` に渡して選ぶ。見せている最初の行は変えない。
    fn select_pane_span(
        &mut self,
        at: (i64, i64),
        window: WindowView,
        select: fn(&mut CellEditor, usize),
    ) {
        let shown = (self.detail_offset(), self.pane_caret());
        let Some(pane) = self.text_pane(window) else {
            return;
        };
        let metrics = window.content_metrics();
        let advances = self.advances_for(metrics);
        let cursor = self.selection.cursor();
        let Some(editor) = self.editor.as_mut() else {
            return;
        };
        let (text, _) = editor.field().display();
        let (index, first) = pane_char_at((pane, metrics, &advances), &text, shown, at);
        select(editor, index);
        self.detail_scroll = Some((cursor, first));
    }

    /// 詳細ペインの本文を押したまま `at` へ動かした。選択をそこまで広げる（本文の上・下へ出れば 1 行ずつ動く・
    /// GitHub Issue #460）。
    fn drag_pane_text(&mut self, at: PointerPoint, window: WindowView) {
        let shown = (self.detail_offset(), self.pane_caret());
        if shown.1.is_some() {
            self.place_in_pane(
                (i64::from(at.x()), i64::from(at.y())),
                shown,
                (true, window),
            );
        }
    }

    /// `at` が、開いている詳細ペインと表の境の線の上（上下に `PANE_GRIP` の幅）か（GitHub Issue #452）。
    fn pane_grip(&self, at: PixelPoint, window: WindowView) -> bool {
        if self.detail != DetailPane::Open {
            return false;
        }
        let client = window.client();
        let bands = ClientBands::split(
            client.size().height(),
            window,
            self.detail,
            self.detail_lines,
        );
        let boundary = client.origin().y().saturating_add(bands.table());
        let grip = window.metrics().px(PANE_GRIP);
        let (left, right) = (
            client.origin().x(),
            client.origin().x().saturating_add(client.size().width()),
        );
        (left..right).contains(&at.x()) && at.y().abs_diff(boundary) <= grip
    }

    /// 境の線を押したまま `at` へ動かした。上へ動かすほどペインが高くなる。表は少なくとも `MIN_TABLE_ROWS` 行を残す。
    fn resize_pane(&mut self, hold: PointerHold, at: PointerPoint, window: WindowView) {
        let PointerHold::PaneHeight { press_y, start } = hold else {
            return;
        };
        let metrics = window.metrics();
        let line = i64::from(ClientBands::body_line(metrics).max(1));
        let dy = i64::from(press_y) - i64::from(at.y());
        let wanted = (i64::from(start) + (dy + line / 2).div_euclid(line))
            .clamp(i64::from(MIN_DETAIL_LINES), i64::from(MAX_DETAIL_LINES));
        let client = window.client();
        let room = client
            .size()
            .height()
            .saturating_sub(TableLayout::row_height_for(metrics))
            .saturating_sub(
                TableLayout::row_height_for(window.content_metrics())
                    .saturating_mul(MIN_TABLE_ROWS),
            );
        let most = ClientBands::lines_for_height(room, window);
        self.detail_lines = u32::try_from(wanted)
            .unwrap_or(DETAIL_LINES)
            .min(most.max(MIN_DETAIL_LINES));
    }

    /// 列IDに付いた手動幅を、配置に渡す現在の位置へ写す。削除中の列は表示しない。
    fn positioned_widths(&self) -> impl Iterator<Item = (usize, u32)> + '_ {
        self.column_views
            .widths
            .iter()
            .filter_map(|(&column, &chars)| {
                self.columns
                    .position_of(column)
                    .map(|position| (position, chars))
            })
    }

    /// 保存成功で列IDを振り直す直前に、残った列の見方・手動幅とドラッグ中の同一性を引き継ぐ。
    fn keep_saved_column_views(&mut self) {
        self.column_views.saved(&self.columns);
        if let Some(PointerHold::ColumnWidth {
            column,
            press,
            start,
            original,
        }) = self.hold
        {
            self.hold = self
                .columns
                .position_of(column)
                .map(|position| PointerHold::ColumnWidth {
                    column: ColumnId::Source(position),
                    press,
                    start,
                    original,
                });
        }
    }

    /// 表示の列 `display` の境目を `at` で押した。離すまで、その元の列の幅を変える。
    fn start_resize(&mut self, at: PixelPoint, display: usize) {
        let column = self.source_column(display);
        let start = self
            .widths
            .resized(self.positioned_widths())
            .columns()
            .get(column)
            .copied()
            .unwrap_or(MIN_COLUMN_COLUMNS);
        let Some(column) = self.columns.column_at(column) else {
            return;
        };
        self.hold = Some(PointerHold::ColumnWidth {
            column,
            press: pointer_of(at),
            start,
            original: self.column_views.widths.get(&column).copied(),
        });
    }

    /// 列の幅を変えるドラッグ `hold` で、指を `at` へ動かした。押した所からの横の距離を半角の字数に丸めて足す。
    fn resize_to(&mut self, hold: PointerHold, at: PointerPoint, window: WindowView) {
        let PointerHold::ColumnWidth {
            column,
            press,
            start,
            ..
        } = hold
        else {
            return;
        };
        let half = i64::from(window.content_metrics().half_width().max(1));
        let dx = i64::from(at.x()) - i64::from(press.x());
        let chars = (i64::from(start) + (dx + half / 2).div_euclid(half)).clamp(
            i64::from(MIN_COLUMN_COLUMNS),
            i64::from(MAX_RESIZED_COLUMNS),
        );
        self.column_views
            .widths
            .insert(column, u32::try_from(chars).unwrap_or(MIN_COLUMN_COLUMNS));
    }

    /// 中身の上で出すカーソルの形。列の境目の上か、列の幅を変えている間は左右の矢印（Issue #64）。詳細ペインの本文の
    /// 上と、本文をドラッグしている間は I 字（読み取り専用なら直せないので矢印・GitHub Issue #472）。
    #[must_use]
    pub fn pointer_shape(&self) -> PointerShape {
        match self.hold {
            Some(PointerHold::ColumnWidth { .. }) => PointerShape::ColumnResize,
            Some(PointerHold::PaneHeight { .. }) => PointerShape::RowResize,
            Some(PointerHold::PaneText) => PointerShape::Text,
            Some(
                PointerHold::Thumb { .. } | PointerHold::Track { .. } | PointerHold::Cells { .. },
            )
            | None => {
                if self.hovered == Some(HoverTarget::PaneGrip) {
                    PointerShape::RowResize
                } else if self.grip {
                    PointerShape::ColumnResize
                } else if self.hovered == Some(HoverTarget::Frame) || self.drags_frame() {
                    PointerShape::Move
                } else if self.hovered == Some(HoverTarget::PaneText) && !self.is_read_only() {
                    PointerShape::Text
                } else {
                    PointerShape::Arrow
                }
            }
        }
    }

    /// 押した所 `at` から、離すまで `kind` を広げるドラッグを数える。
    fn start_hold(&mut self, at: PixelPoint, kind: PressKind, before: CellRestore) {
        let press = pointer_of(at);
        self.hold = Some(PointerHold::Cells {
            kind,
            press,
            at: press,
            dragging: false,
            before,
            ticks: 0,
        });
    }

    /// カーソルを `to` へ動かす。畳むなら前に足した範囲も消し、広げるなら今の範囲だけを広げ、足すなら今の範囲を残して
    /// `to` から新しい範囲を始める（Ctrl+クリック・Issue #46）。
    fn select(&mut self, to: CellPosition, mode: SelectionMode) {
        match mode {
            SelectionMode::Collapse => self.others.clear(),
            SelectionMode::Extend => {}
            SelectionMode::Add => self.others.push(self.selection),
        }
        self.selection = self.selection.moved(to, mode);
    }

    /// 選んだ範囲の並び（今の範囲と前に足した範囲）。
    #[must_use]
    pub fn ranges(&self) -> Ranges<'_> {
        Ranges::new(self.selection, &self.others)
    }

    /// 縦の表示の先頭を本体の `target` 番目へ（1 画面 `page` 行・末尾は行の数が分かってから）。変わるならそこから読ませる。
    fn go_to(&self, target: u64, page: u64) -> DocumentEffect {
        let current = self.view.first_body();
        let first = clamp_first(current, target, page, self.extent().rows());
        if first == current {
            DocumentEffect::Stay
        } else {
            DocumentEffect::Read { first_body: first }
        }
    }

    /// スクロールバーの上で押した・押したまま動かした・離した。スクロールバーの外を押したなら `None`（セルを選ぶ）。
    fn pointer_intent(&mut self, intent: Intent, window: WindowView) -> Option<DocumentEffect> {
        match intent {
            Intent::Point { at, mode } => self.press_bar(at, mode, window),
            Intent::DoubleClick { at, .. } => self.press_bar(at, SelectionMode::Collapse, window),
            Intent::Drag { at } => Some(self.drag(at, window)),
            Intent::Release => Some(self.release(window)),
            Intent::Scroll(_)
            | Intent::Move { .. }
            | Intent::Copy
            | Intent::Cut
            | Intent::OpenFind { .. }
            | Intent::FindAgain { .. }
            | Intent::FindToggle(_)
            | Intent::ReplaceAll
            | Intent::Detail(DetailKey::Toggle | DetailKey::SwitchTyping)
            | Intent::Vim(_)
            | Intent::ToggleReadOnly
            | Intent::Theme(_)
            | Intent::Zoom(_)
            | Intent::OpenPalette
            | Intent::Type(_)
            | Intent::Erase
            | Intent::Confirm
            | Intent::Cancel
            | Intent::SelectAll
            | Intent::SelectRows
            | Intent::SelectColumns
            | Intent::MoveColumns(_)
            | Intent::ResetColumns
            | Intent::ResetWidths
            | Intent::FreezeColumns
            | Intent::UnfreezeColumns
            | Intent::GoTo(_)
            | Intent::OpenGoTo
            | Intent::Edit(_)
            | Intent::Delete
            | Intent::BreakLine
            | Intent::FillSelection
            | Intent::Advance(_)
            | Intent::Save
            | Intent::SaveAs
            | Intent::Root(_)
            | Intent::Paste
            | Intent::Undo
            | Intent::Redo
            | Intent::InsertRows(_)
            | Intent::RemoveRows
            | Intent::InsertColumns(_)
            | Intent::RemoveColumns
            | Intent::InsertHere
            | Intent::InsertAfterHere
            | Intent::RemoveHere
            | Intent::TrimExtraCells => None,
        }
    }

    /// スクロールバーの上の `at` を押した。つまみならドラッグを始め、溝なら 1 画面ぶん動かして押し続けを数え始める。
    /// Shift（`Extend`）で溝を押したら、その位置へつまみを跳ばしてドラッグを始める（Windows の慣習）。
    fn press_bar(
        &mut self,
        at: PixelPoint,
        mode: SelectionMode,
        window: WindowView,
    ) -> Option<DocumentEffect> {
        let (scrollbar, hit) = self.bars(window).hit(at)?;
        let orientation = scrollbar.orientation();
        let along = scrollbar.along(pointer_of(at));
        let grab = match (hit, mode) {
            (
                BarHit::Thumb { grab },
                SelectionMode::Collapse | SelectionMode::Extend | SelectionMode::Add,
            ) => grab,
            (BarHit::Track(_), SelectionMode::Extend) => i64::from(scrollbar.thumb().1 / 2),
            (BarHit::Track(side), SelectionMode::Collapse | SelectionMode::Add) => {
                self.hold = Some(PointerHold::Track {
                    orientation,
                    side,
                    along,
                    ticks: 0,
                });
                return Some(self.page_toward(orientation, side, window));
            }
        };
        self.hold = Some(PointerHold::Thumb {
            orientation,
            grab,
            axis: scrollbar.axis(),
        });
        Some(self.drag_thumb(scrollbar, along.saturating_sub(grab), window))
    }

    /// 押したまま指を `at` へ動かした。つまみなら表示を動かし、溝なら指の位置を覚える（押し続けの止めどころ）。
    fn drag(&mut self, at: PointerPoint, window: WindowView) -> DocumentEffect {
        let Some(hold) = self.hold else {
            return DocumentEffect::Stay;
        };
        if let PointerHold::Cells { .. } = hold {
            self.drag_cells(hold, at, window);
            return DocumentEffect::Stay;
        }
        if let PointerHold::ColumnWidth { .. } = hold {
            self.resize_to(hold, at, window);
            return DocumentEffect::Stay;
        }
        if let PointerHold::PaneHeight { .. } = hold {
            self.resize_pane(hold, at, window);
            return DocumentEffect::Stay;
        }
        if hold == PointerHold::PaneText {
            self.drag_pane_text(at, window);
            return DocumentEffect::Stay;
        }
        let Some(scrollbar) = hold
            .orientation()
            .and_then(|orientation| self.bars(window).bar(orientation))
        else {
            return DocumentEffect::Stay;
        };
        match hold {
            PointerHold::Thumb { grab, axis, .. } => self.drag_thumb(
                scrollbar.with_axis(axis),
                scrollbar.along(at).saturating_sub(grab),
                window,
            ),
            PointerHold::Track {
                orientation,
                side,
                ticks,
                ..
            } => {
                self.hold = Some(PointerHold::Track {
                    orientation,
                    side,
                    along: scrollbar.along(at),
                    ticks,
                });
                DocumentEffect::Stay
            }
            PointerHold::Cells { .. }
            | PointerHold::ColumnWidth { .. }
            | PointerHold::PaneHeight { .. }
            | PointerHold::PaneText => DocumentEffect::Stay,
        }
    }

    /// セルの上で押したまま `at` へ動かした。押した所から `DRAG_THRESHOLD` を超えたらドラッグとし、指の下のセルまで広げる。
    fn drag_cells(&mut self, hold: PointerHold, at: PointerPoint, window: WindowView) {
        let PointerHold::Cells {
            kind,
            press,
            dragging,
            before,
            ticks,
            ..
        } = hold
        else {
            return;
        };
        let dragging = dragging || is_far(press, at, window.metrics());
        self.hold = Some(PointerHold::Cells {
            kind,
            press,
            at,
            dragging,
            before,
            ticks,
        });
        if dragging {
            self.extend_to(at, self.view.first_body(), window);
        }
    }

    /// 縦の表示の先頭が本体の `first` 番目のときの指 `at` の下のセルまで、選択を広げる。表の外なら端のセル。
    fn extend_to(&mut self, at: PointerPoint, first: u64, window: WindowView) {
        let cell = self.cell_toward(at, first, window);
        let kind = match self.hold {
            Some(PointerHold::Cells { kind, .. }) => kind,
            Some(
                PointerHold::Thumb { .. }
                | PointerHold::Track { .. }
                | PointerHold::ColumnWidth { .. }
                | PointerHold::PaneHeight { .. }
                | PointerHold::PaneText,
            )
            | None => PressKind::Cells,
        };
        // 行全体は行だけ、列全体は列だけを広げる（起点はファイルの終わり・最後の列のまま）。
        let to = match kind {
            PressKind::Cells => cell,
            PressKind::Rows => CellPosition::new(cell.body(), 0),
            PressKind::Columns => CellPosition::new(0, cell.column()),
            // 移している間は選択を変えない（落とす位置は離したときに決める）。
            PressKind::MoveColumns
            | PressKind::MoveRows
            | PressKind::MoveCells
            | PressKind::CopyCells => return,
        };
        self.selection = self.selection.moved(to, SelectionMode::Extend);
    }

    /// 行番号・見出し・左上の角の `hit` を選ぶ。列全体はファイルの終わりまで（`TO_END`）、カーソルは列の最初の行・行の最初の
    /// 列・左上。Shift なら今の起点の行（列）から広げ、Ctrl なら足す。
    fn select_line(&mut self, hit: LineHit, mode: SelectionMode) {
        let last_column = self.widths.columns().len().saturating_sub(1);
        let anchor = self.selection.anchor();
        let extend = mode == SelectionMode::Extend;
        let (from, to) = match hit {
            LineHit::Column(column) => {
                let start = if extend { anchor.column() } else { column };
                (
                    CellPosition::new(TO_END, start),
                    CellPosition::new(0, column),
                )
            }
            LineHit::Row(body) => {
                let start = if extend { anchor.body() } else { body };
                (
                    CellPosition::new(start, last_column),
                    CellPosition::new(body, 0),
                )
            }
            LineHit::All => (
                CellPosition::new(TO_END, last_column),
                CellPosition::new(0, 0),
            ),
        };
        match mode {
            SelectionMode::Collapse => self.others.clear(),
            SelectionMode::Extend => {}
            SelectionMode::Add => self.others.push(self.selection),
        }
        self.selection = Selection::at(from).moved(to, SelectionMode::Extend);
        self.totals_cache.select_visible();
        if matches!(hit, LineHit::Column(_)) {
            self.retry_column_totals();
        }
    }

    /// 今の選択が掛かる行の全体を選ぶ。起点とカーソルの行はそのままで、カーソルは行の最初の列。ほかの範囲は外す（Issue #62）。
    fn select_whole_rows(&mut self) {
        let last_column = self.widths.columns().len().saturating_sub(1);
        let (anchor, cursor) = (self.selection.anchor(), self.selection.cursor());
        self.others.clear();
        self.selection = Selection::at(CellPosition::new(anchor.body(), last_column))
            .moved(CellPosition::new(cursor.body(), 0), SelectionMode::Extend);
    }

    fn single_selected_column(&self) -> Option<usize> {
        let column = self.selection.cursor().column();
        (self.columns_selected()
            && !self.ranges().is_multiple()
            && self.selection.anchor().column() == column)
            .then_some(column)
    }

    // 中止した列を明示的に選び直したときだけ再計算する。再描画だけでは再開しない。
    fn retry_column_totals(&mut self) -> bool {
        if self.totals == SelectionTotals::Stopped && self.single_selected_column().is_some() {
            self.totals_cache.invalidate();
            return true;
        }
        false
    }

    /// 今の選択が掛かる列の全体を、ファイルの終わりまで選ぶ。カーソルは列の最初の行。ほかの範囲は外す（Issue #62）。
    fn select_whole_columns(&mut self) {
        if self.retry_column_totals() {
            return;
        }
        if self.projected()
            && let Some(column) = self.single_selected_column()
        {
            self.totals_cache.toggle(column);
            return;
        }
        let (anchor, cursor) = (self.selection.anchor(), self.selection.cursor());
        self.others.clear();
        self.selection = Selection::at(CellPosition::new(TO_END, anchor.column()))
            .moved(CellPosition::new(0, cursor.column()), SelectionMode::Extend);
    }

    /// 今の選択が掛かる列を、表示の上で `shift` の向きへ 1 つ移し、列全体で選び直す（`move_columns` の経路・Issue #62）。
    /// 端なら動かさない。
    fn shift_columns(&mut self, shift: ColumnShift, window: WindowView) {
        let (start, end) = (
            self.selection.top_left().column(),
            self.selection.bottom_right().column(),
        );
        let before = match shift {
            ColumnShift::Left => start.checked_sub(1),
            ColumnShift::Right => {
                let next = end.saturating_add(1);
                (next < self.widths.columns().len()).then(|| next.saturating_add(1))
            }
        };
        let Some(before) = before else {
            return;
        };
        self.move_columns(start..=end, before);
        self.first_column = self.reveal_column(self.selection.cursor().column(), window);
    }

    /// 飛ぶ先 `target` のセルを選び、見えるように表示を動かした先の縦の表示の先頭を返す（1 画面 `page` 行・Issue #54）。
    /// レコードの番号は本体の行に写す（見出しのレコードならその次の行）。行の数より先なら最後の行。列が無ければ今の列。
    fn jump(&mut self, target: GoToTarget, page: u64, window: WindowView) -> u64 {
        let Some(line) = self.visible_line(target.record()) else {
            return self.view.first_body();
        };
        let body = body_of(line, self.header_line()).min(self.last_body());
        let last_column = self.widths.columns().len().saturating_sub(1);
        let column = target
            .column()
            .map_or(self.selection.cursor().column(), |source| {
                self.display_column(source)
            })
            .min(last_column);
        self.others.clear();
        self.selection = Selection::at(CellPosition::new(body, column));
        self.first_column = self.reveal_column(column, window);
        reveal_row(self.view.first_body(), body, page)
    }

    /// 元の列 `source` の、今の表示の位置。
    fn display_column(&self, source: usize) -> usize {
        self.order
            .iter()
            .position(|&column| column == source)
            .unwrap_or(source)
    }

    /// 表示の位置 `display` の列の、元の列の番号。
    fn source_column(&self, display: usize) -> usize {
        self.order.get(display).copied().unwrap_or(display)
    }

    /// 表示の列の範囲の並び `display` を、元の列の範囲の並びにする（表示の順のまま・続く列はまとめる）。
    fn source_columns(&self, display: &[RangeInclusive<usize>]) -> Vec<RangeInclusive<usize>> {
        let mut out: Vec<RangeInclusive<usize>> = Vec::new();
        for source in display
            .iter()
            .cloned()
            .flatten()
            .map(|column| self.source_column(column))
        {
            match out.last_mut() {
                Some(last) if last.end().checked_add(1) == Some(source) => {
                    *last = *last.start()..=source;
                }
                Some(_) | None => out.push(source..=source),
            }
        }
        out
    }

    /// 今の範囲が行全体（ファイルの終わりまでではない）で、本体の `body` 番目を含むか（GitHub Issue #492）。
    fn whole_rows_selected(&self, body: u64) -> bool {
        let (top, bottom) = (self.selection.top_left(), self.selection.bottom_right());
        let last_column = self.widths.columns().len().saturating_sub(1);
        self.others.is_empty()
            && top.column() == 0
            && bottom.column() == last_column
            && bottom.body() != TO_END
            && (top.body()..=bottom.body()).contains(&body)
    }

    /// 今の範囲が列全体で、`column` 列目を含むか。
    fn whole_columns_selected(&self, column: usize) -> bool {
        let (top, bottom) = (self.selection.top_left(), self.selection.bottom_right());
        top.body() == 0
            && bottom.body() == TO_END
            && (top.column()..=bottom.column()).contains(&column)
    }

    /// 左のボタンを離した。選んだ列を移していれば落とす位置へファイルの並びごと移し（GitHub Issue #490）、動かさずに
    /// 離していればその列だけを選ぶ。
    fn release(&mut self, window: WindowView) -> DocumentEffect {
        let hold = self.hold.take();
        if let Some(PointerHold::Cells {
            kind: kind @ (PressKind::MoveCells | PressKind::CopyCells),
            press,
            at,
            dragging,
            ..
        }) = hold
        {
            let copy = kind == PressKind::CopyCells;
            return self.release_frame(copy, (press, at, dragging), window);
        }
        let Some(PointerHold::Cells {
            kind: kind @ (PressKind::MoveColumns | PressKind::MoveRows),
            press,
            at,
            dragging,
            ..
        }) = hold
        else {
            return DocumentEffect::Stay;
        };
        if dragging {
            let (top, bottom) = (self.selection.top_left(), self.selection.bottom_right());
            if kind == PressKind::MoveRows {
                let before = self.row_drop_index(at, window);
                return self.move_rows_in_file(top.body()..=bottom.body(), before, window);
            }
            let before = self.drop_index(at, window);
            return self.move_columns_in_file(top.column()..=bottom.column(), before, window);
        }
        let pressed = PixelPoint::new(
            u32::try_from(press.x()).unwrap_or(0),
            u32::try_from(press.y()).unwrap_or(0),
        );
        if let Some(hit) = self.line_at(pressed, window) {
            self.select_line(hit, SelectionMode::Collapse);
        }
        DocumentEffect::Stay
    }

    /// 表の列 `block` を、表の位置 `before` の前へファイルの並びごと移す。列を消して足し直す 2 つの手を 1 手の束で積み
    /// （Ctrl+Z 1 回で戻る）、移した列を列全体で選び直す。書き換えは列の同一性に付いているので一緒に動く。表示だけの
    /// 入れ替えをしている間・読み取り専用・保存の途中は断る（GitHub Issue #490）。
    fn move_columns_in_file(
        &mut self,
        block: RangeInclusive<usize>,
        before: usize,
        window: WindowView,
    ) -> DocumentEffect {
        let (start, end) = (*block.start(), *block.end());
        let width = self.widths.columns().len();
        if (start..=end.saturating_add(1)).contains(&before) || end >= width {
            return DocumentEffect::Stay;
        }
        if self
            .order
            .iter()
            .enumerate()
            .any(|(index, &column)| index != column)
        {
            self.notice = Some(Notice::Columns(ColumnsNotice::Reordered));
            return DocumentEffect::Stay;
        }
        if self.writing.is_some() {
            self.notice = Some(self.busy_notice());
            return DocumentEffect::Stay;
        }
        if self.refuses_change() {
            return DocumentEffect::Stay;
        }
        self.commit_edit();
        let count = end.saturating_sub(start).saturating_add(1);
        let runs = self.columns.remove(start, count);
        let widths = self.columns_removed(start, count);
        let at = if before > end {
            before.saturating_sub(count)
        } else {
            before
        };
        self.columns.restore(at, runs.clone());
        self.columns_inserted(at, &widths);
        let steps = vec![
            EditStep::Columns(ColumnChange::Removed {
                at: start,
                runs: runs.clone(),
                widths: widths.clone(),
            }),
            EditStep::Columns(ColumnChange::Inserted { at, runs, widths }),
        ];
        self.history
            .record_batch(steps, Vec::new(), &mut self.edits);
        self.notice = Some(Notice::Columns(ColumnsNotice::Moved(count)));
        let effect = self.after_columns_changed(at, window);
        self.others.clear();
        let last = at.saturating_add(count).saturating_sub(1);
        self.selection = Selection::at(CellPosition::new(TO_END, last))
            .moved(CellPosition::new(0, at), SelectionMode::Extend);
        effect
    }

    /// 本体の行 `block` を、本体の位置 `before` の前へファイルの並びごと移す。行を消して足し直す 2 つの手を 1 手の束で
    /// 積み（Ctrl+Z 1 回で戻る）、移した行を行全体で選び直す。書き換えは行の同一性に付いているので一緒に動く。読み取り
    /// 専用・保存の途中は断る（GitHub Issue #492）。
    fn move_rows_in_file(
        &mut self,
        block: RangeInclusive<u64>,
        before: u64,
        window: WindowView,
    ) -> DocumentEffect {
        if self.projected() {
            return DocumentEffect::Stay;
        }
        let (start, end) = (*block.start(), *block.end());
        if (start..=end.saturating_add(1)).contains(&before) || end == TO_END {
            return DocumentEffect::Stay;
        }
        if self.writing.is_some() {
            self.notice = Some(self.busy_notice());
            return DocumentEffect::Stay;
        }
        if self.refuses_change() {
            return DocumentEffect::Stay;
        }
        self.commit_edit();
        let count = end.saturating_sub(start).saturating_add(1);
        let removed = self.remove_body_rows(start, end);
        let runs: Vec<OrderRun> = removed
            .iter()
            .rev()
            .flat_map(|change| change.runs().iter().cloned())
            .collect();
        let at = if before > end {
            before.saturating_sub(count)
        } else {
            before
        };
        let to = self.line_of(at);
        self.rows.restore(to, runs.clone());
        let mut steps: Vec<EditStep> = removed.into_iter().map(EditStep::Rows).collect();
        steps.push(EditStep::Rows(RowChange::Inserted { at: to, runs }));
        self.history
            .record_batch(steps, Vec::new(), &mut self.edits);
        self.notice = Some(Notice::Rows(RowsNotice::Moved(count)));
        self.others.clear();
        let last_column = self.widths.columns().len().saturating_sub(1);
        let last = at.saturating_add(count).saturating_sub(1);
        self.selection = Selection::at(CellPosition::new(last, last_column))
            .moved(CellPosition::new(at, 0), SelectionMode::Extend);
        self.totals_cache.invalidate();
        let page = self.page_rows(window);
        let current = self.view.first_body();
        let first = clamp_first(
            current,
            reveal_row(current, at, page),
            page,
            self.extent().rows(),
        );
        DocumentEffect::Read { first_body: first }
    }

    /// 指 `at` の所で離したときに行を入れる、本体の位置（その位置の行の前）。行の上半分なら前、下半分なら後ろ。見えて
    /// いる行の中だけ（GitHub Issue #492）。
    fn row_drop_index(&self, at: PointerPoint, window: WindowView) -> u64 {
        let bars = self.bars(window);
        let (body, fixed) = (bars.body(), bars.fixed());
        let row = i64::from(fixed.row().max(1));
        let y = i64::from(at.y())
            .saturating_sub(i64::from(body.origin().y()))
            .saturating_sub(i64::from(fixed.header()));
        let visible = i64::try_from(self.view.rows().len()).unwrap_or(0);
        let slot = y.saturating_add(row / 2).div_euclid(row).clamp(0, visible);
        self.view
            .first_body()
            .saturating_add(u64::try_from(slot).unwrap_or(0))
    }

    /// 指 `at` の所で離したときに列を入れる、表示の位置（その位置の列の前）。列の左半分なら前、右半分なら後ろ。
    fn drop_index(&self, at: PointerPoint, window: WindowView) -> usize {
        let body = self.bars(window).body();
        let layout = self.layout(self.first_column, window.content_metrics());
        let x = i64::from(at.x()) - i64::from(body.origin().x());
        for column in layout.visible_columns() {
            let (Some(left), Some(right)) =
                (layout.column_left(column), layout.column_right(column))
            else {
                break;
            };
            let middle = i64::from(left.midpoint(right));
            if x < middle {
                return column;
            }
        }
        self.widths.columns().len()
    }

    /// 名前を照合し、指定順に左へ集めて列全体を選ぶ。残りは現在の表示順を維持する。
    ///
    /// # Errors
    /// 見出しが確定しない、列を特定できない、編集途中なら表示も選択も変えない。
    pub fn select_template(
        &mut self,
        input: &str,
        window: WindowView,
    ) -> Result<(), crate::column_template_error::ColumnTemplateError> {
        use crate::column_template_error::{ColumnTemplateError, resolve};
        if self.editor.is_some()
            || self.writing.is_some()
            || self.outside().is_some()
            || self.header.is_empty()
            || !self.header_cuts.is_empty()
            || self.records().is_none()
            || self.row_total() == 0
        {
            return Err(ColumnTemplateError::Unavailable);
        }
        let count = self.widths.columns().len();
        let mut order = resolve(input, count, |i| self.checked_column_name(i))?;
        let length = order.len();
        let selected: alloc::collections::BTreeSet<_> = order.iter().copied().collect();
        order.extend(
            (0..count)
                .map(|i| self.source_column(i))
                .filter(|id| !selected.contains(id)),
        );
        self.order = order;
        self.select_column_block(0, length);
        self.first_column = self.reveal_column(0, window);
        Ok(())
    }

    /// 表示の列 `block` を、表示の位置 `before` の前へ移す（表示だけ・原本は変えない）。移した列を列全体で選び直す。
    fn move_columns(&mut self, block: RangeInclusive<usize>, before: usize) {
        let count = self.widths.columns().len();
        if self.order.len() < count {
            let known = self.order.len();
            self.order.extend(known..count);
        }
        let (start, end) = (*block.start(), *block.end());
        if (start..=end.saturating_add(1)).contains(&before) || end >= count {
            return;
        }
        let moved: Vec<usize> = self.order.drain(start..=end).collect();
        let length = moved.len();
        let at = if before > end {
            before - length
        } else {
            before
        };
        for (offset, column) in moved.into_iter().enumerate() {
            self.order.insert(at.saturating_add(offset), column);
        }
        self.select_column_block(at, length);
    }

    fn select_column_block(&mut self, at: usize, length: usize) {
        self.others.clear();
        let last = at.saturating_add(length).saturating_sub(1);
        self.selection = Selection::at(CellPosition::new(TO_END, last))
            .moved(CellPosition::new(0, at), SelectionMode::Extend);
        self.totals_cache.invalidate();
    }

    /// 行を移している間の、落とす位置の横の線（行の境・表の所の左上が原点・GitHub Issue #492）。
    fn row_drop_line(
        &self,
        bars: Scrollbars,
        at: PointerPoint,
        (window, palette): (WindowView, Palette),
    ) -> DrawCommand {
        let fixed = bars.fixed();
        let before = self.row_drop_index(at, window);
        let slot = before.saturating_sub(self.view.first_body());
        let y = fixed.header().saturating_add(
            fixed
                .row()
                .saturating_mul(u32::try_from(slot).unwrap_or(u32::MAX)),
        );
        let line = window.content_metrics().px(DROP_LINE);
        DrawCommand::Fill {
            rect: PixelRect::new(
                PixelPoint::new(0, y.saturating_sub(line / 2)),
                PixelSize::new(bars.body().size().width(), line),
            ),
            color: palette.cursor(),
        }
    }

    /// 列を移している間の、落とす位置の線（表の所の左上が原点・`bars` は表の所の置き場所）。
    fn drop_line(
        &self,
        bars: Scrollbars,
        window: WindowView,
        palette: Palette,
    ) -> Option<DrawCommand> {
        let Some(PointerHold::Cells {
            kind: kind @ (PressKind::MoveColumns | PressKind::MoveRows),
            dragging: true,
            at,
            ..
        }) = self.hold
        else {
            return None;
        };
        if kind == PressKind::MoveRows {
            return Some(self.row_drop_line(bars, at, (window, palette)));
        }
        let metrics = window.content_metrics();
        let layout = self.layout(self.first_column, metrics);
        let before = self.drop_index(at, window);
        let line = metrics.px(DROP_LINE);
        // 前の列の右端。先頭なら行番号の列の右端、隠れた列（固定した列と表示の最初の列の間）の後ろなら固定した列の右端。
        let x = before
            .checked_sub(1)
            .and_then(|previous| layout.column_right(previous))
            .unwrap_or_else(|| {
                if before == 0 {
                    layout.gutter_width()
                } else if before <= self.first_column {
                    layout.gutter_width().saturating_add(layout.frozen_width())
                } else {
                    layout.table_width()
                }
            });
        Some(DrawCommand::Fill {
            rect: PixelRect::new(
                PixelPoint::new(x.saturating_sub(line / 2), 0),
                PixelSize::new(line, bars.body().size().height()),
            ),
            color: palette.cursor(),
        })
    }

    /// 列の左端・固定見出しの下端を窓の座標にする。
    #[must_use]
    pub fn column_anchor(&self, at: PixelPoint, window: WindowView) -> Option<PixelPoint> {
        let LineHit::Column(column) = self.line_at(at, window)? else {
            return None;
        };
        let bars = self.bars(window);
        let origin = bars.body().origin();
        let rect = self
            .layout(self.first_column, window.content_metrics())
            .cell_rect(0, column)?;
        Some(PixelPoint::new(
            origin.x().saturating_add(rect.origin().x()),
            origin.y().saturating_add(bars.fixed().header()),
        ))
    }

    /// 見出し末尾のメニューを押した列を、表の列番号（1 始まり）で返す。
    #[must_use]
    pub fn query_column_at(&self, at: PixelPoint, window: WindowView) -> Option<usize> {
        if self.editor.is_some() || self.writing.is_some() || self.outside().is_some() {
            return None;
        }
        let LineHit::Column(column) = self.line_at(at, window)? else {
            return None;
        };
        let metrics = window.content_metrics();
        let rect = self
            .layout(self.first_column, metrics)
            .cell_rect(0, column)?;
        let x = at.x().checked_sub(self.bars(window).body().origin().x())?;
        let left = crate::column_menu::button_left(rect, metrics)?;
        let end = rect
            .origin()
            .x()
            .saturating_add(rect.size().width())
            .saturating_sub(metrics.px(4));
        (left..end)
            .contains(&x)
            .then(|| self.source_column(column).saturating_add(1))
    }

    /// 窓の中の `at` が、行番号（本体の行）・見出しか列の番号（列）・左上の角のどれか。
    fn line_at(&self, at: PixelPoint, window: WindowView) -> Option<LineHit> {
        let bars = self.bars(window);
        let (body, fixed) = (bars.body(), bars.fixed());
        let x = at.x().checked_sub(body.origin().x())?;
        let y = at.y().checked_sub(body.origin().y())?;
        if x >= body.size().width() || y >= body.size().height() {
            return None;
        }
        let in_gutter = x < fixed.gutter();
        if y < fixed.header() {
            if in_gutter {
                return Some(LineHit::All);
            }
            let layout = self.layout(self.first_column, window.content_metrics());
            return layout.column_at(x).map(LineHit::Column);
        }
        if !in_gutter {
            return None;
        }
        let index = (y - fixed.header()) / fixed.row().max(1);
        let index = usize::try_from(index).ok()?;
        self.view.rows().get(index)?;
        Some(LineHit::Row(
            self.view
                .first_body()
                .saturating_add(u64::try_from(index).ok()?),
        ))
    }

    /// 本体の最後の行の番号（ファイルの終わりまでの選択を切る所・索引を作っている間は見積もり）。
    fn last_body(&self) -> u64 {
        self.row_total().saturating_sub(1)
    }

    /// 選んだ範囲を囲む本体の行（ファイルの終わりまでの選択は最後の行で切る）。
    fn row_span(&self) -> (u64, u64) {
        let (first, last) = self.ranges().row_span();
        (first, last.min(self.last_body()))
    }

    /// 縦の表示の先頭が本体の `first` 番目のときの、指 `at` の下のセル。見出しの行より上なら見えている最初の行、
    /// 下の端より下なら見えている最後の行、行番号の列より左なら表示の最初の列、最後の列より右なら最後の列（端で止める）。
    fn cell_toward(&self, at: PointerPoint, first: u64, window: WindowView) -> CellPosition {
        let bars = self.bars(window);
        let (body, fixed) = (bars.body(), bars.fixed());
        let page = self.page_rows(window).max(1);
        let rows_top = i64::from(body.origin().y()) + i64::from(fixed.header());
        let below = i64::from(at.y()) - rows_top;
        let slot = u64::try_from(below.max(0)).unwrap_or(0) / u64::from(fixed.row().max(1));
        let last_row = self.row_total().saturating_sub(1);
        let row = first
            .saturating_add(slot.min(page.saturating_sub(1)))
            .min(last_row);
        let last_column = self.widths.columns().len().saturating_sub(1);
        let right = i64::from(at.x()) - i64::from(body.origin().x());
        let layout = self.layout(self.first_column, window.content_metrics());
        let x = u32::try_from(right.clamp(0, i64::from(body.size().width().saturating_sub(1))))
            .unwrap_or(0);
        let column = if x < fixed.gutter() {
            layout.visible_columns().next().unwrap_or(self.first_column)
        } else {
            layout.column_at(x).unwrap_or(last_column)
        };
        CellPosition::new(row, column.min(last_column))
    }

    /// ドラッグの自動スクロールの 1 刻みの量（縦は行・上が負、横は列・左が負）。指が本体のセルの所の外にある距離から決める。
    /// 最後の列より右の空き・最後の行より下の空きでは流さない（端のセルで止める）。
    fn autoscroll(&self, at: PointerPoint, ticks: u64, window: WindowView) -> (i64, i64) {
        let bars = self.bars(window);
        let (body, fixed) = (bars.body(), bars.fixed());
        let top = i64::from(body.origin().y()) + i64::from(fixed.header());
        let bottom = i64::from(body.origin().y()) + i64::from(body.size().height());
        let left = i64::from(body.origin().x()) + i64::from(fixed.gutter());
        let right = i64::from(body.origin().x()) + i64::from(body.size().width());
        let (x, y) = (i64::from(at.x()), i64::from(at.y()));
        let page = i64::try_from(self.page_rows(window)).unwrap_or(1);
        let rows = if y < top {
            -rows_per_tick(top - y, page)
        } else if y >= bottom {
            rows_per_tick(y - bottom + 1, page)
        } else {
            0
        };
        let more_right = self
            .layout(self.first_column, window.content_metrics())
            .column_right(self.widths.columns().len().saturating_sub(1))
            .is_none_or(|edge| i64::from(edge) > right - i64::from(body.origin().x()));
        let columns = if x < left {
            -columns_per_tick(left - x, ticks)
        } else if x >= right && more_right {
            columns_per_tick(x - right + 1, ticks)
        } else {
            0
        };
        (rows, columns)
    }

    /// セルのドラッグの 1 刻み。指が本体の外なら表示を流し、選択を指の下（端）のセルまで広げる。
    fn tick_cells(&mut self, ticks: u64, window: WindowView) -> DocumentEffect {
        let Some(PointerHold::Cells {
            kind,
            press,
            at,
            dragging: true,
            before,
            ticks: before_ticks,
        }) = self.hold
        else {
            return DocumentEffect::Stay;
        };
        let after = before_ticks.saturating_add(ticks);
        self.hold = Some(PointerHold::Cells {
            kind,
            press,
            at,
            dragging: true,
            before,
            ticks: after,
        });
        let (rows, columns) = self.autoscroll(at, after, window);
        if rows == 0 && columns == 0 {
            return DocumentEffect::Stay;
        }
        let last_column = self.widths.columns().len().saturating_sub(1);
        let shifted = i64::try_from(self.first_column)
            .unwrap_or(0)
            .saturating_add(columns);
        self.first_column = usize::try_from(shifted.max(0))
            .unwrap_or(0)
            .max(self.frozen)
            .min(last_column);
        let page = self.page_rows(window);
        let current = self.view.first_body();
        let target = u64::try_from(
            i64::try_from(current)
                .unwrap_or(i64::MAX)
                .saturating_add(rows)
                .max(0),
        )
        .unwrap_or(0);
        let effect = self.go_to(target, page);
        let first = match effect {
            DocumentEffect::Read { first_body } => first_body,
            DocumentEffect::Stay
            | DocumentEffect::Copy { .. }
            | DocumentEffect::CopyField
            | DocumentEffect::StopTotals
            | DocumentEffect::Save
            | DocumentEffect::SaveAs
            | DocumentEffect::Reload(_)
            | DocumentEffect::StopSaving
            | DocumentEffect::Find
            | DocumentEffect::StopFinding
            | DocumentEffect::Replace
            | DocumentEffect::StopReplacing
            | DocumentEffect::ReadPasted { .. } => current,
        };
        self.extend_to(at, first, window);
        effect
    }

    /// ドラッグ中のホイール。縦の表示の先頭が `target` へ動いた後の、指の下のセルまで広げる（Excel と同じ）。
    fn follow_wheel(&mut self, target: u64, page: u64, window: WindowView) {
        if let Some(PointerHold::Cells {
            at, dragging: true, ..
        }) = self.hold
        {
            let first = clamp_first(self.view.first_body(), target, page, self.extent().rows());
            self.extend_to(at, first, window);
        }
    }

    /// ドラッグ中の Esc。押す前の選択と表示に戻す。ドラッグしていなければ `None`。
    fn cancel_drag(&mut self, window: WindowView) -> Option<DocumentEffect> {
        // 詳細ペインの高さを変えている途中の Esc は、押す前の高さに戻す（GitHub Issue #452）。
        if let Some(PointerHold::PaneHeight { start, .. }) = self.hold {
            self.hold = None;
            self.detail_lines = start;
            return Some(DocumentEffect::Stay);
        }
        if let Some(PointerHold::ColumnWidth {
            column, original, ..
        }) = self.hold
        {
            self.hold = None;
            match original {
                Some(chars) => self.column_views.widths.insert(column, chars),
                None => self.column_views.widths.remove(&column),
            };
            return Some(DocumentEffect::Stay);
        }
        let Some(PointerHold::Cells {
            dragging: true,
            before,
            ..
        }) = self.hold
        else {
            return None;
        };
        self.hold = None;
        self.selection = before.selection();
        self.others.truncate(before.others());
        self.first_column = before.first_column();
        let page = self.page_rows(window);
        Some(self.go_to(before.first_body(), page))
    }

    /// つまみの始まりを溝の `offset` に置いた位置へ表示を動かす。縦は索引を作った所より先へは動かさない。
    fn drag_thumb(
        &mut self,
        scrollbar: ScrollBar,
        offset: i64,
        window: WindowView,
    ) -> DocumentEffect {
        let position = scrollbar.axis().first_at(scrollbar.length(), offset);
        match scrollbar.orientation() {
            ScrollOrientation::Vertical => {
                let page = self.page_rows(window);
                let reachable = self
                    .reachable_rows()
                    .map_or(position, |rows| position.min(rows.saturating_sub(page)));
                self.go_to(reachable, page)
            }
            ScrollOrientation::Horizontal => {
                self.first_column = self.column_from(position, window);
                DocumentEffect::Stay
            }
        }
    }

    /// 溝の `side` 側を押した 1 回ぶん。縦は 1 画面の行、横は見えている列の数だけ動かす。
    fn page_toward(
        &mut self,
        orientation: ScrollOrientation,
        side: TrackSide,
        window: WindowView,
    ) -> DocumentEffect {
        match orientation {
            ScrollOrientation::Vertical => {
                let page = self.page_rows(window);
                let current = self.view.first_body();
                let target = match side {
                    TrackSide::Before => current.saturating_sub(page),
                    TrackSide::After => current.saturating_add(page),
                };
                self.go_to(target, page)
            }
            ScrollOrientation::Horizontal => {
                let shown = self.columns_shown(window).max(1);
                let last = self.widths.columns().len().saturating_sub(1);
                self.first_column = match side {
                    TrackSide::Before => self.first_column.saturating_sub(shown).max(self.frozen),
                    TrackSide::After => self.first_column.saturating_add(shown).min(last),
                };
                DocumentEffect::Stay
            }
        }
    }

    /// 時計の刻み `ticks` を取り込む。溝を押し続けていれば、押してから 500ms（10 刻み）の後は 1 刻みごとに 1 画面ぶん
    /// 動かし、つまみが指の位置まで来たら止める（Issue #44）。
    pub fn tick(&mut self, ticks: u64, window: WindowView) -> DocumentEffect {
        if self.hold.is_some_and(PointerHold::dragging_cells) {
            return self.tick_cells(ticks, window);
        }
        let Some(PointerHold::Track {
            orientation,
            side,
            along,
            ticks: before,
        }) = self.hold
        else {
            return DocumentEffect::Stay;
        };
        let after = before.saturating_add(ticks);
        self.hold = Some(PointerHold::Track {
            orientation,
            side,
            along,
            ticks: after,
        });
        let reached = self.bars(window).bar(orientation).is_none_or(|scrollbar| {
            scrollbar.thumb_covers(along) || passed(scrollbar, side, along)
        });
        if after <= REPEAT_DELAY_TICKS || reached {
            return DocumentEffect::Stay;
        }
        self.page_toward(orientation, side, window)
    }

    /// 時計の刻みが要るか（溝を押し続けている間と、セルをドラッグしている間）。
    #[must_use]
    pub fn wants_ticks(&self) -> bool {
        matches!(self.hold, Some(PointerHold::Track { .. }))
            || self.hold.is_some_and(PointerHold::dragging_cells)
    }

    /// 指が窓の中の `at` に乗った（`None` は窓の外）。つまみの上か、タイトルバーの「≡ 操作」の上かが変わったら `true`
    /// （描き直す）。
    pub fn hover(&mut self, at: Option<PixelPoint>, window: WindowView) -> bool {
        let thumb = at.and_then(|at| match self.bars(window).hit(at)? {
            (scrollbar, BarHit::Thumb { .. }) => Some(HoverTarget::Thumb(scrollbar.orientation())),
            (_, BarHit::Track(_)) => None,
        });
        let hovered = if view_menu_hit(window, at) {
            Some(HoverTarget::Menu)
        } else if let Some(column) = at.and_then(|point| self.query_column_at(point, window)) {
            Some(HoverTarget::ColumnMenu(column))
        } else if at.is_some_and(|at| self.pane_grip(at, window)) {
            Some(HoverTarget::PaneGrip)
        } else if at.is_some_and(|at| {
            self.pane_rect(window)
                .is_some_and(|pane| contains_point(pane, at))
        }) {
            Some(if at.is_some_and(|at| self.in_pane_body(at, window)) {
                HoverTarget::PaneText
            } else {
                HoverTarget::Pane
            })
        } else if at.is_some_and(|at| self.frame_grip(at, window)) {
            Some(HoverTarget::Frame)
        } else {
            thumb
        };
        let changed = hovered != self.hovered;
        self.hovered = hovered;
        self.grip = at.is_some_and(|at| self.column_grip(at, window).is_some());
        changed
    }

    /// 窓 `window` の表の所の、本体とスクロールバー。
    fn bars(&self, window: WindowView) -> Scrollbars {
        divided(
            self.bars_in(self.table_area(window), window.content_metrics()),
            window,
        )
    }

    /// 表の所 `area` の、本体とスクロールバー。縦は本体の行、横は列の画素で測る。つまみのドラッグ中は押したときの総数。
    fn bars_in(&self, area: PixelRect, metrics: GlyphMetrics) -> Scrollbars {
        let whole = self.layout(0, metrics);
        let row = whole.row_height();
        // 上に固定した行は、見出しの行か、見出しが無ければ列の番号の行（Issue #48・ADR 0034）。
        let header = row.saturating_mul(self.fixed_rows());
        let gutter = whole.gutter_width();
        let rows = match self.hold {
            Some(PointerHold::Thumb {
                orientation: ScrollOrientation::Vertical,
                axis,
                ..
            }) => axis.total(),
            Some(
                PointerHold::Thumb { .. }
                | PointerHold::Track { .. }
                | PointerHold::Cells { .. }
                | PointerHold::ColumnWidth { .. }
                | PointerHold::PaneHeight { .. }
                | PointerHold::PaneText,
            )
            | None => self.row_total(),
        };
        // 横は、固定した列を除いた動く列の画素で測る（VIEW-01）。
        let frozen = whole.frozen_width();
        let columns = u64::from(
            whole
                .table_width()
                .saturating_sub(gutter)
                .saturating_sub(frozen),
        );
        Scrollbars::fit(
            area,
            FixedParts::new(header, row, gutter)
                .with_frozen(frozen)
                .with_scale(metrics.scale()),
            ScrollAxis::new(rows, 0, self.view.first_body()),
            ScrollAxis::new(
                columns,
                0,
                u64::from(column_left(&whole, self.first_column).saturating_sub(frozen)),
            ),
        )
    }

    /// 本体の行の数。索引を作り終えていればその数、作っている間は読んだバイトの割合からの見積もり
    /// （見えている行より少なくはしない）。
    fn row_total(&self) -> u64 {
        if let Some(view) = &self.projection {
            return view.len();
        }
        let seen = self
            .view
            .first_body()
            .saturating_add(u64::try_from(self.view.rows().len()).unwrap_or(u64::MAX));
        let estimate = match self.index {
            // 作り終えていれば正しい数（足し消しを戻した直後の古い表示の行の数を混ぜない・GitHub Issue #147）。
            JobState::Finished(summary) => return self.body_lines(summary.records()),
            JobState::Running(progress) | JobState::CancelRequested(progress) => {
                let records = u128::from(progress.records()) * u128::from(progress.total())
                    / u128::from(progress.done().max(1));
                self.body_lines(u64::try_from(records).unwrap_or(u64::MAX))
            }
            JobState::Waiting | JobState::Failed | JobState::Cancelled => seen,
        };
        estimate.max(seen)
    }

    /// 索引を作っている間の、目印が付いた本体の行の数（その先へはつまみで動かさない）。作り終えていれば `None`。
    fn reachable_rows(&self) -> Option<u64> {
        match self.index {
            JobState::Running(progress) | JobState::CancelRequested(progress) => {
                Some(self.body_lines(progress.records()))
            }
            JobState::Finished(_) | JobState::Waiting | JobState::Failed | JobState::Cancelled => {
                None
            }
        }
    }

    /// 列の画素 `position`（行番号の列と固定した列を除いた左端から）の所から見せる、表示の最初の列。その位置より後ろで
    /// 最初に始まる列（つまみを右端まで寄せたら最後の列まで見える）。固定した列より前にはしない。
    fn column_from(&self, position: u64, window: WindowView) -> usize {
        let whole = self.layout(0, window.content_metrics());
        let frozen = whole.frozen_width();
        let count = self.widths.columns().len();
        (self.frozen..count)
            .find(|&column| {
                u64::from(column_left(&whole, column).saturating_sub(frozen)) >= position
            })
            .unwrap_or(count.saturating_sub(1))
            .max(self.frozen)
    }

    /// 今の最初の列から、本体の幅に全部入る列の数。
    fn columns_shown(&self, window: WindowView) -> usize {
        let width = self.bars(window).body().size().width();
        let layout = self.layout(self.first_column, window.content_metrics());
        (self.first_column..self.widths.columns().len())
            .take_while(|&column| {
                layout
                    .column_right(column)
                    .is_some_and(|right| right <= width)
            })
            .count()
    }

    /// スクロールバー `scrollbar` の印（選んだ範囲とカーソル）。
    fn marks(&self, scrollbar: ScrollBar, metrics: GlyphMetrics) -> BarMarks {
        let cursor = self.selection.cursor();
        let ranges = self.ranges().all();
        match scrollbar.orientation() {
            ScrollOrientation::Vertical => BarMarks::new(
                ranges
                    .map(|range| {
                        (
                            range.top_left().body(),
                            range.bottom_right().body().saturating_add(1),
                        )
                    })
                    .collect(),
                cursor.body(),
            ),
            ScrollOrientation::Horizontal => {
                let whole = self.layout(0, metrics);
                let left = |column: usize| u64::from(column_left(&whole, column));
                let center = left(cursor.column())
                    .saturating_add(left(cursor.column().saturating_add(1)))
                    / 2;
                BarMarks::new(
                    ranges
                        .map(|range| {
                            (
                                left(range.top_left().column()),
                                left(range.bottom_right().column().saturating_add(1)),
                            )
                        })
                        .collect(),
                    center,
                )
            }
        }
    }

    /// スクロールバー `scrollbar` のつまみの見え方。
    fn thumb_state(&self, scrollbar: ScrollBar) -> ThumbState {
        let orientation = scrollbar.orientation();
        if self
            .hold
            .is_some_and(|hold| hold.orientation() == Some(orientation))
        {
            ThumbState::Held
        } else if self.hovered == Some(HoverTarget::Thumb(orientation)) {
            ThumbState::Hovered
        } else {
            ThumbState::Normal
        }
    }

    /// 表の所（大きさ `size`・左上が原点）のスクロールバーの命令。縦のつまみのドラッグ中は、先頭の行の番号の札も。
    fn bar_commands(
        &self,
        bars: Scrollbars,
        view: WindowView,
        palette: Palette,
    ) -> Vec<DrawCommand> {
        let painter = ScrollbarPainter::new(bars, palette);
        let mut commands = painter.frame();
        for scrollbar in bars.bars() {
            commands.extend(painter.bar(
                scrollbar,
                self.thumb_state(scrollbar),
                &self.marks(scrollbar, view.content_metrics()),
            ));
        }
        if let (
            Some(PointerHold::Thumb {
                orientation: ScrollOrientation::Vertical,
                ..
            }),
            Some(scrollbar),
        ) = (self.hold, bars.bar(ScrollOrientation::Vertical))
        {
            let line = self.line_of(self.view.first_body());
            let text = table_text(
                self.language,
                TableWord::RowNumber,
                &[&group_digits(line.saturating_add(1))],
            );
            commands.extend(painter.tip(scrollbar, text, view.metrics()));
        }
        commands
    }

    /// 選択の行をレコードの範囲にして読ませる。`MAX_COPY_ROWS` を超えればコピーせず知らせる。
    /// ファイルの終わりまでの選択は、索引を作り終えて行の数が決まるまでコピーしない（GitHub Issue #39。分かった行だけを
    /// コピーして黙って欠けていた）。
    /// 切り取り（Ctrl+X・ADR 0029 の決定 5）。コピーと同じ行を読ませ、`copy_text` で枠を作る。離れた範囲は切り取らない。
    fn cut_request(&mut self) -> DocumentEffect {
        if self.ranges().is_multiple() {
            self.notice = Some(Notice::Paste(PasteNotice::CutManyRanges));
            return DocumentEffect::Stay;
        }
        let effect = self.copy_request();
        if let DocumentEffect::Copy { .. } = effect {
            self.cutting = Some(self.selection);
        }
        effect
    }

    fn copy_request(&mut self) -> DocumentEffect {
        self.cutting = None;
        let _stale = self.frame.take_dropping();
        if self.ranges().copy_shape().is_none() {
            self.notice = Some(Notice::RangesNotAligned);
            return DocumentEffect::Stay;
        }
        let to_end = self
            .ranges()
            .all()
            .any(|range| range.bottom_right().body() == TO_END);
        if to_end && self.records().is_none() {
            self.notice = Some(Notice::CopyAwaitsIndex);
            return DocumentEffect::Stay;
        }
        let (top, bottom) = self.row_span();
        if bottom.saturating_sub(top) >= MAX_COPY_ROWS {
            self.notice = Some(Notice::TooLargeToCopy);
            return DocumentEffect::Stay;
        }
        let lines = self.selected_line_range();
        DocumentEffect::Copy {
            first_line: lines.start,
            count: lines.end.saturating_sub(lines.start),
        }
    }

    /// 選択の先頭から末尾までの並び位置。途中の固定見出しも読取範囲には含める。
    fn selected_line_range(&self) -> Range<u64> {
        let (top, bottom) = self.row_span();
        self.line_of(top)..self.line_of(bottom).saturating_add(1)
    }

    /// レコード `first_record` から読んだ行 `rows`（復号したセルの値）から、見出しのレコードを除いて選択の列だけを
    /// タブ区切りにする。`MAX_COPY_BYTES` を超えればコピーせず知らせる。コピーしたら行と列の数を知らせる。
    /// コピーする行が無ければ、クリップボードを替えずに知らせる（GitHub Issue #39）。`cuts` は読んだ行のうち上限で
    /// 切り詰めたレコードで、コピーした行に入っていれば知らせに数える（GitHub Issue #36）。
    pub fn copy_text(
        &mut self,
        first_record: u64,
        rows: &[CellRow],
        cuts: &[CutRecord],
    ) -> Option<ClipboardText> {
        let copied = self.copied_text(first_record, rows, cuts);
        let dropping = self.frame.take_dropping();
        let text = copied?;
        let Some(target) = dropping else {
            return Some(text);
        };
        // 枠のドラッグ（EDIT-17）：OS のクリップボードには置かず、落とした先へ貼る（`take_drop`）。
        self.notice = None;
        self.frame = FrameDrag::Dropped(target, String::from(text.as_str()));
        None
    }

    /// [`Self::copy_text`] の中身。
    fn copied_text(
        &mut self,
        first_record: u64,
        rows: &[CellRow],
        cuts: &[CutRecord],
    ) -> Option<ClipboardText> {
        let cutting = self.cutting.take();
        let shape = self.ranges().copy_shape()?;
        let (top, _) = self.ranges().row_span();
        // 書き換えたセルは、書き換えた値でコピーする（画面と同じ）。
        // 切り取りの元のファイルの値は、並べ直す前の原本の行から読む（並べ直した行を並べ直さない・GitHub Issue #153）。
        let source_rows = rows;
        // 選択した行だけを借用する。列の値は各形式の生成時に差分と重ね、選択外を複製しない。
        let kept: Vec<(&CellRow, u64)> = self
            .body_cells(first_record, rows)
            .into_iter()
            .zip(top..)
            .filter(|&(_, body)| shape.has_row(body))
            .collect();
        let cut = kept
            .iter()
            .filter(|&&(_, body)| {
                let line = self.line_of(body);
                cuts.iter().any(|cut| cut.record() == line)
            })
            .count();
        if kept.is_empty() {
            self.notice = Some(Notice::NothingToCopy);
            return None;
        }
        let columns = self.source_columns(shape.columns());
        let Some(clipboard) = self.copy_formats(&kept, &columns) else {
            self.notice = Some(Notice::TooLargeToCopy);
            return None;
        };
        let rows_copied = u64::try_from(kept.len()).unwrap_or(u64::MAX);
        if let Some(range) = cutting {
            let clears = self.cut_cells(range, first_record, source_rows);
            self.cut = Some(CutMark::new(
                range,
                clears,
                String::from(clipboard.as_str()),
                self.history.revision(),
            ));
            self.notice = Some(Notice::Paste(PasteNotice::Cut {
                rows: rows_copied,
                columns: shape.column_count(),
            }));
            return Some(clipboard);
        }
        self.notice = Some(Notice::Copied {
            rows: rows_copied,
            columns: shape.column_count(),
            cut: u64::try_from(cut).unwrap_or(u64::MAX),
        });
        Some(clipboard)
    }

    /// 直前に返した文字列をOSへ置けたか。次の操作より前に一度だけ戻す。
    /// 入力欄の切り取りは成功後に確定し、失敗なら値と選択を保持する。
    pub fn clipboard_written(&mut self, succeeded: bool) {
        let cutting = self.field_clip.written(succeeded);
        if !succeeded {
            self.cut = None;
            self.notice = Some(Notice::CopyFailed);
            return;
        }
        if cutting && let Some(editor) = self.editor.as_mut() {
            editor.erase_after();
        }
    }

    /// OSへ渡す表の二形式。内部ドラッグは従来どおりTSVだけ。
    fn copy_formats<'cells>(
        &'cells self,
        body: &[(&'cells CellRow, u64)],
        columns: &[core::ops::RangeInclusive<usize>],
    ) -> Option<ClipboardText> {
        let cell = |&(cells, body_row): &(&'cells CellRow, u64), table| {
            let line = self.line_of(body_row);
            let row = self.shown_row(line).unwrap_or(RowId::Source(line));
            let source = self.source_cell(table, cells);
            self.edits
                .effective(row, self.column_id(table), Some(source))
                .unwrap_or_default()
        };
        let text = tsv_cells(body, columns, MAX_COPY_BYTES, cell)?;
        if matches!(self.frame, FrameDrag::Dropping(_)) {
            return Some(ClipboardText::new(text));
        }
        let html = crate::clipboard_html::table_html(body, columns, MAX_COPY_BYTES, cell)?;
        Some(ClipboardText::table(text, html))
    }

    /// 切り取る範囲 `range` の、空でないセルを空にする書き換えと、それぞれのファイルの今の値（位置 `first_record` から
    /// 読んだ行 `rows` から）。「セルが無い」にしたセルは触らない。
    fn cut_cells(
        &self,
        range: Selection,
        first_record: u64,
        rows: &[CellRow],
    ) -> Vec<(CellChange, String)> {
        let (top, bottom) = self.row_span();
        let (left, right) = (range.top_left().column(), range.bottom_right().column());
        let tables: Vec<usize> = (left..=right)
            .map(|display| self.source_column(display))
            .collect();
        self.body_cells(first_record, rows)
            .into_iter()
            .zip(top..=bottom)
            .flat_map(|(cells, body)| {
                let line = self.line_of(body);
                let row = self.shown_row(line).unwrap_or(RowId::Source(line));
                tables
                    .iter()
                    .filter_map(|&table| self.cleared_cell((row, table), cells))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// 行 `row` の表の `table` 列目（原本のセル `cells`）を空にする書き換えと、そのファイルの今の値。もう空・セルが無い
    /// なら `None`。
    fn cleared_cell(
        &self,
        (row, table): (RowId, usize),
        cells: &CellRow,
    ) -> Option<(CellChange, String)> {
        let id = self.column_id(table);
        let source = self.source_cell(table, cells);
        let shown = self.overlaid_cell(row, table, source);
        (!shown.is_empty()).then(|| {
            (
                CellChange::new(row, id, String::from(shown), String::new()),
                String::from(source),
            )
        })
    }

    /// 現在の表位置から原本セルを借用する。追加列と原本に無いセルは空。
    fn source_cell<'cells>(&self, table: usize, cells: &'cells CellRow) -> &'cells str {
        match self.column_id(table) {
            ColumnId::Source(column) => cells.get(column).unwrap_or(""),
            ColumnId::Added(_) => "",
        }
    }

    /// 選んだ範囲が変わっていれば集計を作り直す（VIEW-14）。1 つのセルなら出さない。
    /// 範囲が見えている行の中なら読み直さずに数え、外なら選んだ行を読ませる（`count_totals` に渡す）。
    /// `MAX_TOTAL_ROWS` を超えれば裏で数えさせる（`totals_report` に知らせる・Issue #43）。
    pub fn refresh_totals(&mut self) -> TotalsRequest {
        self.selection_request(false)
    }

    /// 集計欄から要求された場合だけ同じ対象を順位付きで数え直す。
    pub fn detailed_totals(&mut self) -> TotalsRequest {
        if !matches!(self.calculation_stats(),Some(stats) if stats.details().is_none()) {
            return TotalsRequest::Unchanged;
        }
        self.totals_cache.invalidate();
        self.selection_request(true)
    }

    fn selection_request(&mut self, detailed: bool) -> TotalsRequest {
        let ranges: Vec<Selection> = self.ranges().all().collect();
        // ドラッグ中は数えず、離してから数える（裏の計算が指の動きのたびに始まっては止まるのを避ける）。
        if self.hold.is_some_and(PointerHold::dragging_cells)
            || self.totals_cache.reuse(
                ranges,
                self.history.revision(),
                self.single_selected_column(),
            )
        {
            return TotalsRequest::Unchanged;
        }
        if self.totals_cache.all_rows_column().is_some() {
            let Some(count) = self.records() else {
                self.totals = SelectionTotals::Failed;
                return TotalsRequest::Settled;
            };
            return self.background_totals(0, count);
        }
        let (top, bottom) = (self.selection.top_left(), self.selection.bottom_right());
        if top == bottom && !self.ranges().is_multiple() {
            self.totals = SelectionTotals::Hidden;
            return TotalsRequest::Settled;
        }
        if self.selected_rows_are_cut(&self.cuts) {
            self.totals = SelectionTotals::Truncated;
            return TotalsRequest::Settled;
        }
        let (first, last) = self.row_span();
        // 見えている行でも、窓の行が範囲の列を持っていなければ、原本から読んで数える（ADR 0033 の決定 3）。
        if let Some(rows) = self
            .visible_rows(first, last)
            .filter(|rows| self.rows_hold_ranges(rows))
        {
            let stats = self.stats_of(
                (first, detailed),
                rows.iter(),
                (
                    |row: &&ViewRow, column| row.values().get(column),
                    |row: &&ViewRow| row.values().len(),
                ),
            );
            self.totals = stats.map_or(SelectionTotals::Failed, SelectionTotals::Counted);
            return TotalsRequest::Settled;
        }
        let first_line = self.line_of(first);
        let count = self
            .line_of(last)
            .saturating_sub(first_line)
            .saturating_add(1);
        if last.saturating_sub(first) >= MAX_TOTAL_ROWS {
            return self.background_totals(first_line, count);
        }
        // 読めなければ出さないまま（前の範囲の集計を残さない）。
        self.totals = SelectionTotals::Hidden;
        TotalsRequest::Read { first_line, count }
    }

    /// 並べ替え・絞り込み後の単一範囲は、選んだ行だけを原本順に数える。
    /// 行列の構成を変えた場合や表示順で複数の帯がある場合は、原本の連続範囲で代用しない。
    fn background_totals(&mut self, first_line: u64, count: u64) -> TotalsRequest {
        self.totals = SelectionTotals::Failed;
        if !self.rows.is_whole() || !self.columns.is_whole() {
            return TotalsRequest::Settled;
        }
        let (first_line, count, projected) = if let Some(view) = self
            .projection
            .as_ref()
            .filter(|_| self.totals_cache.all_rows_column().is_none())
        {
            if self.ranges().is_multiple() {
                return TotalsRequest::Settled;
            }
            let (first, last) = self.row_span();
            let Some(lines) = view.source_lines(first..=last) else {
                return TotalsRequest::Settled;
            };
            let (start, length) = lines.span();
            (start, length, Some(lines))
        } else {
            (first_line, count, None)
        };
        self.totals = SelectionTotals::Counting(JobProgress::new(0, count, None));
        TotalsRequest::Background {
            first_line,
            count,
            projected,
        }
    }

    /// 本体の `first` 番目から続く行 `rows`（復号した値）を、選んだ範囲の帯で数える（重なりは 1 回だけ）。
    /// 列の数が見出しと違う原本の行は数えておく（`width` は行のセルの数・GitHub Issue #329）。
    fn stats_of<R, C, W>(
        &self,
        (first, detailed): (u64, bool),
        rows: impl Iterator<Item = R>,
        (cell, width): (C, W),
    ) -> Option<SelectionStats>
    where
        C: for<'row> Fn(&'row R, usize) -> Option<&'row str>,
        W: Fn(&R) -> usize,
    {
        let bands = self.ranges().bands();
        let expected = self.expected_columns();
        let mut stats = crate::selection_accumulator::SelectionAccumulator::new(detailed);
        for (row, body) in rows.zip(first..) {
            let Some(band) = bands.iter().find(|band| band.rows().contains(&body)) else {
                continue;
            };
            let line = self.line_of(body);
            let id = self.shown_row(line).unwrap_or(RowId::Source(line));
            if let Some(expected) = expected.filter(|_| matches!(id, RowId::Source(_))) {
                stats.add_shape(width(&row), expected);
            }
            let columns = self.source_columns(band.columns());
            for value in columns.into_iter().flatten().filter_map(|column| {
                self.edits
                    .effective(id, self.column_id(column), cell(&row, column))
            }) {
                stats.add(&value);
            }
        }
        stats.finish();
        stats.stats()
    }

    /// 裏の集計の知らせ（進み具合・数え終えた・止めた・読めなかった）を取り込む。裏で数えている間だけ受け付ける。
    pub fn totals_report(&mut self, totals: SelectionTotals) {
        if let SelectionTotals::Counting(_) = self.totals {
            self.totals = totals;
        }
    }

    /// 選んだ範囲の帯（行はレコードの番号）と、見出しの行の範囲（裏の集計に渡す）。
    #[must_use]
    pub fn totals_scope(&self) -> (Vec<RowBand>, Option<HeaderRows>) {
        if let Some(column) = self.totals_cache.all_rows_column() {
            let source = self.source_column(column);
            let band = RowBand::new(0..=u64::MAX, core::iter::once(source..=source).collect());
            return (alloc::vec![band], self.file_header());
        }
        self.visible_totals_scope()
    }

    fn visible_totals_scope(&self) -> (Vec<RowBand>, Option<HeaderRows>) {
        let bands = self
            .ranges()
            .bands()
            .into_iter()
            .map(|band| {
                let rows = band.rows();
                let end = (*rows.end()).min(self.last_body());
                RowBand::new(
                    self.line_of(*rows.start())..=self.line_of(end),
                    self.source_columns(band.columns()),
                )
            })
            .collect();
        (bands, self.header_line())
    }

    /// 選んだ本文のレコードに、全体を読めていない行があるか。帯の間と見出しは除く。
    fn selected_rows_are_cut(&self, cuts: &[CutRecord]) -> bool {
        let (bands, header) = self.visible_totals_scope();
        cuts.iter().any(|cut| {
            !header.is_some_and(|header| header.contains(cut.record()))
                && bands.iter().any(|band| band.rows().contains(&cut.record()))
        })
    }

    /// 裏の集計で、列の数が見出しと違う行を数えるときの、見出しのセルの数（GitHub Issue #329）。
    #[must_use]
    pub fn totals_expected_columns(&self) -> Option<usize> {
        self.expected_columns()
    }

    /// レコード `first_record`（選んだ範囲の最初の行）から読んだ行 `rows`（復号したセルの値）から、見出しのレコードを除いて
    /// 選んだ範囲を集計する（重なりは 1 回だけ）。
    pub fn count_totals(&mut self, first_record: u64, (rows, cuts): (&[CellRow], &[CutRecord])) {
        self.count_selection(first_record, (rows, cuts), false);
    }

    /// 読み直した範囲を、明示されたときだけ順位付きで集計する。
    pub fn count_selection(
        &mut self,
        first_record: u64,
        (rows, cuts): (&[CellRow], &[CutRecord]),
        detailed: bool,
    ) {
        if self.selected_rows_are_cut(cuts) {
            self.totals = SelectionTotals::Truncated;
            return;
        }
        let body = self.body_cells(first_record, rows);
        let (first, _) = self.ranges().row_span();
        // 窓内と同じ列順で差分を重ねる。列の構成がそのままなら行を複製しない。
        let arranged = body.into_iter().map(|row| {
            if self.columns.is_whole() {
                alloc::borrow::Cow::Borrowed(row)
            } else {
                alloc::borrow::Cow::Owned(self.arranged_row(row))
            }
        });
        let stats = self.stats_of(
            (first, detailed),
            arranged,
            (|row, column| row.get(column), |row| row.len()),
        );
        self.totals = stats.map_or(SelectionTotals::Failed, SelectionTotals::Counted);
    }

    /// 行 `rows` が、選んだ範囲の列（元の列）をどれも持っているか（窓の行が一部の列だけを持つとき・ADR 0033 の決定 3）。
    fn rows_hold_ranges(&self, rows: &[ViewRow]) -> bool {
        let columns: Vec<RangeInclusive<usize>> = self
            .ranges()
            .bands()
            .iter()
            .flat_map(|band| self.source_columns(band.columns()))
            .collect();
        rows.iter().all(|row| {
            row.values().is_whole()
                || columns
                    .iter()
                    .all(|span| span.clone().all(|column| row.values().holds(column)))
        })
    }

    /// 本体の `first` 番目から `last` 番目までが見えていれば、その行。
    fn visible_rows(&self, first: u64, last: u64) -> Option<&[ViewRow]> {
        let start = usize::try_from(first.checked_sub(self.view.first_body())?).ok()?;
        let end = usize::try_from(last.checked_sub(self.view.first_body())?).ok()?;
        self.view.rows().get(start..=end)
    }

    /// レコード `first_record` から読んだ行 `rows` のうち、見出しのレコードを除いたもの。
    /// レコード `first_record` から読んだ行 `rows` に、書き換えたセルを重ねた写し。「セルが無い」にしたセルは空にする。
    fn overlaid(&self, first_record: u64, rows: &[CellRow]) -> Vec<Vec<String>> {
        // 列の数が足りない行にも、足したセルの値を出す（欠けたセルはコピーで空になるので、空で埋めても同じ）。
        let width = self.widths.columns().len();
        rows.iter()
            .zip(first_record..)
            .map(|(cells, line)| {
                let row = self.shown_row(line).unwrap_or(RowId::Source(line));
                let cells = self.arranged(cells);
                (0..cells.len().max(width))
                    .map(|column| {
                        let cell = cells.get(column).map_or("", String::as_str);
                        // 複製先でも同じ列規則が働くため、変換前の編集値を複製する。
                        String::from(self.overlaid_cell(row, column, cell))
                    })
                    .collect()
            })
            .collect()
    }

    /// 行 `row` の列 `column` の、書き換えを重ねた値。
    fn overlaid_cell<'cell>(
        &'cell self,
        row: RowId,
        column: usize,
        cell: &'cell str,
    ) -> &'cell str {
        match self.edits.get(row, self.column_id(column)) {
            Some(CellValue::Text(value)) => value,
            Some(CellValue::Absent) => "",
            None => cell,
        }
    }

    fn body_cells<'rows, T>(&self, first_record: u64, rows: &'rows [T]) -> Vec<&'rows T> {
        let header = self.header_line();
        rows.iter()
            .zip(first_record..)
            .filter(|&(_, line)| !header.is_some_and(|header| header.contains(line)))
            .map(|(cells, _)| cells)
            .collect()
    }

    /// ホイールで動いた先の縦の表示の先頭。横はここで動かす（読み直しが要らない）。
    fn scroll(&mut self, scroll: Scroll, current: u64) -> u64 {
        let last_column = self.widths.columns().len().saturating_sub(1);
        match scroll {
            Scroll::Up { rows } => current.saturating_sub(rows),
            Scroll::Down { rows } => current.saturating_add(rows),
            Scroll::Left { columns } => {
                self.first_column = self.first_column.saturating_sub(columns).max(self.frozen);
                current
            }
            Scroll::Right { columns } => {
                self.first_column = self.first_column.saturating_add(columns).min(last_column);
                current
            }
        }
    }

    /// 表の大きさ（本体の行の数は索引を作り終えてから）。
    fn extent(&self) -> TableExtent {
        let rows = self.records().map(|records| self.body_lines(records));
        TableExtent::new(rows, self.widths.columns().len())
    }

    /// 列 `column` が表の幅に全部入るようにした、表示の最初の列。今の最初の列から見えていれば動かさない。
    /// 固定した列は常に見えているので動かさない。
    fn reveal_column(&self, column: usize, window: WindowView) -> usize {
        if column < self.frozen {
            return self.first_column;
        }
        if column < self.first_column {
            return column;
        }
        let width = self.bars(window).body().size().width();
        // 配置は 1 回だけ作る（候補ごとに作り直すと列の数の 2 乗の手間になる・GitHub Issue #236）。
        self.layout(self.first_column, window.content_metrics())
            .first_column_showing(column, self.first_column, width)
    }

    /// 窓の中の位置 `at` の、本体のセル。見出しの行・行番号の列・見えている行と列の外なら `None`。
    fn cell_at(&self, at: PixelPoint, window: WindowView) -> Option<CellPosition> {
        let area = self.bars(window).body();
        let local = area.local_point(at)?;
        let (x, y) = (local.x(), local.y());
        let layout = self.layout(self.first_column, window.content_metrics());
        let slot = layout.row_at(y);
        // 上の行は上に固定した行（見出しか列の番号）。
        let index = slot.checked_sub(self.fixed_slots())?;
        self.view.rows().get(index)?;
        let body = self
            .view
            .first_body()
            .saturating_add(u64::try_from(index).ok()?);
        Some(CellPosition::new(body, layout.column_at(x)?))
    }

    /// 窓 `window` の表の所（中身から詳細ペインと下の状態の行を除いた所）。
    fn table_area(&self, window: WindowView) -> PixelRect {
        let client = window.client();
        let bands = ClientBands::split(
            client.size().height(),
            window,
            self.detail,
            self.detail_lines,
        );
        PixelRect::new(
            client.origin(),
            PixelSize::new(client.size().width(), bands.table()),
        )
    }

    /// 表示の最初の列 `first_column` からの表の配置（左に固定した列を含む）。
    fn layout(&self, first_column: usize, metrics: GlyphMetrics) -> TableLayout {
        TableLayout::new(
            &self
                .widths
                .resized(self.positioned_widths())
                .reordered(&self.order),
            first_column,
            self.last_number(),
            metrics,
        )
        .with_gutter_action(
            self.projection
                .as_ref()
                .map_or(0, |view| view.reveal_width(metrics.half_width())),
        )
        .with_frozen(self.frozen)
    }

    /// 左の `wanted` 列を固定する（0 で外す・表示だけ・原本も列の順も変えない・VIEW-01）。固定した列の幅が本体の幅
    /// （行番号の列を除く）の 2/3 を超えるなら、収まる数まで減らす（横に動く列の場所を残す）。横の表示は固定した列の次から。
    fn freeze_columns(&mut self, wanted: usize, window: WindowView) {
        let room = self
            .bars(window)
            .body()
            .size()
            .width()
            .saturating_sub(self.layout(0, window.content_metrics()).gutter_width());
        let fits = |frozen: usize| {
            self.layout(frozen, window.content_metrics())
                .with_frozen(frozen)
                .frozen_width()
                <= room / 3 * 2
        };
        let frozen = (0..=wanted.min(self.widths.columns().len()))
            .rev()
            .find(|&frozen| fits(frozen))
            .unwrap_or(0);
        self.frozen = frozen;
        self.first_column = self.first_column.max(frozen);
        self.notice = Some(Notice::Frozen { columns: frozen });
    }

    /// 行番号の列の幅を決める最後の行の番号。見えている最後の行と（分かれば）レコードの数の大きいほう。
    fn last_number(&self) -> u64 {
        let visible_last = self
            .view
            .rows()
            .last()
            .map_or(0, |row| row.line().saturating_add(1));
        let lines = self.records().map_or(0, |records| self.rows.len(records));
        visible_last.max(lines)
    }

    /// 状態の行に一度だけ知らせる（次の操作で消える）。
    pub fn notify(&mut self, notice: Notice) {
        self.notice = Some(notice);
    }

    /// 索引の作業のスレッドからの知らせを取り込む。
    ///
    /// 索引を作り終えた知らせなら、今の縦の表示の行を読み直させる（`DocumentEffect::Read`）。開いた直後の行は索引の
    /// 無いまま読んだので、1 MiB を超えるレコードで窓が短く止まっていることがある（GitHub Issue #32）。
    pub fn report(&mut self, report: JobReport) -> DocumentEffect {
        let finished_before = self.records().is_some();
        // 索引がファイル全体で数えた改行の内訳に替える（開くときは先頭の標本だけで数えている・OPEN-08）。
        if let JobReport::Finished(summary) = report
            && let Some(endings) = summary.line_endings()
        {
            self.format = FormatSummary::new(self.format.format(), endings);
        }
        self.index = self.index.apply(report);
        // ファイルの終わりまでの選択は、行の数が決まったとき 1 度だけ数え直す（見積もりで切っていた）。
        if !finished_before
            && self.records().is_some()
            && self
                .ranges()
                .all()
                .any(|range| range.bottom_right().body() == TO_END)
        {
            self.totals_cache.invalidate();
        }
        if !finished_before && self.records().is_some() {
            DocumentEffect::Read {
                first_body: self.view.first_body(),
            }
        } else {
            DocumentEffect::Stay
        }
    }

    /// 見出しのレコードの範囲（無ければ `None`・ADR 0034）。
    #[must_use]
    pub fn header_record(&self) -> Option<HeaderRows> {
        let count = u64::try_from(self.header.len()).ok()?;
        match self.header.first().map(ViewRow::row) {
            Some(RowId::Source(record)) => HeaderRows::new(record, count),
            Some(RowId::Added(_)) | None => None,
        }
    }

    /// 見出しの行の、行の並びの位置の範囲（前書きの行を足し消しすると動く。見出しの行の間には足せないので続いている）。
    #[must_use]
    pub fn header_line(&self) -> Option<HeaderRows> {
        let header = self.file_header()?;
        if self.projected() {
            header.at(0)
        } else {
            Some(header)
        }
    }

    /// 保存する表での見出しの範囲。
    #[must_use]
    pub fn file_header(&self) -> Option<HeaderRows> {
        let header = self.header_record()?;
        header.at(self.rows.position_of(RowId::Source(header.first()))?)
    }

    /// 上に固定した行の数（見出しの行の数か、見出しが無ければ列の番号の 1 行・ADR 0034）。
    fn fixed_slots(&self) -> usize {
        self.header.len().max(1)
    }

    /// [`Self::fixed_slots`] を画素の掛け算に使う形で。
    fn fixed_rows(&self) -> u32 {
        u32::try_from(self.fixed_slots()).unwrap_or(1)
    }

    /// 原本のレコードの数 `records` のときの、本体の行の数（行の並びの行の数から見出しを除く）。
    fn body_lines(&self, records: u64) -> u64 {
        self.projection.as_ref().map_or_else(
            || body_count(self.rows.len(records), self.header_line()),
            crate::query_results::QueryResults::len,
        )
    }

    /// 索引を作り終えていれば、レコードの数。
    fn records(&self) -> Option<u64> {
        match self.index {
            JobState::Finished(summary) => Some(summary.records()),
            JobState::Waiting
            | JobState::Running(_)
            | JobState::CancelRequested(_)
            | JobState::Failed
            | JobState::Cancelled => None,
        }
    }

    /// 窓 `view` の画面。上にタイトルバー、その下に表、下の 1 行に索引の状態、最後に縁の線（ADR 0013）。
    #[must_use]
    pub fn frame(&self, view: WindowView, palette: Palette) -> Frame {
        self.frame_found(
            view,
            palette,
            (None, |text, format| format.surely_unrepresentable(text)),
        )
    }

    /// [`Self::frame`] に、問い `found` に当たる見えているセルと字の印を付けた画面（検索と置換の欄が開いている間・
    /// GitHub Issue #189）。全部の置換の件数を見せている間は、`found` が無くても数えた問いに印を付ける。
    #[must_use]
    pub fn frame_found(
        &self,
        view: WindowView,
        palette: Palette,
        (found, check): (Option<&FindQuery>, CheckEncoding),
    ) -> Frame {
        let commands = self.pane_commands(view, palette, (found, check));
        self.finish_frame(view, palette, commands)
    }

    /// 一つの表の描画命令。隣の表と同じ窓の座標で返す。
    #[must_use]
    pub fn pane_commands(
        &self,
        view: WindowView,
        palette: Palette,
        (found, check): (Option<&FindQuery>, CheckEncoding),
    ) -> Vec<DrawCommand> {
        let client = view.client();
        let (dx, dy) = (client.origin().x(), client.origin().y());
        let found = found.or_else(|| self.replacing.as_ref().map(ReplaceRun::query));
        self.client_commands(view, (palette, found), check)
            .into_iter()
            .map(|command| command.offset(dx, dy))
            .collect()
    }

    /// 表を描き終えた後、操作中の表の題名と確認欄を窓に一度だけ重ねる。
    #[must_use]
    pub fn finish_frame(
        &self,
        view: WindowView,
        palette: Palette,
        mut commands: Vec<DrawCommand>,
    ) -> Frame {
        if view.chrome().title_bar().size().height() != 0 {
            commands.extend(
                ChromePainter::new(view, palette)
                    .in_language(self.language)
                    .with_menu_hovered(self.hovered == Some(HoverTarget::Menu))
                    .title_bar(&self.window_name()),
            );
            commands.extend(ChromePainter::new(view, palette).border());
        }
        if self.closing == CloseState::Asking {
            // 尋ねる画面は窓の真ん中に、表の上に重ねる（位置は窓の左上が原点・押した位置と同じ）。
            commands.extend(
                ClosePrompt::new(view)
                    .in_language(self.language)
                    .paint(palette),
            );
        } else if self.outside.asking() {
            commands.extend(
                ClosePrompt::outside(view, self.outside.rescuable())
                    .in_language(self.language)
                    .paint(palette),
            );
        }
        Frame::new(view.size(), commands)
    }

    /// 中身（大きさ `size`）の命令。左上を原点とする。上に表、下の 1 行に索引の状態。
    fn client_commands(
        &self,
        view: WindowView,
        (palette, found): (Palette, Option<&FindQuery>),
        check: CheckEncoding,
    ) -> Vec<DrawCommand> {
        let resting = view.is_resting();
        let palette = if resting { palette.at_rest() } else { palette };
        let size = view.client().size();
        let content = view.content_metrics();
        let bands = ClientBands::split(size.height(), view, self.detail, self.detail_lines);
        let table_height = bands.table();
        let status_height = bands.status();
        let area = PixelRect::new(
            PixelPoint::new(0, 0),
            PixelSize::new(size.width(), table_height),
        );
        let bars = divided(self.bars_in(area, content), view);
        let marks = (palette, found, self.drop_range(view), resting);
        let mut commands = self.table_commands(bars.body().size(), content, marks);
        commands.extend(self.bar_commands(bars, view, palette));
        commands.extend(self.drop_line(bars, view, palette));
        if bands.detail() > 0 {
            let pane = PixelRect::new(
                PixelPoint::new(0, table_height),
                PixelSize::new(size.width(), bands.detail()),
            );
            commands.extend(self.detail_commands(pane, view, (palette, check)));
        }
        let status_top = table_height.saturating_add(bands.detail());
        let band = PixelRect::new(
            PixelPoint::new(0, status_top),
            PixelSize::new(size.width(), status_height),
        );
        commands.extend(self.status_commands(band, view, palette));
        commands
    }

    /// カーソルのセルの、詳細ペインに出す中身。
    fn detail_content<'a>(&'a self, scratch: &'a mut Option<CellValue>) -> DetailContent<'a> {
        let cursor = self.selection.cursor();
        if let Some(editor) = self.editor.as_ref().filter(|_| self.renaming().is_none()) {
            // 編集中は欄の確定した字（確定前の文字列は入力中の側にだけ出す）。見出しの名前を直している間は、カーソルの
            // セルのまま。
            return DetailContent::Value(editor.field().text());
        }
        let row = cursor
            .body()
            .checked_sub(self.view.first_body())
            .and_then(|index| usize::try_from(index).ok())
            .and_then(|index| self.view.rows().get(index));
        let Some(row) = row else {
            // 索引を作り終えて本体の行が無いと分かっていれば、「見えている範囲の外」でなくそう言う（GitHub Issue #256）。
            return match self.records() {
                Some(records) if body_count(self.rows.len(records), self.file_header()) == 0 => {
                    DetailContent::NoRows
                }
                Some(_) | None if self.projection.as_ref().is_some_and(|view| view.len() == 0) => {
                    DetailContent::NoVisibleRows
                }
                Some(_) | None => DetailContent::OutOfView,
            };
        };
        let cut = self
            .cuts
            .iter()
            .find(|cut| cut.record() == row.line())
            .copied();
        let column = self.source_column(cursor.column());
        let original = if cut.is_none() {
            row.values().get(column)
        } else {
            None
        };
        match self
            .edits
            .shown_edit((row.row(), self.column_id(column)), original, scratch)
        {
            Some(CellValue::Text(value)) => return DetailContent::Value(value),
            Some(CellValue::Absent) => return DetailContent::Missing,
            None => {}
        }
        if let Some(cut) = cut {
            return DetailContent::Cut {
                value: row.values().get(column).unwrap_or(""),
                cut,
            };
        }
        // 窓の行がカーソルの列を持っていなければ（読み直す前）、空の値として見せる（「セルが無い」と取り違えない）。
        if !row.values().holds(column) {
            return DetailContent::Value("");
        }
        row.values()
            .get(column)
            .map_or(DetailContent::Missing, DetailContent::Value)
    }

    /// 見えている行のうち、上限で切り詰めて先頭の部分だけを読んだレコード（読むたびに app が渡す・GitHub Issue #36）。
    /// `show` で行を差し替えると空に戻る。
    pub fn mark_cut(&mut self, cuts: Vec<CutRecord>) {
        self.mark_header_cuts(&cuts);
        if self.selected_rows_are_cut(&cuts) || self.totals == SelectionTotals::Truncated {
            self.totals_cache.invalidate();
        }
        self.cuts = cuts;
    }

    /// 読んだ位置を原本の行IDへ戻し、固定見出しの切り詰め情報を保持する。
    fn mark_header_cuts(&mut self, cuts: &[CutRecord]) {
        for cut in cuts {
            let Some(RowId::Source(record)) = self.rows.row_at(cut.record()) else {
                continue;
            };
            if !self
                .header
                .iter()
                .any(|row| row.row() == RowId::Source(record))
            {
                continue;
            }
            let remembered = CutRecord::new(record, cut.total_bytes());
            if let Some(existing) = self
                .header_cuts
                .iter_mut()
                .find(|stored| stored.record() == record)
            {
                *existing = remembered;
            } else {
                self.header_cuts.push(remembered);
                self.totals_cache.invalidate();
            }
        }
    }

    /// 固定した見出しの原本の行 `row` は、表示上限で切り詰めたか。
    fn header_is_cut(&self, row: RowId) -> bool {
        self.header_cuts
            .iter()
            .any(|cut| RowId::Source(cut.record()) == row)
    }

    /// 詳細ペイン（矩形 `pane`）の命令。字は窓の見え `view` の中身の字の寸法と送り幅で。
    fn detail_commands(
        &self,
        pane: PixelRect,
        view: WindowView,
        (palette, check): (Palette, CheckEncoding),
    ) -> Vec<DrawCommand> {
        let cursor = self.selection.cursor();
        let name = if self.record_editor().is_some() {
            Some(table_text(
                self.language,
                TableWord::Detail(TableDetailWord::OriginalRow),
                &[],
            ))
        } else {
            self.column_name(self.source_column(cursor.column()))
        };
        let shape = self.expected_columns().and_then(|expected| {
            self.view_row(cursor.body())
                .filter(|row| matches!(row.row(), RowId::Source(_)))
                .filter(|row| !self.cuts.iter().any(|cut| cut.record() == row.line()))
                .map(|row| self.edits.kept_width(row.row(), row.cells().len()))
                .filter(|&cells| cells != expected)
                .map(|cells| (cells, expected))
        });
        let place = DetailPlace::new(
            self.original_line(self.line_of(cursor.body())).unwrap_or(0),
            self.source_column(cursor.column()),
            name.as_deref(),
        )
        .with_shape(shape)
        .with_file_lines(
            self.current_record_context()
                .and_then(crate::record_context::RecordContext::file_lines),
        )
        .with_record_preview(self.record_editor().map(|editor| {
            crate::record_preview::RecordPreview::new(
                editor.field().text(),
                self.format.format().dialect(),
                self.expected_columns(),
            )
        }));
        // 詳細ペインで打っている間は、確定前の字も含めた欄の字とカーソルの棒を見せる（GitHub Issue #458）。
        let typing = self
            .editor
            .as_ref()
            .filter(|editor| editor.surface() == EditSurface::Pane)
            .map(|editor| editor.field().display());
        let painter = DetailPainter::new(
            pane,
            view.content_metrics(),
            palette,
            (self.format.format().encoding(), check),
        )
        .in_language(self.language)
        .beside_divider(view.beside_divider().0)
        .with_scroll(self.detail_offset())
        .with_advances(self.advances_for(view.content_metrics()))
        .with_context(self.record_layout(pane, view.content_metrics()));
        match &typing {
            Some((text, caret)) => painter
                .with_caret(Some(*caret))
                .paint(place, DetailContent::Value(text)),
            None => painter.paint(place, self.detail_content(&mut None)),
        }
    }

    /// 閉じなかった引用符のある行の、今の行の並びの位置（索引を作り終えていて、行を消していなければ）。
    fn unclosed_line(&self) -> Option<u64> {
        let JobState::Finished(summary) = self.index else {
            return None;
        };
        self.rows
            .position_of(RowId::Source(summary.unclosed_record()?))
    }

    /// パレット「閉じていない引用符の行へ飛ぶ」（ADR 0018 の決定 2・GitHub Issue #519）。無ければ知らせる。窓は合成ルートが
    /// 渡す（開いた直後は、表がまだ窓を知らない。最初の版は表が覚えた窓を使い、開いてすぐには飛べなかった）。
    pub fn go_to_unclosed_quote(&mut self, window: WindowView) -> DocumentEffect {
        let Some(line) = self.unclosed_line() else {
            self.notice = Some(Notice::Find(FindNotice::NoUnclosedQuote));
            return DocumentEffect::Stay;
        };
        self.apply(Intent::GoTo(GoToTarget::at_record(line)), window)
    }

    /// 状態の行に見せる索引の状態。作り終えていれば、行の数は足し消しの後の行の並びの数（ADR 0027 の決定 1）。
    fn shown_index(&self) -> JobState {
        match self.index {
            JobState::Finished(summary) => JobState::Finished(
                IndexSummary::new(self.rows.len(summary.records()), summary.unclosed_quote())
                    // 行は、今の行の並びの位置で言う（行番号と同じ数え方。消した行なら言わない）。
                    .with_unclosed_record(self.unclosed_line()),
            ),
            other @ (JobState::Waiting
            | JobState::Running(_)
            | JobState::CancelRequested(_)
            | JobState::Failed
            | JobState::Cancelled) => other,
        }
    }

    fn column_verdict(
        &self,
        row: &ViewRow,
        rule: &crate::column_check::ColumnCheck,
        cut: bool,
    ) -> Option<Result<(), nene_ledger_core::cell_fault::CellFault>> {
        if self
            .projection
            .as_ref()
            .is_some_and(|view| view.stale_unique(self.content_revision(), rule))
        {
            return None;
        }
        let mut scratch = None;
        let source = if cut {
            None
        } else {
            row.values().get(rule.column)
        };
        let edited = self.edits.shown_edit(
            (row.row(), self.column_id(rule.column)),
            source,
            &mut scratch,
        );
        rule.current(row, edited, cut)
    }

    fn fault_items(&self) -> Vec<(Option<usize>, String)> {
        use nene_ledger_core::validation_word::ValidationWord;
        let label = |key| String::from(crate::column_check::label(self.language, key));
        let body = self.selection.cursor().body();
        let Some((view, line)) = self
            .projection
            .as_ref()
            .and_then(|view| Some((view, view.original(body)?)))
            .filter(|(view, _)| view.check().is_some())
        else {
            return alloc::vec![(None, label(ValidationWord::NoCheckRow))];
        };
        let row = self.view_row(body);
        let cut = row.is_some_and(|r| self.cuts.iter().any(|cut| cut.record() == r.line()));
        let mut items = Vec::new();
        for rule in view.checks() {
            let column = self.display_column(rule.column);
            let position = cursor_status(self.language, line, column);
            let reason = match row.and_then(|r| self.column_verdict(r, rule, cut)) {
                Some(Ok(())) => continue,
                Some(Err(reason)) => {
                    crate::column_check::ColumnCheck::reason(self.language, Err(reason))
                }
                None => label(ValidationWord::Unchecked),
            };
            items.push((Some(column), format!("{position} · {reason}  ↵")));
        }
        if items.is_empty() {
            items.push((None, label(ValidationWord::Corrected)));
        }
        items
    }

    /// 今の行の列ごとの違反。未取得の列も区別して移動対象にする。
    #[must_use]
    pub fn fault_lines(&self) -> Vec<String> {
        self.fault_items()
            .into_iter()
            .map(|(_, label)| label)
            .collect()
    }

    /// 一覧を出してから判定が変わっていれば移動せず更新する。
    pub fn focus_fault(
        &mut self,
        selected: usize,
        shown: &[String],
        window: WindowView,
    ) -> Option<DocumentEffect> {
        let items = self.fault_items();
        if !items.iter().map(|(_, label)| label).eq(shown) {
            return None;
        }
        let column = items.get(selected)?.0?;
        let to = CellPosition::new(self.selection.cursor().body(), column);
        let page = self.page_rows(window);
        let first = self.move_to(to, SelectionMode::Collapse, (page, window));
        Some(self.go_to(first, page))
    }

    fn check_result(
        &self,
        view: &crate::query_results::QueryResults,
        first: usize,
    ) -> (
        usize,
        Option<Result<(), nene_ledger_core::cell_fault::CellFault>>,
    ) {
        let cursor = self.selection.cursor();
        let Some(row) = self.view_row(cursor.body()) else {
            return (first, None);
        };
        let selected = self.source_column(cursor.column());
        let cut = self.cuts.iter().any(|cut| cut.record() == row.line());
        let mut failure = None;
        let mut missing = false;
        for rule in view.checks() {
            match self.column_verdict(row, rule, cut) {
                Some(Err(reason)) if rule.column == selected => {
                    return (selected, Some(Err(reason)));
                }
                Some(Err(reason)) => {
                    failure.get_or_insert((rule.column, Some(Err(reason))));
                }
                Some(Ok(())) => {}
                None => missing = true,
            }
        }
        failure.unwrap_or((first, (!missing).then_some(Ok(()))))
    }

    fn check_status(
        &self,
        view: &crate::query_results::QueryResults,
        check: &crate::column_check::ColumnCheck,
    ) -> String {
        use core::fmt::Write;
        use nene_ledger_core::validation_word::ValidationWord;
        let word = |key| crate::column_check::label(self.language, key);
        let cursor = self.selection.cursor();
        let mut result = String::new();
        if let Some(line) = view.original(cursor.body()) {
            let (column, current) = self.check_result(view, check.column);
            let position = cursor_status(self.language, line, column);
            result = format!("{position} · ");
            if let Some(value) = current {
                let reason = crate::column_check::ColumnCheck::reason(self.language, value);
                let _ = write!(result, "{reason} · ");
            }
        }
        let hidden = view.hidden_matches();
        let total = view.len().saturating_add(hidden);
        let _ = write!(
            result,
            "{} {}",
            word(ValidationWord::Previous),
            group_digits(total)
        );
        if hidden > 0 {
            let _ = write!(
                result,
                " · {} {}",
                word(ValidationWord::Hidden),
                group_digits(hidden)
            );
        }
        if let Some(tally) = view.tally() {
            let key = if tally.narrowed() {
                ValidationWord::CheckedFiltered
            } else {
                ValidationWord::CheckedAll
            };
            let scope = wording::fill(
                self.language,
                Word::Palette(PaletteWord::Validation(key)),
                &[
                    &group_digits(tally.examined()),
                    &group_digits(tally.passed()),
                    &group_digits(tally.input()),
                ],
            );
            let _ = write!(result, " · {scope}");
        }
        let _ = write!(result, " · F1 :recheck · :faults · Esc");
        result
    }

    /// 状態の行の左の文言。索引の状態 · 読み方 · 列の数 · カーソルの位置（VIEW-13）。
    fn status(&self) -> String {
        if let Some(view) = &self.projection {
            if let Some(check) = view.check() {
                return self.check_status(view, check);
            }
            let count = self.records().map_or_else(
                || format!("{}", view.len()),
                |records| {
                    let total = body_count(self.rows.len(records), self.header_line());
                    format!("{} / {total}", view.len())
                },
            );
            let unreadable = view.unreadable();
            let warning = if unreadable == 0 {
                String::new()
            } else {
                format!("   ·   ⚠ {unreadable}")
            };
            let cursor = self.selection.cursor();
            let position = view
                .original(cursor.body())
                .map_or_else(String::new, |line| {
                    cursor_status(self.language, line, self.source_column(cursor.column()))
                });
            let hidden = view.hidden().count();
            let restore = if hidden > 0 {
                format!("   ·   {hidden} ↶ :show all")
            } else {
                String::new()
            };
            let reset = if view.filtered() {
                "   ·   Esc ↶"
            } else {
                ""
            };
            return format!("⇅  {count}{warning}{restore}{reset}   ·   {position}");
        }
        let cursor = self.selection.cursor();
        format!(
            // 壊れた行の数は行の数のすぐ後ろ（狭い窓で後ろの項目から落としても残す・GitHub Issue #409）。
            "{}{} · {} · {} · {}",
            reading_index_status(
                self.language,
                self.shown_index(),
                self.header_line(),
                self.format.format().dialect().unclosed_quote()
            ),
            self.structure_status(),
            format_status(self.language, self.format),
            width_status(
                self.language,
                self.widths.columns().len(),
                self.expected_columns()
            ),
            cursor_status(
                self.language,
                self.original_line(self.line_of(cursor.body())).unwrap_or(0),
                self.source_column(cursor.column())
            )
        )
    }

    /// 状態の行（帯 `band`）の命令。左に状態の文言、右端に集計かパレットの案内。
    fn status_commands(
        &self,
        band: PixelRect,
        view: WindowView,
        palette: Palette,
    ) -> Vec<DrawCommand> {
        let metrics = view.metrics();
        let (status_top, status_height) = (band.origin().y(), band.size().height());
        let width = band.size().width();
        let spare = status_height.saturating_sub(metrics.line_height());
        let baseline_y = status_top
            .saturating_add(spare / 2)
            .saturating_add(metrics.ascent());
        let switch = ModeSwitch::new(band, metrics);
        let right = self.visible_right(width, metrics);
        let hint_left = width
            .saturating_sub(right_width(&right, metrics))
            .max(switch.end())
            .min(width);
        let hint_width = width.saturating_sub(hint_left);
        let mut commands = status_background(band, metrics, palette);
        switch.paint(
            &mut commands,
            palette,
            (self.vim.enabled, baseline_y, view.is_resting()),
        );
        let mut start = switch.end();
        let mut append = |label, gap| {
            let bounds = (start, hint_left);
            let line = (band, baseline_y, metrics);
            start = status_item(&mut commands, bounds, line, label)
                .saturating_add(metrics.half_width().saturating_mul(gap));
        };
        if let Some(label) = self.pane_label(view, palette) {
            append(label, 1);
        }
        if self.vim.enabled {
            append(self.mode_label(palette), 2);
        }
        let left_width = hint_left
            .saturating_sub(start)
            .saturating_sub(metrics.half_width().saturating_mul(2));
        if left_width > metrics.half_width().saturating_mul(4) {
            let text = fitted_status(
                &self.status(),
                left_width.checked_div(metrics.half_width()).unwrap_or(0),
            );
            status_item(
                &mut commands,
                (start, hint_left.saturating_sub(metrics.half_width())),
                (band, baseline_y, metrics),
                (text, palette.gutter_text()),
            );
        }
        let hint_clip = PixelRect::new(
            PixelPoint::new(hint_left, status_top),
            PixelSize::new(hint_width, status_height),
        );
        commands.push(DrawCommand::Text {
            baseline: PixelPoint::new(hint_left, baseline_y),
            color: self.right_status_color(&right, palette),
            text: right,
            clip: hint_clip,
            role: TextRole::Chrome,
        });
        commands
    }
    fn pane_label(
        &self,
        view: WindowView,
        palette: Palette,
    ) -> Option<(String, nene_ledger_core::color::Color)> {
        if !view.is_pane() {
            return (view.chrome().placement().is_fullscreen() && self.has_unsaved())
                .then(|| (String::from("●"), palette.text()));
        }
        let (active, sync) = view.pane_state();
        let marker = if active { "▶" } else { "▷" };
        let dirty = if self.has_unsaved() { "●" } else { "" };
        let link = if sync { "↕ " } else { "" };
        let name = self
            .title
            .strip_suffix(" — NeNe Ledger")
            .unwrap_or(&self.title);
        let short: String = name.chars().take(16).collect();
        let tail = if short.len() < name.len() { "…" } else { "" };
        let color = if active {
            palette.cursor()
        } else {
            palette.gutter_text()
        };
        Some((format!("{marker}{dirty} {link}{short}{tail}"), color))
    }

    fn right_status_color(&self, right: &str, palette: Palette) -> nene_ledger_core::color::Color {
        // 範囲に列の数が違う行があれば、集計は注意の色（GitHub Issue #329）。
        // 操作の一覧の案内は、見落とされないよう本文の字の色（押せる・GitHub Issue #422）。
        if right.starts_with(ragged_totals(self.language)) {
            palette.danger()
        } else if right == self.palette_hint() {
            palette.text()
        } else {
            palette.gutter_text()
        }
    }

    fn mode_label(&self, palette: Palette) -> (String, nene_ledger_core::color::Color) {
        if self.replacing.is_some() {
            return (String::from("REPLACE"), palette.text());
        }
        let editing = self.editor.is_some();
        let color = if editing {
            palette.success()
        } else {
            palette.text()
        };
        (self.vim.label(editing, self.language), color)
    }

    fn visible_right(&self, width: u32, metrics: GlyphMetrics) -> String {
        let right = self.right_status();
        // 確認欄に同じ案内が出ているときだけ省く。読み飛ばしなどの警告は残す。
        if let Some(run) = &self.replacing
            && self.cover.is_some()
            && matches!(run.counted(), Some((_, 0)))
            && right == replacing_status(self.language, run)
        {
            return String::new();
        }
        if right == self.palette_hint()
            && (width < metrics.half_width().saturating_mul(76)
                || self
                    .projection
                    .as_ref()
                    .and_then(crate::query_results::QueryResults::check)
                    .is_some())
        {
            return String::from("F1");
        }
        right
    }

    fn status_band(&self, window: WindowView) -> PixelRect {
        let client = window.client();
        let bands = ClientBands::split(
            client.size().height(),
            window,
            self.detail,
            self.detail_lines,
        );
        let top = client
            .origin()
            .y()
            .saturating_add(bands.table())
            .saturating_add(bands.detail());
        PixelRect::new(
            PixelPoint::new(client.origin().x(), top),
            PixelSize::new(client.size().width(), bands.status()),
        )
    }

    /// モード名を押すとそのモードを選ぶ。同じ名前の再押下でも反転しない。
    pub fn choose_mode(&mut self, at: PixelPoint, window: WindowView) -> bool {
        let switch = ModeSwitch::new(self.status_band(window), window.metrics());
        let Some(enabled) = switch.target(at) else {
            return false;
        };
        if enabled != self.vim.enabled {
            self.toggle_vim();
        }
        true
    }

    /// 操作案内の描画幅に合わせて押せる範囲を決める。
    #[must_use]
    pub fn palette_hint_hit(&self, at: PixelPoint, window: WindowView) -> bool {
        if self.right_status() != self.palette_hint() {
            return false;
        }
        let band = self.status_band(window);
        let hint = self.visible_right(band.size().width(), window.metrics());
        let right = band.origin().x().saturating_add(band.size().width());
        let left = right
            .saturating_sub(right_width(&hint, window.metrics()))
            .max(ModeSwitch::new(band, window.metrics()).end());
        let top = band.origin().y();
        (left..right).contains(&at.x())
            && (top..top.saturating_add(band.size().height())).contains(&at.y())
    }

    /// 状態の行の右端の文言。ドラッグ中は選んでいる行と列の数（Excel の「5R x 3C」）。一度だけの知らせがあればそれ
    /// （次の操作で消え、集計に戻る・Issue #46）。そうでなければ選んだ範囲の集計（VIEW-14・Excel と同じ右端）、出さなければパレットの案内（気づけるように）。
    fn right_status(&self) -> String {
        if let Some(PointerHold::Cells {
            kind: PressKind::MoveColumns,
            dragging: true,
            ..
        }) = self.hold
        {
            return self.hint_text(TableHintWord::MoveColumns, &[]);
        }
        if let Some(PointerHold::Cells {
            kind: PressKind::MoveRows,
            dragging: true,
            ..
        }) = self.hold
        {
            return self.hint_text(TableHintWord::MoveRows, &[]);
        }
        if self.hold.is_some_and(PointerHold::dragging_cells) {
            let (top, bottom) = (self.selection.top_left(), self.selection.bottom_right());
            let rows = group_digits(
                bottom
                    .body()
                    .min(self.last_body())
                    .saturating_sub(top.body())
                    .saturating_add(1),
            );
            let columns = bottom
                .column()
                .saturating_sub(top.column())
                .saturating_add(1);
            return self.hint_text(TableHintWord::DragSize, &[&rows, &format!("{columns}")]);
        }
        if let Some(notice) = self.notice {
            return self.notice_text(notice);
        }
        // 外からの変更は、読み直すまで言い続ける（次の操作で消えない）。
        if let Some(change) = self.outside.change() {
            return notice_status(self.language, self.stale_notice(change));
        }
        if self.closing == CloseState::AfterSave {
            return self.hint_text(TableHintWord::SaveThenClose, &[]);
        }
        if let Some(kind) = self.writing {
            return saving_status(self.language, self.save_progress, kind);
        }
        if let Some(run) = &self.finding {
            return finding_status(self.language, run.progress());
        }
        if let Some(run) = &self.replacing {
            return replacing_status(self.language, run);
        }
        if let Some(editor) = &self.editor {
            if self.vim.enabled {
                return String::from("Esc  ✓  →  NORMAL");
            }
            let word = match editor.mode() {
                EditMode::Entering => TableHintWord::Entering,
                EditMode::Editing => TableHintWord::Editing,
            };
            return self.hint_text(word, &[]);
        }
        self.selection_status()
    }

    fn calculation_stats(&self) -> Option<SelectionStats> {
        if self.single_selected_column().is_some() && !self.projected() && self.records().is_none()
        {
            return None;
        }
        if let SelectionTotals::Counted(stats) = self.totals {
            Some(stats)
        } else {
            None
        }
    }

    /// 選んだ範囲の計算欄。状態欄が集めた値だけを使い、未完の値は出さない。
    #[must_use]
    pub fn calculation_lines(&self, input: &str) -> Vec<String> {
        use crate::calculation::{Calculation, label};
        use nene_ledger_core::notice_totals_word::NoticeTotalsWord;
        let Some(stats) = self.calculation_stats() else {
            let message = if self.totals == SelectionTotals::Hidden {
                label(self.language, NoticeTotalsWord::ChooseCells, &[])
            } else {
                self.selection_status()
            };
            return alloc::vec![message];
        };
        let scope = if let Some(column) = self.single_selected_column() {
            let (name, visible) = self.totals_column(column);
            let key = if visible {
                NoticeTotalsWord::VisibleRows
            } else {
                NoticeTotalsWord::AllRows
            };
            label(self.language, key, &[&name])
        } else {
            label(self.language, NoticeTotalsWord::Selection, &[])
        };
        Calculation::lines(input, self.language, stats, &scope)
    }

    /// 見せた結果が現在も有効な場合だけ、区切りや式のない値を渡す。
    #[must_use]
    pub fn calculation_value(&self, input: &str, index: usize, shown: &[String]) -> Option<String> {
        let stats = self.calculation_stats()?;
        if shown != self.calculation_lines(input) {
            return None;
        }
        crate::calculation::Calculation::copy(input, stats, index)
    }

    fn totals_column(&self, column: usize) -> (String, bool) {
        let name = self.find_columns_label(&(column..column.saturating_add(1)));
        let label = crate::cell_display::fitted(&crate::cell_display::single_line(&name), 20);
        (
            label,
            self.projected() && self.totals_cache.all_rows_column().is_none(),
        )
    }

    fn selection_status(&self) -> String {
        if let SelectionTotals::Counted(stats) = self.totals
            && let Some(column) = self.single_selected_column()
        {
            // 索引がまだ終わっていないときの見積もりを全行の合計として出さない。
            if !self.projected() && self.records().is_none() {
                return crate::status_line::index_status(
                    self.language,
                    self.index,
                    self.header_line(),
                );
            }
            let (label, visible) = self.totals_column(column);
            return crate::status_line::stats_status(self.language, stats, Some((&label, visible)));
        }
        totals_status(self.language, self.totals).unwrap_or_else(|| self.palette_hint())
    }

    /// 表（大きさ `size`）の命令。表示の最初の列から、選択を付けて描く。
    fn table_commands(
        &self,
        size: PixelSize,
        metrics: GlyphMetrics,
        (palette, found, drop, resting): (Palette, Option<&FindQuery>, Option<Selection>, bool),
    ) -> Vec<DrawCommand> {
        let layout = self.layout(self.first_column, metrics);
        let editing = self.editing_cell();
        let ids = if self.columns.is_whole() {
            Vec::new()
        } else {
            self.table_ids()
        };
        FramePainter::new(&layout, metrics, palette, size)
            .with_ranges(self.ranges())
            .with_cut(self.live_cut())
            .with_drop(drop)
            .at_rest(resting)
            .with_order(&self.order)
            .with_projection(
                self.projection.as_ref(),
                self.content_revision(),
                self.hovered,
            )
            .with_column_ids(&ids)
            .with_edits(&self.edits)
            .with_editing(editing.as_ref())
            .with_advances(self.advances.as_deref())
            .with_renaming(self.renaming())
            .with_found(found)
            .with_found_within(self.find_columns())
            .with_found_rows(self.find_rows())
            .with_expected(self.expected_columns())
            .with_cut_records(&self.cuts)
            .with_row_bands(!self.columns_selected())
            .with_easy(self.vim.easy.as_ref())
            .with_focus(self.focus.motion())
            .paint(self.header(), self.column_numbers().as_ref(), &self.view)
    }

    /// 今の範囲が列全体（本体の頭から終わりまで）か。行の帯を描かない（GitHub Issue #325）。
    fn columns_selected(&self) -> bool {
        self.selection.top_left().body() == 0 && self.selection.bottom_right().body() == TO_END
    }

    /// 索引の完了後、一度だけ原本の検査範囲と見出しを渡す。見出しなしでも引用符とバイトは調べる。
    pub fn structure_scope(&mut self) -> Option<(u64, Option<HeaderRows>, Option<usize>)> {
        if self.structure_check() != StructureCheck::Unasked {
            return None;
        }
        let records = self.records()?;
        let header = self.header_record();
        let expected = self.expected_columns();
        self.structure.set_check(StructureCheck::Counting);
        Some((records, header, expected))
    }

    /// 種類ごとの件数と、全体を検査できなかった行数を受け取る。
    pub fn structure_report(&mut self, rows: StructureCounts) {
        self.structure.set_check(StructureCheck::Counted(rows));
    }

    /// 全種類の件数の合計。同じ行の別の種類は別件と数える（ADR 0038）。
    fn structure_status(&self) -> String {
        let StructureCheck::Counted(counts) = self.structure_check() else {
            return String::new();
        };
        let partial = counts.skipped() > 0 || counts.columns_unknown();
        if counts.total() == 0 && !partial {
            return String::new();
        }
        let word = if partial {
            TableHintWord::StructureProblemsPartial
        } else {
            TableHintWord::StructureProblems
        };
        format!(
            " · {}",
            self.hint_text(word, &[&group_digits(counts.total())])
        )
    }

    /// 原本の検査の状態。未保存の表には元の件数を表示しない。
    #[must_use]
    pub fn structure_check(&self) -> StructureCheck {
        if self.outside.change().is_some() {
            StructureCheck::Stale
        } else if self.has_unsaved() || !self.rows.is_whole() || !self.columns.is_whole() {
            StructureCheck::Edited
        } else {
            self.structure.check()
        }
    }

    /// 裏の検査が中止されたか、原本を読めなかった。
    pub fn structure_failed(&mut self) {
        self.structure.set_check(StructureCheck::Failed);
    }

    /// 一覧で選んだ種類を、先頭から探す。以後の F8 も同じ種類を巡る。
    pub fn select_problem(&mut self, kind: StructureProblem) -> DocumentEffect {
        self.structure.select(kind);
        let effect = self.find_ragged(true);
        let records = self.records().unwrap_or(u64::MAX);
        if effect == DocumentEffect::Find
            && let Some(run) = self.finding.as_mut()
        {
            run.set_pending(FindPass::new(0, records, FindBound::After(None)));
        }
        effect
    }

    fn expected_columns(&self) -> Option<usize> {
        if !self.columns.is_whole()
            || self
                .header
                .first()
                .is_some_and(|row| self.header_is_cut(row.row()))
        {
            return None;
        }
        self.header.first().map(|row| row.cells().len())
    }

    /// まだ使える切り取りの範囲（その後に表が変わっていない）。
    fn live_cut(&self) -> Option<Selection> {
        self.cut
            .as_ref()
            .filter(|mark| mark.is_current(self.history.revision()))
            .map(CutMark::range)
    }

    /// 見出しの行が無い表の、列の番号の行（1 始まり・Issue #48）。見出しの行があれば `None`。
    fn column_numbers(&self) -> Option<ViewRow> {
        if !self.header.is_empty() {
            return None;
        }
        let numbers: Vec<String> = (1..=self.widths.columns().len())
            .map(|number| format!("{number}"))
            .collect();
        Some(ViewRow::new(0, &numbers))
    }
}

/// 行 `rows` の表示の文字列から、今より多い列の幅を決めて `widths` に足す（VIEW-02・今ある列の幅は変えない）。
/// 読んだ行 `rows` の中の、見出しの行 `header`（ファイルが短ければ、ある行だけ）。
/// 枠を押したときのドラッグの種類。Ctrl（範囲を足す押し方）なら写し、そうでなければ動かす。
const fn frame_kind(mode: SelectionMode) -> PressKind {
    match mode {
        SelectionMode::Add => PressKind::CopyCells,
        SelectionMode::Collapse | SelectionMode::Extend => PressKind::MoveCells,
    }
}

/// セル `cell` の上の指が、範囲 `range` の枠の上か。`near` は、指がセルの左・上・右・下の辺に近いか。範囲の縁のセルの外側の
/// 辺と、範囲のすぐ外のセルの範囲の側の辺が枠（EDIT-17・GitHub Issue #498）。
fn on_frame(
    range: Selection,
    cell: CellPosition,
    (left, top, right, bottom): (bool, bool, bool, bool),
) -> bool {
    let (first, last) = (range.top_left(), range.bottom_right());
    let (body, column) = (cell.body(), cell.column());
    let in_rows = (first.body()..=last.body()).contains(&body);
    let in_columns = (first.column()..=last.column()).contains(&column);
    if in_rows && in_columns {
        return (top && body == first.body())
            || (bottom && body == last.body())
            || (left && column == first.column())
            || (right && column == last.column());
    }
    let above = bottom && body.checked_add(1) == Some(first.body());
    let below = top && last.body().checked_add(1) == Some(body);
    let before = right && column.checked_add(1) == Some(first.column());
    let after = left && last.column().checked_add(1) == Some(column);
    (in_columns && (above || below)) || (in_rows && (before || after))
}

/// 列 `columns` の幅を、行 `rows` の値が測った字の送り幅 `advances` で入り切るまで広げる（狭めない・GitHub Issue #528）。
fn widen_measured<I: IntoIterator<Item = usize>>(
    widths: &mut ColumnWidths,
    advances: &CharAdvances,
    (rows, headers): (&[&ViewRow], usize),
    columns: I,
) {
    let half = advances.of('0').max(1);
    for column in columns {
        let needed = rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| {
                let extra = if index < headers { 3 } else { 0 };
                Some(
                    measured_columns(advances, row.cells().get(column)?, half)
                        .saturating_add(extra),
                )
            })
            .max()
            .unwrap_or(0);
        widths.widen_to(column, needed);
    }
}

/// 値 `value` を 1 行にして描くのに要る幅を、半角の幅 `half`（`SUBPIXELS` 分の 1 画素）の何字ぶんかで（切り上げ）。
fn measured_columns(advances: &CharAdvances, value: &str, half: u32) -> u32 {
    let width = single_line(value).chars().fold(0_u32, |sum, character| {
        sum.saturating_add(advances.of(character))
    });
    width.div_ceil(half)
}

/// 式から外した書き直し先の列を飛ばして表の位置に戻す。見本と書き込みで共通。
fn formula_column_index(index: usize, skip: Option<usize>) -> usize {
    if skip.is_some_and(|removed| index >= removed) {
        index.saturating_add(1)
    } else {
        index
    }
}

/// 並び `items` から、`skip` 番目を除いたもの（`None` か範囲の外ならそのまま）。
fn without<T>(mut items: Vec<T>, skip: Option<usize>) -> Vec<T> {
    if let Some(index) = skip.filter(|&index| index < items.len()) {
        items.remove(index);
    }
    items
}

/// Tab と見出しのクリックで同じ列参照を入れる。開いた括弧があれば打ちかけの名前を置き換える。
fn insert_reference(
    text: &str,
    start: Option<usize>,
    index: usize,
    headers: &[String],
) -> Option<String> {
    headers.get(index)?;
    let reference = column_reference(index, headers);
    match start {
        Some(start) => Some(format!("{}{reference}]", text.get(..start)?)),
        None => Some(format!("{text}[{reference}]")),
    }
}

/// 打ちかけの式 `text` の終わりが列の名前の途中なら、その `[` の次の位置と、当たる列（`headers` の番号）。
fn open_candidates(text: &str, headers: &[String]) -> Option<(usize, Vec<usize>)> {
    let start = open_column(text)?;
    Some((start, column_candidates(text.get(start..)?, headers)))
}

/// 最初に読んだ見出しと本文から、原本の列の数・最初のカーソル・表の見えを決める。
fn initial_shape(header: &[ViewRow], rows: Vec<CellRow>) -> (usize, Selection, TableView) {
    let width = rows.iter().map(CellRow::len).max().unwrap_or(0);
    let first = header.first().map_or(0, ViewRow::line);
    let view = TableView::from_records(0, rows, lines_of(header));
    (width, Selection::at(CellPosition::new(first, 0)), view)
}

fn initial_widths(header: &[ViewRow], view: &TableView) -> ColumnWidths {
    let mut widths = ColumnWidths::fit(&[]);
    let shown: Vec<&ViewRow> = header.iter().chain(view.rows()).collect();
    widen_to(&mut widths, &shown);
    widths
}

/// 行 `row` の元の列 `column` のセルを直し始める材料（原本の行・行の同一性・原本の値）。窓の行がその列を持って
/// いなければ（読み直す前）`None`（「セルが無い」と取り違えない・ADR 0033 の決定 1）。
fn editable_cell(row: &ViewRow, column: usize) -> Option<(u64, RowId, Option<String>)> {
    row.values().holds(column).then(|| {
        (
            row.line(),
            row.row(),
            row.values().get(column).map(String::from),
        )
    })
}

fn header_rows_in(header: Option<HeaderRows>, rows: &[CellRow]) -> Vec<ViewRow> {
    header
        .iter()
        .flat_map(|header| header.lines())
        .map_while(|record| {
            let cells = rows.get(usize::try_from(record).ok()?)?;
            Some(ViewRow::from_values(record, cells.clone()))
        })
        .collect()
}

/// 見出しの行 `header`（上から）の、行の並びの位置の範囲。
fn lines_of(header: &[ViewRow]) -> Option<HeaderRows> {
    HeaderRows::new(header.first()?.line(), u64::try_from(header.len()).ok()?)
}

/// 小さい順の列の番号 `columns`（重ならない）を、続く列をまとめた範囲の並びにする。
fn spans_of(columns: &[usize]) -> Vec<Range<usize>> {
    let mut spans: Vec<Range<usize>> = Vec::new();
    for &column in columns {
        match spans.last_mut() {
            Some(last) if last.end == column => last.end = column.saturating_add(1),
            Some(_) | None => spans.push(column..column.saturating_add(1)),
        }
    }
    spans
}

/// 窓の行が一部の列だけを持つなら、その列の範囲（窓の行は 1 回の読みで同じ列を持つ・ADR 0033 の決定 1）を見て、まだ
/// 決めていない列の幅は持っている列だけ決める。持っていない列の仮の幅は、見出しの名前の幅（見出しが無ければ下限）。
fn widen_to(widths: &mut ColumnWidths, rows: &[&ViewRow]) {
    let all = 0..usize::MAX;
    let held = rows
        .iter()
        .find_map(|row| row.values().held_spans())
        .unwrap_or(core::slice::from_ref(&all));
    let header = rows.iter().find(|row| row.values().is_whole());
    widths.widen_held(
        rows,
        (
            |row: &&ViewRow| row.cells().len(),
            |row: &&ViewRow, column| row.cells().get(column),
        ),
        (held, |column| {
            header
                .and_then(|row| row.cells().get(column))
                .map_or(MIN_COLUMN_COLUMNS, display_columns)
        }),
    );
}

/// 列 `column` の左端（行番号の列を除いた画素・`whole` は最初の列からの配置）。
fn column_left(whole: &TableLayout, column: usize) -> u32 {
    let gutter = whole.gutter_width();
    match column.checked_sub(1) {
        Some(previous) => whole
            .column_right(previous)
            .unwrap_or_else(|| whole.table_width())
            .saturating_sub(gutter),
        None => 0,
    }
}

/// 窓の中の位置 `at` を、窓の外にも出うる指の位置にする。
fn pointer_of(at: PixelPoint) -> PointerPoint {
    PointerPoint::new(
        i32::try_from(at.x()).unwrap_or(i32::MAX),
        i32::try_from(at.y()).unwrap_or(i32::MAX),
    )
}

/// 押した所 `press` から `at` が `DRAG_THRESHOLD`（画面の倍率を掛けたもの）を超えて離れたか。
fn is_far(press: PointerPoint, at: PointerPoint, metrics: GlyphMetrics) -> bool {
    let threshold = i64::from(metrics.px(DRAG_THRESHOLD));
    let dx = i64::from(at.x()) - i64::from(press.x());
    let dy = i64::from(at.y()) - i64::from(press.y());
    dx.abs() > threshold || dy.abs() > threshold
}

/// 縁から `distance` 画素出たときの、1 刻みに流す行の数。24 までは 1、72 までは 3、その先は 2^(d/24)。
/// 上限は 1 画面 `page` の 4 分の 1（1 秒に約 5 画面）。
fn rows_per_tick(distance: i64, page: i64) -> i64 {
    let limit = (page / 4).max(3);
    if distance <= 24 {
        1
    } else if distance <= 72 {
        3
    } else {
        let power = u32::try_from((distance / 24).min(30)).unwrap_or(30);
        2_i64.saturating_pow(power).min(limit).max(3)
    }
}

/// 縁から `distance` 画素出たときの、刻み `ticks` で流す列の数。48 までは 2 刻みに 1 列、その先は 1 刻みに 1 列。
fn columns_per_tick(distance: i64, ticks: u64) -> i64 {
    i64::from(distance > 48 || ticks.is_multiple_of(2))
}

/// 溝の `side` 側を押し続けて、つまみが指の位置 `along` を越えたか（行き過ぎない）。
fn passed(scrollbar: ScrollBar, side: TrackSide, along: i64) -> bool {
    let (offset, length) = scrollbar.thumb();
    match side {
        TrackSide::Before => along >= i64::from(offset),
        TrackSide::After => along < i64::from(offset) + i64::from(length),
    }
}

/// 表の語 `word` を、言語 `language` の型紙に引数 `arguments` を埋めて文にする。
fn table_text(language: Language, word: TableWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Table(word), arguments)
}

/// 探している間の状態の行。進み具合が分かれば割合と、やめ方を添える。
fn finding_status(language: Language, progress: Option<(u64, u64)>) -> String {
    match progress {
        Some((done, total)) if total > 0 && total < u64::MAX => {
            let percent = u128::from(done).saturating_mul(100) / u128::from(total);
            table_text(
                language,
                TableWord::Find(TableFindWord::FindingPercent),
                &[&format!("{}", percent.min(99))],
            )
        }
        Some(_) | None => table_text(language, TableWord::Find(TableFindWord::Finding), &[]),
    }
}

/// 全部の置換の状態の行。数えている間は進み具合、数え終えたら件数と決め方。
fn replacing_status(language: Language, run: &ReplaceRun) -> String {
    let replace =
        |word, arguments: &[&str]| table_text(language, TableWord::Replace(word), arguments);
    if let Some((changes, skipped)) = run.counted() {
        let cells = group_digits(u64::try_from(changes.len()).unwrap_or(u64::MAX));
        let skipped = skipped_note(language, *skipped);
        return replace(TableReplaceWord::StatusReady, &[&cells, &skipped]);
    }
    match run.progress() {
        Some((done, total)) if total > 0 && total < u64::MAX => {
            let percent = u128::from(done).saturating_mul(100) / u128::from(total);
            replace(
                TableReplaceWord::StatusCountingPercent,
                &[&format!("{}", percent.min(99))],
            )
        }
        Some(_) | None => replace(TableReplaceWord::StatusCounting, &[]),
    }
}

/// 保存の途中の状態の行。進み具合が分かれば割合（書き終える前は 99% で止める）と、やめ方を添える。
fn saving_status(language: Language, progress: Option<(u64, u64)>, kind: WriteKind) -> String {
    let hint = |word, arguments: &[&str]| table_text(language, TableWord::Hint(word), arguments);
    match progress {
        // 書き出しは、書く前に表せない字を調べる間は 1 バイトも書かない（割合を出さない）。
        Some((written, total)) if total > 0 && (written > 0 || kind == WriteKind::Save) => {
            let percent = format!("{}", (written.saturating_mul(100) / total).min(99));
            let word = match kind {
                WriteKind::Export => TableHintWord::ExportingPercent,
                WriteKind::Save => TableHintWord::SavingPercent,
            };
            hint(word, &[&percent])
        }
        Some(_) | None => hint(
            match kind {
                WriteKind::Export => TableHintWord::Exporting,
                WriteKind::Save => TableHintWord::Saving,
            },
            &[],
        ),
    }
}

/// 選択を畳んで `step` の向きへ動く意図（編集していないときの Enter・Tab）。
const fn plain_move(step: CursorStep) -> Intent {
    Intent::Move {
        step,
        mode: SelectionMode::Collapse,
    }
}

/// 検索の 1 回分（`run`）で、行の並びの位置 `at` の行のどの列を照らすか（始めたセルは位置 `line`・列 `column`、表の幅
/// `width`）。前へ探す最初の回は始めたセルより後ろ、反対の端から続ける回は始めたセルまで（後ろへ探すときは逆）。
fn find_columns(
    run: &FindRun,
    (at, line): (u64, u64),
    (column, width): (usize, usize),
) -> Range<usize> {
    let after = column.saturating_add(1).min(width);
    match (run.forward(), run.wrapped(), at.cmp(&line)) {
        (true, false, Ordering::Greater)
        | (true, true, Ordering::Less)
        | (false, false, Ordering::Less)
        | (false, true, Ordering::Greater) => 0..width,
        (true, false, Ordering::Equal) => after..width,
        (true, true, Ordering::Equal) => 0..after,
        (false, false, Ordering::Equal) => 0..column.min(width),
        (false, true, Ordering::Equal) => column.min(width)..width,
        (true, false, Ordering::Less)
        | (true, true, Ordering::Greater)
        | (false, false, Ordering::Greater)
        | (false, true, Ordering::Less) => 0..0,
    }
}

/// 表を変える意図か（保存の途中は受けない・SAVE-02）。
fn changes_the_table(intent: Intent) -> bool {
    matches!(
        intent,
        Intent::Type(_)
            | Intent::Edit(_)
            | Intent::Delete
            | Intent::BreakLine
            | Intent::FillSelection
            | Intent::Save
            | Intent::SaveAs
            | Intent::Root(_)
            | Intent::Paste
            | Intent::Undo
            | Intent::Redo
            | Intent::InsertRows(_)
            | Intent::RemoveRows
            | Intent::InsertColumns(_)
            | Intent::RemoveColumns
            | Intent::InsertHere
            | Intent::InsertAfterHere
            | Intent::RemoveHere
            | Intent::TrimExtraCells
    )
}

/// 読み取り専用の間は止める、表の値・行・列を変える意図（EDIT-13・GitHub Issue #238）。名前を付けて保存と新しい表は
/// 止めない（今の表を変えない）。見る・選ぶ・動く・コピー・検索・表示だけの列の入れ替えと固定も止めない。
const fn changes_when_writable(intent: Intent) -> bool {
    matches!(
        intent,
        Intent::Type(_)
            | Intent::Edit(_)
            | Intent::Delete
            | Intent::BreakLine
            | Intent::FillSelection
            | Intent::Save
            | Intent::Paste
            | Intent::Cut
            | Intent::ReplaceAll
            | Intent::Undo
            | Intent::Redo
            | Intent::InsertRows(_)
            | Intent::RemoveRows
            | Intent::InsertColumns(_)
            | Intent::RemoveColumns
            | Intent::InsertHere
            | Intent::InsertAfterHere
            | Intent::RemoveHere
            | Intent::TrimExtraCells
    )
}

/// 意図 `intent` の後も切り取りの枠を残すか（見るだけ・選ぶだけ・動くだけの意図）。表の値・並び・列の見せる順を変える
/// 意図・Esc・別のコピーと切り取り・直し始めは消す（ADR 0029 の決定 5）。
const fn keeps_cut(intent: Intent) -> bool {
    match intent {
        Intent::Scroll(_)
        | Intent::Move { .. }
        | Intent::Point { .. }
        | Intent::Drag { .. }
        | Intent::Release
        | Intent::GoTo(_)
        | Intent::OpenGoTo
        | Intent::SelectAll
        | Intent::SelectRows
        | Intent::SelectColumns
        | Intent::ResetWidths
        | Intent::FreezeColumns
        | Intent::UnfreezeColumns
        | Intent::Detail(DetailKey::Toggle | DetailKey::SwitchTyping)
        | Intent::Vim(_)
        | Intent::ToggleReadOnly
        | Intent::Theme(_)
        | Intent::Zoom(_)
        | Intent::OpenPalette
        | Intent::Confirm
        | Intent::Advance(_)
        | Intent::Root(_)
        | Intent::Paste
        | Intent::OpenFind { .. }
        | Intent::FindAgain { .. }
        | Intent::FindToggle(_)
        | Intent::ReplaceAll => true,
        Intent::Copy
        | Intent::Cut
        | Intent::Cancel
        | Intent::Type(_)
        | Intent::Erase
        | Intent::Edit(_)
        | Intent::Delete
        | Intent::BreakLine
        | Intent::FillSelection
        | Intent::DoubleClick { .. }
        | Intent::MoveColumns(_)
        | Intent::ResetColumns
        | Intent::Save
        | Intent::SaveAs
        | Intent::Undo
        | Intent::Redo
        | Intent::InsertRows(_)
        | Intent::RemoveRows
        | Intent::InsertColumns(_)
        | Intent::RemoveColumns
        | Intent::InsertHere
        | Intent::InsertAfterHere
        | Intent::RemoveHere
        | Intent::TrimExtraCells => false,
    }
}

/// 行/列だけの移動は、セル数0ではなく移した軸の数で知らせる。
fn batch_history_notice(steps: &[&EditStep], cells: usize, redo: bool) -> Notice {
    if let Some(count) = replaced_row_count(steps) {
        return Notice::Rows(if redo {
            RowsNotice::Redone(count)
        } else {
            RowsNotice::Undone(count)
        });
    }
    if let Some(count) = moved_column_count(steps) {
        return Notice::Columns(if redo {
            ColumnsNotice::Redone(count)
        } else {
            ColumnsNotice::Undone(count)
        });
    }
    if redo {
        Notice::Redone(cells)
    } else {
        Notice::Undone(cells)
    }
}

/// 行の入れ替えは移動数、残す行だけを戻した場合は削除数。
fn replaced_row_count(steps: &[&EditStep]) -> Option<u64> {
    let (added, removed) = steps
        .iter()
        .try_fold((0_u64, 0_u64), |(added, removed), step| {
            let change = step.row_change()?;
            Some(match change {
                RowChange::Inserted { .. } => (added.saturating_add(change.count()), removed),
                RowChange::Removed { .. } => (added, removed.saturating_add(change.count())),
            })
        })?;
    if added > 0 && added < removed {
        return removed.checked_sub(added);
    }
    (added > 0 && added == removed).then_some(added)
}

/// 移動を表す列だけの束なら、削除と挿入が同じ正の列数になる。
fn moved_column_count(steps: &[&EditStep]) -> Option<usize> {
    let (added, removed) =
        steps
            .iter()
            .try_fold((0_usize, 0_usize), |(added, removed), step| {
                let change = step.column_change()?;
                Some(if change.adds() {
                    (added.saturating_add(change.count()), removed)
                } else {
                    (added, removed.saturating_add(change.count()))
                })
            })?;
    (added > 0 && added == removed).then_some(added)
}

/// 束を開いた手の並び（束の中の束も開く）。
fn flattened(steps: &[EditStep]) -> Vec<&EditStep> {
    steps
        .iter()
        .flat_map(|step| match step {
            EditStep::Batch(inner) => flattened(inner),
            EditStep::Transform(_)
            | EditStep::Cells(_)
            | EditStep::Rows(_)
            | EditStep::Columns(_)
            | EditStep::Patch(_) => {
                vec![step]
            }
        })
        .collect()
}

/// 矩形 `rect` が点 `at` を含むか（右と下の端は含まない）。
fn contains_point(rect: PixelRect, at: PixelPoint) -> bool {
    let (left, top) = (rect.origin().x(), rect.origin().y());
    (left..left.saturating_add(rect.size().width())).contains(&at.x())
        && (top..top.saturating_add(rect.size().height())).contains(&at.y())
}

/// 窓 `window` の点 `at` が、タイトルバーの左端の「≡ 操作」の上か（GitHub Issue #446・#448）。
fn view_menu_hit(window: WindowView, at: Option<PixelPoint>) -> bool {
    let menu = window.chrome().menu();
    let (left, top) = (menu.origin().x(), menu.origin().y());
    at.is_some_and(|at| {
        (left..left.saturating_add(menu.size().width())).contains(&at.x())
            && (top..top.saturating_add(menu.size().height())).contains(&at.y())
    })
}

fn status_background(band: PixelRect, metrics: GlyphMetrics, palette: Palette) -> Vec<DrawCommand> {
    vec![
        DrawCommand::Fill {
            rect: band,
            color: palette.gutter(),
        },
        DrawCommand::Fill {
            rect: PixelRect::new(
                band.origin(),
                PixelSize::new(
                    band.size().width(),
                    metrics.px(GRID_LINE).min(band.size().height()),
                ),
            ),
            color: palette.grid(),
        },
    ]
}

fn status_item(
    commands: &mut Vec<DrawCommand>,
    (start, end): (u32, u32),
    (band, baseline, metrics): (PixelRect, u32, GlyphMetrics),
    (text, color): (String, nene_ledger_core::color::Color),
) -> u32 {
    let x = start.saturating_add(metrics.half_width());
    let next = x.saturating_add(display_columns(&text).saturating_mul(metrics.half_width()));
    commands.push(DrawCommand::Text {
        baseline: PixelPoint::new(x, baseline),
        text,
        color,
        clip: PixelRect::new(
            PixelPoint::new(start, band.origin().y()),
            PixelSize::new(end.saturating_sub(start), band.size().height()),
        ),
        role: TextRole::Chrome,
    });
    next.min(end)
}

/// 状態の行の右端の文言 `text` の幅（左右に半角 1 字ずつの余白）。
fn right_width(text: &str, metrics: GlyphMetrics) -> u32 {
    display_columns(text)
        .saturating_mul(metrics.half_width())
        .saturating_add(metrics.half_width().saturating_mul(2))
}

/// 状態の行の左の文言 `status`（` · ` で区切った項目）を、表示の桁 `columns` に収める。収まらなければ後ろの項目から
/// 落として ` · …` を付ける（字の途中で切らない・GitHub Issue #409）。最初の項目も収まらなければそのまま（描く側が切る）。
fn fitted_status(status: &str, columns: u32) -> String {
    if display_columns(status) <= columns {
        return String::from(status);
    }
    let parts: Vec<&str> = status.split(" · ").collect();
    (1..parts.len())
        .rev()
        .filter_map(|kept| parts.get(..kept))
        .map(|kept| format!("{} · …", kept.join(" · ")))
        .find(|shown| display_columns(shown) <= columns)
        .unwrap_or_else(|| String::from(status))
}

/// 並べ替えていない行と列の並び（開いたときの、未保存かの基準・ADR 0028 の決定 2）。
fn whole_orders() -> (Vec<OrderRun>, Vec<OrderRun>) {
    (
        RowOrder::whole().runs().to_vec(),
        ColumnOrder::whole().runs().to_vec(),
    )
}

/// つまみと 2 つの表の区切りの間（100% の画素・GitHub #1436）。
const DIVIDER_GAP: u32 = 4;

/// 表の右の端が区切りに接していれば、横のバーを少し手前で止める。
fn divided(bars: Scrollbars, view: WindowView) -> Scrollbars {
    if view.beside_divider().1 {
        bars.short_of_divider(DIVIDER_GAP)
    } else {
        bars
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_bands::DETAIL_PADDING;
    use crate::cursor_step::CursorStep;
    use crate::index_summary::IndexSummary;
    use crate::scroll::Scroll;
    use crate::selection_mode::SelectionMode;
    use alloc::collections::BTreeMap;
    use core::ops::ControlFlow;
    use nene_ledger_core::char_advances::SUBPIXELS;
    use nene_ledger_core::chrome_button::ChromeButton;
    use nene_ledger_core::color::Color;
    use nene_ledger_core::split_kind::SplitKind;
    use nene_ledger_core::text_caret::TextCaret;
    use nene_ledger_core::window_placement::WindowPlacement;

    /// 状態の行の右端の案内の、日本語の文（移す前と 1 字も変わらない）。
    const PALETTE_HINT: &str = "F1 · Ctrl+Shift+P で操作の一覧";

    /// 試しの配色（表の先頭のライト `neutral-light` を導いたもの）。
    fn palette() -> Palette {
        crate::theme_state::ThemeState::at(1).palette()
    }

    /// 索引の知らせが無い間の、1 列の表の状態の行。
    /// 詳細ペインを閉じた画面（表と状態の行だけの位置を確かめるテスト）。
    fn closed(mut document: Document) -> Document {
        document.detail = DetailPane::Closed;
        document
    }

    /// UTF-8・カンマ区切り・LF の読み方。
    fn summary() -> FormatSummary {
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::line_ending::LineEnding;
        use nene_ledger_core::line_ending_counts::LineEndingCounts;
        use nene_ledger_core::text_encoding::TextEncoding;
        use nene_ledger_core::text_format::TextFormat;
        let format = TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180());
        FormatSummary::new(
            format,
            LineEndingCounts::tally([LineEnding::Lf].into_iter()),
        )
    }

    fn view(width: u32, height: u32, placement: WindowPlacement) -> WindowView {
        view_over(width, height, placement, None)
    }

    fn view_over(
        width: u32,
        height: u32,
        placement: WindowPlacement,
        hovered: Option<ChromeButton>,
    ) -> WindowView {
        WindowView::new(
            PixelSize::new(width, height),
            GlyphMetrics::new(8, 16, 12),
            placement,
            hovered,
        )
    }

    use nene_ledger_core::find_options::FindOptions;

    fn normal() -> WindowView {
        view(400, 300, WindowPlacement::Normal)
    }

    fn document() -> Document {
        let rows: Vec<Vec<String>> = vec![vec![String::from("a")]];
        closed(Document::open(
            String::from("a.csv — NeNe Ledger"),
            summary(),
            None,
            cell_rows(&rows),
        ))
    }

    /// 文字 `wanted` を書く命令の基準線と切り取りの矩形。
    fn text_at(frame: &Frame, wanted: &str) -> (PixelPoint, PixelRect) {
        frame
            .commands()
            .iter()
            .find_map(|command| match command {
                DrawCommand::Text {
                    text,
                    baseline,
                    clip,
                    ..
                } if text == wanted => Some((*baseline, *clip)),
                DrawCommand::Text { .. }
                | DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .unwrap_or_else(|| panic!("{wanted} を書く命令が無い"))
    }

    /// 色 `wanted` で塗る矩形。
    fn fills(frame: &Frame, wanted: Color) -> Vec<PixelRect> {
        frame
            .commands()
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

    /// 線の命令の色。
    fn line_colors(frame: &Frame) -> Vec<Color> {
        frame
            .commands()
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Line { color, .. } => Some(*color),
                DrawCommand::Fill { .. }
                | DrawCommand::Text { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect()
    }

    #[test]
    fn the_status_line_sits_at_the_bottom_of_the_client() {
        let mut document = document();
        document.report(JobReport::Finished(IndexSummary::new(1, None)));
        assert_eq!(
            document.index(),
            JobState::Finished(IndexSummary::new(1, None))
        );
        let frame = document.frame(normal(), palette());
        // 中身は (1, 28) から 398 × 271。状態の行の高さは表の行と同じ 25 で、中身の下に寄せる。
        let (baseline, clip) = text_at(
            &frame,
            &fitted_status(
                "1 行 · UTF-8 · カンマ区切り · LF · 1 列 · 1 行目 · 1 列目",
                30,
            ),
        );
        // 幅 398 のときは左の切り替え 104 と右の F1 32 の間に状態を収める。
        assert_eq!(
            clip,
            PixelRect::new(PixelPoint::new(105, 274), PixelSize::new(254, 25))
        );
        assert_eq!(baseline, PixelPoint::new(113, 290));
        let (hint, hint_clip) = text_at(&frame, "F1");
        assert_eq!(hint, PixelPoint::new(367, 290));
        assert_eq!(hint_clip.size(), PixelSize::new(32, 25));
        assert!(document.palette_hint_hit(PixelPoint::new(368, 284), normal()));
        assert!(!document.palette_hint_hit(PixelPoint::new(366, 284), normal()));
        assert!(!document.palette_hint_hit(PixelPoint::new(368, 200), normal()));
        assert_eq!(document.view().rows().len(), 1);
    }

    #[test]
    fn mode_switch_targets_match_the_drawn_labels() {
        let mut document = document();
        let frame = document.frame(normal(), palette());
        let (basic, _) = text_at(&frame, "Basic");
        let (vim, _) = text_at(&frame, "Vim");
        assert!(!document.choose_mode(PixelPoint::new(vim.x(), 200), normal()));
        assert!(document.choose_mode(vim, normal()));
        assert!(document.vim_normal());
        assert!(document.choose_mode(vim, normal()));
        assert!(document.vim_normal());
        text_at(&document.frame(normal(), palette()), "NORMAL 移動");
        assert!(document.choose_mode(basic, normal()));
        assert!(!document.vim_normal());
    }

    #[test]
    fn the_table_starts_below_the_title_bar() {
        let frame = document().frame(normal(), palette());
        // 最初の命令は中身の背景。タイトルバー 28 の下・左の縁の線 1 の右から。
        let Some(DrawCommand::Fill { rect, color }) = frame.commands().first() else {
            panic!("最初は中身の背景");
        };
        assert_eq!(*color, palette().background());
        assert_eq!(rect.origin(), PixelPoint::new(1, 28));
        // 見出しの行が無いので、上に列の番号の行（高さ 25）があり、その下に本体の最初の行。
        let (_, number) = text_at(&frame, "1");
        assert_eq!(number.origin().y(), 28);
        let (_, cell) = text_at(&frame, "a");
        assert_eq!(cell.origin().y(), 28 + 25);
    }

    #[test]
    fn restoring_a_pane_keeps_the_shared_edit_and_undo_history() {
        let mut table = editable();
        let first = table.pane_position();
        typed(&mut table, "13");
        table.apply(Intent::Confirm, normal());
        let second = table.pane_position();
        assert_ne!(first, second);
        assert_eq!(table.restore_pane(first, normal()), 0);
        assert_eq!(table.selection().cursor(), CellPosition::new(0, 0));
        text_at(&table.frame(normal(), palette()), "13");
        table.apply(Intent::Undo, normal());
        assert_eq!(table.restore_pane(second, normal()), 0);
        assert_eq!(table.selection().cursor(), CellPosition::new(1, 0));
        assert!(!table.has_unsaved());
    }

    #[test]
    fn fullscreen_preserves_headers_and_marks_unsaved_edits_below_the_grid() {
        let hidden = view(800, 600, WindowPlacement::Fullscreen);
        let shown = view(800, 600, WindowPlacement::FullscreenOverlay);
        let mut table = editable();
        let clean = table.frame(hidden, palette());
        assert!(!clean.commands().iter().any(
            |c| matches!(c, DrawCommand::Text { text, .. } if text == "●" || text == "≡ 操作")
        ));
        typed(&mut table, "13");
        table.apply(Intent::Confirm, hidden);
        let frame = table.frame(hidden, palette());
        let overlay = table.frame(shown, palette());
        assert_eq!(text_at(&frame, "1").1.origin().y(), 0);
        assert_eq!(text_at(&frame, "13"), text_at(&overlay, "13"));
        let mark = text_at(&frame, "●");
        assert!(mark.0.y() > 550);
        assert_eq!(mark, text_at(&overlay, "●"));
        text_at(&overlay, "● e.csv — NeNe Ledger");
        text_at(&overlay, "≡ 操作");
    }

    #[test]
    fn the_title_bar_has_the_title_and_three_buttons() {
        let frame = document().frame(normal(), palette());
        // タイトルバーの色の塗りは、タイトルバー（高さ 28）が 1 つと、状態の行で選んでいない Vim のボタンの 2 つ。
        let bars = fills(&frame, palette().title_bar());
        assert_eq!(bars.len(), 3);
        assert_eq!(
            bars.iter().filter(|bar| bar.size().height() == 28).count(),
            1
        );
        let (baseline, clip) = text_at(&frame, "a.csv — NeNe Ledger");
        // 左端に「≡ 操作」（半角 9 桁＝72・字は左から半角 1.5 字）。題名はその右から半角 1.5 字。縦は 28 の余り 12 の
        // 半分 6 ＋ ascent 12。ボタン 3 つ（42 × 3）と右の縁の線の左で切る（GitHub Issue #446）。
        let (menu, menu_clip) = text_at(&frame, "≡ 操作");
        assert_eq!(menu, PixelPoint::new(12, 6 + 12));
        assert_eq!(menu_clip.size(), PixelSize::new(72, 28));
        assert_eq!(baseline, PixelPoint::new(72 + 12, 6 + 12));
        assert_eq!(clip.size(), PixelSize::new(400 - 1 - 126 - 72, 28));
        // 印の線は最小化 1・最大化 4・閉じる 2。指が乗っていないので背景を塗らない。
        assert_eq!(line_colors(&frame), vec![palette().title_text(); 7]);
        assert!(fills(&frame, palette().button_hover()).is_empty());
        assert!(fills(&frame, palette().close_hover()).is_empty());
    }

    /// 指が「≡ 操作」に乗れば、ほかのボタンと同じ色で背景を塗り、離れれば塗らない。変わったときだけ描き直す
    /// （GitHub Issue #448）。
    #[test]
    fn hovering_the_menu_highlights_it() {
        let mut document = document();
        let menu = normal().chrome().menu();
        assert!(
            fills(
                &document.frame(normal(), palette()),
                palette().button_hover()
            )
            .is_empty()
        );
        assert!(document.hover(Some(PixelPoint::new(10, 10)), normal()));
        assert_eq!(
            fills(
                &document.frame(normal(), palette()),
                palette().button_hover()
            ),
            vec![menu]
        );
        assert!(!document.hover(Some(PixelPoint::new(20, 12)), normal()));
        assert!(document.hover(Some(PixelPoint::new(200, 12)), normal()));
        assert!(
            fills(
                &document.frame(normal(), palette()),
                palette().button_hover()
            )
            .is_empty()
        );
        assert!(document.hover(Some(PixelPoint::new(10, 10)), normal()));
        assert!(document.hover(None, normal()));
    }

    #[test]
    fn the_border_is_drawn_last() {
        let frame = document().frame(normal(), palette());
        assert_eq!(fills(&frame, palette().border()).len(), 4);
        assert!(matches!(
            frame.commands().last(),
            Some(DrawCommand::Fill { color, .. }) if *color == palette().border()
        ));
    }

    #[test]
    fn a_hovered_close_button_turns_red() {
        let over_close = view_over(400, 300, WindowPlacement::Normal, Some(ChromeButton::Close));
        let frame = document().frame(over_close, palette());
        let close = over_close.chrome().button(ChromeButton::Close);
        assert_eq!(fills(&frame, palette().close_hover()), vec![close]);
        let colors = line_colors(&frame);
        assert_eq!(
            colors.get(5..),
            Some(&[palette().close_hover_text(); 2][..])
        );
        assert_eq!(over_close.hovered(), Some(ChromeButton::Close));
    }

    #[test]
    fn another_hovered_button_is_highlighted() {
        let over_minimize = view_over(
            400,
            300,
            WindowPlacement::Normal,
            Some(ChromeButton::Minimize),
        );
        let frame = document().frame(over_minimize, palette());
        assert_eq!(fills(&frame, palette().button_hover()).len(), 1);
        assert_eq!(line_colors(&frame), vec![palette().title_text(); 7]);
    }

    #[test]
    fn a_maximized_window_has_no_border_and_a_restore_icon() {
        let frame = document().frame(view(400, 300, WindowPlacement::Maximized), palette());
        assert!(fills(&frame, palette().border()).is_empty());
        // 元に戻すの印は前の四角 4 本と後ろの 2 本。
        assert_eq!(line_colors(&frame).len(), 1 + 6 + 2);
        // 状態の行は窓の左端から（縁の線が無い）。左に Basic / Vim の切り替え（幅 104）があり、文はその右で、収まらない分を
        // 「…」で切る。
        let (_, switch) = text_at(&frame, "Basic");
        assert_eq!(switch.origin().x(), 8);
        let (_, clip) = text_at(&frame, "索引を作る準備をしています · …");
        assert_eq!(clip.origin(), PixelPoint::new(104, 275));
    }

    #[test]
    fn a_page_excludes_the_title_bar_and_the_border() {
        // 高さ 303: 中身は 303 − 28 − 1 = 274、状態の行 25 と列の番号の行 25 を除いて 224 に高さ 25 の行が 8 行。
        // 最大化すると縁の線が無く 225 で 9 行。
        assert_eq!(
            document().page_rows(view(400, 303, WindowPlacement::Normal)),
            8
        );
        assert_eq!(
            document().page_rows(view(400, 303, WindowPlacement::Maximized)),
            9
        );
        assert_eq!(
            document().page_rows(view(400, 10, WindowPlacement::Normal)),
            1
        );
    }

    fn moving(step: CursorStep) -> Intent {
        Intent::Move {
            step,
            mode: SelectionMode::Collapse,
        }
    }

    #[test]
    fn scrolling_uses_the_record_count_once_the_index_is_finished() {
        let mut document = document();
        let window = view(400, 303, WindowPlacement::Normal);
        // 行の数が分からない間は末尾へ行けない。下へは止めない（1 画面は 8 行）。
        assert_eq!(
            document.apply(moving(CursorStep::Bottom), window),
            DocumentEffect::Stay
        );
        assert_eq!(
            document.apply(Intent::Scroll(Scroll::Down { rows: 9 }), window),
            DocumentEffect::Read { first_body: 9 }
        );
        document.report(JobReport::Finished(IndexSummary::new(100, None)));
        // 末尾の行へカーソルを動かし、最後の画面が埋まる所まで表示を動かす。
        assert_eq!(
            document.apply(moving(CursorStep::Bottom), window),
            DocumentEffect::Read { first_body: 92 }
        );
        assert_eq!(document.selection().cursor(), CellPosition::new(99, 0));
        let rows: Vec<Vec<String>> = vec![vec![String::from("b")]];
        document.show(92, cell_rows(&rows));
        assert_eq!(document.view().first_body(), 92);
        assert_eq!(
            document.apply(Intent::Scroll(Scroll::Down { rows: 1 }), window),
            DocumentEffect::Stay
        );
    }

    #[test]
    fn a_tiny_window_gives_the_title_bar_all_it_has() {
        let frame = document().frame(view(100, 10, WindowPlacement::Normal), palette());
        // タイトルバーが窓の高さ 10 を全部取り、中身の高さは 0（状態の行の文は入る幅が無く、右端の「F1」だけが残る）。
        let (_, clip) = text_at(&frame, "F1");
        assert_eq!((clip.origin().y(), clip.size().height()), (10, 0));
        // タイトルバーの色の塗りは、状態の行の Vim のボタン（高さ 0）とタイトルバー。
        let bars = fills(&frame, palette().title_bar());
        assert_eq!(bars.iter().map(|bar| bar.size().height()).max(), Some(10));
    }

    fn table(cells: &[&[&str]]) -> Vec<CellRow> {
        cells.iter().map(|row| CellRow::new(row)).collect()
    }

    /// セルごとの文字列の行を、窓の行の形にする。
    fn cell_rows(rows: &[Vec<String>]) -> Vec<CellRow> {
        rows.iter().map(|row| CellRow::new(row)).collect()
    }

    fn headed() -> Document {
        let rows = table(&[&["id", "name"], &["1", "a"], &["2", "b"]]);
        closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ))
    }

    #[test]
    fn the_header_is_frozen_and_left_out_of_the_body() {
        let document = headed();
        assert_eq!(document.header().first().map(ViewRow::line), Some(0));
        let records: Vec<u64> = document.view().rows().iter().map(ViewRow::line).collect();
        assert_eq!(records, vec![1, 2]);
        let frame = document.frame(normal(), palette());
        // 見出しは表の最初の行（タイトルバー 28 の下）、本体の最初の行はその下（行の高さ 25）。
        let (_, id) = text_at(&frame, "id");
        let (_, first) = text_at(&frame, "a");
        assert_eq!(id.origin().y(), 28);
        assert_eq!(first.origin().y(), 28 + 25);
        assert_eq!(document.line_of(0), 1);
    }

    #[test]
    fn a_header_beyond_the_rows_is_dropped() {
        let rows = table(&[&["only"]]);
        let document = Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(3)),
            rows.clone(),
        );
        assert!(document.header().is_empty());
        assert_eq!(document.view().rows().len(), 1);
    }

    /// 前書き 1 行（レコード 0）と 2 行の見出し（レコード 1・2）の表（ADR 0034）。
    fn two_header_rows() -> (Document, Vec<CellRow>) {
        with_two_headers(5)
    }

    fn with_two_headers(count: u64) -> (Document, Vec<CellRow>) {
        let rows = table(&[
            &["note"],
            &["id", "n"],
            &["", "円"],
            &["1", "10"],
            &["2", "20"],
        ]);
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            HeaderRows::new(1, 2),
            rows.clone(),
        ));
        document.report(JobReport::Finished(IndexSummary::new(count, None)));
        (document, rows)
    }

    fn project_for_sort(doc: &mut Document, command: &str, positions: Vec<u64>) {
        doc.project(Some(crate::query_results::QueryResults::new(
            String::from(command),
            positions,
            0,
            None,
        )));
    }

    #[test]
    fn visible_copy_order_keeps_headers_added_rows_and_edits_without_changing_document() {
        let (mut doc, _) = two_header_rows();
        let extra = doc.rows.insert(4, 1)[0];
        doc.edits.set(
            extra,
            ColumnId::Source(0),
            CellValue::Text(String::from("x")),
        );
        project_for_sort(
            &mut doc,
            ":filter 1 text filled; sort 1 text desc",
            vec![5, 4, 3],
        );
        assert!(doc.change_row_visibility(":hide 4").is_some());
        let before = doc.clone();
        let order = doc.visible_copy_order().unwrap();
        assert_eq!(order.len(5), 4);
        assert_eq!(
            (0..4).filter_map(|i| order.row_at(i)).collect::<Vec<_>>(),
            vec![RowId::Source(1), RowId::Source(2), RowId::Source(4), extra]
        );
        assert_eq!(doc.rows, before.rows);
        assert_eq!(doc.projection, before.projection);
        assert_eq!(doc.content_revision(), before.content_revision());
        assert_eq!(
            doc.edits.get(order.row_at(3).unwrap(), ColumnId::Source(0)),
            Some(&CellValue::Text(String::from("x")))
        );
    }

    #[test]
    fn visible_copy_order_checks_range_duplicates_and_shown_count() {
        let (mut doc, _) = with_two_headers(100_003);
        assert!(doc.visible_copy_order().is_none());
        for positions in [
            vec![],
            vec![0, 0],
            vec![1],
            vec![100_003],
            (0..1).chain(3..100_003).collect(),
        ] {
            project_for_sort(&mut doc, ":filter 1 text filled", positions);
            assert!(doc.visible_copy_order().is_none());
        }
        project_for_sort(&mut doc, ":filter 1 text filled", (3..100_003).collect());
        assert_eq!(doc.visible_copy_order().unwrap().len(100_003), 100_002);
    }

    #[test]
    fn filtered_deletion_preserves_hidden_added_rows_and_headers_in_file_order() {
        let (mut doc, _) = two_header_rows();
        let extra = doc.rows.insert(4, 1)[0];
        doc.edits.set(
            extra,
            ColumnId::Source(0),
            CellValue::Text(String::from("kept")),
        );
        let before = doc.rows.clone();
        project_for_sort(
            &mut doc,
            ":filter 1 text filled; sort 1 text desc",
            vec![5, 4, 0],
        );
        assert!(doc.change_row_visibility(":hide 5").is_some());
        let (now, view) = doc.filtered_deletion().unwrap();
        assert!(doc.delete_filtered_rows(now, &view).is_some());
        assert_eq!(
            (doc.file_header(), doc.projected()),
            (HeaderRows::new(0, 2), false)
        );
        let after = doc.rows.clone();
        assert_eq!(
            (0..4)
                .filter_map(|i| doc.rows.row_at(i))
                .collect::<Vec<_>>(),
            vec![RowId::Source(1), RowId::Source(2), RowId::Source(3), extra]
        );
        doc.apply(Intent::Undo, normal());
        assert_eq!(doc.rows, before);
        assert_eq!(doc.notice, Some(Notice::Rows(RowsNotice::Undone(2))));
        doc.apply(Intent::Redo, normal());
        assert_eq!(doc.rows, after);
        assert_eq!(doc.notice, Some(Notice::Rows(RowsNotice::Redone(2))));
        assert_eq!(
            doc.edits.get(extra, ColumnId::Source(0)),
            Some(&CellValue::Text(String::from("kept")))
        );
    }

    #[test]
    fn filtered_deletion_requires_same_view_and_revision() {
        let (mut doc, _) = two_header_rows();
        project_for_sort(&mut doc, ":filter 1 text filled", vec![3, 4]);
        let (now, view) = doc.filtered_deletion().unwrap();
        assert_eq!(doc.delete_filtered_rows(now.wrapping_add(1), &view), None);
        project_for_sort(&mut doc, ":filter 1 text filled", vec![0, 3]);
        assert_eq!(doc.delete_filtered_rows(now, &view), None);
        assert!(!doc.has_unsaved());
    }

    #[test]
    fn filtered_deletion_rejects_invalid_and_unfiltered_views() {
        let (mut doc, _) = two_header_rows();
        for positions in [vec![], vec![0, 3, 4], vec![3, 3], vec![1], vec![5]] {
            project_for_sort(&mut doc, ":filter 1 text filled", positions);
            assert!(doc.filtered_deletion().is_none());
        }
        project_for_sort(&mut doc, ":sort 1 text", vec![4, 3, 0]);
        assert!(doc.change_row_visibility(":hide 5").is_some());
        assert!(doc.filtered_deletion().is_none());
        assert!(!doc.has_unsaved());
    }

    #[test]
    fn filtered_deletion_alternating_at_limit() {
        let (mut doc, _) = with_two_headers(100_002);
        project_for_sort(
            &mut doc,
            ":any 1 text filled",
            (3..100_002).step_by(2).collect(),
        );
        let (now, view) = doc.filtered_deletion().unwrap();
        assert!(doc.delete_filtered_rows(now, &view).is_some());
        assert_eq!(doc.rows.len(100_002), 50_002);
        assert_eq!(doc.rows.row_at(50_001), Some(RowId::Source(100_000)));
        doc.apply(Intent::Undo, normal());
        assert!(doc.rows.is_whole());
        let (mut larger, _) = with_two_headers(100_003);
        project_for_sort(&mut larger, ":filter 1 text filled", vec![4]);
        assert!(larger.filtered_deletion().is_none());
    }

    #[test]
    fn apply_sorted_rows_checks_all_permutations_and_header_locations() {
        let mut headers = vec![None];
        for count in 1..=3_u64 {
            headers.extend((0..=5).map(|first| HeaderRows::new(first, count)));
        }
        for header in headers {
            let count = 5 + header.map_or(0, HeaderRows::count);
            let cells = vec![CellRow::new(&["a"]); usize::try_from(count).unwrap()];
            let mut doc = closed(Document::open(
                String::from("sorted"),
                summary(),
                header,
                cells,
            ));
            doc.report(JobReport::Finished(IndexSummary::new(count, None)));
            let body: Vec<_> = (0..5).map(|n| record_of(n, header)).collect();
            for code in 0..120_usize {
                check_permutation(&mut doc, header, &body, code);
            }
        }
    }

    fn check_permutation(
        doc: &mut Document,
        header: Option<HeaderRows>,
        body: &[u64],
        code: usize,
    ) {
        let mut remaining = body.to_vec();
        let mut state = code;
        let mut sorted = Vec::new();
        while !remaining.is_empty() {
            let radix = remaining.len();
            sorted.push(remaining.remove(state % radix));
            state /= radix;
        }
        let mut expected = sorted.clone();
        if let Some(fixed) = header {
            let at = usize::try_from(fixed.first()).unwrap();
            expected.splice(at..at, fixed.lines());
        }
        project_for_sort(doc, ":sort 1 text", sorted);
        assert_eq!(doc.apply_sorted_rows().is_some(), code != 0);
        if code != 0 {
            assert_eq!(doc.file_header(), header);
            for (i, line) in (0..).zip(expected) {
                assert_eq!(doc.rows.row_at(i), Some(RowId::Source(line)));
            }
            doc.apply(Intent::Undo, normal());
        }
        assert!(doc.rows.is_whole() && !doc.has_unsaved());
    }

    #[test]
    fn apply_sorted_rows_preserves_fixed_headers_and_changed_cells_in_one_step() {
        let (mut doc, _) = two_header_rows();
        let extra = doc.rows.insert(4, 1)[0];
        doc.edits.set(
            extra,
            ColumnId::Source(0),
            CellValue::Text(String::from("inserted")),
        );
        let before = doc.rows.clone();
        let revision = doc.content_revision();
        project_for_sort(&mut doc, ":sort 1 text", vec![5, 4, 0, 3]);
        assert_eq!(
            doc.apply_sorted_rows(),
            Some(DocumentEffect::Read { first_body: 0 })
        );
        assert!(!doc.projected());
        assert_ne!(doc.content_revision(), revision);
        assert_eq!(doc.file_header(), HeaderRows::new(1, 2));
        let applied = doc.rows.clone();
        assert_eq!(
            (0..6)
                .map(|i| doc.rows.row_at(i).unwrap())
                .collect::<Vec<_>>(),
            vec![
                RowId::Source(4),
                RowId::Source(1),
                RowId::Source(2),
                extra,
                RowId::Source(0),
                RowId::Source(3)
            ]
        );
        doc.apply(Intent::Undo, normal());
        assert_eq!(doc.rows, before);
        assert_eq!(doc.notice, Some(Notice::Rows(RowsNotice::Undone(4))));
        doc.apply(Intent::Redo, normal());
        assert_eq!(doc.rows, applied);
        assert_eq!(
            doc.edits.get(extra, ColumnId::Source(0)),
            Some(&CellValue::Text(String::from("inserted")))
        );
    }

    #[test]
    fn apply_sorted_rows_rejects_incomplete_hidden_repeated_or_invalid_positions() {
        let (mut doc, _) = two_header_rows();
        for (cmd, positions) in [
            (":sort 1 text", vec![3, 0]),
            (":sort 1 text", vec![3, 0, 3]),
            (":sort 1 text", vec![3, 0, 2]),
            (":sort 1 text", vec![3, 0, 5]),
            (":sort 1 text", vec![0, 3, 4]),
            (":sort 1 text; filter 1 text filled", vec![4, 3, 0]),
        ] {
            project_for_sort(&mut doc, cmd, positions);
            assert_eq!(doc.apply_sorted_rows(), None);
            assert!(doc.projected() && !doc.has_unsaved());
        }
        project_for_sort(&mut doc, ":sort 1 text", vec![4, 3, 0]);
        assert!(doc.change_row_visibility(":hide 5").is_some());
        assert_eq!(doc.apply_sorted_rows(), None);
        assert_eq!(doc.export_counts(), Some((3, 2)));
        assert!(!doc.has_unsaved());
    }

    /// 見出しをまたぐ一回の行削除は、見出しを残し一回のUndoで全行を戻す。
    #[test]
    fn deleting_across_header_rows_is_one_undo_step() {
        let (mut document, source) = two_header_rows();
        let before = document.rows.clone();
        document.select(CellPosition::new(0, 0), SelectionMode::Collapse);
        document.select(CellPosition::new(2, 0), SelectionMode::Extend);
        document.apply(Intent::RemoveRows, normal());
        assert_eq!(document.rows.len(5), 2);
        document.apply(Intent::Undo, normal());
        assert_eq!(document.rows, before);
        assert_eq!(document.notice, Some(Notice::Rows(RowsNotice::Undone(3))));
        reread(&mut document, &source);
        assert_eq!(document.header_line(), HeaderRows::new(1, 2));
        document.apply(Intent::Redo, normal());
        assert_eq!(document.rows.len(5), 2);
    }

    /// 見出しの数によらず、前後の全行削除を1回で戻せる。
    #[test]
    fn deleting_across_header_rows_keeps_one_to_three_headers() {
        let (_, source) = two_header_rows();
        for count in 1_u64..=3 {
            let header = HeaderRows::new(1, count);
            let mut document = closed(Document::open(
                String::from("headers.csv"),
                summary(),
                header,
                source.clone(),
            ));
            document.report(JobReport::Finished(IndexSummary::new(5, None)));
            document.apply(Intent::SelectAll, normal());
            document.apply(Intent::RemoveRows, normal());
            assert_eq!(document.rows.len(5), count);
            assert_eq!(document.header_line(), HeaderRows::new(0, count));
            document.apply(Intent::Undo, normal());
            assert!(document.rows.is_whole());
            assert_eq!(document.header_line(), header);
            document.apply(Intent::Redo, normal());
            assert_eq!(document.rows.len(5), count);
            assert_eq!(
                document.notice,
                Some(Notice::Rows(RowsNotice::Redone(5 - count)))
            );
        }
    }

    /// 元行/追加行の編集を保持し、削除を戻した次のUndoは直前のセル編集へ戻る。
    #[test]
    fn deleting_across_header_rows_preserves_edited_and_added_rows() {
        let (mut document, source) = two_header_rows();
        document.select(CellPosition::new(0, 0), SelectionMode::Collapse);
        typed(&mut document, "P");
        document.apply(Intent::Confirm, normal());
        typed(&mut document, "D");
        document.apply(Intent::Confirm, normal());
        document.apply(Intent::InsertRows(RowPlace::Above), normal());
        reread(&mut document, &source);
        typed(&mut document, "A");
        document.apply(Intent::Confirm, normal());
        let before = document.rows.clone();
        let edits = document.edits.clone();
        document.apply(Intent::SelectAll, normal());
        document.apply(Intent::RemoveRows, normal());
        assert_eq!(document.rows.len(5), 2);
        document.apply(Intent::Undo, normal());
        assert_eq!(document.rows, before);
        assert_eq!(document.edits, edits);
        reread(&mut document, &source);
        assert_eq!(shown_cells(&document, 0), ["P", "D", "A", "2"]);
        document.apply(Intent::Redo, normal());
        assert_eq!(document.rows.len(5), 2);
        document.apply(Intent::Undo, normal());
        document.apply(Intent::Undo, normal());
        reread(&mut document, &source);
        assert_eq!(shown_cells(&document, 0), ["P", "D", "", "2"]);
        typed(&mut document, "B");
        document.apply(Intent::Confirm, normal());
        document.apply(Intent::Redo, normal());
        assert_eq!(document.notice, Some(Notice::NothingToRedo));
        reread(&mut document, &source);
        assert_eq!(shown_cells(&document, 0), ["P", "D", "B", "2"]);
    }

    /// 行番号ドラッグは、見出しを挟む選択でも選択した本体行だけを移す。
    #[test]
    fn moving_rows_across_headers_keeps_headers_together() {
        let (mut document, _) = two_header_rows();
        let window = view(600, 700, WindowPlacement::Normal);
        let bars = document.bars(window);
        let y = |body: u32| {
            bars.body().origin().y()
                + bars.fixed().header()
                + body * bars.fixed().row()
                + bars.fixed().row() / 2
        };
        document.apply(pointing(10, y(0), SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(10, y(1), SelectionMode::Extend), window);
        document.apply(Intent::Release, window);
        assert_eq!(document.selection().top_left(), CellPosition::new(0, 0));
        assert_eq!(document.selection().bottom_right(), CellPosition::new(1, 1));
        document.apply(pointing(10, y(0), SelectionMode::Collapse), window);
        let drop = PointerPoint::new(10, i32::try_from(y(2) + 1).unwrap());
        assert_eq!(document.row_drop_index(drop, window), 3);
        document.apply(Intent::Drag { at: drop }, window);
        document.apply(Intent::Release, window);
        let actual: Vec<RowId> = (0_u64..5)
            .map(|line| document.rows.row_at(line).unwrap())
            .collect();
        let expected: Vec<RowId> = [1_u64, 2, 4, 0, 3].into_iter().map(RowId::Source).collect();
        assert_eq!(actual, expected);
        assert_eq!(document.header_line(), HeaderRows::new(0, 2));
        document.apply(Intent::Undo, window);
        assert!(document.rows.is_whole());
        assert_eq!(document.header_line(), HeaderRows::new(1, 2));
        document.apply(Intent::Redo, window);
        let redone: Vec<RowId> = (0_u64..5)
            .map(|line| document.rows.row_at(line).unwrap())
            .collect();
        assert_eq!(redone, expected);
    }

    /// 独立した行IDの配列と照合し、前後どちらへ動かしても見出しとUndo/Redoを保つ。
    #[test]
    fn moving_rows_across_headers_matches_body_order() {
        let (_, mut source) = two_header_rows();
        source.extend(table(&[&["3"], &["4"]]));
        for count in 1_u64..=3 {
            let header = HeaderRows::new(2, count).unwrap();
            check_header_row_moves(&source, header);
        }
    }

    fn check_header_row_moves(source: &[CellRow], header: HeaderRows) {
        let len = 7 - header.count();
        let blocks = (0..len).flat_map(|first| (first..len).map(move |last| first..=last));
        for block in blocks {
            let targets =
                (0..=len).filter(|before| !(*block.start()..=block.end() + 1).contains(before));
            for before in targets {
                check_header_row_move(source, header, block.clone(), before);
            }
        }
    }

    fn check_header_row_move(
        source: &[CellRow],
        header: HeaderRows,
        block: RangeInclusive<u64>,
        before: u64,
    ) {
        let mut document = closed(Document::open(
            String::from("headers.csv"),
            summary(),
            Some(header),
            source.to_vec(),
        ));
        document.report(JobReport::Finished(IndexSummary::new(7, None)));
        let body: Vec<u64> = (0_u64..7).filter(|&row| !header.contains(row)).collect();
        let first = usize::try_from(*block.start()).unwrap();
        let last = usize::try_from(*block.end()).unwrap();
        let chosen = &body[first..=last];
        let mut expected: Vec<u64> = (0_u64..7).filter(|row| !chosen.contains(row)).collect();
        let target = body.get(usize::try_from(before).unwrap());
        let at = target
            .and_then(|row| expected.iter().position(|item| item == row))
            .unwrap_or(expected.len());
        expected.splice(at..at, chosen.iter().copied());
        document.move_rows_in_file(block, before, normal());
        let actual: Vec<RowId> = (0_u64..7)
            .map(|line| document.rows.row_at(line).unwrap())
            .collect();
        let expected: Vec<RowId> = expected.into_iter().map(RowId::Source).collect();
        assert_eq!(actual, expected);
        let position = actual
            .iter()
            .position(|row| *row == RowId::Source(header.first()))
            .unwrap();
        assert_eq!(
            document.header_line(),
            HeaderRows::new(u64::try_from(position).unwrap(), header.count())
        );
        document.apply(Intent::Undo, normal());
        assert!(document.rows.is_whole());
        assert_eq!(document.header_line(), Some(header));
        document.apply(Intent::Redo, normal());
        let redone: Vec<RowId> = (0_u64..7)
            .map(|line| document.rows.row_at(line).unwrap())
            .collect();
        assert_eq!(redone, expected);
    }

    /// 前書きと本文を複製するとき、間の見出しを読み飛ばすための原本範囲も読む。
    #[test]
    fn duplicating_rows_across_headers_reads_every_selected_body_row() {
        let (mut document, source) = two_header_rows();
        document.select(CellPosition::new(0, 0), SelectionMode::Collapse);
        document.select(CellPosition::new(1, 0), SelectionMode::Extend);
        document.apply(Intent::Release, normal());
        let (first, count) = document.duplicate_rows_request().unwrap();
        let start = usize::try_from(first).unwrap();
        let end = start + usize::try_from(count).unwrap();
        document.duplicate_rows(first, (&source[start..end], &[]));
        assert_eq!(document.rows.len(5), 7);
        reread(&mut document, &source);
        assert_eq!(shown_cells(&document, 0), ["note", "1", "note", "1", "2"]);
        document.apply(Intent::Undo, normal());
        assert!(document.rows.is_whole());
        reread(&mut document, &source);
        assert_eq!(shown_cells(&document, 0), ["note", "1", "2"]);
        document.apply(Intent::Redo, normal());
        reread(&mut document, &source);
        assert_eq!(shown_cells(&document, 0), ["note", "1", "note", "1", "2"]);
    }

    /// 原本行の編集と追加行を、見出しを跨いで移動・複製しても値と1手の履歴を保つ。
    #[test]
    fn moving_and_duplicating_rows_across_headers_preserves_edits() {
        let (mut document, source) = two_header_rows();
        document.select(CellPosition::new(0, 0), SelectionMode::Collapse);
        typed(&mut document, "P");
        document.apply(Intent::Confirm, normal());
        document.apply(Intent::InsertRows(RowPlace::Above), normal());
        reread(&mut document, &source);
        typed(&mut document, "A");
        document.apply(Intent::Confirm, normal());
        let original: Vec<RowId> = (0_u64..6)
            .map(|line| document.rows.row_at(line).unwrap())
            .collect();
        let edits = document.edits.clone();
        document.move_rows_in_file(0..=1, 4, normal());
        reread(&mut document, &source);
        assert_eq!(shown_cells(&document, 0), ["1", "2", "P", "A"]);
        document.apply(Intent::Undo, normal());
        assert_eq!(
            (0_u64..6)
                .map(|line| document.rows.row_at(line).unwrap())
                .collect::<Vec<_>>(),
            original
        );
        assert_eq!(document.edits, edits);
        reread(&mut document, &source);
        assert_eq!(shown_cells(&document, 0), ["P", "A", "1", "2"]);
        document.select(CellPosition::new(0, 0), SelectionMode::Collapse);
        document.select(CellPosition::new(2, 0), SelectionMode::Extend);
        let (first, count) = document.duplicate_rows_request().unwrap();
        let rows: Vec<CellRow> = (first..first + count)
            .map(|line| match document.rows.row_at(line).unwrap() {
                RowId::Source(row) => source[usize::try_from(row).unwrap()].clone(),
                RowId::Added(_) => CellRow::empty(),
            })
            .collect();
        document.duplicate_rows(first, (&rows, &[]));
        reread(&mut document, &source);
        assert_eq!(
            shown_cells(&document, 0),
            ["P", "A", "1", "P", "A", "1", "2"]
        );
        document.apply(Intent::Undo, normal());
        assert_eq!(
            (0_u64..6)
                .map(|line| document.rows.row_at(line).unwrap())
                .collect::<Vec<_>>(),
            original
        );
        assert_eq!(document.edits, edits);
        document.apply(Intent::Redo, normal());
        reread(&mut document, &source);
        assert_eq!(
            shown_cells(&document, 0),
            ["P", "A", "1", "P", "A", "1", "2"]
        );
    }

    /// 読み切れない本文は複製せず、複製の対象でない見出しだけなら続ける。
    #[test]
    fn duplicating_rows_across_headers_checks_only_selected_body_cuts() {
        for cut in [0_u64, 1, 2, 3, 4] {
            let (mut document, source) = two_header_rows();
            document.select(CellPosition::new(0, 0), SelectionMode::Collapse);
            document.select(CellPosition::new(1, 0), SelectionMode::Extend);
            document.apply(Intent::Release, normal());
            assert_eq!(document.duplicate_rows_request(), Some((0, 4)));
            document.duplicate_rows(0, (&source[..4], &[CutRecord::new(cut, None)]));
            if cut == 0 || cut == 3 {
                assert!(document.rows.is_whole());
                assert_eq!(document.notice, Some(Notice::EditCut));
                document.apply(Intent::Undo, normal());
                assert_eq!(document.notice, Some(Notice::NothingToUndo));
            } else {
                assert_eq!(document.rows.len(5), 7);
            }
        }
    }

    #[test]
    fn every_header_row_is_frozen_and_left_out_of_the_body() {
        let (document, _) = two_header_rows();
        let lines: Vec<u64> = document.header().iter().map(ViewRow::line).collect();
        assert_eq!(lines, [1, 2]);
        let records: Vec<u64> = document.view().rows().iter().map(ViewRow::line).collect();
        assert_eq!(records, [0, 3, 4]);
        assert_eq!(document.header_record(), HeaderRows::new(1, 2));
        assert_eq!((document.line_of(0), document.line_of(1)), (0, 3));
        // カーソルはデータの 1 行目（本体の 1 番目）。
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        // 見出しの 2 行が上に固定され、本体はその下（タイトルバー 28・行の高さ 25）。
        let frame = document.frame(normal(), palette());
        assert_eq!(text_at(&frame, "id").1.origin().y(), 28);
        assert_eq!(text_at(&frame, "円").1.origin().y(), 28 + 25);
        assert_eq!(text_at(&frame, "note").1.origin().y(), 28 + 50);
        // 1 画面の行の数は固定した 2 行を除く（1 行の見出しなら 8 行）。
        assert_eq!(
            document.page_rows(view(400, 303, WindowPlacement::Normal)),
            7
        );
    }

    /// 2 列目の見出し「n」のセルの真ん中の x（列の幅は前書きの行でも変わる。境目の近くは幅を変える所）。
    fn second_column_x(document: &Document) -> u32 {
        let (_, cell) = text_at(&document.frame(normal(), palette()), "n");
        cell.origin().x() + cell.size().width() / 2
    }

    fn checks_table(names: &[&str]) -> Document {
        let values: Vec<&str> = names.iter().map(|_| "1").collect();
        closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            table(&[names, &values]),
        ))
    }

    #[test]
    fn check_columns_follow_headers_after_columns_move() {
        use crate::check_columns::{reapply, with_names};
        let saved = checks_table(&["id", "price", "date"]);
        let editor = ":checks 1 required; check 2 digits=3; check 3 date";
        let named = with_names(editor, &saved);
        assert_eq!(
            named,
            ":checks 1 name=id required; check 2 name=price digits=3; check 3 name=date date"
        );
        // 列の順が変わった翌月の表でも、同じ見出しの列に当てる。
        let next = checks_table(&["date", "memo", "id", "price"]);
        let moved = reapply(&named, &next).unwrap();
        assert_eq!(
            moved.editor,
            ":checks 3 name=id required; check 4 name=price digits=3; check 1 name=date date"
        );
        assert_eq!(
            moved.moves,
            alloc::vec![
                (1, 3, String::from("id")),
                (2, 4, String::from("price")),
                (3, 1, String::from("date"))
            ]
        );
        // 名前の無い従来の規則は番号のまま。
        assert_eq!(reapply(editor, &next).unwrap().editor, editor);
        assert!(reapply(editor, &next).unwrap().moves.is_empty());
    }

    #[test]
    fn check_columns_refuse_missing_repeated_or_headerless_columns() {
        use crate::check_columns::{reapply, with_names};
        use nene_ledger_core::validation_word::ValidationWord;
        let named = ":checks 1 name=id required; check 2 name=\"unit price\" num";
        let missing = checks_table(&["id", "price"]);
        assert_eq!(
            reapply(named, &missing),
            Err((ValidationWord::NameMissing, String::from("unit price")))
        );
        let repeated = checks_table(&["id", "unit price", "id"]);
        assert_eq!(
            reapply(named, &repeated),
            Err((ValidationWord::NameAmbiguous, String::from("id")))
        );
        let plain = closed(Document::open(
            String::from("t"),
            summary(),
            None,
            table(&[&["id", "unit price"], &["1", "2"]]),
        ));
        assert_eq!(
            reapply(named, &plain),
            Err((ValidationWord::NameMissing, String::from("id")))
        );
        // 見出しの無い表・同じ見出しが複数ある列・書けない見出しには名前を足さない。
        let editor = ":checks 1 required; check 2 required; check 3 trim";
        assert_eq!(with_names(editor, &plain), editor);
        let odd = checks_table(&["a;b", "x", "x"]);
        assert_eq!(with_names(editor, &odd), editor);
        let spaced = checks_table(&["Unit \"Price\"", "b", "c"]);
        assert_eq!(
            with_names(":checks 1 num", &spaced),
            ":checks 1 name=\"Unit \"\"Price\"\"\" num"
        );
        assert_eq!(
            reapply(&with_names(":checks 1 num", &spaced), &spaced)
                .unwrap()
                .editor,
            ":checks 1 name=\"Unit \"\"Price\"\"\" num"
        );
    }

    #[test]
    fn column_check_header_raw_multirow_and_cut() {
        let (mut doc, _) = two_header_rows();
        let query = crate::row_query::RowQuery::parse(r#":check 2 name="n / 円""#, 2).unwrap();
        assert!(query.header_mismatch(&doc).is_none());
        doc.mark_header_cuts(&[CutRecord::new(2, None)]);
        assert!(query.header_mismatch(&doc).is_some());
        let data = table(&[&["A\nB"], &["x"]]);
        let raw = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            data,
        ));
        assert_eq!(raw.checked_column_name(0).as_deref(), Some("A\nB"));
        assert_ne!(raw.column_name(0), raw.checked_column_name(0));
    }

    #[test]
    fn column_template_reorders_selection_without_changing_source_or_previous_view_on_error() {
        use crate::column_template_error::ColumnTemplateError::{
            Ambiguous, Invalid, Missing, Repeated,
        };
        let data = table(&[&["id", "x", "x", "A,B", "ＩＤ"], &["1", "a", "b", "c", "2"]]);
        let mut doc = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            data,
        ));
        doc.report(JobReport::Finished(IndexSummary::new(2, None)));
        doc.move_columns(2..=2, 1);
        doc.select_template(r#""A,B",ＩＤ,id"#, normal()).unwrap();
        assert_eq!(doc.order, [3, 4, 0, 2, 1]);
        assert_eq!(
            doc.export_selection().unwrap().columns(),
            Some([3, 4, 0].as_slice())
        );
        assert!(!doc.has_unsaved());
        let before = doc.selection;
        for (input, error) in [
            ("id,ID", Missing(2)),
            ("x", Ambiguous(1)),
            ("id,id", Repeated(2)),
            ("id,", Invalid),
            ("\u{22}id", Invalid),
        ] {
            assert_eq!(doc.select_template(input, normal()), Err(error));
            assert_eq!(doc.order, [3, 4, 0, 2, 1]);
            assert_eq!(doc.selection, before);
        }
        let (mut multi, _) = two_header_rows();
        multi.select_template("n / 円,id", normal()).unwrap();
        assert_eq!(multi.order, [1, 0]);
    }

    #[test]
    fn column_names_join_the_header_rows_with_a_slash() {
        let (mut document, _) = two_header_rows();
        assert_eq!(document.column_name(0).as_deref(), Some("id"));
        assert_eq!(document.column_name(1).as_deref(), Some("n / 円"));
        assert_eq!(document.column_name(2), None);
        assert_eq!(headed().column_name(1).as_deref(), Some("name"));
        assert_eq!(self::document().column_name(0), None);
        // 詳細ペインの見出しにも出る（本体の 1 番目の 2 列目を押す）。
        let x = second_column_x(&document);
        document.apply(pointing(x, 110, SelectionMode::Collapse), normal());
        document.apply(Intent::Release, normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        document.detail = DetailPane::Open;
        text_at(&document.frame(normal(), palette()), "n / 円");
    }

    #[test]
    fn any_header_row_selects_the_whole_column() {
        let (mut document, _) = two_header_rows();
        // 2 行目の見出しの 2 列目。
        let x = second_column_x(&document);
        document.apply(pointing(x, 60, SelectionMode::Collapse), normal());
        document.apply(Intent::Release, normal());
        assert_eq!(
            document.selection().bottom_right(),
            CellPosition::new(TO_END, 1)
        );
    }

    #[test]
    fn copying_across_a_header_of_two_rows_skips_both() {
        let (mut document, rows) = two_header_rows();
        document.apply(moving(CursorStep::Up), normal());
        document.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        let text = copy_from(&mut document, &rows).unwrap();
        assert_eq!(text.as_str(), "note\r\n1\r\n");
    }

    #[test]
    fn a_page_excludes_the_header_row() {
        // 中身 274 から状態の行と見出しの行（25 ずつ）を除いて 224 に 8 行。
        assert_eq!(
            headed().page_rows(view(400, 303, WindowPlacement::Normal)),
            8
        );
    }

    #[test]
    fn column_widths_stay_while_scrolling_and_grow_for_new_columns() {
        let mut document = headed();
        assert_eq!(document.widths().columns(), &[3, 4]);
        document.show(10, table(&[&["123456789", "a very long name", "extra"]]));
        // 今ある列は変えず、増えた列だけを足す。
        assert_eq!(document.widths().columns(), &[3, 4, 5]);
        assert_eq!(document.view().first_body(), 9);
        // 見出しだけの範囲は差し替えない。
        document.show(0, table(&[&["id", "name"]]));
        assert_eq!(document.view().first_body(), 9);
    }

    #[test]
    fn scrolling_counts_body_rows_once_the_index_is_finished() {
        let mut document = headed();
        document.report(JobReport::Finished(IndexSummary::new(100, None)));
        // 本体は 99 行。1 画面 8 行なら末尾の先頭は本体の 91 番目（レコード 92）。
        let window = view(400, 303, WindowPlacement::Normal);
        assert_eq!(
            document.apply(moving(CursorStep::Bottom), window),
            DocumentEffect::Read { first_body: 91 }
        );
        assert_eq!(document.selection().cursor(), CellPosition::new(98, 1));
        assert_eq!(document.line_of(91), 92);
    }

    fn wide() -> Document {
        let long = "x".repeat(40);
        let row: Vec<String> = (0..10_u32).map(|_| long.clone()).collect();
        closed(Document::open(
            String::from("t"),
            summary(),
            None,
            vec![CellRow::new(&row)],
        ))
    }

    /// カーソルの枠の動き（ADR 0045）は、1 つのセルから 1 つのセルへ動いたときだけ始まり、時計が測った時間で終わる。
    #[test]
    fn the_cursor_frame_moves_only_between_single_cells() {
        use crate::focus_motion::FocusMotion;
        let window = view(400, 300, WindowPlacement::Normal);
        let mut document = wide();
        // 設定で見せないなら動かない。
        document.apply(moving(CursorStep::Right), window);
        assert!(!document.focus_moving() && !document.focus_started());
        document.set_focus_time(Some(120));
        document.apply(moving(CursorStep::Right), window);
        assert_eq!(
            document.focus.motion(),
            Some(FocusMotion::new(CellPosition::new(0, 1), 120))
        );
        // 動き始めたことは 1 度だけ伝える。
        assert!(document.focus_started());
        assert!(!document.focus_started());
        document.focus_elapsed(60);
        assert_eq!(document.focus.motion().map(FocusMotion::elapsed), Some(60));
        // 動かない操作では、途中の動きを続ける。
        document.apply(Intent::Copy, window);
        assert!(document.focus_moving() && !document.focus_started());
        document.focus_elapsed(120);
        assert!(!document.focus_moving());
    }

    /// 範囲を選んだときと、見せない設定にしたときは、カーソルの枠を動かさない（ADR 0045）。
    #[test]
    fn the_cursor_frame_stays_still_for_ranges_and_when_turned_off() {
        let window = view(400, 300, WindowPlacement::Normal);
        let mut document = wide();
        document.set_focus_time(Some(120));
        // 範囲を広げたときは動かさない。範囲から 1 つのセルへ戻るときも動かさない。
        document.apply(
            Intent::Move {
                step: CursorStep::Right,
                mode: SelectionMode::Extend,
            },
            window,
        );
        assert!(!document.focus_moving());
        document.apply(moving(CursorStep::Left), window);
        assert!(!document.focus_moving() && !document.focus_started());
        // 見せない設定にすると、途中の動きもやめる。
        document.apply(moving(CursorStep::Right), window);
        assert!(document.focus_moving());
        document.set_focus_time(None);
        assert!(!document.focus_moving() && !document.focus_started());
    }

    #[test]
    fn moving_right_reveals_the_column_and_row_start_goes_back() {
        // 窓の幅 400 の表の所は 398。行番号の列 41 ＋ 40 字の列 337 で 1 列だけが全部入る。
        let window = view(400, 300, WindowPlacement::Normal);
        let mut document = wide();
        assert_eq!(
            document.apply(moving(CursorStep::Right), window),
            DocumentEffect::Stay
        );
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 1));
        assert_eq!(document.first_column(), 1);
        document.apply(moving(CursorStep::RowEnd), window);
        assert_eq!(document.first_column(), 9);
        document.apply(moving(CursorStep::RowStart), window);
        assert_eq!(document.first_column(), 0);
        let frame = document.frame(window, palette());
        // 1 つのセルの選択: カーソルの枠 4 辺 ＋ 選んだ範囲の外周 4 辺 ＋ 横のスクロールバーの範囲の棒 ＋ 状態の行で選んで
        // いる Basic のボタンの塗り 2 つ。
        assert_eq!(fills(&frame, palette().cursor()).len(), 11);
    }

    /// 3 字の列が 10（`c0`〜`c9`）。
    fn narrow() -> Document {
        let row: Vec<String> = (0..10_u32).map(|n| format!("c{n}")).collect();
        closed(Document::open(
            String::from("t"),
            summary(),
            None,
            vec![CellRow::new(&row)],
        ))
    }

    fn shown_texts(frame: &Frame) -> Vec<&str> {
        frame
            .commands()
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { text, .. } => Some(text.as_str()),
                DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect()
    }

    #[test]
    fn frozen_columns_stay_while_scrolling_sideways() {
        let window = view(300, 300, WindowPlacement::Normal);
        let mut document = narrow();
        document.apply(moving(CursorStep::Right), window);
        document.apply(moving(CursorStep::Right), window);
        document.apply(Intent::FreezeColumns, window);
        assert_eq!(document.frozen_columns(), 3);
        assert_eq!(document.first_column(), 3);
        assert!(
            shown_texts(&document.frame(window, palette()))
                .contains(&"左の 3 列を固定しました（横に動いても残ります）")
        );
        document.apply(Intent::Scroll(Scroll::Right { columns: 4 }), window);
        assert_eq!(document.first_column(), 7);
        let frame = document.frame(window, palette());
        let texts = shown_texts(&frame);
        assert!(texts.contains(&"c0") && texts.contains(&"c2") && texts.contains(&"c7"));
        assert!(!texts.contains(&"c3"));
    }

    #[test]
    fn scrolling_left_stops_at_the_frozen_columns_until_they_are_unfrozen() {
        let window = view(300, 300, WindowPlacement::Normal);
        let mut document = narrow();
        document.apply(moving(CursorStep::Right), window);
        document.apply(moving(CursorStep::Right), window);
        document.apply(Intent::FreezeColumns, window);
        document.apply(Intent::Scroll(Scroll::Right { columns: 4 }), window);
        assert_eq!(document.first_column(), 7);
        // 左へは固定した列の次まで。固定を外せば先頭まで。
        document.apply(Intent::Scroll(Scroll::Left { columns: 30 }), window);
        assert_eq!(document.first_column(), 3);
        document.apply(Intent::UnfreezeColumns, window);
        assert_eq!(document.frozen_columns(), 0);
        assert!(shown_texts(&document.frame(window, palette())).contains(&"列の固定を外しました"));
        document.apply(Intent::Scroll(Scroll::Left { columns: 30 }), window);
        assert_eq!(document.first_column(), 0);
    }

    #[test]
    fn frozen_and_scrolled_cells_are_hit_where_they_are_drawn() {
        let window = view(300, 300, WindowPlacement::Normal);
        let mut document = narrow();
        document.apply(moving(CursorStep::Right), window);
        document.apply(Intent::FreezeColumns, window);
        document.apply(Intent::Scroll(Scroll::Right { columns: 5 }), window);
        assert_eq!((document.frozen_columns(), document.first_column()), (2, 7));
        let layout = document.layout(7, window.content_metrics());
        let body = document.bars(window).body();
        let inside = |column: usize| {
            let rect = layout.cell_rect(1, column).unwrap();
            PixelPoint::new(
                body.origin().x() + rect.origin().x() + 5,
                body.origin().y() + rect.origin().y() + 5,
            )
        };
        document.apply(pressing(inside(0), SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        document.apply(pressing(inside(8), SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 8));
        // 固定した列へカーソルを戻しても横の表示は動かない。
        document.apply(moving(CursorStep::RowStart), window);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        assert_eq!(document.first_column(), 7);
    }

    #[test]
    fn freezing_more_than_fits_keeps_room_for_the_scrolling_columns() {
        let window = view(300, 300, WindowPlacement::Normal);
        let mut document = narrow();
        document.apply(moving(CursorStep::RowEnd), window);
        document.apply(Intent::FreezeColumns, window);
        // 本体の幅から行番号の列 41 を除いた 2/3 に収まる、41 の列の数まで。
        let room = document.bars(window).body().size().width() - 41;
        let expected = usize::try_from(room / 3 * 2 / 41).unwrap();
        assert_eq!(document.frozen_columns(), expected);
        assert!((1..10).contains(&expected));
        assert!(document.first_column() >= expected);
    }

    #[test]
    fn the_wheel_scrolls_sideways_without_moving_the_cursor() {
        let window = view(400, 300, WindowPlacement::Normal);
        let mut document = wide();
        document.apply(Intent::Scroll(Scroll::Right { columns: 3 }), window);
        assert_eq!(document.first_column(), 3);
        document.apply(Intent::Scroll(Scroll::Right { columns: 30 }), window);
        assert_eq!(document.first_column(), 9);
        document.apply(Intent::Scroll(Scroll::Left { columns: 4 }), window);
        assert_eq!(document.first_column(), 5);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        assert_eq!(
            document.apply(Intent::Scroll(Scroll::Up { rows: 3 }), window),
            DocumentEffect::Stay
        );
    }

    fn pointing(x: u32, y: u32, mode: SelectionMode) -> Intent {
        Intent::Point {
            at: PixelPoint::new(x, y),
            mode,
        }
    }

    #[test]
    fn both_panes_draw_and_hit_test_in_window_coordinates() {
        use nene_ledger_core::{pane_ratio::PaneRatio, pane_split::PaneSplit};
        let window = view(801, 601, WindowPlacement::Normal);
        let table = document();
        for direction in [PaneSplit::SideBySide, PaneSplit::Stacked] {
            let (first, divider, second) = window.split(direction, PaneRatio::HALF);
            for (pane, other) in [(first, second), (second, first)] {
                let frame = table.frame(pane, palette());
                let (point, _) = text_at(&frame, "a");
                assert_eq!(table.cell_at(point, pane), Some(CellPosition::new(0, 0)));
                assert_eq!(table.cell_at(point, other), None);
                assert_eq!(table.cell_at(divider.origin(), pane), None);
                assert_eq!(
                    table.status_band(pane).origin().x(),
                    pane.client().origin().x()
                );
            }
        }
    }

    #[test]
    fn clicking_selects_a_body_cell_and_shift_click_extends() {
        let window = normal();
        let mut document = headed();
        // 表の所は (1, 28) から。見出しの行の下（y = 28 + 25 + 5）・1 列目（x = 1 + 41 + 5）は本体の 0 番目。
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        // 2 列目（1 列目は 3 字で 41）・本体の 1 番目を Shift で。
        document.apply(pointing(1 + 82 + 5, 28 + 55, SelectionMode::Extend), window);
        let selection = document.selection();
        assert_eq!(selection.cursor(), CellPosition::new(1, 1));
        assert!(selection.contains(0, 0) && selection.contains(1, 1));
        // 行の無い所・窓の外では選び直さない（見出しの行と行番号の列は Issue #47 で行全体・列全体を選ぶ）。
        for (x, y) in [(47, 200), (0, 0), (500, 58)] {
            document.apply(pointing(x, y, SelectionMode::Collapse), window);
            assert_eq!(document.selection(), selection, "{x} {y}");
        }
    }

    #[test]
    fn shift_with_keys_extends_the_selection() {
        let window = normal();
        let mut document = headed();
        document.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            window,
        );
        document.apply(
            Intent::Move {
                step: CursorStep::Right,
                mode: SelectionMode::Extend,
            },
            window,
        );
        let selection = document.selection();
        assert!(selection.contains(0, 0) && selection.contains(1, 1));
        let frame = document.frame(window, palette());
        // 選んだセル 4 つ ＋ 選んだ行の行番号 2 つ ＋ 選んだ列の見出し 2 つ。
        assert_eq!(fills(&frame, palette().selection()).len(), 8);
    }

    #[test]
    fn the_status_line_follows_the_cursor_in_record_numbers() {
        let window = normal();
        let mut document = headed();
        document.apply(moving(CursorStep::Down), window);
        document.apply(moving(CursorStep::Right), window);
        // 見出しがレコード 0 なので、本体の 1 番目はレコード 2（3 行目）。
        let frame = document.frame(window, palette());
        text_at(
            &frame,
            "索引を作る準備をしています · UTF-8 · カンマ区切り · LF · 2 列 · 3 行目 · 2 列目",
        );
    }

    fn copy_from(document: &mut Document, rows: &[CellRow]) -> Option<ClipboardText> {
        let DocumentEffect::Copy { first_line, count } = document.apply(Intent::Copy, normal())
        else {
            panic!("コピーなら読ませる");
        };
        let end = usize::try_from(first_line + count).ok()?;
        let start = usize::try_from(first_line).ok()?;
        document.copy_text(first_line, rows.get(start..end)?, &[])
    }

    #[test]
    fn copying_reads_the_selected_records_and_leaves_out_the_header() {
        let rows = table(&[&["id", "name"], &["1", "a"], &["2", "b\tc"]]);
        let mut document = Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        );
        let window = normal();
        document.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            window,
        );
        document.apply(
            Intent::Move {
                step: CursorStep::Right,
                mode: SelectionMode::Extend,
            },
            window,
        );
        // 本体の 0〜1 番目はレコード 1〜2。見出しは入らない。
        assert_eq!(
            document.apply(Intent::Copy, window),
            DocumentEffect::Copy {
                first_line: 1,
                count: 2
            }
        );
        let text = copy_from(&mut document, &rows).unwrap();
        assert_eq!(text.as_str(), "1\ta\r\n2\t\"b\tc\"\r\n");
        let frame = document.frame(window, palette());
        // 知らせは状態の行の右端に（集計の代わりに）。
        text_at(&frame, "2 行 × 2 列をコピーしました");
        // 次の操作で知らせは消える（1 つのセルに戻ったのでパレットの案内）。
        document.apply(moving(CursorStep::Up), window);
        document.refresh_totals();
        assert_eq!(document.right_status(), PALETTE_HINT);
    }

    #[test]
    fn copying_across_a_header_after_preamble_rows_skips_it() {
        // 前書き 1 行（レコード 0）、見出しはレコード 1。本体の 0〜1 番目はレコード 0 と 2。
        let rows = table(&[&["note"], &["id"], &["1"]]);
        let mut document = Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(1)),
            rows.clone(),
        );
        // 開いたときのカーソルはデータの 1 行目（GitHub Issue #273）。前書きの行へ上がってから広げる。
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        document.apply(moving(CursorStep::Up), normal());
        document.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        let text = copy_from(&mut document, &rows).unwrap();
        assert_eq!(text.as_str(), "note\r\n1\r\n");
    }

    #[test]
    fn a_huge_selection_is_not_copied() {
        let mut document = document();
        document.report(JobReport::Finished(IndexSummary::new(1_000_000, None)));
        document.apply(
            Intent::Move {
                step: CursorStep::Bottom,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        assert_eq!(document.apply(Intent::Copy, normal()), DocumentEffect::Stay);
        assert_eq!(
            document.right_status(),
            "選択が大きすぎるのでコピーしませんでした"
        );
        // 文字列が大きすぎるときも同じ。
        let big = vec![vec!["x".repeat(MAX_COPY_BYTES)]];
        let mut small = Document::open(String::from("t"), summary(), None, cell_rows(&big));
        assert_eq!(small.copy_text(0, &cell_rows(&big), &[]), None);
        assert_eq!(
            small.right_status(),
            "選択が大きすぎるのでコピーしませんでした"
        );
    }

    /// 書いた文字の一覧。
    fn all_texts(frame: &Frame) -> Vec<&str> {
        frame
            .commands()
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { text, .. } => Some(text.as_str()),
                DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect()
    }

    /// 列の幅（最大 40 字）に収まらない値は `…` で省略して描き、ちょうど収まる値はそのまま描く（GitHub Issue #7）。
    #[test]
    fn values_wider_than_the_column_end_with_an_ellipsis() {
        let long = "x".repeat(60);
        let exact = "y".repeat(40);
        let rows = table(&[&["id", "note"], &["1", &long], &["2", &exact]]);
        let document = closed(opened_with(&rows));
        let frame = document.frame(normal(), palette());
        let texts = all_texts(&frame);
        assert!(
            texts.contains(&format!("{}…", "x".repeat(38)).as_str()),
            "{texts:?}"
        );
        assert!(texts.contains(&exact.as_str()));
        assert!(!texts.contains(&long.as_str()));
    }

    /// 上限で切り詰めた行は、詳細ペインの見出しの行に切り詰めたことと全体の大きさを出す。行を差し替えると外れる
    /// （GitHub Issue #36）。コピーの知らせも切り詰めた値の行を数える。
    #[test]
    fn a_cut_row_says_so_in_the_detail_pane_and_in_the_copy_notice() {
        let rows = table(&[&["id", "memo"], &["1", "short"], &["2", "zzzz"]]);
        let mut document = opened_with(&rows);
        document.set_detail(DetailPane::Open);
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.mark_cut(vec![CutRecord::new(2, Some(2 * 1_048_576))]);
        document.apply(moving(CursorStep::Down), normal());
        let texts = |shown: &Document| -> Vec<String> {
            all_texts(&shown.frame(normal(), palette()))
                .into_iter()
                .map(String::from)
                .collect()
        };
        let cut_line = "2.0 MiB";
        assert!(
            texts(&document).iter().any(|text| text.contains(cut_line)),
            "{:?}",
            texts(&document)
        );
        document.apply(Intent::SelectAll, normal());
        let copied = document.copy_text(1, &rows[1..], &[CutRecord::new(2, None)]);
        assert!(copied.is_some());
        assert_eq!(
            document.notice,
            Some(Notice::Copied {
                rows: 2,
                columns: 2,
                cut: 1
            })
        );
        // 行を差し替えると、切り詰めの印は外れる（読み直した行の分を app が渡し直す）。
        document.show(1, rows[1..].to_vec());
        assert!(!texts(&document).iter().any(|text| text.contains(cut_line)));
    }

    /// 表示上限で切った部分の列数を、行全体の不足や欠損とみなさない（GitHub Issue #569）。
    #[test]
    fn truncated_row_shape_is_unknown_in_the_gutter_and_detail() {
        let rows = table(&[&["id", "memo"], &["partial"]]);
        let mut document = opened_with(&rows);
        document.set_detail(DetailPane::Open);
        document.mark_cut(vec![CutRecord::new(1, Some(2_000_000))]);
        let frame = document.frame(normal(), palette());
        assert!(
            !all_texts(&frame)
                .iter()
                .any(|text| text.contains("列の数が違う"))
        );
        assert!(!frame.commands().iter().any(|command| matches!(command,
            DrawCommand::Text { text, color, .. } if text == "2" && *color == palette().danger()
        )));
        document.apply(moving(CursorStep::Right), normal());
        assert!(matches!(
            document.detail_content(&mut None),
            DetailContent::Cut { value: "", .. }
        ));
        document.mark_cut(Vec::new());
        assert_eq!(document.detail_content(&mut None), DetailContent::Missing);
        let complete_frame = document.frame(normal(), palette());
        assert!(
            all_texts(&complete_frame)
                .iter()
                .any(|text| text.contains("列の数が違う"))
        );
    }

    #[test]
    fn transform_display_uses_raw_cells_for_table_detail_and_checks() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut doc = indexed_editable();
        let check = crate::column_check::ColumnCheck::parse("check 1 trim", None).unwrap();
        let view = crate::query_results::QueryResults::new(
            String::from(":check 1 trim"),
            vec![0],
            0,
            None,
        )
        .with_checks(vec![check]);
        doc.project(Some(view));
        doc.show(0, table(&[&["\t abc  ", "b"]]));
        let before = doc.fault_lines();
        let step = ColumnTransform {
            column: ColumnId::Source(0),
            header: None,
            rule: Transform::Trim,
        };
        doc.history.record_transform(step, &mut doc.edits);
        assert_eq!(doc.detail_content(&mut None), DetailContent::Value("abc"));
        assert!(doc.fault_lines()[0].contains("修正済"));
        assert!(
            doc.frame(normal(), palette())
                .commands()
                .iter()
                .any(|command| matches!(command,DrawCommand::Text{text,..} if text=="abc"))
        );
        doc.apply(Intent::Undo, normal());
        assert_eq!(doc.fault_lines(), before);
        assert_eq!(
            doc.detail_content(&mut None),
            DetailContent::Value("\t abc  ")
        );
    }

    #[test]
    fn column_check_faults_keep_unread_fields_separate_and_reject_stale_jumps() {
        let mut doc = indexed_editable();
        let rule = crate::column_check::ColumnCheck::parse("check 2 num", None).unwrap();
        let view =
            crate::query_results::QueryResults::new(String::from(":check 2 num"), vec![0], 0, None)
                .with_checks(vec![rule]);
        doc.project(Some(view));
        doc.show(0, table(&[&["1", "bad"]]));
        doc.apply(moving(CursorStep::Left), normal());
        assert_eq!(doc.selection().cursor().column(), 0);
        let old = doc.fault_lines();
        assert!(old[0].contains("数値"));
        doc.mark_cut(vec![CutRecord::new(0, None)]);
        let pending = doc.fault_lines();
        assert!(pending[0].contains("未判定"));
        assert!(doc.focus_fault(0, &old, normal()).is_none());
        doc.mark_cut(vec![]);
        doc.show(0, table(&[&["1", "2"]]));
        let fixed = doc.fault_lines();
        assert!(fixed[0].contains("修正済"));
        assert!(doc.focus_fault(0, &fixed, normal()).is_none());
        assert_eq!(doc.selection().cursor().column(), 0);
    }

    #[test]
    fn truncated_row_cannot_be_trimmed_from_its_partial_width() {
        let rows = table(&[&["a", "b"], &["1", "2", "partial"]]);
        let mut document = opened_with(&rows);
        document.mark_cut(vec![CutRecord::new(1, None)]);
        document.apply(Intent::TrimExtraCells, normal());
        assert!(document.edits().is_empty());
        assert!(!document.has_unsaved());
        assert_eq!(document.notice, Some(Notice::EditCut));
    }

    /// 索引を作り終えたら 1 度だけ数える範囲を渡し、数えた行の数を状態の行に F8 と出す。行を足すと出さない（直した後の
    /// 数はファイルと違いうる）。数えた数が 0 なら出さない（GitHub Issue #391・ADR 0038）。
    #[test]
    fn ragged_rows_of_the_whole_file_are_counted_once_and_shown_until_edited() {
        let rows = table(&[&["a", "b", "c"], &["1", "2"], &["3", "4", "5"]]);
        let mut document = opened_with(&rows);
        assert_eq!(document.structure_scope(), None);
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        assert_eq!(
            document.structure_scope(),
            Some((3, Some(HeaderRows::single(0)), Some(3)))
        );
        assert_eq!(document.structure_scope(), None);
        assert!(!document.status().contains("（F8）"));
        let mut counts = StructureCounts::empty();
        counts.add(StructureProblem::Columns);
        document.structure_report(counts);
        // カーソルの位置によらず、全種類の件数を合計して出す（ADR 0038）。
        assert!(
            document
                .status()
                .contains("行） · 構造の問題 1 件（問題の一覧） · "),
            "{}",
            document.status()
        );
        document.apply(moving(CursorStep::Down), normal());
        assert!(
            document
                .status()
                .contains("行） · 構造の問題 1 件（問題の一覧） · "),
            "{}",
            document.status()
        );
        document.apply(Intent::InsertRows(RowPlace::Below), normal());
        assert!(!document.status().contains("（F8）"));
        let mut clean = opened_with(&rows);
        clean.structure_report(StructureCounts::empty());
        assert!(!clean.status().contains("（F8）"));
    }

    /// 状態の行の左の文言は、収まらなければ後ろの項目から落として「…」を付ける（GitHub Issue #409）。
    #[test]
    fn the_left_status_drops_trailing_items_to_fit() {
        let status = "データ 300 行 · UTF-8 · タブ区切り · 2 行目 · 1 列目";
        assert_eq!(fitted_status(status, 80), status);
        assert_eq!(
            fitted_status(status, 40),
            "データ 300 行 · UTF-8 · タブ区切り · …"
        );
        assert_eq!(fitted_status(status, 20), "データ 300 行 · …");
        assert_eq!(fitted_status(status, 5), status);
    }

    #[test]
    fn moved_sources_make_find_pass_use_display_bounds_and_keep_the_selected_span() {
        let rows = table(&[&["sku"], &["a"], &["b"], &["c"]]);
        let mut document = opened_with(&rows);
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        let first = document.rows.remove(1, 1);
        document.rows.restore(3, first);
        document.apply(extending(CursorStep::Down), normal());
        assert!(document.scope_find_to_selection().is_some());
        let scope = document.find_scope(FindQuery::new("a", FindOptions::standard()));
        let at = (1, 0);
        for (forward, bounds) in [
            (true, [FindBound::After(Some(at)), FindBound::After(None)]),
            (
                false,
                [FindBound::Before(Some(at)), FindBound::Before(None)],
            ),
        ] {
            let mut run = FindRun::new(scope.clone(), forward, at, document.next_search_stamp());
            for bound in bounds {
                assert_eq!(document.find_pass(&run), FindPass::new(2, 2, bound));
                run.wrap();
            }
        }
    }

    /// 範囲に限っているとき、裏の仕事が読むのは範囲のレコードだけ（照らすかは `FindScope` が決める・GitHub Issue #534）。
    #[test]
    fn a_scoped_find_reads_only_the_records_of_its_range() {
        let rows = table(&[&["sku", "name"], &["1", "a"], &["2", "b"], &["3", "c"]]);
        let mut document = opened_with(&rows);
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        assert_eq!(document.find_span(), None);
        document.apply(moving(CursorStep::Down), normal());
        document.apply(extending(CursorStep::Down), normal());
        assert!(document.scope_find_to_selection().is_some());
        assert_eq!(document.find_span(), Some((2, 2)));
        // 範囲より前だけの 1 回分は、読むものが無い。頭からの 1 回分は範囲だけ。
        let early = document.narrowed(FindPass::new(0, 2, FindBound::After(None)));
        assert_eq!(early.count(), 0);
        let whole = document.narrowed(FindPass::new(0, 4, FindBound::After(None)));
        assert_eq!((whole.first(), whole.count()), (2, 2));
    }

    /// 欄を開いた後に行の並びを変えたら（行を足した）、覚えた範囲は別の行を指すので、限定を外して全部を探す。セルの値を
    /// 書き換えただけなら外れない（GitHub Issue #536）。
    #[test]
    fn a_find_range_is_dropped_when_the_rows_are_rearranged() {
        let rows = table(&[&["sku", "name"], &["1", "a"], &["2", "b"], &["3", "c"]]);
        let mut document = opened_with(&rows);
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        document.apply(moving(CursorStep::Down), normal());
        document.apply(extending(CursorStep::Down), normal());
        assert!(document.scope_find_to_selection().is_some());
        typed(&mut document, "x");
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.find_span(), Some((2, 2)));
        document.apply(Intent::InsertRows(RowPlace::Above), normal());
        assert_eq!(document.find_span(), None);
        assert_eq!(document.find_rows(), None);
        assert_eq!(document.find_columns(), None);
    }

    /// 範囲が見出しの行をまたいでも（前書きからデータまでを選ぶ）、範囲の最後の行まで照らす（GitHub Issue #526）。
    #[test]
    fn a_find_range_across_the_header_rows_reaches_its_last_row() {
        let (mut document, rows) = two_header_rows();
        // 本体の 0（前書き）〜2（最後のデータの行）の 2 列。
        document.apply(extending(CursorStep::Down), normal());
        document.apply(extending(CursorStep::Down), normal());
        document.apply(extending(CursorStep::Right), normal());
        assert!(document.scope_find_to_selection().is_some());
        let scope = document.find_scope(FindQuery::new("0", FindOptions::standard()));
        let table_rows = &rows;
        let cells = |record: usize| {
            move |index: usize| {
                table_rows
                    .get(record)
                    .and_then(|row| row.get(index))
                    .map(String::from)
            }
        };
        assert_eq!(
            scope.first_in_row(RowId::Source(3), 0..2, cells(3)),
            Some(1)
        );
        assert_eq!(
            scope.first_in_row(RowId::Source(4), 0..2, cells(4)),
            Some(1)
        );
    }

    /// 見出しの行に無いセル（見出しが本体より短い）の名前を直すと、すぐに列の名前に出る。名前の変更を戻しても、本体の
    /// カーソルは動かない（GitHub Issue #526）。
    #[test]
    fn a_name_for_a_missing_header_cell_shows_at_once_and_undo_keeps_the_cursor() {
        let rows = table(&[&["id"], &["1", "a"], &["2", "b"]]);
        let mut document = opened_with(&rows);
        document.apply(moving(CursorStep::Down), normal());
        document.apply(moving(CursorStep::Right), normal());
        let cursor = document.selection().cursor();
        document.apply(Intent::Edit(EditTarget::Header), normal());
        typed(&mut document, "name");
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.column_name(1).as_deref(), Some("name"));
        document.apply(Intent::Undo, normal());
        assert_eq!(document.column_name(1), None);
        assert_eq!(document.selection().cursor(), cursor);
    }

    /// UI が測った字の送り幅が届いたら、見積もりでは入り切らない列（幅の広い英字）を広げる。狭めはしない（GitHub
    /// Issue #528）。
    #[test]
    fn measured_advances_widen_columns_that_the_estimate_made_too_narrow() {
        let rows = table(&[&["memo", "id"], &["mmmmmm", "1"]]);
        let mut document = opened_with(&rows);
        assert_eq!(document.widths().columns(), [6, MIN_COLUMN_COLUMNS]);
        // `m` が半角の 2 倍の幅の字体。
        let mut advances = CharAdvances::uniform(8);
        advances.set('m', 16 * SUBPIXELS);
        document.set_advances(&advances);
        // id の 2 字と列メニューの 3 字。手動幅は別に保持する。
        assert_eq!(document.widths().columns(), [12, 5]);
        // 後から窓に入って初めて幅が決まる列（ここでは 3 列目が増えた）も、測った幅で決まる。決めてある列は変えない。
        document.show(
            0,
            table(&[&["memo", "id", "www"], &["mmmmmmmm", "1", "mm"]]),
        );
        assert_eq!(document.widths().columns(), [12, 5, 4]);
        // 等幅に戻っても（文字の大きさを変えた後など）、狭めない。
        document.set_advances(&CharAdvances::uniform(8));
        assert_eq!(document.widths().columns(), [12, 5, 4]);
        assert!(document.advances().is_some());
    }

    /// パレット「閉じていない引用符の行へ飛ぶ」は、索引が覚えた行へカーソルを動かす。行を足していれば、足した後の
    /// 位置で数える。無ければ（索引を作っている途中も）知らせる（ADR 0018 の決定 2・GitHub Issue #519）。
    #[test]
    fn the_palette_jumps_to_the_row_of_the_unclosed_quote() {
        let rows = table(&[&["a", "b"], &["1", "x"], &["2", "y"], &["3", "\"z"]]);
        let mut document = opened_with(&rows);
        // 開いた直後（表にまだ 1 度も操作していない）でも動く。
        assert_eq!(
            document.go_to_unclosed_quote(normal()),
            DocumentEffect::Stay
        );
        assert_eq!(
            document.notice,
            Some(Notice::Find(FindNotice::NoUnclosedQuote))
        );
        let summary = IndexSummary::new(4, Some(20)).with_unclosed_record(Some(3));
        document.report(JobReport::Finished(summary));
        document.go_to_unclosed_quote(normal());
        // 見出しの 1 行を除いた、本体の 3 番目（0 始まりで 2）の行。列はそのまま。
        assert_eq!(document.selection().cursor(), CellPosition::new(2, 0));
        assert!(
            document
                .status()
                .contains("4 行目の引用符が閉じていません（20 バイト目）")
        );
    }

    /// 1 つの範囲で 2 つ以上のセルを選んで検索・置換の欄を開くと、照らす行と列をその範囲に限り、名札に行と列を出す。
    /// 範囲の外の当たりは探さず、置き換えもしない。1 つのセルだけなら全部に戻る（FIND-01・GitHub Issue #513）。
    #[test]
    fn find_and_replace_are_scoped_to_a_selected_block() {
        let rows = table(&[
            &["sku", "name", "note"],
            &["1", "free", "free"],
            &["2", "free", "x"],
            &["3", "free", "free"],
        ]);
        let mut document = opened_with(&rows);
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        // 2〜3 行目（本体の 2・3 番目）の name〜note を選ぶ。
        document.apply(moving(CursorStep::Down), normal());
        document.apply(moving(CursorStep::Right), normal());
        document.apply(extending(CursorStep::Down), normal());
        document.apply(extending(CursorStep::Right), normal());
        assert_eq!(
            document.scope_find_to_selection().as_deref(),
            Some("範囲: 3〜4 行目 × name〜note（2 列）")
        );
        let scope = document.find_scope(FindQuery::new("free", FindOptions::standard()));
        let table_rows = &rows;
        let cells = |record: usize| {
            move |index: usize| {
                table_rows
                    .get(record)
                    .and_then(|row| row.get(index))
                    .map(String::from)
            }
        };
        // 範囲の外の行（1 行目のデータ）は当たらず、範囲の中は当たる。列も範囲の中だけ。
        assert_eq!(scope.first_in_row(RowId::Source(1), 0..3, cells(1)), None);
        assert_eq!(
            scope.first_in_row(RowId::Source(2), 0..3, cells(2)),
            Some(1)
        );
        assert_eq!(scope.last_in_row(RowId::Source(3), 0..3, cells(3)), Some(2));
        assert!(
            scope
                .replaced_cell((RowId::Source(1), 1), &cells(1), "paid")
                .is_none()
        );
        assert!(
            scope
                .replaced_cell((RowId::Source(2), 1), &cells(2), "paid")
                .is_some()
        );
        // 1 つのセルだけを選んで開き直せば、全部に戻る。
        document.apply(moving(CursorStep::Up), normal());
        assert_eq!(document.scope_find_to_selection(), None);
        let all = document.find_scope(FindQuery::new("free", FindOptions::standard()));
        assert_eq!(all.first_in_row(RowId::Source(1), 0..3, cells(1)), Some(1));
    }

    /// 列全体を選んで検索・置換の欄を開くと、照らす列をその列に限り、名札を返す。選びを替えて開き直せば全部に戻る
    /// （GitHub Issue #411）。
    #[test]
    fn find_and_replace_are_scoped_to_whole_selected_columns() {
        let rows = table(&[&["sku", "name", "note"], &["1", "free", "free"]]);
        let mut document = opened_with(&rows);
        document.report(JobReport::Finished(IndexSummary::new(2, None)));
        assert_eq!(document.scope_find_to_selection(), None);
        document.apply(moving(CursorStep::Right), normal());
        document.apply(Intent::SelectColumns, normal());
        assert_eq!(
            document.scope_find_to_selection().as_deref(),
            Some("範囲: name")
        );
        let scope = document.find_scope(FindQuery::new("free", FindOptions::standard()));
        let source = |index: usize| ["1", "free", "free"].get(index).map(|v| String::from(*v));
        assert_eq!(scope.first_in_row(RowId::Source(1), 0..3, source), Some(1));
        assert_eq!(scope.last_in_row(RowId::Source(1), 0..3, source), Some(1));
        document.apply(extending(CursorStep::Right), normal());
        assert_eq!(
            document.scope_find_to_selection().as_deref(),
            Some("範囲: name〜note（2 列）")
        );
        document.apply(moving(CursorStep::Down), normal());
        assert_eq!(document.scope_find_to_selection(), None);
    }

    /// カーソルの行の見出しより後ろのセルを消す。1 手で戻せ、見出しより多くない行と見出しの無い表では消さない
    /// （GitHub Issue #413）。
    #[test]
    fn extra_cells_after_the_header_are_trimmed_and_undone() {
        let rows = table(&[&["a", "b"], &["1", "2", "x", "y"], &["3", "4"]]);
        let mut document = opened_with(&rows);
        document.apply(Intent::TrimExtraCells, normal());
        assert_eq!(
            document.edits().get(RowId::Source(1), ColumnId::Source(2)),
            Some(&CellValue::Absent)
        );
        assert_eq!(
            document.edits().get(RowId::Source(1), ColumnId::Source(3)),
            Some(&CellValue::Absent)
        );
        assert_eq!(document.notice, Some(Notice::Trim(Some(2))));
        assert!(document.has_unsaved());
        document.apply(Intent::Undo, normal());
        assert!(document.edits().is_empty());
        document.apply(moving(CursorStep::Down), normal());
        document.apply(Intent::TrimExtraCells, normal());
        assert_eq!(document.notice, Some(Notice::Trim(Some(0))));
        assert!(document.edits().is_empty());
        let mut headless = editable();
        headless.apply(Intent::TrimExtraCells, normal());
        assert_eq!(headless.notice, Some(Notice::Trim(None)));
    }

    fn opened_with(rows: &[CellRow]) -> Document {
        Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.to_vec(),
        )
    }

    #[test]
    fn the_pane_shows_the_full_value_of_the_cursor_cell() {
        let rows = table(&[&["id", "note"], &["1", "東京都千代田区\n丸の内"]]);
        let mut document = opened_with(&rows);
        assert_eq!(document.detail(), DetailPane::Open);
        let window = view(1250, 400, WindowPlacement::Normal);
        document.apply(moving(CursorStep::Right), window);
        let frame = document.frame(window, palette());
        let texts = all_texts(&frame);
        for wanted in [
            "note",
            "2 行目　2 列目　11 文字　UTF-8 で 31 バイト　¶ 改行 1　全角2換算 21 桁",
            "Ctrl+Shift+U で閉じる",
            "東京都千代田区",
            "丸の内",
        ] {
            assert!(texts.contains(&wanted), "{wanted} が無い: {texts:?}");
        }
        // 本文の左に幅 3 の帯。直していない間は控えめな線の色で、直している間だけカーソルの色になる。
        assert!(
            fills(&frame, palette().chrome_rule())
                .iter()
                .any(|rect| rect.size().width() == 3)
        );
        assert!(
            !fills(&frame, palette().cursor())
                .iter()
                .any(|rect| rect.size().width() == 3)
        );
    }

    #[test]
    fn the_pane_says_why_there_is_no_value() {
        let rows = table(&[&["a", "b"], &["", "x"], &["only"]]);
        let window = view(400, 400, WindowPlacement::Normal);
        let mut document = opened_with(&rows);
        assert!(all_texts(&document.frame(window, palette())).contains(&"〈空のセル〉"));
        document.apply(moving(CursorStep::Down), window);
        document.apply(moving(CursorStep::Right), window);
        let texts_missing = document.frame(window, palette());
        assert!(all_texts(&texts_missing).contains(&"〈この行にはこの列のセルが無い〉"));
        // 見出しが無いときは列の番号を名前にし、補助の情報は行だけ。
        let mut bare = Document::open(String::from("t"), summary(), None, rows.clone());
        bare.show(50, rows.clone());
        let texts_out = bare.frame(window, palette());
        let texts = all_texts(&texts_out);
        assert!(texts.contains(&"〈カーソルの行は見えている範囲の外〉"));
        assert!(texts.contains(&"1 列目") && texts.contains(&"1 行目"));
    }

    #[test]
    fn a_long_value_ends_with_the_count_of_hidden_lines() {
        let long = (1..=8_u32)
            .map(|n| alloc::format!("{n}"))
            .collect::<Vec<_>>()
            .join("\n");
        let rows = vec![vec![String::from("h")], vec![long]];
        let document = opened_with(&cell_rows(&rows));
        let frame = document.frame(view(400, 400, WindowPlacement::Normal), palette());
        let texts = all_texts(&frame);
        // 5 行のうち 4 行を出し、残りの 4 行を数える。
        assert!(texts.contains(&"4") && !texts.contains(&"5"));
        assert!(texts.contains(&"〈あと 4 行〉"));
    }

    #[test]
    fn toggling_the_pane_gives_its_rows_back_to_the_table() {
        let window = view(400, 400, WindowPlacement::Normal);
        let mut document = opened_with(&table(&[&["h"], &["1"]]));
        let open = document.page_rows(window);
        document.apply(Intent::Detail(DetailKey::Toggle), window);
        assert_eq!(document.detail(), DetailPane::Closed);
        let closed = document.page_rows(window);
        // ペインは 158。高さ 25 の行で 6 行ぶん。
        assert_eq!(closed - open, 6);
        assert!(!all_texts(&document.frame(window, palette())).contains(&"Ctrl+Shift+U で閉じる"));
    }

    #[test]
    fn rules_separate_the_title_bar_and_the_status_line() {
        let frame = document().frame(normal(), palette());
        // タイトルバー（高さ 28）の最後の 1 画素に区切り。状態の行（中身の下・y = 274）の上端に罫線。
        // 「≡ 操作」と題名の間の縦の線（上下 7 を空ける・GitHub Issue #446）も同じ色。
        let title = fills(&frame, palette().chrome_rule());
        assert_eq!(
            title,
            vec![
                PixelRect::new(PixelPoint::new(71, 7), PixelSize::new(1, 14)),
                PixelRect::new(PixelPoint::new(0, 27), PixelSize::new(400, 1))
            ]
        );
        assert!(fills(&frame, palette().grid()).contains(&PixelRect::new(
            PixelPoint::new(1, 274),
            PixelSize::new(398, 1)
        )));
    }

    /// 文字コード `encoding` のファイルとして `rows` を開いた画面。
    fn framed_as(
        encoding: nene_ledger_core::text_encoding::TextEncoding,
        rows: &[&[&str]],
    ) -> Frame {
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::text_format::TextFormat;
        let format = FormatSummary::new(
            TextFormat::new(encoding, Dialect::rfc4180()),
            summary().line_endings(),
        );
        Document::open(
            String::from("t"),
            format,
            Some(HeaderRows::single(0)),
            table(rows),
        )
        .frame(view(1250, 400, WindowPlacement::Normal), palette())
    }

    #[test]
    fn the_pane_counts_bytes_in_the_file_encoding() {
        use nene_ledger_core::text_encoding::TextEncoding;
        // UTF-16 は 1 字 2 バイト。BOM はセルに関わらないので名前に添えない（Issue #59）。
        let utf16 = framed_as(TextEncoding::Utf16LeWithBom, &[&["id"], &["0012"]]);
        text_at(
            &utf16,
            "2 行目　1 列目　4 文字　UTF-16LE で 8 バイト　全角2換算 4 桁",
        );
        let sjis = framed_as(TextEncoding::ShiftJis, &[&["名"], &["山田ｱ"]]);
        text_at(
            &sjis,
            "2 行目　1 列目　3 文字　Shift_JIS で 5 バイト　全角2換算 5 桁",
        );
        // 絵文字や 𠮷 は Shift_JIS で必ず表せないので、バイト数の代わりにそう言う（GitHub Issue #395）。
        let emoji = framed_as(TextEncoding::ShiftJis, &[&["名"], &["𠮷田😀"]]);
        text_at(
            &emoji,
            "2 行目　1 列目　3 文字　Shift_JIS で表せない字「𠮷」U+20BB7 あり　全角2換算 6 桁",
        );
    }

    #[test]
    fn the_column_name_in_the_pane_is_not_cut_at_the_estimate() {
        let rows = table(&[&["PRODUCTID"], &["CC-9259"]]);
        let document = opened_with(&rows);
        let frame = document.frame(view(400, 400, WindowPlacement::Normal), palette());
        // 英大文字は近似の幅より長いので、名前は中身の幅 398 の半分 199 まで見せる。補助の情報は近似の 1.5 倍の後ろから。
        // 表の見出しのセルにも同じ文字があるので、後に描くペインのほうを見る。
        let name = frame
            .commands()
            .iter()
            .rev()
            .find_map(|command| match command {
                DrawCommand::Text { text, clip, .. } if text == "PRODUCTID" => Some(*clip),
                DrawCommand::Text { .. }
                | DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .unwrap();
        assert_eq!(name.size().width(), 199);
        let (aux, _) = text_at(&frame, "7字 7B 7桁");
        assert_eq!(aux.x(), 1 + 12 + 9 * 8 * 3 / 2 + 8 * 4);
    }

    #[test]
    fn zooming_changes_only_the_table_and_the_pane() {
        use nene_ledger_core::text_role::TextRole;
        let normal = view(400, 400, WindowPlacement::Normal);
        // 中身の字だけを 1.5 倍（行の高さ 25 → 37）にする。
        let zoomed = normal.with_content_metrics(GlyphMetrics::new(12, 24, 18));
        let document = closed(opened_with(&table(&[&["h"], &["1"]])));
        assert!(document.page_rows(zoomed) < document.page_rows(normal));
        let frame = document.frame(zoomed, palette());
        // タイトルバー（28）と状態の行（25）の高さは変わらない。状態の行の字は窓の部品、表の字は中身。
        let roles: Vec<(String, TextRole, PixelRect)> = frame
            .commands()
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text {
                    text, role, clip, ..
                } => Some((text.clone(), *role, *clip)),
                DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect();
        let status = roles
            .iter()
            .find(|(text, ..)| text.starts_with("索引"))
            .unwrap();
        assert_eq!(status.1, TextRole::Chrome);
        assert_eq!(status.2.size().height(), 25);
        let title = roles.iter().find(|(text, ..)| text == "t").unwrap();
        assert_eq!((title.1, title.2.size().height()), (TextRole::Chrome, 28));
        let cell = roles
            .iter()
            .find(|(text, ..)| text == "1" && text.len() == 1)
            .unwrap();
        assert_eq!(cell.1, TextRole::Content);
        // 見出しの行（中身の行の高さ 37）の下から本体。
        let (_, body) = text_at(&frame, "h");
        assert_eq!(body.size().height(), 36);
    }

    #[test]
    fn a_zoomed_pane_shows_fewer_lines_and_counts_the_rest() {
        let long = [
            "line-a", "line-b", "line-c", "line-d", "line-e", "line-f", "line-g", "line-h",
        ]
        .join("\n");
        let rows = vec![vec![String::from("h")], vec![long]];
        let document = opened_with(&cell_rows(&rows));
        // 175% 相当（行の高さ 28）: 本文は 2 行。1 行を出し、残りの 7 行を数える。
        let zoomed = view(400, 400, WindowPlacement::Normal)
            .with_content_metrics(GlyphMetrics::new(14, 28, 21));
        let frame = document.frame(zoomed, palette());
        let texts = all_texts(&frame);
        assert!(texts.contains(&"line-a") && !texts.contains(&"line-b"));
        assert!(texts.contains(&"〈あと 7 行〉"));
    }

    #[test]
    fn a_very_large_zoom_still_shows_the_first_line_of_the_value() {
        let long = ["line-a", "line-b", "line-c"].join("\n");
        let rows = vec![vec![String::from("h")], vec![long]];
        let document = opened_with(&cell_rows(&rows));
        // 300% 相当（行の高さ 48）でも本文は 2 行: 値の 1 行目と「あと 2 行」。
        let zoomed = view(400, 600, WindowPlacement::Normal)
            .with_content_metrics(GlyphMetrics::new(24, 48, 36));
        let texts_frame = document.frame(zoomed, palette());
        let texts = all_texts(&texts_frame);
        assert!(texts.contains(&"line-a") && !texts.contains(&"line-b"));
        assert!(texts.contains(&"〈あと 2 行〉"));
    }

    fn extend(document: &mut Document, step: CursorStep) -> DocumentEffect {
        document.apply(
            Intent::Move {
                step,
                mode: SelectionMode::Extend,
            },
            normal(),
        )
    }

    #[test]
    fn cut_header_editing_stays_refused_after_scrolling() {
        let mut document = headed();
        document.mark_cut(vec![CutRecord::new(0, None)]);
        assert!(!document.begin_rename(0, 0));
        document.show(2, table(&[&["2", "b"]]));
        document.mark_cut(Vec::new());
        assert!(!document.begin_rename(0, 0));
        assert_eq!(document.notice, Some(Notice::EditCut));
        assert!(document.editor().is_none());
        assert!(!document.has_unsaved());
    }

    #[test]
    fn cut_header_editing_tracks_each_header_through_row_moves_and_save() {
        for (index, insert) in [(0_usize, false), (0, true), (1, false), (1, true)] {
            let (mut document, _) = two_header_rows();
            if insert {
                let _added = document.rows.insert(0, 2);
            } else {
                let _removed = document.rows.remove(0, 1);
            }
            let source = u64::try_from(index).unwrap() + 1;
            let line = document.rows.position_of(RowId::Source(source)).unwrap();
            document.mark_cut(vec![CutRecord::new(line, None)]);
            document.show(line + 2, table(&[&["1", "10"]]));
            document.mark_cut(Vec::new());
            assert!(!document.begin_rename(index, 0));
            assert_eq!(document.expected_columns().is_none(), index == 0);
            let _read = document.saved(document.edits().clone());
            document.mark_cut(Vec::new());
            assert!(!document.begin_rename(index, 0));
            assert_eq!(document.notice, Some(Notice::EditCut));
            assert!(document.begin_rename(1 - index, 0));
            document.apply(Intent::Cancel, normal());
            assert!(!document.has_unsaved());
        }
    }

    #[test]
    fn truncated_header_is_not_a_column_count_reference_after_scrolling() {
        let mut document = headed();
        document.mark_cut(vec![CutRecord::new(0, None)]);
        assert_eq!(document.expected_columns(), None);
        document.show(1, table(&[&["1", "a", "extra"]]));
        document.mark_cut(Vec::new());
        assert_eq!(document.expected_columns(), None);
        document.trim_extra_cells(normal());
        assert!(!document.has_unsaved());
        assert_eq!(document.find_ragged(true), DocumentEffect::Stay);
        assert_eq!(document.notice, Some(Notice::Find(FindNotice::NoShape)));
    }

    #[test]
    fn truncated_totals_do_not_publish_a_visible_prefix() {
        let mut document = headed();
        extend(&mut document, CursorStep::Down);
        document.refresh_totals();
        assert!(matches!(document.totals, SelectionTotals::Counted(_)));
        document.mark_cut(vec![CutRecord::new(1, None)]);
        document.refresh_totals();
        assert!(!matches!(document.totals, SelectionTotals::Counted(_)));
        document.mark_cut(Vec::new());
        document.refresh_totals();
        assert!(matches!(document.totals, SelectionTotals::Counted(_)));
    }

    #[test]
    fn truncated_totals_from_rereading_exclude_headers_and_unselected_rows() {
        let rows = table(&[&["id", "n"], &["1", "10"], &["2", "20"]]);
        let mut document = headed();
        extend(&mut document, CursorStep::Down);
        document.show(2, table(&[&["2", "20"]]));
        assert!(matches!(
            document.refresh_totals(),
            TotalsRequest::Read { .. }
        ));
        document.count_totals(0, (&rows, &[CutRecord::new(1, None)]));
        assert_eq!(document.totals, SelectionTotals::Truncated);
        assert_eq!(
            document.right_status(),
            "長い行の全体を読めないので、合計を出せません"
        );
        document.count_totals(
            0,
            (&rows, &[CutRecord::new(0, None), CutRecord::new(3, None)]),
        );
        assert!(matches!(document.totals, SelectionTotals::Counted(_)));
    }

    #[test]
    fn a_single_cell_has_no_totals_and_a_range_is_counted_without_the_header() {
        let mut document = headed();
        assert_eq!(document.refresh_totals(), TotalsRequest::Settled);
        assert_eq!(document.right_status(), PALETTE_HINT);
        extend(&mut document, CursorStep::Down);
        extend(&mut document, CursorStep::Right);
        // 見えている行の中なので読み直さない。見出しの id と name は数えない。
        assert_eq!(document.refresh_totals(), TotalsRequest::Settled);
        assert_eq!(
            document.right_status(),
            "件数 4 · 合計 3 · 平均 1.5 · 範囲 1〜2 · 数でない 2"
        );
        // 右端のパレットの案内の代わりに描く。
        let frame = document.frame(view(1000, 300, WindowPlacement::Normal), palette());
        let (totals, _) = text_at(
            &frame,
            "件数 4 · 合計 3 · 平均 1.5 · 範囲 1〜2 · 数でない 2",
        );
        assert!(totals.x() > 500);
        assert!(!frame.commands().iter().any(|command| matches!(
            command,
            DrawCommand::Text { text, .. } if text == PALETTE_HINT
        )));
        // 1 つのセルに戻せば消える。
        document.apply(moving(CursorStep::Up), normal());
        document.refresh_totals();
        assert_eq!(document.right_status(), PALETTE_HINT);
    }

    /// 範囲に列の数が見出しと違う行があれば、その場の集計の頭にその数を言い、注意の色で描く（GitHub Issue #329）。
    #[test]
    fn totals_over_rows_with_another_number_of_cells_say_so() {
        let rows = table(&[&["id", "n"], &["1", "10"], &["2", "20", "x"], &["3", "30"]]);
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows,
        ));
        document.apply(moving(CursorStep::Right), normal());
        extend(&mut document, CursorStep::Down);
        extend(&mut document, CursorStep::Down);
        assert_eq!(document.refresh_totals(), TotalsRequest::Settled);
        let wanted =
            "列の数が違う行 1 を含む · 件数 3 · 合計 60 · 平均 20 · 範囲 10〜30 · 数でない 0";
        assert_eq!(document.right_status(), wanted);
        let frame = document.frame(view(1000, 300, WindowPlacement::Normal), palette());
        assert!(frame.commands().iter().any(|command| matches!(
            command,
            DrawCommand::Text { text, color, .. } if text == wanted && *color == palette().danger()
        )));
    }

    #[test]
    fn edited_totals_match_after_rereading_and_undo() {
        let mut document = headed();
        document.apply(moving(CursorStep::Down), normal());
        extend(&mut document, CursorStep::Up);
        assert_eq!(document.refresh_totals(), TotalsRequest::Settled);
        assert!(document.right_status().contains("合計 3"));
        let original = document.selection;
        document.apply(moving(CursorStep::Up), normal());
        typed(&mut document, "-2");
        document.apply(Intent::Confirm, normal());
        extend(&mut document, CursorStep::Up);
        assert_eq!(document.selection, original);
        assert_eq!(document.refresh_totals(), TotalsRequest::Settled);
        assert!(
            document.right_status().contains("合計 0"),
            "{}",
            document.right_status()
        );
        let before = document.totals;
        document.count_totals(1, (&table(&[&["1", "a"], &["2", "b"]]), &[]));
        assert_eq!(document.totals, before);
        document.apply(Intent::Undo, normal());
        extend(&mut document, CursorStep::Down);
        document.refresh_totals();
        assert!(document.right_status().contains("合計 3"));
    }

    #[test]
    fn a_range_outside_the_visible_rows_is_read_and_counted() {
        let rows = table(&[&["id", "n"], &["1", "0.1"], &["2", "0.2"]]);
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ));
        extend(&mut document, CursorStep::Down);
        extend(&mut document, CursorStep::Right);
        // 表示が 2 行目からだけになると、選んだ範囲の 1 行目が見えていない。
        document.show(2, table(&[&["2", "0.2"]]));
        assert_eq!(
            document.refresh_totals(),
            TotalsRequest::Read {
                first_line: 1,
                count: 2
            }
        );
        assert_eq!(document.right_status(), PALETTE_HINT);
        // 見出しのレコードを含めて渡されても除く。
        document.count_totals(0, (&rows, &[]));
        assert_eq!(
            document.right_status(),
            "件数 4 · 合計 3.3 · 平均 0.825 · 範囲 0.1〜2 · 数でない 0"
        );
        // 範囲が変わらなければ作り直さない。
        assert_eq!(document.refresh_totals(), TotalsRequest::Unchanged);
    }

    #[test]
    fn projected_totals_scan_only_the_selected_source_lines() {
        let mut document = headed();
        let end = MAX_TOTAL_ROWS + 4;
        document.report(JobReport::Finished(IndexSummary::new(end + 1, None)));
        let positions = (1..=end).rev().filter(|&line| line != 3).collect();
        document.project(Some(crate::query_results::QueryResults::new(
            String::from(":sort 1 number desc"),
            positions,
            0,
            None,
        )));
        document.selection = Selection::at(CellPosition::new(1, 0)).moved(
            CellPosition::new(MAX_TOTAL_ROWS + 1, 0),
            SelectionMode::Extend,
        );
        let expected: Vec<_> = (2..end).filter(|&line| line != 3).collect();
        assert_eq!(
            document.refresh_totals(),
            TotalsRequest::Background {
                first_line: 2,
                count: end - 2,
                projected: crate::projected_rows::ProjectedRows::new(&expected),
            }
        );
        assert_eq!(document.refresh_totals(), TotalsRequest::Unchanged);
        assert_eq!(
            document.apply(Intent::Cancel, normal()),
            DocumentEffect::StopTotals
        );
        assert!(document.projected());
        document.totals_report(SelectionTotals::Counted(SelectionStats::empty()));
        assert_eq!(document.totals, SelectionTotals::Stopped);
        document.apply(Intent::Cancel, normal());
        assert!(!document.projected());
    }

    #[test]
    fn a_range_over_the_row_limit_is_counted_in_the_background_and_esc_stops_it() {
        let mut document = headed();
        let records = MAX_TOTAL_ROWS + 2;
        document.report(JobReport::Finished(IndexSummary::new(records, None)));
        extend(&mut document, CursorStep::Bottom);
        // 見出しのレコード 0 の次から最後まで。
        assert_eq!(
            document.refresh_totals(),
            TotalsRequest::Background {
                first_line: 1,
                count: MAX_TOTAL_ROWS + 1,
                projected: None,
            }
        );
        assert_eq!(
            document.totals_scope(),
            (
                vec![RowBand::new(
                    1..=MAX_TOTAL_ROWS + 1,
                    vec![core::ops::RangeInclusive::new(0, 1)]
                )],
                Some(HeaderRows::single(0))
            )
        );
        assert_eq!(
            document.right_status(),
            "合計を計算しています 0%（Esc でやめる）"
        );
        let total = MAX_TOTAL_ROWS + 1;
        document.totals_report(SelectionTotals::Counting(JobProgress::new(
            total / 2,
            total,
            None,
        )));
        assert_eq!(
            document.right_status(),
            "合計を計算しています 49%（Esc でやめる）"
        );
        // 数えている間の Esc は止めさせる。
        assert_eq!(
            document.apply(Intent::Cancel, normal()),
            DocumentEffect::StopTotals
        );
        document.totals_report(SelectionTotals::Stopped);
        assert_eq!(document.right_status(), "合計の計算をやめました");
        // 止めた後の Esc と、遅れて来た知らせは何もしない。
        assert_eq!(
            document.apply(Intent::Cancel, normal()),
            DocumentEffect::Stay
        );
        document.totals_report(SelectionTotals::Counted(SelectionStats::empty()));
        assert_eq!(document.right_status(), "合計の計算をやめました");
    }

    /// 見出しと 99 行の本体（索引を作り終えた）。
    fn tall() -> Document {
        let mut document = headed();
        document.report(JobReport::Finished(IndexSummary::new(100, None)));
        document
    }

    fn pressing(at: PixelPoint, mode: SelectionMode) -> Intent {
        Intent::Point { at, mode }
    }

    fn center(rect: PixelRect) -> PixelPoint {
        PixelPoint::new(
            rect.origin().x() + rect.size().width() / 2,
            rect.origin().y() + rect.size().height() / 2,
        )
    }

    fn vertical(document: &Document, window: WindowView) -> ScrollBar {
        document
            .bars(window)
            .bar(ScrollOrientation::Vertical)
            .expect("縦のスクロールバー")
    }

    #[test]
    fn a_tall_table_gets_a_vertical_bar_and_the_page_excludes_it() {
        let window = normal();
        assert!(headed().bars(window).bars().next().is_none());
        let document = tall();
        let scrollbar = vertical(&document, window);
        // 縦のバーだけ。表の所 398 のうち 17 を取る。
        assert!(
            document
                .bars(window)
                .bar(ScrollOrientation::Horizontal)
                .is_none()
        );
        assert_eq!(document.bars(window).body().size().width(), 398 - 17);
        assert_eq!(scrollbar.axis().total(), 99);
        let frame = document.frame(window, palette());
        assert_eq!(fills(&frame, palette().scroll_thumb()).len(), 1);
        // バーの上を押してもセルは選ばない。
        let mut pressed = tall();
        pressed.apply(
            pressing(center(scrollbar.track()), SelectionMode::Collapse),
            window,
        );
        assert_eq!(pressed.selection().cursor(), CellPosition::new(0, 0));
    }

    #[test]
    fn dragging_the_thumb_scrolls_and_shows_the_row_tip() {
        let window = normal();
        let mut document = tall();
        let scrollbar = vertical(&document, window);
        let thumb = scrollbar.thumb_rect(false);
        assert_eq!(
            document.apply(pressing(center(thumb), SelectionMode::Collapse), window),
            DocumentEffect::Stay
        );
        // つまみを溝の下の端まで引くと末尾へ。
        let end = PointerPoint::new(390, 2_000);
        let DocumentEffect::Read { first_body } = document.apply(Intent::Drag { at: end }, window)
        else {
            panic!("縦に動く");
        };
        assert_eq!(first_body, 99 - document.page_rows(window));
        let frame = document.frame(window, palette());
        assert!(frame.commands().iter().any(|command| matches!(
            command,
            DrawCommand::Text { text, .. } if text == "2 行目"
        )));
        // 離したら札は消え、ドラッグは終わる。
        document.apply(Intent::Release, window);
        assert_eq!(
            document.apply(Intent::Drag { at: end }, window),
            DocumentEffect::Stay
        );
    }

    #[test]
    fn pressing_the_track_pages_and_repeats_after_a_delay_until_the_thumb_arrives() {
        let window = normal();
        let mut document = tall();
        let scrollbar = vertical(&document, window);
        let page = document.page_rows(window);
        let below = PixelPoint::new(
            center(scrollbar.track()).x(),
            scrollbar.track().origin().y() + scrollbar.length() - 2,
        );
        assert_eq!(
            document.apply(pressing(below, SelectionMode::Collapse), window),
            DocumentEffect::Read { first_body: page }
        );
        assert!(document.wants_ticks());
        assert_eq!(
            document.tick(REPEAT_DELAY_TICKS, window),
            DocumentEffect::Stay
        );
        assert_eq!(
            document.tick(1, window),
            DocumentEffect::Read { first_body: page }
        );
        // つまみが指の位置まで来たら止まる（表示が末尾へ動いた後）。
        let last = table(&[&["98", "x"]]);
        document.show(99, last.clone());
        assert_eq!(document.tick(1, window), DocumentEffect::Stay);
        document.apply(Intent::Release, window);
        assert!(!document.wants_ticks());
    }

    #[test]
    fn shift_pressing_the_track_jumps_there_and_keeps_dragging() {
        let window = normal();
        let mut document = tall();
        let scrollbar = vertical(&document, window);
        let below = PixelPoint::new(
            center(scrollbar.track()).x(),
            scrollbar.track().origin().y() + scrollbar.length() - 2,
        );
        assert!(matches!(
            document.apply(pressing(below, SelectionMode::Extend), window),
            DocumentEffect::Read { .. }
        ));
        assert!(!document.wants_ticks());
        assert_eq!(
            document
                .bars(window)
                .bar(ScrollOrientation::Vertical)
                .map(|held| document.thumb_state(held)),
            Some(ThumbState::Held)
        );
    }

    #[test]
    fn hovering_the_thumb_is_reported_once() {
        let window = normal();
        let mut document = tall();
        let thumb = center(vertical(&document, window).thumb_rect(false));
        assert!(document.hover(Some(thumb), window));
        assert!(!document.hover(Some(thumb), window));
        let frame = document.frame(window, palette());
        assert!(fills(&frame, palette().scroll_thumb()).is_empty());
        assert!(document.hover(None, window));
    }

    /// 索引を作り終えた知らせで 1 度だけ、今の表示の行を読み直させる（GitHub Issue #32。開いた直後の行は索引の
    /// 無いまま読んだので、長いレコードで短く止まっていることがある）。途中の知らせ・2 度目の終わりでは読み直さない。
    #[test]
    fn finishing_the_index_rereads_the_shown_rows_once() {
        let mut document = headed();
        let progress = document.report(JobReport::Progress(
            JobProgress::new(1_000, 4_000, None).with_records(51),
        ));
        assert_eq!(progress, DocumentEffect::Stay);
        let finished = document.report(JobReport::Finished(IndexSummary::new(204, None)));
        assert_eq!(finished, DocumentEffect::Read { first_body: 0 });
        let again = document.report(JobReport::Finished(IndexSummary::new(204, None)));
        assert_eq!(again, DocumentEffect::Stay);
    }

    #[test]
    fn the_thumb_does_not_go_past_the_indexed_rows() {
        let window = normal();
        let mut document = headed();
        // 4,000 バイトのうち 1,000（レコード 51）まで索引を作った。総数は 204 と見積もる。
        document.report(JobReport::Progress(
            JobProgress::new(1_000, 4_000, None).with_records(51),
        ));
        let scrollbar = vertical(&document, window);
        assert_eq!(scrollbar.axis().total(), 203);
        document.apply(
            pressing(center(scrollbar.thumb_rect(false)), SelectionMode::Collapse),
            window,
        );
        let effect = document.apply(
            Intent::Drag {
                at: PointerPoint::new(390, 2_000),
            },
            window,
        );
        assert_eq!(
            effect,
            DocumentEffect::Read {
                first_body: 50 - document.page_rows(window)
            }
        );
    }

    #[test]
    fn the_horizontal_bar_moves_by_columns() {
        let window = view(400, 300, WindowPlacement::Normal);
        let mut document = wide();
        let scrollbar = document
            .bars(window)
            .bar(ScrollOrientation::Horizontal)
            .expect("横のスクロールバー");
        let right = PixelPoint::new(
            scrollbar.track().origin().x() + scrollbar.length() - 2,
            center(scrollbar.track()).y(),
        );
        document.apply(pressing(right, SelectionMode::Collapse), window);
        assert_eq!(document.first_column(), 1);
        document.apply(Intent::Release, window);
        // 動いた後のつまみを押す。
        let moved = document
            .bars(window)
            .bar(ScrollOrientation::Horizontal)
            .expect("横のスクロールバー");
        document.apply(
            pressing(center(moved.thumb_rect(false)), SelectionMode::Collapse),
            window,
        );
        document.apply(
            Intent::Drag {
                at: PointerPoint::new(5_000, 0),
            },
            window,
        );
        assert_eq!(document.first_column(), 9);
        document.apply(
            Intent::Drag {
                at: PointerPoint::new(-5_000, 0),
            },
            window,
        );
        assert_eq!(document.first_column(), 0);
    }

    /// 表と詳細ペインの境の線を掴んで上へ動かすとペインが高くなり、上下の矢印の形になる。ダブルクリックで既定の高さ、
    /// 動かしている途中の Esc で押す前の高さに戻る。閉じたペインには掴む所が無い（GitHub Issue #452）。
    #[test]
    fn the_pane_border_can_be_dragged_reset_and_cancelled() {
        let window = view(400, 600, WindowPlacement::Normal);
        let mut document = opened_with(&table(&[&["h"], &["1"]]));
        let client = window.client();
        let bands = |shown: &Document| {
            ClientBands::split(
                client.size().height(),
                window,
                shown.detail,
                shown.detail_lines,
            )
        };
        let border = client.origin().y() + bands(&document).table();
        let before = bands(&document).detail();
        document.hover(Some(PixelPoint::new(100, border)), window);
        assert_eq!(document.pointer_shape(), PointerShape::RowResize);
        document.apply(pointing(100, border, SelectionMode::Collapse), window);
        let line = i32::try_from(ClientBands::body_line(window.metrics())).unwrap();
        let up = i32::try_from(border).unwrap() - line * 3_i32;
        document.apply(dragging_to(100, up), window);
        assert_eq!(document.detail_lines(), DETAIL_LINES + 3);
        assert!(bands(&document).detail() > before);
        document.apply(Intent::Release, window);
        assert_eq!(document.detail_lines(), DETAIL_LINES + 3);
        // ダブルクリックで既定の高さ。
        let moved = client.origin().y() + bands(&document).table();
        document.apply(
            Intent::DoubleClick {
                at: PixelPoint::new(100, moved),
                count: ClickCount::Second,
            },
            window,
        );
        assert_eq!(document.detail_lines(), DETAIL_LINES);
        // 動かしている途中の Esc は押す前の高さ。下へは下限まで。
        document.apply(pointing(100, border, SelectionMode::Collapse), window);
        document.apply(
            dragging_to(100, i32::try_from(border).unwrap() + line * 20),
            window,
        );
        assert_eq!(document.detail_lines(), MIN_DETAIL_LINES);
        document.apply(Intent::Cancel, window);
        assert_eq!(document.detail_lines(), DETAIL_LINES);
        // 上へは表に 3 行を残すまで。
        document.apply(pointing(100, border, SelectionMode::Collapse), window);
        document.apply(dragging_to(100, 0), window);
        document.apply(Intent::Release, window);
        assert!(
            bands(&document).table()
                >= TableLayout::row_height_for(window.content_metrics()) * MIN_TABLE_ROWS
        );
        document.apply(Intent::Detail(DetailKey::Toggle), window);
        document.hover(Some(PixelPoint::new(100, border)), window);
        assert_eq!(document.pointer_shape(), PointerShape::Arrow);
    }

    /// 指が詳細ペインの上なら、ホイールで表でなくペインの本文が動き、最後の行が見える所で止まる。カーソルが別のセルへ
    /// 動けば先頭に戻る（GitHub Issue #454）。
    #[test]
    fn the_wheel_over_the_pane_scrolls_the_long_value() {
        let window = view(400, 600, WindowPlacement::Normal);
        let long = (1..=30_u32)
            .map(|n| format!("line {n}"))
            .collect::<Vec<String>>()
            .join("\n");
        let mut document = opened_with(&table(&[&["note"], &[long.as_str()], &["short"]]));
        let pane = document.pane_rect(window).unwrap();
        let inside = PixelPoint::new(
            pane.origin().x() + 50,
            pane.origin().y() + pane.size().height() / 2,
        );
        let first_line = |shown: &Document| {
            let frame = shown.frame(window, palette());
            all_texts(&frame)
                .iter()
                .find(|text| text.starts_with("line ") && !text.contains('¶'))
                .map(|text| String::from(*text))
                .unwrap()
        };
        assert_eq!(first_line(&document), "line 1");
        document.hover(Some(inside), window);
        let top = document.view.first_body();
        document.apply(Intent::Scroll(Scroll::Down { rows: 3 }), window);
        assert_eq!(first_line(&document), "line 4");
        assert_eq!(document.view.first_body(), top);
        document.apply(Intent::Scroll(Scroll::Down { rows: 1_000 }), window);
        let (total, room) = body_extent(
            pane,
            window.content_metrics(),
            document.detail_content(&mut None),
        );
        assert_eq!(document.detail_offset(), total - room);
        let bottom = document.frame(window, palette());
        assert!(all_texts(&bottom).contains(&"line 30"));
        document.apply(Intent::Scroll(Scroll::Up { rows: 1_000 }), window);
        assert_eq!(first_line(&document), "line 1");
        document.apply(Intent::Scroll(Scroll::Down { rows: 3 }), window);
        document.apply(moving(CursorStep::Down), window);
        document.apply(moving(CursorStep::Up), window);
        assert_eq!(first_line(&document), "line 1");
    }

    /// 詳細ペインの本文を押すと、カーソルのセルをペインで直し始める（棒はペインだけ）。Alt+Enter で改行、Esc でやめれば
    /// 何も変わらず、Enter で確定すれば表のセルに入る。表のセルで直している途中に押せば、打っている所だけがペインへ移る
    /// （GitHub Issue #458）。
    #[test]
    fn the_pane_accepts_editing_like_a_formula_bar() {
        let window = view(1250, 600, WindowPlacement::Normal);
        let mut document = editable();
        document.set_detail(DetailPane::Open);
        let pane = document.pane_rect(window).unwrap();
        let inside = PixelPoint::new(
            pane.origin().x() + 40,
            pane.origin().y() + pane.size().height() - 12,
        );
        let body = |_: &Document| inside;
        // ペインの本文の中の、強調の色の細い棒（カーソルの棒）の数。
        let caret_fills = |shown: &Document| {
            let frame = shown.frame(window, palette());
            fills(&frame, palette().cursor())
                .into_iter()
                .filter(|rect| {
                    rect.size().width() == 2
                        && rect.origin().y() > pane.origin().y() + 30
                        && rect.origin().x() > pane.origin().x() + 4
                })
                .count()
        };
        let at = body(&document);
        document.apply(pointing(at.x(), at.y(), SelectionMode::Collapse), window);
        assert!(document.editor().is_some());
        assert_eq!(document.editor().unwrap().surface(), EditSurface::Pane);
        assert_eq!(caret_fills(&document), 1);
        let frame = document.frame(window, palette());
        assert!(all_texts(&frame).contains(&"編集中 · Enter 確定 · Alt+Enter 改行 · Esc やめる"));
        document.apply(Intent::Type('9'), window);
        document.apply(Intent::BreakLine, window);
        document.apply(Intent::Type('x'), window);
        assert_eq!(document.editor().unwrap().field().text(), "00129\nx");
        document.apply(Intent::Cancel, window);
        assert!(document.editor().is_none());
        assert!(document.edits().is_empty());
        document.apply(pointing(at.x(), at.y(), SelectionMode::Collapse), window);
        document.apply(Intent::Type('9'), window);
        document.apply(Intent::Confirm, window);
        assert_eq!(
            document.edits().get(RowId::Source(0), ColumnId::Source(0)),
            Some(&CellValue::Text(String::from("00129")))
        );
    }

    /// 表のセルで直している途中に詳細ペインを押すと、値はそのまま、打っている所だけがペインへ移る（GitHub Issue #458）。
    #[test]
    fn clicking_the_pane_moves_typing_there_and_keeps_the_value() {
        let window = view(400, 600, WindowPlacement::Normal);
        let mut document = editable();
        document.set_detail(DetailPane::Open);
        let pane = document.pane_rect(window).unwrap();
        let at = PixelPoint::new(
            pane.origin().x() + 40,
            pane.origin().y() + pane.size().height() - 12,
        );
        document.apply(Intent::Edit(EditTarget::Cell), window);
        document.apply(Intent::Type('7'), window);
        assert_eq!(document.editor().unwrap().surface(), EditSurface::Cell);
        document.apply(pointing(at.x(), at.y(), SelectionMode::Collapse), window);
        assert_eq!(document.editor().unwrap().surface(), EditSurface::Pane);
        assert_eq!(document.editor().unwrap().field().text(), "00127");
    }

    /// 詳細ペインの本文の最初の行の、`column` 桁目の左端の少し右下（窓の中）。
    fn pane_text_at(document: &Document, window: WindowView, column: u32) -> (u32, u32) {
        let pane = document.pane_rect(window).unwrap();
        let metrics = window.content_metrics();
        let left = pane.origin().x() + metrics.px(12) + column * metrics.half_width();
        let top = pane.origin().y()
            + metrics.px(DETAIL_RULE)
            + TableLayout::row_height_for(metrics)
            + metrics.px(DETAIL_PADDING);
        (left, top + 2)
    }

    /// 詳細ペインの本文の最初の行の `column` 桁目を `mode` で押す。
    fn press_pane(document: &mut Document, window: WindowView, column: u32, mode: SelectionMode) {
        let (x, y) = pane_text_at(document, window, column);
        document.apply(pointing(x, y, mode), window);
    }

    /// 選択の色で塗った、詳細ペインの本文の中の矩形。
    fn pane_selection(document: &Document, window: WindowView) -> Vec<PixelRect> {
        let (_, top) = pane_text_at(document, window, 0);
        fills(&document.frame(window, palette()), palette().selection())
            .into_iter()
            .filter(|rect| rect.origin().y() + 2 >= top)
            .collect()
    }

    /// 詳細ペインで打っている間、IME の確定前の字の下に字の色の細い線を引く。確定すれば消える（GitHub Issue #476）。
    #[test]
    fn the_pane_underlines_the_characters_being_composed() {
        let window = view(400, 600, WindowPlacement::Normal);
        let mut document = editable();
        document.set_detail(DetailPane::Open);
        press_pane(&mut document, window, 0, SelectionMode::Collapse);
        document.apply(Intent::Release, window);
        let (left, top) = pane_text_at(&document, window, 0);
        let underlines = |shown: &Document| -> Vec<PixelRect> {
            fills(&shown.frame(window, palette()), palette().text())
                .into_iter()
                .filter(|rect| rect.origin().y() >= top && rect.size().height() == 1)
                .collect()
        };
        assert!(underlines(&document).is_empty());
        document.compose(Some(Preedit::new("かな", 2)));
        let lines = underlines(&document);
        assert_eq!(document.editing_cell().unwrap().text(), "0012");
        check_pane_ime(&document, window);
        assert_eq!(lines.len(), 1, "{lines:?}");
        let line = lines[0];
        assert!(line.origin().x().abs_diff(left) <= 1, "{line:?}");
        // 最初の行の箱の中の、下の方。
        let body_line = ClientBands::body_line(window.content_metrics());
        assert!(line.origin().y() > top + body_line / 2 && line.origin().y() < top + body_line);
        let full = window.content_metrics().half_width() * 2;
        assert_eq!(line.size().width(), full * 2);
        document.compose(None);
        document.commit_text("かな");
        assert!(underlines(&document).is_empty());
        assert_eq!(document.editor().unwrap().field().text(), "かな0012");
    }

    fn check_pane_ime(document: &Document, window: WindowView) {
        let pane = document.pane_rect(window).unwrap();
        let anchor = document.composition_area(window).unwrap();
        assert_eq!(document.typing_area(window), Some(anchor));
        assert!(anchor.origin().y() > pane.origin().y());
        assert!(anchor.origin().y() < pane.origin().y() + pane.size().height());
        assert!(fills(&document.frame(window, palette()), palette().cursor()).contains(&anchor));
    }

    #[test]
    fn pane_ime_follows_the_drawn_caret_across_wrap_scroll_and_f6() {
        let window = view(400, 600, WindowPlacement::Normal);
        let mut document = editable();
        let switch = Intent::Detail(DetailKey::SwitchTyping);
        let cell = document.typing_area(window).unwrap();
        document.apply(switch, window);
        document.set_detail_lines(3);
        let text = "日本語".repeat(150);
        document.commit_text(&text);
        document.apply(Intent::BreakLine, window);
        for cursor in [0_usize, 1, 2] {
            document.compose(Some(Preedit::new("かな", cursor)));
            check_pane_ime(&document, window);
        }
        document.compose(None);
        document.apply(switch, window);
        assert_eq!(document.composition_area(window), Some(cell));
    }

    /// 詳細ペインを押した所にカーソルの棒を置く。ペインの中で押し直しても確定しない（Esc で何も変わらない・
    /// GitHub Issue #460）。
    #[test]
    fn pressing_the_pane_places_the_caret_without_committing() {
        let window = view(400, 600, WindowPlacement::Normal);
        let mut document = editable();
        document.set_detail(DetailPane::Open);
        press_pane(&mut document, window, 2, SelectionMode::Collapse);
        assert_eq!(
            document.editor().unwrap().field().caret(),
            TextCaret::new(2, 2)
        );
        assert!(pane_selection(&document, window).is_empty());
        document.apply(Intent::Type('x'), window);
        document.apply(Intent::Release, window);
        press_pane(&mut document, window, 0, SelectionMode::Collapse);
        assert_eq!(document.editor().unwrap().field().text(), "00x12");
        assert_eq!(
            document.editor().unwrap().field().caret(),
            TextCaret::new(0, 0)
        );
        assert!(document.edits().is_empty());
        document.apply(Intent::Cancel, window);
        assert!(document.editor().is_none());
        assert!(document.edits().is_empty());
    }

    /// 詳細ペインで Shift+押す・ドラッグで選び、Ctrl+A ですべてを選ぶ。選んだ字の下を選択の色で塗る（GitHub Issue #460）。
    #[test]
    fn the_pane_selects_by_shift_drag_and_select_all() {
        let window = view(400, 600, WindowPlacement::Normal);
        let mut document = editable();
        document.set_detail(DetailPane::Open);
        let half = window.content_metrics().half_width();
        let caret = |shown: &Document| shown.editor().unwrap().field().caret();
        press_pane(&mut document, window, 1, SelectionMode::Collapse);
        document.apply(Intent::Release, window);
        press_pane(&mut document, window, 3, SelectionMode::Extend);
        assert_eq!(caret(&document), TextCaret::new(3, 1));
        assert_eq!(
            pane_selection(&document, window)[0].size().width(),
            2 * half
        );
        // 押したまま左へ動かすと、起点（最初に押した所）はそのままで広がる。
        let (x, y) = pane_text_at(&document, window, 0);
        document.apply(
            dragging_to(i32::try_from(x).unwrap(), i32::try_from(y).unwrap()),
            window,
        );
        assert_eq!(caret(&document), TextCaret::new(0, 1));
        document.apply(Intent::Release, window);
        document.apply(Intent::SelectAll, window);
        assert_eq!(caret(&document), TextCaret::new(4, 0));
        assert_eq!(
            pane_selection(&document, window)[0].size().width(),
            4 * half
        );
    }

    /// 詳細ペインの本文の最初の行の `column` 桁目を、1 度押して離してから `count` の押しで押して離す。
    fn press_pane_repeatedly(
        document: &mut Document,
        window: WindowView,
        column: u32,
        count: ClickCount,
    ) {
        let (x, y) = pane_text_at(document, window, column);
        document.apply(pointing(x, y, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        let at = PixelPoint::new(x, y);
        if count == ClickCount::Third {
            document.apply(
                Intent::DoubleClick {
                    at,
                    count: ClickCount::Second,
                },
                window,
            );
            document.apply(Intent::Release, window);
        }
        document.apply(Intent::DoubleClick { at, count }, window);
        document.apply(Intent::Release, window);
    }

    /// 詳細ペインの本文の上と、本文をドラッグしている間は I 字。見出しの帯と表の上は矢印、読み取り専用なら本文の上でも
    /// 矢印（GitHub Issue #472）。
    #[test]
    fn the_pointer_is_an_i_beam_over_the_pane_text() {
        let window = view(400, 600, WindowPlacement::Normal);
        let mut document = editable();
        document.set_detail(DetailPane::Open);
        let (x, y) = pane_text_at(&document, window, 0);
        let text = PixelPoint::new(x, y);
        document.hover(Some(text), window);
        assert_eq!(document.pointer_shape(), PointerShape::Text);
        document.apply(pointing(x, y, SelectionMode::Collapse), window);
        // 本文から外へドラッグしても、離すまで I 字。
        document.hover(Some(PixelPoint::new(x, 5)), window);
        assert_eq!(document.pointer_shape(), PointerShape::Text);
        document.apply(Intent::Release, window);
        assert_eq!(document.pointer_shape(), PointerShape::Arrow);
        let header = window.client().origin().y()
            + ClientBands::split(
                window.client().size().height(),
                window,
                document.detail,
                document.detail_lines,
            )
            .table()
            + window.content_metrics().px(DETAIL_RULE)
            + TableLayout::row_height_for(window.content_metrics()) / 2;
        document.hover(Some(PixelPoint::new(x, header)), window);
        assert_eq!(document.pointer_shape(), PointerShape::Arrow);
        document.apply(Intent::Cancel, window);
        document.apply(Intent::ToggleReadOnly, window);
        document.hover(Some(text), window);
        assert_eq!(document.pointer_shape(), PointerShape::Arrow);
        document.hover(None, window);
        assert_eq!(document.pointer_shape(), PointerShape::Arrow);
    }

    /// 詳細ペインの本文の 3 度押しで、押した所の行（改行で区切った 1 行・改行は含まない）を選ぶ。表の上の 3 度押しは
    /// 1 度押したのと同じ（GitHub Issue #468）。
    #[test]
    fn triple_clicking_the_pane_selects_the_line() {
        let window = view(400, 600, WindowPlacement::Normal);
        let mut document = editable();
        document.set_detail(DetailPane::Open);
        press_pane_repeatedly(&mut document, window, 0, ClickCount::Second);
        document.apply(Intent::SelectAll, window);
        typed(&mut document, "ab cd");
        document.apply(Intent::BreakLine, window);
        typed(&mut document, "ef");
        press_pane_repeatedly(&mut document, window, 4, ClickCount::Third);
        let caret = document.editor().unwrap().field().caret();
        assert_eq!(caret, TextCaret::new(5, 0));
        // 行の右の何も無い所でも、その行。
        press_pane_repeatedly(&mut document, window, 30, ClickCount::Third);
        assert_eq!(
            document.editor().unwrap().field().caret(),
            TextCaret::new(5, 0)
        );
        assert!(document.edits().is_empty());
        document.apply(Intent::Cancel, window);
        // 表の上の 3 度押しは、セルを選ぶだけで直し始めない。
        let layout = document.layout(0, window.content_metrics());
        let body = document.bars(window).body();
        let rect = layout.cell_rect(2, 1).unwrap();
        let cell = PixelPoint::new(
            body.origin().x() + rect.origin().x() + 3,
            body.origin().y() + rect.origin().y() + 3,
        );
        document.apply(
            Intent::DoubleClick {
                at: cell,
                count: ClickCount::Third,
            },
            window,
        );
        assert!(document.editor().is_none());
        assert_eq!(document.selection(), Selection::at(CellPosition::new(1, 1)));
    }

    /// F6 は、直していなければペインを開いてペインで直し始め、直している間は同じ値・同じカーソルのまま打つ先をセルと
    /// ペインで替える。確定はしない（GitHub Issue #478）。
    #[test]
    fn f6_switches_where_the_characters_are_typed() {
        let window = normal();
        let switch = Intent::Detail(DetailKey::SwitchTyping);
        let surface = |shown: &Document| shown.editor().map(CellEditor::surface);
        let mut document = editable();
        document.detail = DetailPane::Closed;
        document.apply(switch, window);
        assert_eq!(document.detail(), DetailPane::Open);
        assert_eq!(surface(&document), Some(EditSurface::Pane));
        assert_eq!(
            document.editor().unwrap().field().caret(),
            TextCaret::new(4, 4)
        );
        typed(&mut document, "x");
        document.apply(switch, window);
        assert_eq!(surface(&document), Some(EditSurface::Cell));
        // セルへ戻っても、矢印は欄の中を動く。
        document.apply(plain_move(CursorStep::Left), window);
        assert_eq!(document.editor().unwrap().field().text(), "0012x");
        assert_eq!(
            document.editor().unwrap().field().caret(),
            TextCaret::new(4, 4)
        );
        document.apply(switch, window);
        assert_eq!(surface(&document), Some(EditSurface::Pane));
        assert!(document.edits().is_empty());
        document.apply(Intent::Cancel, window);
        assert!(document.edits().is_empty());
    }

    /// 読み取り専用の F6 はペインを開くだけで、直し始めない（GitHub Issue #478）。
    #[test]
    fn f6_only_opens_the_pane_when_read_only() {
        let window = normal();
        let mut document = editable();
        document.apply(Intent::ToggleReadOnly, window);
        document.detail = DetailPane::Closed;
        document.apply(Intent::Detail(DetailKey::SwitchTyping), window);
        assert_eq!(document.detail(), DetailPane::Open);
        assert!(document.editor().is_none());
    }

    /// 直している欄で「ab」改行「cd」と打った文書。
    fn editing_two_lines() -> Document {
        let mut document = editable();
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        document.apply(Intent::SelectAll, normal());
        typed(&mut document, "ab");
        document.apply(Intent::BreakLine, normal());
        typed(&mut document, "cd");
        document
    }

    fn taken_field_text(document: &mut Document) -> Option<String> {
        document
            .field_text()
            .map(|text| String::from(text.as_str()))
    }

    /// 直している欄の Ctrl+C は選んだ字（改行は CRLF）をクリップボードへ。選択が無ければ何もしない。取るのは 1 度
    /// だけ。直していなければ今までどおり表のコピー（GitHub Issue #474）。
    #[test]
    fn copy_in_the_field_takes_the_selected_characters() {
        let window = normal();
        let mut document = editing_two_lines();
        assert_eq!(document.apply(Intent::Copy, window), DocumentEffect::Stay);
        assert_eq!(taken_field_text(&mut document), None);
        document.apply(Intent::SelectAll, window);
        assert_eq!(
            document.apply(Intent::Copy, window),
            DocumentEffect::CopyField
        );
        assert_eq!(
            taken_field_text(&mut document),
            Some(String::from("ab\r\ncd"))
        );
        assert_eq!(taken_field_text(&mut document), None);
        document.apply(Intent::Cancel, window);
        assert!(matches!(
            document.apply(Intent::Copy, window),
            DocumentEffect::Copy { .. }
        ));
    }

    /// 原セルのCRLFを欄でコピー/貼付けしても改行を増やさない。
    #[test]
    fn field_clipboard_roundtrip_keeps_original_crlf_as_one_break() {
        let rows = table(&[&["note"], &["a\r\nb"]]);
        let mut document = opened_with(&rows);
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        for _round in 0_u8..3 {
            document.apply(Intent::SelectAll, normal());
            assert_eq!(
                document.apply(Intent::Copy, normal()),
                DocumentEffect::CopyField
            );
            let copied = taken_field_text(&mut document).unwrap();
            assert_eq!(copied, "a\r\nb");
            document.clipboard_written(true);
            document.paste(&copied);
            assert_eq!(document.editor().unwrap().field().text(), "a\nb");
            assert!(document.edits().is_empty());
        }
        document.apply(Intent::Cancel, normal());
        assert!(document.edits().is_empty());
    }

    /// OSへの書込みがまだ成功していない切り取りは、入力中の値を失わない。
    #[test]
    fn field_cut_preserves_text_until_clipboard_accepts_it() {
        let window = normal();
        let mut document = editing_two_lines();
        document.apply(Intent::SelectAll, window);
        assert_eq!(
            document.apply(Intent::Cut, window),
            DocumentEffect::CopyField
        );
        assert_eq!(
            taken_field_text(&mut document),
            Some(String::from("ab\r\ncd"))
        );
        assert_eq!(document.editor().unwrap().field().text(), "ab\ncd");
    }

    /// コピー失敗では欄の値・選択・未確定状態を保ち、遅い成功通知でも消さない。
    #[test]
    fn field_cut_failure_keeps_value_and_selection() {
        let mut document = editing_two_lines();
        document.apply(Intent::SelectAll, normal());
        let caret = document.editor().unwrap().field().caret();
        document.apply(Intent::Cut, normal());
        assert!(taken_field_text(&mut document).is_some());
        document.clipboard_written(false);
        document.clipboard_written(true);
        assert_eq!(document.editor().unwrap().field().text(), "ab\ncd");
        assert_eq!(document.editor().unwrap().field().caret(), caret);
        assert_eq!(document.notice, Some(Notice::CopyFailed));
        assert!(document.edits().is_empty());
    }

    /// 成功通知は選択を一度だけ消し、残りの次の文字を重ねて消さない。
    #[test]
    fn field_cut_success_removes_selection_only_once() {
        let mut document = editing_two_lines();
        document.apply(moving(CursorStep::Left), normal());
        document.apply(moving(CursorStep::Left), normal());
        document.apply(extending(CursorStep::Right), normal());
        document.apply(Intent::Cut, normal());
        assert!(taken_field_text(&mut document).is_some());
        document.clipboard_written(true);
        let after = String::from(document.editor().unwrap().field().text());
        document.clipboard_written(true);
        assert_eq!(document.editor().unwrap().field().text(), after);
        assert!(!after.is_empty());
        assert!(document.edits().is_empty());
    }

    /// 表の切り取りの転送失敗では枠を外し、同じ文字列の貼付けでも元を消さない。
    #[test]
    fn clipboard_failure_drops_table_cut_without_changing_source() {
        let mut document = indexed_editable();
        let text = cut_text(&mut document);
        assert!(document.live_cut().is_some());
        document.clipboard_written(false);
        assert!(document.live_cut().is_none());
        assert_eq!(document.notice, Some(Notice::CopyFailed));
        assert!(document.edits().is_empty());
        document.apply(moving(CursorStep::Down), normal());
        pasted(&mut document, &text);
        assert_eq!(cell_text(&document, 0, 0), None);
        assert_eq!(cell_text(&document, 1, 0), Some("0012"));
    }

    /// 直している欄の Ctrl+X は選んだ字をクリップボードへ置いてから欄から消す。確定はしない（GitHub Issue #474）。
    #[test]
    fn cut_in_the_field_removes_the_selected_characters() {
        let window = normal();
        let mut document = editing_two_lines();
        let left = Intent::Move {
            step: CursorStep::Left,
            mode: SelectionMode::Extend,
        };
        document.apply(left, window);
        document.apply(left, window);
        assert_eq!(
            document.apply(Intent::Cut, window),
            DocumentEffect::CopyField
        );
        assert_eq!(taken_field_text(&mut document), Some(String::from("cd")));
        document.clipboard_written(true);
        assert_eq!(document.editor().unwrap().field().text(), "ab\n");
        assert!(document.edits().is_empty());
        document.apply(Intent::Cancel, window);
        assert!(document.edits().is_empty());
    }

    /// 詳細ペインの本文のダブルクリックで、指の下の字を含む語を選ぶ。字の右半分でもその字の語・行の右は最後の語・
    /// 直していなければ直し始めて選ぶ。確定はしない（GitHub Issue #466）。
    #[test]
    fn double_clicking_the_pane_selects_the_word_under_the_pointer() {
        let window = view(400, 600, WindowPlacement::Normal);
        let mut document = editable();
        document.set_detail(DetailPane::Open);
        let caret = |shown: &Document| shown.editor().unwrap().field().caret();
        let double_click = |shown: &mut Document, column: u32| {
            press_pane_repeatedly(shown, window, column, ClickCount::Second);
        };
        // 直していないセル「0012」：直し始めて、数字の続きの全体を選ぶ。
        double_click(&mut document, 1);
        assert_eq!(document.editor().unwrap().surface(), EditSurface::Pane);
        assert_eq!(caret(&document), TextCaret::new(4, 0));
        assert!(!pane_selection(&document, window).is_empty());
        document.apply(Intent::SelectAll, window);
        typed(&mut document, "ab-cd 東京");
        // 桁：a0 b1 -2 c3 d4 空白5 東6・7 京8・9。
        let cases: [(u32, TextCaret); 5] = [
            (1, TextCaret::new(2, 0)),
            (2, TextCaret::new(3, 2)),
            (5, TextCaret::new(6, 5)),
            (7, TextCaret::new(8, 6)),
            (30, TextCaret::new(8, 6)),
        ];
        for (column, expected) in cases {
            double_click(&mut document, column);
            assert_eq!(caret(&document), expected, "{column}");
        }
        assert_eq!(document.editor().unwrap().field().text(), "ab-cd 東京");
        assert!(document.edits().is_empty());
    }

    /// UI が測った送り幅（全角が数字 2 つより狭い字体）で、押した所とカーソルの棒が実際の字に合う（GitHub Issue #462）。
    #[test]
    fn the_pane_uses_the_measured_advances() {
        let window = view(400, 600, WindowPlacement::Normal);
        let mut advances = CharAdvances::uniform(8);
        advances.set_wide(12 * SUBPIXELS);
        let mut document = editable();
        document.set_advances(&advances);
        document.set_detail(DetailPane::Open);
        document.apply(moving(CursorStep::Right), window);
        let (left, top) = pane_text_at(&document, window, 0);
        // 「東京」の字の境目は 0・12・24 画素。20 画素は 24 に近い（数字の幅の 2 倍で数えると 16 に近い）。
        document.apply(pointing(left + 20, top, SelectionMode::Collapse), window);
        assert_eq!(
            document.editor().unwrap().field().caret(),
            TextCaret::new(2, 2)
        );
        let frame = document.frame(window, palette());
        let bars: Vec<PixelRect> = fills(&frame, palette().cursor())
            .into_iter()
            .filter(|rect| rect.size().width() == 2 && rect.origin().y() + 2 >= top)
            .collect();
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].origin().x(), left + 24);
    }

    fn dragging_to(x: i32, y: i32) -> Intent {
        Intent::Drag {
            at: PointerPoint::new(x, y),
        }
    }

    #[test]
    fn dragging_past_the_threshold_extends_and_totals_wait_for_the_release() {
        let window = normal();
        let mut document = headed();
        // 本体の 0 番目・1 列目を押して、4 画素だけ動かしても広げない。
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        document.apply(dragging_to(51, 60), window);
        assert_eq!(document.selection(), Selection::at(CellPosition::new(0, 0)));
        // 本体の 1 番目・2 列目まで動かすと広がり、右端は「2 行 × 2 列」。合計はまだ数えない。
        document.apply(dragging_to(88, 83), window);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        assert!(document.selection().contains(0, 0));
        assert_eq!(document.right_status(), "2 行 × 2 列");
        assert_eq!(document.refresh_totals(), TotalsRequest::Unchanged);
        document.apply(Intent::Release, window);
        assert_eq!(document.refresh_totals(), TotalsRequest::Settled);
        assert_eq!(
            document.right_status(),
            "件数 4 · 合計 3 · 平均 1.5 · 範囲 1〜2 · 数でない 2"
        );
    }

    #[test]
    fn dragging_outside_stops_at_the_edge_cells() {
        let window = normal();
        let mut document = headed();
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        // 最後の列より右・最後の行より下の空きでは、端のセルで止まり、流さない。
        document.apply(dragging_to(380, 200), window);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        assert_eq!(document.tick(1, window), DocumentEffect::Stay);
        // 行番号の列より左と見出しの行より上は、見えている最初の行と表示の最初の列。
        document.apply(dragging_to(-30, 10), window);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
    }

    #[test]
    fn dragging_below_the_table_scrolls_while_the_pointer_stays() {
        // 1 刻みの上限は 1 画面の 4 分の 1 なので、速さの違いが見える高い窓で。
        let window = view(400, 900, WindowPlacement::Normal);
        let mut document = tall();
        let page = document.page_rows(window);
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        let bottom = i32::try_from(document.bars(window).body().size().height()).unwrap() + 28_i32;
        document.apply(dragging_to(47, bottom + 10), window);
        assert!(document.wants_ticks());
        // 縁から 11 画素なので 1 刻みに 1 行。選択は見えている最後の行まで。
        assert_eq!(
            document.tick(1, window),
            DocumentEffect::Read { first_body: 1 }
        );
        assert_eq!(document.selection().cursor().body(), page);
        // 縁から遠いほど速い（100 画素で 3 行より多い）。
        document.show(2, table(&[&["1", "a"]]));
        let effect = document.tick(1, window);
        document.apply(dragging_to(47, bottom + 100), window);
        let faster = document.tick(1, window);
        let (DocumentEffect::Read { first_body: slow }, DocumentEffect::Read { first_body: fast }) =
            (effect, faster)
        else {
            panic!("縦に流れる");
        };
        assert!(fast - 1 > slow - 1 + 2);
        document.apply(Intent::Release, window);
        assert!(!document.wants_ticks());
    }

    #[test]
    fn esc_during_a_drag_restores_the_selection_and_the_view() {
        let window = normal();
        let mut document = tall();
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        document.apply(dragging_to(88, 2_000), window);
        document.tick(1, window);
        assert_ne!(document.selection(), Selection::at(CellPosition::new(0, 0)));
        assert_eq!(document.apply(Intent::Cancel, window), DocumentEffect::Stay);
        assert_eq!(document.selection(), Selection::at(CellPosition::new(0, 0)));
        assert!(!document.wants_ticks());
    }

    #[test]
    fn the_wheel_during_a_drag_extends_to_the_cell_under_the_pointer() {
        let window = normal();
        let mut document = tall();
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        document.apply(dragging_to(47, 83), window);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        assert_eq!(
            document.apply(Intent::Scroll(Scroll::Down { rows: 3 }), window),
            DocumentEffect::Read { first_body: 3 }
        );
        assert_eq!(document.selection().cursor(), CellPosition::new(4, 0));
    }

    /// 見出し（id・n）と本体 3 行の数の表。
    fn numbers() -> Document {
        let rows = table(&[&["id", "n"], &["1", "10"], &["2", "20"], &["3", "30"]]);
        closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ))
    }

    #[test]
    fn ctrl_click_adds_ranges_and_a_plain_click_starts_over() {
        let window = normal();
        let mut document = numbers();
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        // 本体の 2 番目・2 列目を Ctrl で足す。範囲は 2 つで、カーソルは足したほう。
        document.apply(pointing(88, 108, SelectionMode::Add), window);
        document.apply(Intent::Release, window);
        assert!(document.ranges().is_multiple());
        assert_eq!(document.selection().cursor(), CellPosition::new(2, 1));
        document.refresh_totals();
        assert_eq!(
            document.right_status(),
            "件数 2 · 合計 31 · 平均 15.5 · 範囲 1〜30 · 数でない 0"
        );
        // 範囲ごとに選択の色: セル 2 つ ＋ 行番号 2 つ ＋ 見出し 2 つ。
        let frame = document.frame(window, palette());
        assert_eq!(fills(&frame, palette().selection()).len(), 6);
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        assert!(!document.ranges().is_multiple());
    }

    #[test]
    fn a_cell_chosen_twice_is_counted_once() {
        let window = normal();
        let mut document = numbers();
        // 1 列目の 3 行と、2 列目の 2 行目から 3 行目、さらに 2 列目の 3 行目を Ctrl で足す。
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        document.apply(dragging_to(47, 108), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(88, 83, SelectionMode::Add), window);
        document.apply(dragging_to(88, 108), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(88, 108, SelectionMode::Add), window);
        document.apply(Intent::Release, window);
        document.refresh_totals();
        // 1 + 2 + 3 + 20 + 30（30 は 2 回選んだが 1 回だけ）。
        assert_eq!(
            document.right_status(),
            "件数 5 · 合計 56 · 平均 11.2 · 範囲 1〜30 · 数でない 0"
        );
    }

    #[test]
    fn ranges_on_the_same_rows_are_copied_side_by_side_and_others_are_refused() {
        let window = normal();
        let rows = table(&[&["id", "n"], &["1", "10"], &["2", "20"], &["3", "30"]]);
        let mut document = numbers();
        // 1 行目の 1 列目と 2 列目を別々の範囲で。同じ行なので詰めて 1 行。
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(88, 58, SelectionMode::Add), window);
        document.apply(Intent::Release, window);
        assert_eq!(
            copy_from(&mut document, &rows).map(|text| String::from(text.as_str())),
            Some(String::from("1\t10\r\n"))
        );
        // 同じ列なら上から詰める（間の 2 行目は入れない）。
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(47, 108, SelectionMode::Add), window);
        document.apply(Intent::Release, window);
        assert_eq!(
            copy_from(&mut document, &rows).map(|text| String::from(text.as_str())),
            Some(String::from("1\r\n3\r\n"))
        );
        document.apply(pointing(88, 58, SelectionMode::Add), window);
        document.apply(Intent::Release, window);
        // 行も列も揃っていない範囲はコピーしない。
        assert_eq!(document.apply(Intent::Copy, window), DocumentEffect::Stay);
        assert_eq!(
            document.right_status(),
            "離れた範囲は、行か列がそろっていないとコピーできません"
        );
    }

    #[test]
    fn esc_during_a_ctrl_drag_drops_the_range_being_added() {
        let window = normal();
        let mut document = numbers();
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(88, 83, SelectionMode::Add), window);
        document.apply(dragging_to(88, 108), window);
        document.apply(Intent::Cancel, window);
        assert!(!document.ranges().is_multiple());
        assert_eq!(document.selection(), Selection::at(CellPosition::new(0, 0)));
    }

    #[test]
    fn column_totals_retry_on_header_or_shortcut_but_never_on_redraw() {
        let mut doc = numbers();
        doc.report(JobReport::Finished(IndexSummary::new(
            MAX_TOTAL_ROWS + 3,
            None,
        )));
        let press = |table_doc: &mut Document| {
            table_doc.apply(pointing(88, 35, SelectionMode::Collapse), normal());
            table_doc.apply(Intent::Release, normal());
        };
        press(&mut doc);
        let request = doc.refresh_totals();
        assert!(matches!(request, TotalsRequest::Background { .. }));
        doc.apply(Intent::Cancel, normal());
        assert_eq!(doc.refresh_totals(), TotalsRequest::Unchanged);
        press(&mut doc);
        assert_eq!(doc.refresh_totals(), request);
        doc.project(Some(crate::query_results::QueryResults::new(
            String::from(":filter 1 text = 1"),
            vec![1],
            0,
            None,
        )));
        doc.apply(Intent::SelectColumns, normal());
        doc.refresh_totals();
        doc.apply(Intent::SelectColumns, normal());
        let all = doc.refresh_totals();
        assert!(matches!(
            all,
            TotalsRequest::Background {
                projected: None,
                ..
            }
        ));
        doc.apply(Intent::Cancel, normal());
        assert_eq!(doc.refresh_totals(), TotalsRequest::Unchanged);
        doc.apply(Intent::SelectColumns, normal());
        assert_eq!(doc.refresh_totals(), all);
        assert!(doc.projected());
    }

    #[test]
    fn column_totals_name_the_scope_and_distinguish_zero_from_no_numbers() {
        let rows = table(&[&["金額"], &["360"], &["1000"], &["300"], &[""], &["abc"]]);
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows,
        ));
        document.apply(Intent::SelectColumns, normal());
        document.refresh_totals();
        assert!(!document.right_status().contains("全行"));
        document.report(JobReport::Finished(IndexSummary::new(6, None)));
        document.refresh_totals();
        let all_rows = document.right_status();
        assert!(
            all_rows.starts_with("金額（全行） · 数値 3 · 合計 1,660"),
            "{all_rows}"
        );
        assert!(all_rows.contains("数でない 1"));
        assert!(all_rows.contains("空"));
        document.project(Some(crate::query_results::QueryResults::new(
            String::from(":filter 1"),
            vec![1, 3, 4, 5],
            0,
            None,
        )));
        document.show(1, table(&[&["360"], &["300"], &[""], &["abc"]]));
        document.apply(Intent::SelectColumns, normal());
        document.refresh_totals();
        let status = document.right_status();
        assert!(
            status.starts_with("金額（表示行） · 数値 2 · 合計 660"),
            "{status}"
        );
        document.count_totals(1, (&table(&[&[""], &["abc"], &[""], &["abc"]]), &[]));
        assert!(document.right_status().contains("数値なし"));
        assert!(!document.right_status().contains("合計"));
        document.count_totals(1, (&table(&[&["-1"], &["1"], &[""], &["abc"]]), &[]));
        assert!(document.right_status().contains("数値 2 · 合計 0"));
    }

    #[test]
    fn the_header_selects_a_whole_column_and_the_gutter_a_whole_row() {
        let window = normal();
        let mut document = numbers();
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        // 2 列目の見出し。全部の行（ファイルの終わりまで）で、カーソルは最初の行。
        document.apply(pointing(88, 35, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        let column = document.selection();
        assert_eq!(column.cursor(), CellPosition::new(0, 1));
        assert_eq!(column.bottom_right(), CellPosition::new(TO_END, 1));
        document.refresh_totals();
        assert_eq!(
            document.right_status(),
            "n（全行） · 数値 3 · 合計 60 · 平均 20 · 範囲 10〜30 · 数でない 0"
        );
        // 行番号は行全体。Shift で前の起点の行から広げる。
        document.apply(pointing(10, 58, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(10, 108, SelectionMode::Extend), window);
        assert_eq!(document.selection().top_left(), CellPosition::new(0, 0));
        assert_eq!(document.selection().bottom_right(), CellPosition::new(2, 1));
        document.apply(Intent::Release, window);
        // 左上の角と Ctrl+A はすべて。
        document.apply(pointing(10, 35, SelectionMode::Collapse), window);
        document.refresh_totals();
        assert_eq!(
            document.right_status(),
            "件数 6 · 合計 66 · 平均 11 · 範囲 1〜30 · 数でない 0"
        );
        document.apply(moving(CursorStep::Down), window);
        document.apply(Intent::SelectAll, window);
        assert_eq!(
            document.selection().bottom_right(),
            CellPosition::new(TO_END, 1)
        );
    }

    #[test]
    fn dragging_across_headers_widens_whole_columns() {
        let window = normal();
        let mut document = numbers();
        document.apply(pointing(47, 35, SelectionMode::Collapse), window);
        document.apply(dragging_to(88, 40), window);
        assert_eq!(document.selection().top_left(), CellPosition::new(0, 0));
        assert_eq!(
            document.selection().bottom_right(),
            CellPosition::new(TO_END, 1)
        );
        // ドラッグ中の「行 × 列」は本体の行の数で切る。
        assert_eq!(document.right_status(), "3 行 × 2 列");
    }

    #[test]
    fn a_selection_to_the_end_is_recounted_when_the_index_finishes() {
        let window = normal();
        let mut document = numbers();
        document.apply(Intent::SelectAll, window);
        document.refresh_totals();
        assert_eq!(document.refresh_totals(), TotalsRequest::Unchanged);
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        assert_eq!(document.refresh_totals(), TotalsRequest::Settled);
    }

    #[test]
    fn later_reports_after_the_index_finished_do_not_recount() {
        let window = normal();
        let mut document = numbers();
        document.apply(Intent::SelectAll, window);
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        assert_eq!(document.refresh_totals(), TotalsRequest::Settled);
        document.report(JobReport::Progress(JobProgress::new(10, 10, None)));
        assert_eq!(document.refresh_totals(), TotalsRequest::Unchanged);
    }

    #[test]
    fn a_table_without_a_header_gets_a_row_of_column_numbers_to_press() {
        let window = normal();
        let rows = table(&[&["1", "10"], &["2", "20"]]);
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            None,
            rows.clone(),
        ));
        let frame = document.frame(window, palette());
        // 列の番号の行は行番号の列を空けて「1」「2」。本体の最初の行の行番号も「1」なので、2 回書く。
        let ones = all_texts(&frame)
            .iter()
            .filter(|&&text| text == "1")
            .count();
        assert_eq!(ones, 3);
        // 2 列目の番号を押すと列全体。合計は本体だけ（番号の行は数えない）。
        document.report(JobReport::Finished(IndexSummary::new(2, None)));
        document.apply(pointing(88, 35, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        assert_eq!(
            document.selection().bottom_right(),
            CellPosition::new(TO_END, 1)
        );
        document.refresh_totals();
        assert_eq!(
            document.right_status(),
            "2 列目（全行） · 数値 2 · 合計 30 · 平均 15 · 範囲 10〜20 · 数でない 0"
        );
        // 本体の最初の行は列の番号の行の下。
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        assert_eq!(
            copy_from(&mut document, &rows).map(|text| String::from(text.as_str())),
            Some(String::from("1\r\n"))
        );
    }

    /// 見出し（a・b・c）と本体 2 行。2 行目は 1 列だけ（セルが無い）。
    fn three() -> Document {
        let rows = table(&[&["a", "b", "c"], &["1", "2", "3"], &["4"]]);
        closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ))
    }

    fn header_texts(document: &Document) -> Vec<String> {
        let frame = document.frame(normal(), palette());
        all_texts(&frame)
            .into_iter()
            .filter(|text| ["a", "b", "c"].contains(text))
            .map(String::from)
            .collect()
    }

    /// 選んだ列の見出しのドラッグは、列をファイルの並びごと移す。移した列を選び直し、Ctrl+Z 1 回で戻る（Issue #49 の
    /// 表示だけの入れ替えから替えた・GitHub Issue #490）。
    #[test]
    fn dragging_a_selected_column_header_moves_the_column_in_the_file() {
        let window = normal();
        let rows = table(&[&["a", "b", "c"], &["1", "2", "3"], &["4"]]);
        let mut document = three();
        // 3 列目（c）を選び、もう一度押して 1 列目の左半分へ動かす。
        document.apply(pointing(140, 35, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(140, 35, SelectionMode::Collapse), window);
        document.apply(dragging_to(50, 40), window);
        assert_eq!(
            document.right_status(),
            "離した所へ列を移します（Esc でやめる）"
        );
        // 落とす位置の線は行番号の列の右端（41）に。
        let frame = document.frame(window, palette());
        assert!(
            fills(&frame, palette().cursor())
                .iter()
                .any(|rect| rect.origin().x() == 1 + 41 - 1 && rect.size().width() == 3)
        );
        document.apply(Intent::Release, window);
        assert_eq!(header_texts(&document), ["c", "a", "b"]);
        // 移した列を列全体で選び直す。状態の行はファイルの今の列の番号。
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        assert!(
            document.status().ends_with("2 行目 · 1 列目"),
            "{}",
            document.status()
        );
        text_at(
            &document.frame(window, palette()),
            "1 列を移しました（Ctrl+Z で戻す）",
        );
        // コピーはファイルの今の順。セルが無い所は空のまま。
        document.apply(pointing(47, 58, SelectionMode::Collapse), window);
        document.apply(dragging_to(140, 83), window);
        document.apply(Intent::Release, window);
        assert_eq!(
            copy_from(&mut document, &rows).map(|text| String::from(text.as_str())),
            Some(String::from("3\t1\t2\r\n\t4\t\r\n"))
        );
        // Ctrl+Z 1 回で元の並び。
        document.apply(Intent::Undo, window);
        assert_eq!(header_texts(&document), ["a", "b", "c"]);
    }

    #[test]
    fn values_that_look_like_dates_numbers_or_genes_are_drawn_as_they_are() {
        let values = [
            "00123",
            "2026/01/02",
            "1-2",
            "3/4",
            "MARCH1",
            "SEPT2",
            "DEC1",
            "12345678901234567890",
            "1.20E+03",
            "1e5",
            "0x1F",
            "TRUE",
            "NaN",
            "-0",
            "+81-3-1234-5678",
            "001.50",
        ];
        let mut cells: Vec<&[&str]> = vec![&["value"]];
        let rows: Vec<[&str; 1]> = values.iter().map(|&value| [value]).collect();
        cells.extend(rows.iter().map(<[&str; 1]>::as_slice));
        let document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            table(&cells),
        ));
        let frame = document.frame(view(800, 900, WindowPlacement::Normal), palette());
        let shown = all_texts(&frame);
        for value in values {
            assert!(shown.contains(&value), "{value}");
        }
    }

    #[test]
    fn duplicate_and_empty_headers_are_drawn_as_they_are_and_pointed_by_position() {
        let window = normal();
        let rows = table(&[
            &["id", "名前", "名前", "", "id"],
            &["1", "山田", "太郎", "x", "10"],
            &["2", "佐藤", "花子", "", "20"],
        ]);
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ));
        let frame = document.frame(window, palette());
        let headings: Vec<PixelRect> = frame
            .commands()
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { text, clip, .. } if text == "名前" => Some(*clip),
                DrawCommand::Text { .. }
                | DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect();
        // 同じ名前の見出しは 2 つとも、改名せずにそのまま描く。
        assert_eq!(headings.len(), 2);
        assert_eq!(
            all_texts(&frame)
                .iter()
                .filter(|&&text| text == "id")
                .count(),
            2
        );
        // 2 つめの「名前」を押すと、その位置（3 列目）の列全体が選ばれる。
        // 列の境目（左右に数画素・Issue #64）を避けて、見出しの真ん中を押す。
        let second = headings[1];
        document.apply(
            pointing(
                second.origin().x() + second.size().width() / 2,
                second.origin().y() + 2,
                SelectionMode::Collapse,
            ),
            window,
        );
        document.apply(Intent::Release, window);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 2));
        // 列全体はファイルの終わりまでなので、索引を作り終えてからコピーする（GitHub Issue #39）。
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        assert_eq!(
            copy_from(&mut document, &rows).map(|text| String::from(text.as_str())),
            Some(String::from("太郎\r\n花子\r\n"))
        );
    }

    /// ファイルの終わりまでの選択は、索引を作り終えるまでコピーせず知らせる。作り終えたら全部の行を読ませる
    /// （GitHub Issue #39。直す前は読んだ 3 行だけをコピーした）。
    #[test]
    fn copying_to_the_end_waits_for_the_index() {
        let rows = table(&[&["n"], &["1"], &["2"], &["3"]]);
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ));
        document.apply(Intent::SelectColumns, normal());
        assert_eq!(document.apply(Intent::Copy, normal()), DocumentEffect::Stay);
        assert_eq!(document.notice, Some(Notice::CopyAwaitsIndex));
        document.report(JobReport::Finished(IndexSummary::new(5_001, None)));
        assert_eq!(
            document.apply(Intent::Copy, normal()),
            DocumentEffect::Copy {
                first_line: 1,
                count: 5_000
            }
        );
    }

    /// コピーする行が無ければクリップボードを替えない（見出しだけのファイル・GitHub Issue #39）。
    #[test]
    fn nothing_is_copied_from_a_header_only_file() {
        let rows = table(&[&["id", "name"]]);
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ));
        document.report(JobReport::Finished(IndexSummary::new(1, None)));
        document.apply(Intent::SelectAll, normal());
        let effect = document.apply(Intent::Copy, normal());
        if let DocumentEffect::Copy { first_line, .. } = effect {
            assert_eq!(document.copy_text(first_line, &[], &[]), None);
        }
        assert_eq!(document.notice, Some(Notice::NothingToCopy));
    }

    #[test]
    fn keys_select_whole_rows_and_columns_of_the_selection() {
        let window = normal();
        let mut document = three();
        // b1 から c2 まで選び、行全体（1〜2 行目・全部の列）。カーソルの行はそのまま。
        document.apply(moving(CursorStep::Right), window);
        document.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            window,
        );
        document.apply(
            Intent::Move {
                step: CursorStep::Right,
                mode: SelectionMode::Extend,
            },
            window,
        );
        document.apply(Intent::SelectRows, window);
        assert_eq!(document.selection().top_left(), CellPosition::new(0, 0));
        assert_eq!(document.selection().bottom_right(), CellPosition::new(1, 2));
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        // 列全体はファイルの終わりまで。行全体の後なら全部の列。
        document.apply(Intent::SelectColumns, window);
        assert_eq!(document.selection().top_left(), CellPosition::new(0, 0));
        assert_eq!(
            document.selection().bottom_right(),
            CellPosition::new(TO_END, 2)
        );
        // 1 つのセルからなら、その列だけ。離れた範囲は外す。
        document.apply(Intent::GoTo(GoToTarget::parse("2,2").unwrap()), window);
        document.apply(pointing(140, 83, SelectionMode::Add), window);
        document.apply(Intent::Release, window);
        assert!(document.ranges().is_multiple());
        document.apply(Intent::SelectColumns, window);
        assert!(!document.ranges().is_multiple());
        assert_eq!(document.selection().top_left(), CellPosition::new(0, 2));
        assert_eq!(
            document.selection().bottom_right(),
            CellPosition::new(TO_END, 2)
        );
    }

    #[test]
    fn keys_move_the_selected_columns_one_step_for_display_only() {
        let window = normal();
        let mut document = three();
        // 1 列目（a）のセルから右へ 2 回。列全体で選び直される。
        document.apply(Intent::MoveColumns(ColumnShift::Right), window);
        assert_eq!(header_texts(&document), ["b", "a", "c"]);
        assert_eq!(document.selection().top_left(), CellPosition::new(0, 1));
        assert_eq!(
            document.selection().bottom_right(),
            CellPosition::new(TO_END, 1)
        );
        document.apply(Intent::MoveColumns(ColumnShift::Right), window);
        assert_eq!(header_texts(&document), ["b", "c", "a"]);
        // 右の端では動かない。
        document.apply(Intent::MoveColumns(ColumnShift::Right), window);
        assert_eq!(header_texts(&document), ["b", "c", "a"]);
        document.apply(Intent::MoveColumns(ColumnShift::Left), window);
        assert_eq!(header_texts(&document), ["b", "a", "c"]);
        // 2 列（b と a）をまとめて左へ。左の端では動かない。
        document.apply(
            Intent::Move {
                step: CursorStep::Left,
                mode: SelectionMode::Extend,
            },
            window,
        );
        document.apply(Intent::MoveColumns(ColumnShift::Left), window);
        assert_eq!(header_texts(&document), ["b", "a", "c"]);
        document.apply(Intent::MoveColumns(ColumnShift::Right), window);
        assert_eq!(header_texts(&document), ["c", "b", "a"]);
        document.apply(Intent::ResetColumns, window);
        assert_eq!(header_texts(&document), ["a", "b", "c"]);
    }

    /// 見出しの字 `text` の切り取りの幅（列の幅から余白を除いたもの）。
    fn heading_width(document: &Document, text: &str) -> u32 {
        document
            .frame(normal(), palette())
            .commands()
            .iter()
            .find_map(|command| match command {
                DrawCommand::Text {
                    text: shown, clip, ..
                } if shown == text => Some(clip.size().width()),
                DrawCommand::Text { .. }
                | DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .unwrap()
    }

    /// 見出しの行（y = 35）を左からなぞって、カーソルが左右の矢印になる最初の x。
    fn first_grip(document: &mut Document) -> u32 {
        let window = normal();
        let grip = (0..400_u32)
            .find(|&x| {
                document.hover(Some(PixelPoint::new(x, 35)), window);
                document.pointer_shape() == PointerShape::ColumnResize
            })
            .unwrap();
        document.hover(None, window);
        grip
    }

    #[test]
    fn only_a_header_border_shows_the_resize_cursor() {
        let window = normal();
        let mut document = three();
        let grip = first_grip(&mut document);
        assert_eq!(document.pointer_shape(), PointerShape::Arrow);
        // 本体のセルの境目は矢印のまま。カーソルのセルの枠の上は「動かす」形（EDIT-17）なので、カーソルを離れた列へ。
        document.apply(plain_move(CursorStep::Right), window);
        document.apply(plain_move(CursorStep::Right), window);
        document.hover(Some(PixelPoint::new(grip, 60)), window);
        assert_eq!(document.pointer_shape(), PointerShape::Arrow);
        document.apply(pointing(grip, 35, SelectionMode::Collapse), window);
        assert_eq!(document.pointer_shape(), PointerShape::ColumnResize);
    }

    #[test]
    fn dragging_a_column_border_resizes_it_without_changing_the_selection() {
        let window = normal();
        let mut document = three();
        let before = heading_width(&document, "a");
        // 境目を押して右へ 5 字ぶん（半角の幅 8 × 5）。
        let grip = first_grip(&mut document);
        document.apply(pointing(grip, 35, SelectionMode::Collapse), window);
        document.apply(dragging_to(i32::try_from(grip).unwrap() + 40, 35), window);
        assert_eq!(heading_width(&document, "a"), before + 40);
        document.apply(Intent::Release, window);
        assert_eq!(document.selection(), Selection::at(CellPosition::new(0, 0)));
        // 左へ大きく動かすと下限（3 字）で止まる。Esc でドラッグの前（広げた幅）に戻る。
        let widened = first_grip(&mut document);
        document.apply(pointing(widened, 35, SelectionMode::Collapse), window);
        document.apply(dragging_to(0, 35), window);
        assert_eq!(heading_width(&document, "a"), before);
        document.apply(Intent::Cancel, window);
        assert_eq!(heading_width(&document, "a"), before + 40);
    }

    /// ファイル順の見出しドラッグでも、利用者の列幅は列と一緒に動く。
    #[test]
    fn a_resized_width_follows_file_column_movement_and_history() {
        let window = normal();
        let mut document = three();
        let before = heading_width(&document, "a");
        let grip = first_grip(&mut document);
        document.apply(pointing(grip, 35, SelectionMode::Collapse), window);
        document.apply(dragging_to(i32::try_from(grip).unwrap() + 40, 35), window);
        document.apply(Intent::Release, window);
        assert_eq!(heading_width(&document, "a"), before + 40);
        document.apply(pointing(50, 35, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(50, 35, SelectionMode::Collapse), window);
        document.apply(dragging_to(300, 40), window);
        document.apply(Intent::Release, window);
        assert_eq!(header_texts(&document), ["b", "c", "a"]);
        assert_eq!(heading_width(&document, "a"), before + 40);
        document.apply(Intent::Undo, window);
        assert_eq!(header_texts(&document), ["a", "b", "c"]);
        assert_eq!(heading_width(&document, "a"), before + 40);
        document.apply(Intent::Redo, window);
        assert_eq!(header_texts(&document), ["b", "c", "a"]);
        assert_eq!(heading_width(&document, "a"), before + 40);
        document.apply(Intent::ResetWidths, window);
        assert_eq!(heading_width(&document, "a"), before);
    }

    fn widen_column(document: &mut Document, display: usize) {
        document.start_resize(PixelPoint::new(0, 0), display);
        let hold = document.hold.unwrap();
        document.resize_to(hold, PointerPoint::new(40, 0), normal());
        document.apply(Intent::Release, normal());
    }

    #[test]
    fn undo_column_move_restores_distinct_automatic_widths() {
        let mut document = three();
        document.widths.widen_to(1, 8);
        document.widths.widen_to(2, 15);
        let before = document.widths.columns().to_vec();
        document.move_columns_in_file(2..=2, 0, normal());
        assert_eq!(document.widths.columns(), [before[2], before[0], before[1]]);
        document.apply(Intent::Undo, normal());
        assert_eq!(document.widths.columns(), before);
        document.apply(Intent::Redo, normal());
        assert_eq!(document.widths.columns(), [before[2], before[0], before[1]]);
    }

    #[test]
    fn undo_column_move_reports_columns_instead_of_zero_cells() {
        let mut document = three();
        document.move_columns_in_file(2..=2, 0, normal());
        document.apply(Intent::Undo, normal());
        assert_eq!(
            document.notice,
            Some(Notice::Columns(ColumnsNotice::Undone(1)))
        );
        document.apply(Intent::Redo, normal());
        assert_eq!(
            document.notice,
            Some(Notice::Columns(ColumnsNotice::Redone(1)))
        );
    }

    #[test]
    fn undo_row_move_across_headers_reports_body_rows_once() {
        let (mut document, _) = two_header_rows();
        document.move_rows_in_file(0..=1, 3, normal());
        document.apply(Intent::Undo, normal());
        assert_eq!(document.notice, Some(Notice::Rows(RowsNotice::Undone(2))));
        document.apply(Intent::Redo, normal());
        assert_eq!(document.notice, Some(Notice::Rows(RowsNotice::Redone(2))));
    }

    #[test]
    fn undo_column_block_move_reports_its_columns_once() {
        let mut document = three();
        document.move_columns_in_file(0..=1, 3, normal());
        document.apply(Intent::Undo, normal());
        assert_eq!(
            document.notice,
            Some(Notice::Columns(ColumnsNotice::Undone(2)))
        );
        document.apply(Intent::Redo, normal());
        assert_eq!(
            document.notice,
            Some(Notice::Columns(ColumnsNotice::Redone(2)))
        );
    }

    #[test]
    fn manual_column_width_keeps_latest_resize_through_move_history() {
        let mut document = three();
        widen_column(&mut document, 0);
        document.move_columns_in_file(0..=0, 3, normal());
        widen_column(&mut document, 2);
        let latest = heading_width(&document, "a");
        document.apply(Intent::Undo, normal());
        assert_eq!(header_texts(&document), ["a", "b", "c"]);
        assert_eq!(heading_width(&document, "a"), latest);
        document.apply(Intent::Redo, normal());
        assert_eq!(header_texts(&document), ["b", "c", "a"]);
        assert_eq!(heading_width(&document, "a"), latest);
    }

    #[test]
    fn column_view_follows_insert_delete_undo_move_and_save() {
        let mut doc = three();
        assert!(doc.set_column_view(":as 1 num"));
        assert!(!doc.has_unsaved());
        doc.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        assert!(doc.set_column_view(":as 1 date"));
        doc.apply(Intent::RemoveColumns, normal());
        assert_eq!(doc.resolve_row_query(":sort 1"), ":sort 1 num");
        doc.apply(Intent::Undo, normal());
        assert_eq!(
            doc.resolve_row_query(":sort 1; sort 2"),
            ":sort 1 date; sort 2 num"
        );
        doc.move_columns_in_file(0..=0, 4, normal());
        doc.saved(CellEdits::empty());
        assert_eq!(
            doc.resolve_row_query(":sort 1; sort 4"),
            ":sort 1 num; sort 4 date"
        );
        assert!(doc.set_column_view(":as 4 text"));
        assert_eq!(doc.resolve_row_query(":sort 4 desc"), ":sort 4 text desc");
        assert!(!doc.has_unsaved());
    }

    #[test]
    fn column_view_rejects_invalid_settings_and_respects_explicit_methods() {
        let mut doc = three();
        for invalid in [
            ":as 0 num",
            ":as 4 num",
            ":as 1",
            ":as 2 bad",
            ":as 1 num desc",
            ":as 2 len",
        ] {
            assert!(!doc.set_column_view(invalid));
        }
        assert!(doc.set_column_view(":as 2 num"));
        let command = ":sort 2 desc; filter 2 >= 3; any 1 =  x ; any 2 text = 001";
        let resolved = doc.resolve_row_query(command);
        assert_eq!(
            resolved,
            ":sort 2 num desc; filter 2 num >= 3; any 1 text =  x ; any 2 text = 001"
        );
        assert!(crate::row_query::RowQuery::parse(&resolved, 3).is_some());
        assert_eq!(doc.resolve_row_query(&resolved), resolved);
        assert_eq!(
            doc.resolve_row_query(":check 1 required"),
            ":check 1 required"
        );
        assert!(!doc.has_unsaved());
    }

    #[test]
    fn manual_column_width_of_added_column_survives_delete_and_save() {
        let mut document = three();
        document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        widen_column(&mut document, 0);
        let width = document.column_views.widths[&ColumnId::Added(0)];
        document.apply(Intent::RemoveColumns, normal());
        assert_eq!(document.positioned_widths().count(), 0);
        document.apply(Intent::Undo, normal());
        assert_eq!(
            document.positioned_widths().collect::<Vec<_>>(),
            [(0, width)]
        );
        document.move_columns_in_file(0..=0, 4, normal());
        document.saved(CellEdits::empty());
        assert_eq!(
            document.column_views.widths,
            BTreeMap::from([(ColumnId::Source(3), width)])
        );
        document.select(CellPosition::new(0, 0), SelectionMode::Collapse);
        document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        assert_eq!(document.columns.column_at(0), Some(ColumnId::Added(0)));
        assert!(
            !document
                .column_views
                .widths
                .contains_key(&ColumnId::Added(0))
        );
        assert_eq!(
            document.positioned_widths().collect::<Vec<_>>(),
            [(4, width)]
        );
    }

    #[test]
    fn manual_column_widths_follow_a_block_and_display_resize_cancel() {
        let mut document = three();
        for column in 0_usize..3 {
            for _repeat in 0..=column {
                widen_column(&mut document, column);
            }
        }
        let original = document.column_views.widths.clone();
        document.move_columns_in_file(0..=1, 3, normal());
        assert_eq!(header_texts(&document), ["c", "a", "b"]);
        assert_eq!(document.column_views.widths, original);
        let mut positions: Vec<(usize, u32)> = document.positioned_widths().collect();
        positions.sort_unstable();
        assert_eq!(
            positions,
            [
                (0, original[&ColumnId::Source(2)]),
                (1, original[&ColumnId::Source(0)]),
                (2, original[&ColumnId::Source(1)])
            ]
        );
        document.apply(Intent::Undo, normal());
        document.apply(Intent::Redo, normal());
        assert_eq!(document.column_views.widths, original);
        document.order = vec![2, 0, 1];
        document.start_resize(PixelPoint::new(0, 0), 0);
        document.resize_to(document.hold.unwrap(), PointerPoint::new(40, 0), normal());
        assert!(
            document.column_views.widths[&ColumnId::Source(1)] > original[&ColumnId::Source(1)]
        );
        document.apply(Intent::Cancel, normal());
        assert_eq!(document.column_views.widths, original);
        document.apply(Intent::ResetWidths, normal());
        assert!(document.column_views.widths.is_empty());
    }

    #[test]
    fn manual_column_width_save_rebases_an_active_resize_and_escape() {
        let mut document = three();
        document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        widen_column(&mut document, 0);
        let original = document.column_views.widths[&ColumnId::Added(0)];
        document.start_resize(PixelPoint::new(0, 0), 0);
        document.resize_to(document.hold.unwrap(), PointerPoint::new(40, 0), normal());
        document.saved(CellEdits::empty());
        document.resize_to(document.hold.unwrap(), PointerPoint::new(80, 0), normal());
        assert!(document.column_views.widths[&ColumnId::Source(0)] > original);
        document.apply(Intent::Cancel, normal());
        assert_eq!(
            document.column_views.widths,
            BTreeMap::from([(ColumnId::Source(0), original)])
        );
    }

    #[test]
    fn manual_column_width_save_failure_keeps_ids_and_success_drops_deleted() {
        let mut document = three();
        document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        widen_column(&mut document, 0);
        let custom = document.column_views.widths.clone();
        document.save_failed(SaveProblem::Cancelled);
        assert_eq!(document.column_views.widths, custom);
        document.save_failed(SaveProblem::Locked);
        assert_eq!(document.column_views.widths, custom);
        document.apply(Intent::RemoveColumns, normal());
        assert_eq!(document.column_views.widths, custom);
        document.saved(CellEdits::empty());
        assert!(document.column_views.widths.is_empty());
        document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        assert!(
            !document
                .column_views
                .widths
                .contains_key(&ColumnId::Added(0))
        );
    }

    #[test]
    fn a_resized_width_follows_its_column_until_reset() {
        let window = normal();
        let mut document = three();
        let before = heading_width(&document, "a");
        let grip = first_grip(&mut document);
        document.apply(pointing(grip, 35, SelectionMode::Collapse), window);
        document.apply(dragging_to(i32::try_from(grip).unwrap() + 40, 35), window);
        document.apply(Intent::Release, window);
        document.apply(Intent::MoveColumns(ColumnShift::Right), window);
        assert_eq!(header_texts(&document), ["b", "a", "c"]);
        assert_eq!(heading_width(&document, "a"), before + 40);
        document.apply(Intent::ResetWidths, window);
        assert_eq!(heading_width(&document, "a"), before);
    }

    #[test]
    fn the_middle_of_a_header_still_selects_the_whole_column() {
        let window = normal();
        let mut document = three();
        let grip = first_grip(&mut document);
        // 境目から十分に離れた見出しの真ん中を押すと、今までどおり列全体。
        document.apply(pointing(grip - 12, 35, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        assert_eq!(
            document.selection().bottom_right(),
            CellPosition::new(TO_END, 0)
        );
    }

    #[test]
    fn pressing_a_selected_header_without_moving_selects_just_that_column() {
        let window = normal();
        let mut document = three();
        // 1〜3 列目を選んで、2 列目の見出しを押して離す。
        document.apply(pointing(47, 35, SelectionMode::Collapse), window);
        document.apply(dragging_to(140, 35), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(100, 35, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        assert_eq!(document.selection().top_left(), CellPosition::new(0, 1));
        assert_eq!(
            document.selection().bottom_right(),
            CellPosition::new(TO_END, 1)
        );
        // 選んでいない見出しのドラッグは今までどおり広げる。
        document.apply(pointing(47, 35, SelectionMode::Collapse), window);
        document.apply(dragging_to(100, 35), window);
        assert_eq!(document.selection().bottom_right().column(), 1);
        // Esc で移すのをやめても何も変わらない。
        document.apply(Intent::Release, window);
        document.apply(pointing(47, 35, SelectionMode::Collapse), window);
        document.apply(dragging_to(140, 35), window);
        document.apply(Intent::Cancel, window);
        assert_eq!(header_texts(&document), ["a", "b", "c"]);
    }

    #[test]
    fn going_to_a_row_number_selects_that_cell_and_scrolls_to_it() {
        let window = normal();
        let mut document = tall();
        let page = document.page_rows(window);
        // 52 行目（レコード 51）は、見出しのレコード 0 の後なので本体の 50 番目。
        let effect = document.apply(Intent::GoTo(GoToTarget::parse("52,2").unwrap()), window);
        assert_eq!(
            document.selection(),
            Selection::at(CellPosition::new(50, 1))
        );
        assert_eq!(
            effect,
            DocumentEffect::Read {
                first_body: 50 + 1 - page
            }
        );
        assert!(document.status().ends_with("52 行目 · 2 列目"));
        // 行の数より先は最後の行。見出しの行は本体の最初の行。
        document.apply(Intent::GoTo(GoToTarget::parse("5000").unwrap()), window);
        assert_eq!(document.selection().cursor(), CellPosition::new(98, 1));
        document.apply(Intent::GoTo(GoToTarget::parse("1").unwrap()), window);
        assert_eq!(document.selection().cursor().body(), 0);
    }

    fn encoding_issue(row: u64, column: usize) -> crate::encoding_issue::EncodingIssue {
        crate::encoding_issue::EncodingIssue::new(
            (row, column),
            crate::encoding_issue_kind::EncodingIssueKind::Unrepresentable('😀'),
        )
    }

    #[test]
    fn encoding_issue_navigation_maps_display_columns_without_editing() {
        let mut document = three();
        document.order = vec![2, 0, 1];
        let revision = document.content_revision();
        document.reveal_encoding_issue(encoding_issue(1, 2), normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        document.reveal_encoding_issue(encoding_issue(2, 0), normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        assert_eq!(document.content_revision(), revision);
        assert!(document.editor().is_none());
    }

    #[test]
    fn encoding_issue_navigation_maps_headers_after_hiding_the_preamble() {
        let (mut document, _) = two_header_rows();
        document.project(Some(crate::query_results::QueryResults::new(
            String::from(":sort 1 num desc"),
            vec![4, 3],
            0,
            None,
        )));
        let preamble = encoding_issue(0, 0);
        assert!(!document.encoding_issue_is_header(preamble));
        assert_eq!(document.encoding_issue_line(preamble), None);
        for row in [1, 2] {
            let issue = encoding_issue(row, 1);
            assert!(document.encoding_issue_is_header(issue));
            assert_eq!(document.encoding_issue_line(issue), Some(row - 1));
        }
        document.reveal_encoding_issue(encoding_issue(3, 0), normal());
        let selected = document.selection();
        assert_eq!(selected.cursor().body(), 1);
        document.reveal_encoding_issue(preamble, normal());
        assert_eq!(document.selection(), selected);
    }

    #[test]
    fn encoding_issue_navigation_preserves_body_selection_for_both_header_rows() {
        let (mut document, _) = two_header_rows();
        document.reveal_encoding_issue(encoding_issue(4, 1), normal());
        let selection = document.selection();
        let first = document.view().first_body();
        let revision = document.content_revision();
        for row in [1, 2] {
            let issue = encoding_issue(row, 1);
            assert!(document.encoding_issue_is_header(issue));
            assert_eq!(
                document.reveal_encoding_issue(issue, normal()),
                DocumentEffect::Stay
            );
            assert_eq!(document.selection(), selection);
            assert_eq!(document.view().first_body(), first);
            assert_eq!(document.content_revision(), revision);
            assert!(document.editor().is_none());
        }
        document.reveal_encoding_issue(encoding_issue(0, 0), normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
    }

    #[test]
    fn encoding_issue_navigation_does_not_finish_an_active_editor() {
        let mut document = editable();
        typed(&mut document, "未確定");
        let editor = document.editor().cloned();
        let selection = document.selection();
        let revision = document.content_revision();
        assert_eq!(
            document.reveal_encoding_issue(encoding_issue(2, 1), normal()),
            DocumentEffect::Stay
        );
        assert_eq!(document.editor(), editor.as_ref());
        assert_eq!(document.selection(), selection);
        assert_eq!(document.content_revision(), revision);
    }

    #[test]
    fn going_to_a_column_uses_the_original_column_number_after_reordering() {
        let window = normal();
        let mut document = three();
        // c 列（元の 3 列目）を表示の上で先頭へ移してから（Ctrl+Shift+PageUp を 2 回）、3 列目へ飛ぶ。
        document.apply(pointing(140, 35, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(Intent::MoveColumns(ColumnShift::Left), window);
        document.apply(Intent::MoveColumns(ColumnShift::Left), window);
        document.apply(Intent::GoTo(GoToTarget::parse("2,3").unwrap()), window);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
    }

    /// 表示だけの入れ替えをしている間は、見出しのドラッグでファイルの並びを変えない（先に列の並びを元に戻す・GitHub
    /// Issue #490）。
    #[test]
    fn dragging_columns_waits_while_the_display_order_is_changed() {
        let window = normal();
        let mut document = three();
        document.apply(pointing(140, 35, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(Intent::MoveColumns(ColumnShift::Left), window);
        document.apply(pointing(95, 35, SelectionMode::Collapse), window);
        document.apply(dragging_to(50, 40), window);
        document.apply(Intent::Release, window);
        assert!(document.columns.is_whole());
        text_at(
            &document.frame(window, palette()),
            "入れ替えた列が離れているので足し消しできません（先に「列の並びを元に戻す」）",
        );
    }

    /// 選んだ行の行番号のドラッグは、行をファイルの並びごと移す。書き換えは行と一緒に動き、移した行を選び直し、Ctrl+Z
    /// 1 回で戻る。動かさずに離せばその行だけを選ぶ（GitHub Issue #492）。
    #[test]
    fn dragging_a_selected_row_number_moves_the_row_in_the_file() {
        let window = normal();
        let mut document = editable();
        document.apply(moving(CursorStep::Right), window);
        document.apply(Intent::Edit(EditTarget::Cell), window);
        document.apply(Intent::SelectAll, window);
        typed(&mut document, "京都");
        document.apply(Intent::Confirm, window);
        // 1 行目を選び、もう一度押して 3 行目の下半分へ動かす。
        document.apply(pointing(10, 58, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(10, 58, SelectionMode::Collapse), window);
        document.apply(dragging_to(10, 118), window);
        assert_eq!(
            document.right_status(),
            "離した所へ行を移します（Esc でやめる）"
        );
        document.apply(Intent::Release, window);
        reread(&mut document, &editable_rows());
        assert_eq!(shown_cells(&document, 0), ["b1", "c1", "0012"]);
        assert_eq!(shown_cells(&document, 1), ["b2", "", "京都"]);
        assert_eq!(document.selection().top_left(), CellPosition::new(2, 0));
        assert_eq!(document.selection().bottom_right(), CellPosition::new(2, 1));
        text_at(
            &document.frame(window, palette()),
            "1 行を移しました（Ctrl+Z で戻す）",
        );
        document.apply(Intent::Undo, window);
        reread(&mut document, &editable_rows());
        assert_eq!(shown_cells(&document, 0), ["0012", "b1", "c1"]);
        // 動かさずに離せば、その行だけを選ぶ。
        document.apply(pointing(10, 58, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(10, 83, SelectionMode::Extend), window);
        document.apply(Intent::Release, window);
        document.apply(pointing(10, 83, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        assert_eq!(document.selection().top_left(), CellPosition::new(1, 0));
        assert_eq!(document.selection().bottom_right(), CellPosition::new(1, 1));
    }

    /// 見出しの無い 3 行 × 2 列の表（レコード 0〜2）。
    fn editable() -> Document {
        let rows: Vec<Vec<String>> = vec![
            vec![String::from("0012"), String::from("東京")],
            vec![String::from("b1"), String::from("b2")],
            vec![String::from("c1")],
        ];
        closed(Document::open(
            String::from("e.csv — NeNe Ledger"),
            summary(),
            None,
            cell_rows(&rows),
        ))
    }

    fn typed(document: &mut Document, text: &str) {
        for character in text.chars() {
            document.apply(Intent::Type(character), normal());
        }
    }

    fn edited(document: &Document, record: u64, column: usize) -> Option<&CellValue> {
        document
            .edits()
            .get(RowId::Source(record), ColumnId::Source(column))
    }

    fn entry_table() -> Document {
        let line: &[&str] = &["a", "b", "c", "d"];
        let rows = table(&[line; 3]);
        let mut document = closed(Document::open(String::from("t"), summary(), None, rows));
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.apply(moving(CursorStep::Right), normal());
        document
    }

    #[test]
    fn tab_entry_returns_to_the_first_column_after_committing_each_value() {
        let mut document = entry_table();
        let tab = Intent::Advance(CursorStep::Right);
        for (text, intent) in [("12", tab), ("34", tab), ("56", Intent::Confirm)] {
            typed(&mut document, text);
            document.apply(intent, normal());
        }
        assert_eq!(document.selection.cursor(), CellPosition::new(1, 1));
        for (column, value) in [(1, "12"), (2, "34"), (3, "56")] {
            assert_eq!(
                edited(&document, 0, column),
                Some(&CellValue::Text(String::from(value)))
            );
        }
        document.apply(tab, normal());
        document.apply(tab, normal());
        document.apply(Intent::Advance(CursorStep::Left), normal());
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.selection.cursor(), CellPosition::new(2, 1));
        document.apply(tab, normal());
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.selection.cursor(), CellPosition::new(2, 2));
    }

    #[test]
    fn tab_entry_follows_display_order_and_leaves_the_detail_pane_alone() {
        let mut document = entry_table();
        document.project(Some(crate::query_results::QueryResults::new(
            String::from(":sort 1 text desc"),
            vec![2, 0],
            0,
            None,
        )));
        let line: &[&str] = &["a", "b", "c", "d"];
        document.show(0, table(&[line; 2]));
        document.apply(Intent::Advance(CursorStep::Right), normal());
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.selection.cursor(), CellPosition::new(1, 1));
        assert_eq!(document.cursor_target().record(), 0);
        let mut pane = entry_table();
        pane.apply(Intent::Advance(CursorStep::Right), normal());
        pane.apply(Intent::Detail(DetailKey::SwitchTyping), normal());
        pane.apply(Intent::Confirm, normal());
        assert_eq!(pane.selection.cursor(), CellPosition::new(1, 2));
    }

    #[test]
    fn tab_entry_resets_on_arrow_click_escape_or_standalone_backtab() {
        for intent in [
            moving(CursorStep::Right),
            pointing(47, 58, SelectionMode::Collapse),
            Intent::Cancel,
        ] {
            let mut document = entry_table();
            document.apply(Intent::Advance(CursorStep::Right), normal());
            document.apply(intent, normal());
            document.apply(Intent::Release, normal());
            let column = document.selection.cursor().column();
            document.apply(Intent::Confirm, normal());
            assert_eq!(document.selection.cursor(), CellPosition::new(1, column));
        }
        let mut document = entry_table();
        document.apply(Intent::Advance(CursorStep::Left), normal());
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.selection.cursor(), CellPosition::new(1, 0));
    }

    #[test]
    fn typing_on_a_cell_replaces_its_value_and_enter_commits_and_moves_down() {
        let mut document = editable();
        typed(&mut document, "13");
        assert_eq!(
            document.editor().map(CellEditor::mode),
            Some(EditMode::Entering)
        );
        assert!(document.edits().is_empty());
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.editor(), None);
        assert_eq!(
            edited(&document, 0, 0),
            Some(&CellValue::Text(String::from("13")))
        );
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        // 原本の表示は原本のまま（派生値は描くときに重ねる）。
        assert_eq!(document.view().rows()[0].values().get(0), Some("0012"));
        let frame = document.frame(normal(), palette());
        text_at(&frame, "13");
        text_at(&frame, "● e.csv — NeNe Ledger");
        assert_eq!(
            document.window_name(),
            "● e.csv — NeNe Ledger",
            "OS の窓の名前も同じ（#167）"
        );
    }

    #[test]
    fn escape_cancels_without_an_edit_and_enter_alone_only_moves() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(Intent::Cancel, normal());
        assert_eq!(document.editor(), None);
        assert!(document.edits().is_empty());
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        document.apply(Intent::Advance(CursorStep::Right), normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        assert!(document.edits().is_empty());
    }

    #[test]
    fn f2_continues_and_arrows_stay_inside_while_editing() {
        let mut document = editable();
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        assert_eq!(
            document.editor().map(CellEditor::mode),
            Some(EditMode::Editing)
        );
        document.apply(moving(CursorStep::RowStart), normal());
        typed(&mut document, "A-");
        document.apply(Intent::Advance(CursorStep::Right), normal());
        assert_eq!(
            edited(&document, 0, 0),
            Some(&CellValue::Text(String::from("A-0012")))
        );
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 1));
    }

    #[test]
    fn a_preedit_starts_entering_and_the_commit_goes_into_the_field() {
        let mut document = editable();
        // 組み立ての始まり（空）では編集に入らない。
        document.compose(Some(Preedit::new("", 0)));
        assert_eq!(document.editor(), None);
        document.compose(Some(Preedit::new("にほ", 2)));
        assert_eq!(
            document.editor().map(CellEditor::mode),
            Some(EditMode::Entering)
        );
        // 確定前の文字列はセルの中に描くが、差分にはまだ入らない。
        assert!(
            document
                .editing_cell()
                .is_some_and(|cell| cell.text() == "にほ"
                    && cell.caret() == 2
                    && cell.underline() == Some((0, 2)))
        );
        assert!(document.edits().is_empty());
        document.commit_text("日本");
        document.compose(None);
        document.apply(Intent::Confirm, normal());
        assert_eq!(
            edited(&document, 0, 0),
            Some(&CellValue::Text(String::from("日本")))
        );
        // 編集していないときの確定だけでも、入力の状態で入る。
        document.commit_text("語");
        document.apply(Intent::Confirm, normal());
        assert_eq!(
            edited(&document, 1, 0),
            Some(&CellValue::Text(String::from("語")))
        );
    }

    #[test]
    fn a_preedit_inside_f2_keeps_the_value_and_esc_drops_both() {
        let mut document = editable();
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        document.compose(Some(Preedit::new("か", 1)));
        assert!(
            document
                .editing_cell()
                .is_some_and(|cell| cell.text() == "0012か" && cell.underline() == Some((4, 5)))
        );
        document.compose(None);
        document.apply(Intent::Cancel, normal());
        assert_eq!(document.editor(), None);
        assert!(document.edits().is_empty());
    }

    #[test]
    fn composing_is_ignored_while_saving_or_asking_to_close() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(Intent::Confirm, normal());
        document.begin_saving();
        document.compose(Some(Preedit::new("に", 1)));
        assert_eq!(document.editor(), None);
        document.commit_text("に");
        assert_eq!(document.editor(), None);
        assert_eq!(document.notice, Some(Notice::StillSaving));

        let mut asking = editable();
        typed(&mut asking, "x");
        assert!(!asking.ask_close());
        asking.compose(Some(Preedit::new("す", 1)));
        asking.commit_text("す");
        assert_eq!(asking.editor(), None);
        assert_eq!(asking.close_state(), CloseState::Asking);
    }

    #[test]
    fn the_composition_area_is_the_editing_cell() {
        let mut document = editable();
        assert_eq!(document.composition_area(normal()), None);
        // 2 列目のまま下へ動く。Tab だと Enter で入力開始列へ戻る。
        document.apply(moving(CursorStep::Right), normal());
        document.apply(Intent::Confirm, normal());
        // 編集していなくても、打ち始めるセル（カーソルのセル）は分かる。編集に入れば同じ矩形になる。
        let typing = document.typing_area(normal()).unwrap();
        assert_eq!(document.composition_area(normal()), None);
        document.compose(Some(Preedit::new("と", 1)));
        let area = document.composition_area(normal()).unwrap();
        assert_eq!(typing, area);
        assert_eq!(document.typing_area(normal()), Some(area));
        assert_eq!(
            document.cell_at(center(area), normal()),
            Some(CellPosition::new(1, 1))
        );
    }

    /// 原本の行 `source`（レコードの順）から、合成ルートと同じく区間ごとに並べて、今の縦の位置から読み直させる。
    fn reread(document: &mut Document, source: &[CellRow]) {
        let top = document.line_of(document.view().first_body());
        let mut rows: Vec<CellRow> = Vec::new();
        for run in document.runs_from(top, 50) {
            match run {
                OrderRun::Source { first, count } => {
                    let start = usize::try_from(first).unwrap();
                    let end = (start + usize::try_from(count.unwrap()).unwrap()).min(source.len());
                    rows.extend(source.get(start..end).unwrap_or_default().iter().cloned());
                }
                OrderRun::Added(added) => rows.extend(added.iter().map(|_| CellRow::empty())),
            }
        }
        document.show(top, rows.clone());
    }

    fn editable_rows() -> Vec<CellRow> {
        table(&[&["0012", "東京"], &["b1", "b2"], &["c1"]])
    }

    fn first_cells(document: &Document) -> Vec<String> {
        document
            .view()
            .rows()
            .iter()
            .map(|row| row.cells().get(0).map(String::from).unwrap_or_default())
            .collect()
    }

    #[test]
    fn hidden_find_matches_the_visible_sequence_for_every_subrange() {
        let (mut doc, _) = two_header_rows();
        for action in [":hide 4", ":hide 1", ":hide 5", ":show 4", ":show 1"] {
            doc.change_row_visibility(action).unwrap();
            check_hidden_find_ranges(&doc, action);
        }
    }

    fn check_hidden_find_ranges(doc: &Document, action: &str) {
        let end = doc.line_of(doc.row_total());
        for lines in (0..=end).flat_map(|first| (first..=end).map(move |last| first..last)) {
            let base = FindScope::new(
                FindQuery::new("a", FindOptions::standard()),
                Vec::new(),
                CellEdits::empty(),
            );
            let scope = doc.project_scope(base, lines.clone());
            for record in 0..=5 {
                let row = RowId::Source(record);
                let expected = lines.clone().find(|&line| doc.shown_row(line) == Some(row));
                assert_eq!(
                    scope.projected_line(row),
                    expected,
                    "{action} {lines:?} {record}"
                );
            }
            assert!(!scope.covers_row(RowId::Added(0)));
        }
    }

    #[test]
    fn filtered_find_snapshot_shares_save_order_and_keeps_hidden_lines() {
        let mut doc = editable();
        doc.report(JobReport::Finished(IndexSummary::new(12, None)));
        doc.project(Some(crate::query_results::QueryResults::new(
            String::new(),
            vec![0, 2, 5, 7, 11],
            0,
            None,
        )));
        doc.change_row_visibility(":hide 3-6").unwrap();
        let scope = doc.find_scope(FindQuery::new("z", FindOptions::standard()));
        doc.change_row_visibility(":show all").unwrap();
        doc.project(None);
        for row in 0..13 {
            let expected = [0, 7, 11].iter().position(|&n| n == row);
            assert_eq!(
                scope.projected_line(RowId::Source(row)),
                expected.map(|i| u64::try_from(i).unwrap())
            );
        }
        assert_eq!(scope.projected_line(RowId::Added(0)), None);
    }

    #[test]
    fn hidden_find_snapshot_keeps_its_original_range_after_reveal() {
        let mut doc = editable();
        doc.report(JobReport::Finished(IndexSummary::new(4_000_000, None)));
        doc.change_row_visibility(":hide 2").unwrap();
        let scope = doc.find_scope(FindQuery::new("z", FindOptions::standard()));
        doc.change_row_visibility(":show all").unwrap();
        assert_eq!(scope.projected_line(RowId::Source(1)), None);
        assert_eq!(
            scope.projected_line(RowId::Source(3_999_999)),
            Some(3_999_998)
        );
        assert_eq!(scope.projected_line(RowId::Source(4_000_000)), None);
    }

    #[test]
    fn row_visibility_sorted_gaps_restore_only_the_displayed_neighbours() {
        for (label, expected) in [("↑2", vec![4_u64, 1, 3]), ("↓1", vec![3_u64, 0])] {
            let mut doc = editable();
            doc.report(JobReport::Finished(IndexSummary::new(6, None)));
            doc.project(Some(crate::query_results::QueryResults::new(
                String::from(":sort 1 text asc"),
                vec![4, 1, 3, 0],
                0,
                None,
            )));
            doc.change_row_visibility(":hide 1-3").unwrap();
            doc.change_row_visibility(":hide 5").unwrap();
            let source = table(&[&["a"], &["b"], &["c"], &["d"], &["e"], &["f"]]);
            reread(&mut doc, &source);
            let frame = doc.frame(normal(), palette());
            let (button, _) = text_at(&frame, label);
            doc.apply(
                pointing(button.x(), button.y(), SelectionMode::Collapse),
                normal(),
            );
            let view = doc.projection.as_ref().unwrap();
            assert_eq!(
                (0..view.len())
                    .filter_map(|n| view.original(n))
                    .collect::<Vec<_>>(),
                expected
            );
            assert_eq!(view.hidden().visible(2), None);
            assert!(!doc.has_unsaved());
        }
    }

    #[test]
    fn row_visibility_gutter_buttons_reveal_one_range_or_everything() {
        let mut document = editable();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.change_row_visibility(":hide 1").unwrap();
        document.change_row_visibility(":hide 3").unwrap();
        reread(&mut document, &editable_rows());
        let initial = document.frame(normal(), palette());
        let (button, _) = text_at(&initial, "↑1");
        let effect = document.apply(
            pointing(button.x(), button.y(), SelectionMode::Collapse),
            normal(),
        );
        assert!(matches!(effect, DocumentEffect::Read { .. }));
        assert_eq!(document.hidden_rows().count(), 1);
        assert_eq!(document.visible_line(2), None);
        document.change_row_visibility(":hide 1-3").unwrap();
        reread(&mut document, &editable_rows());
        let frame = document.frame(normal(), palette());
        let (restore, _) = text_at(&frame, "↶3");
        document.apply(
            pointing(restore.x(), restore.y(), SelectionMode::Collapse),
            normal(),
        );
        assert!(!document.projected());
        assert!(!document.has_unsaved());
    }

    #[test]
    fn row_visibility_cannot_shift_to_a_neighbour_on_structural_undo() {
        for action in [Intent::InsertRows(RowPlace::Above), Intent::RemoveRows] {
            let mut document = editable();
            document.report(JobReport::Finished(IndexSummary::new(3, None)));
            document.apply(moving(CursorStep::Down), normal());
            document.apply(action, normal());
            reread(&mut document, &editable_rows());
            document.change_row_visibility(":hide 2").unwrap();
            assert!(document.projected());
            assert_eq!(document.visible_line(1), None);
            assert_eq!(
                document.apply(Intent::RemoveRows, normal()),
                DocumentEffect::Stay
            );
            assert_eq!(
                document.apply(Intent::InsertRows(RowPlace::Above), normal()),
                DocumentEffect::Stay
            );
            document.apply(Intent::Undo, normal());
            assert!(!document.projected());
            reread(&mut document, &editable_rows());
            assert_eq!(first_cells(&document), ["0012", "b1", "c1"]);
        }
    }

    #[test]
    fn row_visibility_skips_headers_and_hidden_rows_in_background_totals() {
        let mut document = headed();
        let records = MAX_TOTAL_ROWS + 8;
        document.report(JobReport::Finished(IndexSummary::new(records, None)));
        document.change_row_visibility(":hide 1-2").unwrap();
        document.change_row_visibility(":hide 8").unwrap();
        document.apply(Intent::SelectColumns, normal());
        let TotalsRequest::Background {
            first_line,
            count,
            projected: Some(rows),
        } = document.refresh_totals()
        else {
            panic!("background totals expected");
        };
        assert_eq!((first_line, count), (2, records - 2));
        for line in [0, 1, 7, records] {
            assert!(!rows.contains(line));
        }
        for line in [2, 6, 8, records - 1] {
            assert!(rows.contains(line));
        }
    }

    #[test]
    fn rows_are_inserted_above_and_below_and_undo_takes_them_back() {
        let mut document = editable();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.apply(moving(CursorStep::Down), normal());
        let effect = document.apply(Intent::InsertRows(RowPlace::Above), normal());
        assert!(matches!(effect, DocumentEffect::Read { .. }));
        reread(&mut document, &editable_rows());
        assert_eq!(first_cells(&document), ["0012", "", "b1", "c1"]);
        // カーソルは足した行（本体の 1 番目）。状態の行で知らせる。
        assert_eq!(document.selection().cursor().body(), 1);
        text_at(&document.frame(normal(), palette()), "1 行を足しました");
        // 行全体を 2 行選んで下に足すと 2 行。
        document.apply(moving(CursorStep::Down), normal());
        document.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        document.apply(Intent::SelectRows, normal());
        document.apply(Intent::InsertRows(RowPlace::Below), normal());
        reread(&mut document, &editable_rows());
        assert_eq!(first_cells(&document), ["0012", "", "b1", "c1", "", ""]);
        document.apply(Intent::Undo, normal());
        reread(&mut document, &editable_rows());
        assert_eq!(first_cells(&document), ["0012", "", "b1", "c1"]);
        text_at(
            &document.frame(normal(), palette()),
            "元に戻しました（2 行）",
        );
        document.apply(Intent::Undo, normal());
        assert!(document.rows.is_whole());
        document.apply(Intent::Redo, normal());
        reread(&mut document, &editable_rows());
        assert_eq!(first_cells(&document), ["0012", "", "b1", "c1"]);
    }

    /// `duplicate_request` が求めた行を `editable_rows` から読んで渡す（合成ルートの代わり）。
    fn duplicate_from_editable(document: &mut Document) -> Option<DocumentEffect> {
        let (first_line, count) = document.duplicate_rows_request()?;
        let rows: Vec<CellRow> = editable_rows()
            .into_iter()
            .skip(usize::try_from(first_line).ok()?)
            .take(usize::try_from(count).ok()?)
            .collect();
        Some(document.duplicate_rows(first_line, (&rows, &[])))
    }

    /// 見えている行の `column` 列目の、書き換えを重ねた値（画面と同じ）。
    fn shown_cells(document: &Document, column: usize) -> Vec<String> {
        document
            .view()
            .rows()
            .iter()
            .map(|row| {
                let raw = row
                    .cells()
                    .get(column)
                    .map(String::from)
                    .unwrap_or_default();
                text_of(document, row.row(), ColumnId::Source(column)).map_or(raw, String::from)
            })
            .collect()
    }

    /// 行の複製は、選択がかかる行（行全体でなくても）を、そのすぐ下に同じ値で足す。書き換えた値は書き換えた値で写し、
    /// 元の行で「セルが無い」所は空のセル。Ctrl+Z 1 回で全部戻る。カーソルは足した最初の行（GitHub Issue #486）。
    #[test]
    fn duplicating_rows_keeps_single_transform_and_undo() {
        use nene_ledger_core::{
            column_transform::ColumnTransform, find_options::FindOptions, find_query::FindQuery,
            transform::Transform,
        };
        let mut doc = editable();
        let column = ColumnId::Source(0);
        let rule = ColumnTransform {
            column,
            header: None,
            rule: Transform::Replace(
                (
                    FindQuery::new("0", FindOptions::standard()),
                    String::from("00"),
                )
                    .into(),
            ),
        };
        doc.history.record_transform(rule, &mut doc.edits);
        doc.apply(moving(CursorStep::Up), normal());
        assert!(duplicate_from_editable(&mut doc).is_some());
        reread(&mut doc, &editable_rows());
        let row = doc
            .view()
            .rows()
            .iter()
            .map(crate::view_row::ViewRow::row)
            .find(|id| matches!(id, RowId::Added(_)))
            .unwrap();
        assert_eq!(
            doc.edits.effective(row, column, None).as_deref(),
            Some("000012")
        );
        doc.apply(Intent::Undo, normal());
        doc.apply(Intent::Undo, normal());
        assert!(!doc.has_unsaved());
        doc.apply(Intent::Redo, normal());
        doc.apply(Intent::Redo, normal());
        assert_eq!(
            doc.edits.effective(row, column, None).as_deref(),
            Some("000012")
        );
    }

    #[test]
    fn duplicating_rows_adds_the_same_values_just_below_as_one_step() {
        let mut document = editable();
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        document.apply(Intent::SelectAll, normal());
        typed(&mut document, "0013");
        document.apply(Intent::Confirm, normal());
        document.apply(moving(CursorStep::Up), normal());
        document.apply(extending(CursorStep::Down), normal());
        document.apply(extending(CursorStep::Down), normal());
        assert!(duplicate_from_editable(&mut document).is_some());
        reread(&mut document, &editable_rows());
        assert_eq!(
            shown_cells(&document, 0),
            ["0013", "b1", "c1", "0013", "b1", "c1"]
        );
        assert_eq!(
            shown_cells(&document, 1),
            ["東京", "b2", "", "東京", "b2", ""]
        );
        assert_eq!(document.selection().cursor().body(), 3);
        text_at(
            &document.frame(normal(), palette()),
            "3 行を複製しました（Ctrl+Z で戻す）",
        );
        document.apply(Intent::Undo, normal());
        reread(&mut document, &editable_rows());
        assert_eq!(shown_cells(&document, 0), ["0013", "b1", "c1"]);
        document.apply(Intent::Redo, normal());
        reread(&mut document, &editable_rows());
        assert_eq!(first_cells(&document).len(), 6);
    }

    /// 列の複製は、索引を作り終えてから表の全部の行（見出しを含む）を読み、選んだ列のすぐ右に同じ値の列を足す。見出しの
    /// 名前と書き換えた値も写す。Ctrl+Z 1 回で列ごと戻る（GitHub Issue #488）。
    #[test]
    fn duplicating_a_column_copies_every_value_just_to_the_right() {
        let rows = table(&[&["id", "name"], &["1", "a"], &["2", "b"]]);
        let mut document = headed();
        document.apply(moving(CursorStep::Right), normal());
        assert_eq!(document.duplicate_columns_request(), None);
        text_at(
            &document.frame(normal(), palette()),
            "列の複製・分割・結合は、行の数が分かってからできます（索引を作っています）",
        );
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        document.apply(Intent::SelectAll, normal());
        typed(&mut document, "z");
        document.apply(Intent::Confirm, normal());
        document.apply(moving(CursorStep::Up), normal());
        let (first_line, count) = document.duplicate_columns_request().unwrap();
        assert_eq!((first_line, count), (0, 3));
        document.duplicate_columns(first_line, (&rows, &[]));
        assert_eq!(document.widths.columns().len(), 3);
        let copy = document.column_id(2);
        let copied: Vec<Option<&str>> = (0..3)
            .map(|line| text_of(&document, RowId::Source(line), copy))
            .collect();
        assert_eq!(copied, [Some("name"), Some("z"), Some("b")]);
        // 写した見出しの名前は、表の見出しにも詳細ペインにも出る（保存と同じ）。
        assert_eq!(document.column_name(2).as_deref(), Some("name"));
        assert_eq!(document.selection().cursor().column(), 2);
        text_at(
            &document.frame(normal(), palette()),
            "1 列を複製しました（Ctrl+Z で戻す）",
        );
        document.apply(Intent::Undo, normal());
        assert_eq!(document.widths.columns().len(), 2);
        assert_eq!(text_of(&document, RowId::Source(1), copy), None);
    }

    /// 選択元が移動済み/追加列でも、右側への複製で同じIDの値を使う。追加行と欠落も含む。
    #[test]
    fn projected_duplicate_columns_keeps_ids_added_rows_and_missing_values() {
        let mut document = indexed_editable();
        document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        let moved = document.columns.remove(2, 1);
        document.columns.restore(0, moved);
        let added = document.rows.insert(0, 1)[0];
        for (row, column, value) in [
            (
                added,
                ColumnId::Source(1),
                CellValue::Text(String::from("new")),
            ),
            (RowId::Source(0), ColumnId::Source(1), CellValue::Absent),
            (
                RowId::Source(1),
                ColumnId::Added(0),
                CellValue::Text(String::from("added")),
            ),
            (
                RowId::Source(2),
                ColumnId::Source(1),
                CellValue::Text(String::from("edited")),
            ),
        ] {
            document.edits.set(row, column, value);
        }
        let before = document.edits.clone();
        let rows = table(&[&[], &["a"], &["b", ""], &["c", "d", "unseen"]]);
        document.selection = Selection::at(CellPosition::new(0, 0));
        document.apply(Intent::SelectColumns, normal());
        document.apply(
            Intent::Move {
                step: CursorStep::Right,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        assert_eq!(document.duplicate_columns_request(), Some((0, 4)));
        document.duplicate_columns(0, (&rows, &[]));
        let ids = [added, RowId::Source(0), RowId::Source(1), RowId::Source(2)];
        let expected = [
            (Some("new"), None),
            (None, None),
            (None, Some("added")),
            (Some("edited"), None),
        ];
        assert_duplicated_pairs(&document, &ids, &expected);
        document.apply(Intent::Undo, normal());
        assert_eq!(document.edits, before);
        document.apply(Intent::Redo, normal());
        assert_duplicated_pairs(&document, &ids, &expected);
        assert_eq!(document.source_width, 3);
        assert_eq!(rows[3].get(2), Some("unseen"));
    }

    fn assert_duplicated_pairs(
        document: &Document,
        rows: &[RowId],
        expected: &[(Option<&str>, Option<&str>)],
    ) {
        let actual: Vec<_> = rows
            .iter()
            .map(|&row| {
                (
                    text_of(document, row, document.column_id(2)),
                    text_of(document, row, document.column_id(3)),
                )
            })
            .collect();
        assert_eq!(actual, expected);
    }

    /// 原本と編集値の大きな選択外セルを保ち、選んだ小さい列だけを複製する。
    #[test]
    fn projected_duplicate_columns_keeps_large_unselected_values() {
        let large = "x".repeat(65536);
        let rows = table(&[&[large.as_str(), "tiny"], &["b", "second"], &["c"]]);
        let mut document = indexed_editable();
        document.edits.set(
            RowId::Source(1),
            ColumnId::Source(0),
            CellValue::Text(large.clone()),
        );
        let before = document.edits.clone();
        document.apply(moving(CursorStep::Right), normal());
        assert_eq!(document.duplicate_columns_request(), Some((0, 3)));
        document.duplicate_columns(0, (&rows, &[]));
        assert_eq!(
            written_in(&document, 2, 3),
            [Some("tiny"), Some("second"), None]
        );
        document.apply(Intent::Undo, normal());
        assert_eq!(document.edits, before);
        document.apply(Intent::Redo, normal());
        assert_eq!(
            written_in(&document, 2, 3),
            [Some("tiny"), Some("second"), None]
        );
        assert_eq!(rows[0].get(0), Some(large.as_str()));
    }

    /// 名前の列を分ける見本の表（見出し 1 行 ＋ 3 行。3 行目は列が足りない）。索引は作り終えてある。
    fn people() -> (Document, Vec<CellRow>) {
        let rows = table(&[
            &["id", "氏名", "市"],
            &["1", "山田 太郎", "東京"],
            &["2", "鈴木 花子 ジュニア", ""],
            &["3", "佐藤"],
        ]);
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ));
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        (document, rows)
    }

    /// 足した列 `column` の、行ごとの書いた値（書いていなければ `None`）。
    fn written_in(document: &Document, column: usize, lines: u64) -> Vec<Option<&str>> {
        let id = document.column_id(column);
        (0..lines)
            .map(|line| text_of(document, RowId::Source(line), id))
            .collect()
    }

    /// 列の分割は、元の列を残して、すぐ右に最も多く分かれた数の列を足して書く。見出しは分けずに番号を付ける。段の見本は
    /// 書く値と同じ分け方。Ctrl+Z 1 回で列ごと戻る（ADR 0037 の決定 1〜3・5）。
    #[test]
    fn splitting_a_column_adds_the_parts_to_the_right_and_keeps_the_original() {
        let (mut document, rows) = people();
        document.apply(moving(CursorStep::Right), normal());
        let splitter = Splitter::parse(SplitKind::Literal, " ").unwrap();
        assert_eq!(
            document.split_preview(&splitter, 2),
            [
                "山田 太郎 → 山田 ｜ 太郎",
                "鈴木 花子 ジュニア → 鈴木 ｜ 花子 ｜ ジュニア"
            ]
        );
        let (first_line, count) = document.split_column_request().unwrap();
        assert_eq!((first_line, count), (0, 4));
        document.split_column(first_line, (&rows, &[]), &splitter);
        assert_eq!(document.widths.columns().len(), 6);
        assert_eq!(
            written_in(&document, 2, 4),
            [Some("氏名 1"), Some("山田"), Some("鈴木"), Some("佐藤")]
        );
        assert_eq!(
            written_in(&document, 3, 4),
            [Some("氏名 2"), Some("太郎"), Some("花子"), None]
        );
        assert_eq!(
            written_in(&document, 4, 4),
            [Some("氏名 3"), None, Some("ジュニア"), None]
        );
        // 元の列には何も書いていない。
        assert_eq!(written_in(&document, 1, 4), [None; 4]);
        text_at(
            &document.frame(normal(), palette()),
            "列を分けて、右に 3 列を足しました（元の列は残っています · Ctrl+Z で戻す）",
        );
        document.apply(Intent::Undo, normal());
        assert_eq!(document.widths.columns().len(), 3);
        assert!(document.edits().is_empty());
    }

    /// coreの上限を通った結果が、見本/保存/一手Undo/Redoでも一致する。
    #[test]
    fn splitting_sixty_four_columns_preserves_preview_save_and_undo() {
        let separators = "漢|".repeat(99) + "漢";
        let widths = vec!["1"; 100].join(",");
        for (kind, rule, value, tail) in [
            (
                SplitKind::Literal,
                "|",
                separators.as_str(),
                "漢|".repeat(36) + "漢",
            ),
            (
                SplitKind::Pattern,
                "[|]",
                separators.as_str(),
                "漢|".repeat(36) + "漢",
            ),
            (
                SplitKind::Widths,
                widths.as_str(),
                "漢".repeat(100).as_str(),
                "漢".repeat(37),
            ),
        ] {
            check_split_boundary(kind, rule, value, &tail);
        }
    }

    fn check_split_boundary(kind: SplitKind, rule: &str, value: &str, tail: &str) {
        let rows = table(&[&["value", "keep"], &[value, "001"]]);
        let mut document = closed(Document::open(
            String::from("split-boundary"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ));
        document.report(JobReport::Finished(IndexSummary::new(2, None)));
        document.apply(moving(CursorStep::Down), normal());
        let splitter = Splitter::parse(kind, rule).unwrap();
        let mut parts = vec!["漢"; 63];
        parts.push(tail);
        assert_eq!(
            document.split_preview(&splitter, 1),
            [format!("{value} → {}", parts.join(" ｜ "))]
        );
        assert_eq!(document.split_column_request(), Some((0, 2)));
        document.split_column(0, (&rows, &[]), &splitter);
        assert_eq!(document.widths.columns().len(), 66);
        assert_eq!(written_in(&document, 0, 2), [None, None]);
        assert_eq!(written_in(&document, 65, 2), [None, None]);
        assert_eq!(document.history.undo_count(), 1);
        let names: Vec<String> = (1_usize..=64)
            .map(|number| format!("value {number}"))
            .collect();
        let original = format!("value,keep\r\n{value},001");
        let expected = format!(
            "value,{},keep\r\n{value},{},001",
            names.join(","),
            parts.join(",")
        );
        assert_eq!(
            raw_saved(&document, original.as_bytes()),
            expected.as_bytes()
        );
        check_split_history(&mut document, &original, &expected);
    }

    fn check_split_history(document: &mut Document, original: &str, expected: &str) {
        document.apply(Intent::Undo, normal());
        assert!(document.edits.is_empty());
        assert!(document.columns.is_whole());
        assert_eq!(document.widths.columns().len(), 2);
        assert_eq!(
            raw_saved(document, original.as_bytes()),
            original.as_bytes()
        );
        document.apply(Intent::Redo, normal());
        assert_eq!(
            raw_saved(document, original.as_bytes()),
            expected.as_bytes()
        );
    }

    /// どの値も分かれない分け方では列を足さない。2 列以上を選んでいれば分けない。
    #[test]
    fn a_split_that_parts_nothing_or_spans_columns_adds_nothing() {
        let (mut document, rows) = people();
        // 表は、最初の操作で窓を覚える。
        document.apply(moving(CursorStep::Down), normal());
        let dash = Splitter::parse(SplitKind::Literal, "-").unwrap();
        let (first_line, _) = document.split_column_request().unwrap();
        document.split_column(first_line, (&rows, &[]), &dash);
        assert_eq!(document.widths.columns().len(), 3);
        text_at(
            &document.frame(normal(), palette()),
            "その分け方では、どの行の値も分かれません（列は足していません）",
        );
        document.apply(Intent::SelectColumns, normal());
        document.apply(
            Intent::Move {
                step: CursorStep::Right,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        assert_eq!(document.split_column_request(), None);
        text_at(
            &document.frame(normal(), palette()),
            "分けるのは 1 列だけです（列を 1 つ選んでください）",
        );
    }

    /// 式の見本の表（見出し 1 行 ＋ 4 行。値が空・数でない・列が足りない行を含む）。索引は作り終えてある。
    fn sales() -> (Document, Vec<CellRow>) {
        let rows = table(&[
            &["品名", "単価", "数量", "税率"],
            &["りんご", "1,200", "3", "10%"],
            &["みかん", "", "2", "8%"],
            &["なし", "abc", "1", "10%"],
            &["もも", "500"],
        ]);
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ));
        document.report(JobReport::Finished(IndexSummary::new(5, None)));
        document.apply(moving(CursorStep::Right), normal());
        (document, rows)
    }

    #[test]
    fn transform_inputs_reach_formula_preview_and_written_values() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let (mut doc, rows) = sales();
        let column = ColumnId::Source(1);
        doc.edits
            .set(RowId::Source(1), column, CellValue::Text("\t 12 \t".into()));
        doc.edits.push_transform(ColumnTransform {
            column,
            header: Some(HeaderRows::single(0)),
            rule: Transform::Trim,
        });
        let formula = "[単価]*[数量]";
        let preview = doc
            .formula_preview((formula, FormulaPlace::Right), 6, (0, 0))
            .0;
        assert!(
            preview.iter().any(|line| line == "12 ｜ 3 → 36"),
            "{preview:?}"
        );
        let (first, _) = doc.formula_column_request().unwrap();
        doc.formula_column(first, (&rows, &[]), formula);
        assert_eq!(written_in(&doc, 2, 5)[1], Some("36"));
    }

    #[test]
    fn transform_inputs_reach_duplicate_split_and_join() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let dataset = || {
            let (mut doc, rows) = people();
            doc.apply(moving(CursorStep::Right), normal());
            let column = ColumnId::Source(1);
            doc.edits
                .set(RowId::Source(1), column, CellValue::Text("a b".into()));
            doc.edits.push_transform(ColumnTransform {
                column,
                header: Some(HeaderRows::single(0)),
                rule: Transform::Upper,
            });
            (doc, rows)
        };
        let (mut split, rows) = dataset();
        let splitter = Splitter::parse(SplitKind::Literal, " ").unwrap();
        assert_eq!(split.split_preview(&splitter, 1), ["A B → A ｜ B"]);
        split.split_column(0, (&rows, &[]), &splitter);
        assert_eq!(written_in(&split, 2, 4)[1], Some("A"));
        let (mut duplicate, _) = dataset();
        duplicate.duplicate_columns(0, (&rows, &[]));
        assert_eq!(written_in(&duplicate, 2, 4)[1], Some("A B"));
        let (mut join, _) = dataset();
        join.apply(Intent::SelectColumns, normal());
        extend(&mut join, CursorStep::Right);
        join.join_columns(0, (&rows, &[]), "-");
        assert_eq!(written_in(&join, 3, 4)[1], Some("A B-東京"));
    }

    #[test]
    fn formula_sources_exclude_new_columns_and_keep_the_rewrite_target() {
        let rows = table(&[&vec!["h"; 32], &vec!["1"; 32]]);
        let mut doc = closed(Document::open(
            String::from("wide"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ));
        doc.report(JobReport::Finished(IndexSummary::new(2, None)));
        doc.apply(moving(CursorStep::Right), normal());
        assert_eq!(
            doc.formula_sources("[#1]+[#3]", FormulaPlace::Rewrite),
            Some(vec![0..2, 3..4])
        );
        doc.formula_column(0, (&rows, &[]), "Result = [#1]+[#32]");
        assert_eq!(doc.formula_stage().0, FormulaPlace::Rewrite);
        assert_eq!(
            doc.formula_sources("[#1]+[#32]", FormulaPlace::Rewrite),
            Some(vec![0..1, 31..32])
        );
        assert_eq!(
            doc.formula_sources("[Result]", FormulaPlace::Right),
            Some(Vec::new())
        );
        assert_eq!(
            doc.sheet_sources("X = [Y]*[Result]\nY = [#33]+[#1]"),
            Some(vec![0..1, 31..32])
        );
        assert_eq!(doc.formula_sources("[unknown]", FormulaPlace::Right), None);
    }

    #[test]
    fn limited_formula_preview_counts_all_rows_after_skipping_a_column() {
        let rows = table(&[
            &vec!["h"; 2048],
            &["2", "old", "4"],
            &["2"],
            &["1", "", "x"],
        ]);
        let document = closed(Document::open(
            String::from("wide"),
            summary(),
            Some(HeaderRows::single(0)),
            rows,
        ));
        let headers = vec![String::new(); 2047];
        let preview = |limit| document.formula_lines("[#1]*[#2]", (&headers, Some(1)), limit);
        let all = preview(3);
        assert_eq!(all.len(), 4);
        assert_eq!(all[1], "2 ｜ 4 → 8");
        assert_eq!(preview(0), all[..1]);
        for _ in 0..512_usize {
            assert_eq!(preview(1), all[..2]);
        }
    }

    #[test]
    fn wide_formula_uses_only_the_selected_cells_after_excluding_the_rewritten_column() {
        let width = 2048_usize;
        let rows = table(&[&vec!["h"; width], &["2", "old", "4"]]);
        let mut document = closed(Document::open(
            String::from("wide"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ));
        assert_eq!(document.widths.columns().len(), width);
        let headers = vec![String::new(); width - 1];
        let formula = Formula::parse("IF([#1]>0,[#2]*[#2047],0)", &headers).unwrap();
        let mut tally = FormulaTally::zero();
        for line in 1_u64..=512_u64 {
            document.edits.set(
                RowId::Source(line),
                ColumnId::Source(width - 1),
                CellValue::Text(String::from("3")),
            );
        }
        for line in 1_u64..=512_u64 {
            let result = document.formula_value((&formula, Some(1)), (line, &rows[1]), &mut tally);
            assert_eq!(result.as_deref(), Some("12"));
        }
        let missing = document.formula_value((&formula, Some(1)), (513, &rows[1]), &mut tally);
        assert_eq!(missing, None);
    }

    /// 式で列を作ると、カーソルの列のすぐ右に 1 列を足して結果を書く。見出しは `計算1`。空のセル・数として読めない値の
    /// 行は書かず、理由ごとに数えて、式と一緒に知らせる。元の列には触らない。Ctrl+Z 1 回で列ごと戻る（ADR 0046 の決定 1・5）。
    #[test]
    fn formula_preflight_counts_headers_and_defers_commit_until_file_choice() {
        let mut doc = headed();
        assert!(!doc.can_import_formulas());
        assert_eq!(
            doc.notice,
            Some(Notice::Columns(ColumnsNotice::FormulaAwaitIndex))
        );
        doc.report(JobReport::Finished(IndexSummary::new(MAX_COPY_ROWS, None)));
        doc.apply(Intent::Type('9'), normal());
        assert!(doc.can_import_formulas());
        assert!(doc.editor().is_some());
        doc.apply(Intent::Cancel, normal());
        assert_eq!(doc.formula_column_request(), Some((0, MAX_COPY_ROWS)));
        doc.project(Some(crate::query_results::QueryResults::new(
            String::from(":filter 1 text = 1"),
            vec![1],
            0,
            None,
        )));
        assert_eq!(doc.formula_sheet_request(), None);
        assert_eq!(
            doc.notice,
            Some(Notice::Columns(ColumnsNotice::FormulaView))
        );
        assert!(!doc.has_unsaved());
    }

    #[test]
    fn a_formula_writes_one_column_to_the_right_and_keeps_the_originals() {
        let (mut document, rows) = sales();
        let (first_line, count) = document.formula_column_request().unwrap();
        assert_eq!((first_line, count), (0, 5));
        document.formula_column(first_line, (&rows, &[]), " [単価]*[数量] ");
        assert_eq!(document.widths.columns().len(), 5);
        assert_eq!(
            written_in(&document, 2, 5),
            [Some("計算1"), Some("3600"), None, None, None]
        );
        // 元の列（品名・単価と、右へずれた数量・税率）には何も書いていない。
        for column in [0, 1, 3, 4] {
            assert_eq!(written_in(&document, column, 5), [None; 5], "{column}");
        }
        text_at(
            &document.frame(normal(), palette()),
            "式の列を右に足しました（1 行 · Ctrl+Z で戻す） · 結果が空 3 行（空のセル 2 · 数として読めない値 1） · 式: [単価]*[数量]",
        );
        document.apply(Intent::Undo, normal());
        assert_eq!(document.widths.columns().len(), 4);
        assert!(document.edits().is_empty());
    }

    /// 段の見本は、書く値と同じ評価を通る。見えている行に結果が空になる行があれば、その数を先頭に出す（ADR 0046 の
    /// 決定 1・5）。
    #[test]
    fn the_formula_preview_shows_what_will_be_written() {
        let (mut document, rows) = sales();
        let preview = document
            .formula_preview(("[単価]*[数量]", FormulaPlace::Right), 6, (0, 0))
            .0;
        assert_eq!(
            preview,
            [
                "結果が空 3 行（空のセル 2 · 数として読めない値 1）",
                "1,200 ｜ 3 → 3600",
                " ｜ 2 → （結果は空: 空のセル）",
                "abc ｜ 1 → （結果は空: 数として読めない値）",
                "500 ｜  → （結果は空: 空のセル）",
            ]
        );
        // 見本の行の数は上限まで。数の行は、その上に 1 行ずつ足す。空の式には見本が無い。
        assert_eq!(
            document
                .formula_preview(("[#1]", FormulaPlace::Right), 2, (0, 0))
                .0
                .len(),
            2
        );
        assert!(
            document
                .formula_preview(("  ", FormulaPlace::Right), 6, (0, 0))
                .0
                .is_empty()
        );
        assert_eq!(
            document
                .formula_preview(("[単価]*[税率]", FormulaPlace::Right), 1, (0, 0))
                .0,
            [
                "結果が空 3 行（空のセル 2 · 数として読めない値 1）",
                "% を数に読み替えた 1 行",
                "1,200 ｜ 10% → 120",
            ]
        );
        document.formula_column(0, (&rows, &[]), "[単価]*[数量]");
        let written = written_in(&document, 2, 5);
        for (line, value) in preview.iter().skip(1).zip(written.iter().skip(1)) {
            let shown = line.rsplit(" → ").next().unwrap();
            assert_eq!(value.is_none(), shown.starts_with('（'), "{line}");
            assert!(value.is_none_or(|value| value == shown), "{line}");
        }
    }

    /// 列の値の `%` は式の中でだけ数に読み替え、その行の数を知らせる。続けて作った列は次の番号の名前になり、前に作った
    /// 列を式で読める（ADR 0046 の決定 1・4）。
    #[test]
    fn formulas_count_percent_cells_and_number_the_new_columns() {
        let (mut document, rows) = sales();
        document.formula_column(0, (&rows, &[]), "[単価]*[税率]");
        assert_eq!(
            written_in(&document, 2, 5),
            [Some("計算1"), Some("120"), None, None, None]
        );
        text_at(
            &document.frame(normal(), palette()),
            "式の列を右に足しました（1 行 · Ctrl+Z で戻す） · 結果が空 3 行（空のセル 2 · 数として読めない値 1） · % を数に読み替えた 1 行 · 式: [単価]*[税率]",
        );
        document.formula_column(0, (&rows, &[]), "ROUNDDOWN([計算1]*110%, 0) & \"円\"");
        assert_eq!(document.widths.columns().len(), 6);
        assert_eq!(
            written_in(&document, 3, 5),
            [Some("計算2"), Some("132円"), None, None, None]
        );
    }

    /// 読めない式は、位置と理由を見本の所に出し、Enter では列を足さずに知らせる（ADR 0046 の決定 1）。
    #[test]
    fn an_unreadable_formula_adds_nothing_and_says_where() {
        let (mut document, rows) = sales();
        assert_eq!(
            document
                .formula_preview(("[単価]^2", FormulaPlace::Right), 6, (0, 0))
                .0,
            ["5 文字目: ^（累乗）は使えません"]
        );
        assert_eq!(
            document
                .formula_preview(("[金額]*2", FormulaPlace::Right), 6, (0, 0))
                .0,
            ["1 文字目: その名前の列がありません（[#3] のように番号でも指せます）"]
        );
        assert!(!document.reads_formula("[単価]^2", FormulaPlace::Right));
        text_at(
            &document.frame(normal(), palette()),
            "式を読めません（欄の下の案内を見てください）",
        );
        document.formula_column(0, (&rows, &[]), "[単価]^2");
        assert_eq!(document.widths.columns().len(), 4);
        assert!(document.edits().is_empty());
        assert!(document.reads_formula("[単価]*2", FormulaPlace::Right));
    }

    /// 式で作った列にカーソルがあれば、段はその式を入れて「書き直す」で開く。書き直しはその列だけを 1 手で書き換え、
    /// 結果が空になった行は空の値にする。見出しとほかの列には触らず、Ctrl+Z 1 回で前の値に戻る（ADR 0046 の補足）。
    #[test]
    fn a_formula_column_can_be_rewritten_with_an_edited_formula() {
        let (mut document, rows) = sales();
        assert_eq!(document.formula_stage(), (FormulaPlace::Right, None));
        document.formula_column(0, (&rows, &[]), "[単価]*[数量]");
        assert_eq!(
            document.formula_stage(),
            (FormulaPlace::Rewrite, Some(String::from("[単価]*[数量]")))
        );
        document.formula_rewrite(0, (&rows, &[]), "NZ([単価])*[数量]");
        assert_eq!(document.widths.columns().len(), 5);
        assert_eq!(
            written_in(&document, 2, 5),
            [Some("計算1"), Some("3600"), Some("0"), None, None]
        );
        assert_eq!(written_in(&document, 1, 5), [None; 5]);
        assert_eq!(written_in(&document, 3, 5), [None; 5]);
        text_at(
            &document.frame(normal(), palette()),
            "式の列を書き直しました（2 行 · Ctrl+Z で戻す） · 結果が空 2 行（空のセル 1 · 数として読めない値 1） · 式: NZ([単価])*[数量]",
        );
        assert_eq!(
            document.formula_stage().1.as_deref(),
            Some("NZ([単価])*[数量]")
        );
    }

    /// 書き直しは 1 手ずつ戻る。結果が空に戻った行は、足した列の元の値（空）と同じなので書き換えも残らない。
    #[test]
    fn rewrites_of_a_formula_column_undo_one_at_a_time() {
        let (mut document, rows) = sales();
        document.formula_column(0, (&rows, &[]), "[単価]*[数量]");
        document.formula_rewrite(0, (&rows, &[]), "NZ([単価])*[数量]");
        // 元の式に戻すと、0 だった行は空に戻る（足した列の元の値と同じなので、書き換えも残らない）。
        document.formula_rewrite(0, (&rows, &[]), "[単価]*[数量]");
        assert_eq!(written_in(&document, 2, 3).get(2), Some(&None));
        document.apply(Intent::Undo, normal());
        assert_eq!(written_in(&document, 2, 3).get(2), Some(&Some("0")));
        document.apply(Intent::Undo, normal());
        assert_eq!(
            written_in(&document, 2, 5),
            [Some("計算1"), Some("3600"), None, None, None]
        );
    }

    /// `名前 = 式` と打つと、新しい列の見出しがその名前になる。覚える式は名前を除いた式。既にある名前は断り、式の誤りの
    /// 位置は欄の字の頭から数える。書き直すときに名前を打てば、見出しも書き直す（ADR 0046 の補足 3）。
    #[test]
    fn a_named_formula_names_the_column_and_a_taken_name_is_refused() {
        let (mut document, rows) = sales();
        document.formula_column(0, (&rows, &[]), "金額 = [単価]*[数量]");
        assert_eq!(
            written_in(&document, 2, 5),
            [Some("金額"), Some("3600"), None, None, None]
        );
        assert_eq!(
            document.formula_stage(),
            (FormulaPlace::Rewrite, Some(String::from("[単価]*[数量]")))
        );
        let taken = ["その名前の列は既にあります（別の名前にしてください）"];
        let beside = FormulaPlace::Beside;
        assert_eq!(
            document.formula_preview(("品名 = 1", beside), 3, (0, 0)).0,
            taken
        );
        assert!(!document.reads_formula("金額 = 1", beside));
        assert_eq!(
            document.formula_column(0, (&rows, &[]), "金額 = 1"),
            DocumentEffect::Stay
        );
        assert_eq!(document.widths.columns().len(), 5);
        assert_eq!(
            document.formula_preview(("x = 1+", beside), 3, (0, 0)).0,
            ["7 文字目: ここには置けない字か、式が途中で終わっています"]
        );
        document.formula_rewrite(0, (&rows, &[]), "税込 = [単価]*2");
        assert_eq!(
            written_in(&document, 2, 5),
            [Some("税込"), Some("2400"), None, None, Some("1000")]
        );
        assert_eq!(document.formula_stage().1.as_deref(), Some("[単価]*2"));
    }

    /// 末尾の編集と、それまでの式の結果を名前・列番号で読む。
    #[test]
    fn sparse_sheet_on_wide_rows_reads_edits_and_prior_results() {
        let rows = table(&[&vec!["h"; 2048], &["2"]]);
        let mut document = closed(Document::open(
            String::from("wide"),
            summary(),
            Some(HeaderRows::single(0)),
            rows.clone(),
        ));
        let plans = document
            .sheet_plans("X = [#1]*[#2048]\nY = [X]&\"!\"\nZ = [#2049]&[Y]")
            .unwrap();
        for line in 1_u64..=512_u64 {
            document.edits.set(
                RowId::Source(line),
                ColumnId::Source(2047),
                CellValue::Text(String::from("3")),
            );
        }
        for line in 1_u64..=513_u64 {
            let result = document.sheet_cells(&plans, (line, &rows[1]));
            if line == 513 {
                assert_eq!(result[0], None);
                assert_eq!(result[2].as_deref(), Some("!"));
            } else {
                assert_eq!(result[2].as_deref(), Some("66!"));
            }
        }
    }

    /// 式ごとに直前の式の結果を読む。途中に空の結果があっても後ろの位置は変わらない。
    #[test]
    fn a_chain_of_sheet_formulas_reads_each_previous_result() {
        use core::fmt::Write;

        let (document, rows) = sales();
        let mut sheet = String::from("X0 = [数量]\nX1 = 1/0\nX2 = [X0]+1\n");
        for index in 3..256_usize {
            writeln!(sheet, "X{index} = [X{}]", index - 1).unwrap();
        }
        let plans = document.sheet_plans(&sheet).unwrap();
        for _ in 0..256_usize {
            let result = document.sheet_cells(&plans, (1, &rows[1]));
            assert_eq!(result.len(), 256);
            assert_eq!(result[0].as_deref(), Some("3"));
            assert_eq!(result[1], None);
            assert!(
                result[2..]
                    .iter()
                    .all(|value| value.as_deref() == Some("4"))
            );
        }
    }

    #[test]
    fn saving_keeps_formulas_on_their_columns_and_not_on_new_ones() {
        let (mut document, rows) = sales();
        document.formula_column(0, (&rows, &[]), "金額 = [単価]*[数量]");
        let expected = document.formula_sheet().unwrap();
        document.saved(document.edits().clone());
        assert_eq!(
            document.formula_stage(),
            (FormulaPlace::Rewrite, Some(String::from("[単価]*[数量]")))
        );
        assert_eq!(document.formula_sheet(), Some(expected.clone()));
        document.report(JobReport::Finished(IndexSummary::new(5, None)));
        document.apply(Intent::InsertColumns(ColumnPlace::Right), normal());
        assert_eq!(document.formula_stage(), (FormulaPlace::Right, None));
        assert_eq!(document.formula_sheet(), Some(expected));
    }

    #[test]
    fn saving_after_removing_a_formula_does_not_revive_it_on_another_column() {
        let (mut document, rows) = sales();
        document.formula_column(0, (&rows, &[]), "金額 = [単価]*[数量]");
        document.apply(Intent::RemoveColumns, normal());
        assert_eq!(document.formula_sheet(), None);
        document.saved(document.edits().clone());
        document.report(JobReport::Finished(IndexSummary::new(5, None)));
        document.apply(Intent::InsertColumns(ColumnPlace::Right), normal());
        assert_eq!(document.widths.columns().len(), 5);
        assert_eq!(document.formula_sheet(), None);
    }

    #[test]
    fn a_wide_formula_sheet_keeps_order_names_results_and_one_step_undo() {
        use core::fmt::Write;

        let (mut document, rows) = sales();
        let mut sheet = String::from("# NeNe Ledger formulas 1\n");
        for index in 0..1024_usize {
            writeln!(sheet, "X{index} = {index}").unwrap();
        }
        document.formula_sheet_columns(0, (&rows, &[]), &sheet);
        assert_eq!(document.formula_sheet(), Some((1024, sheet)));
        assert_eq!(
            written_in(&document, 1027, 2),
            [Some("X1023"), Some("1023")]
        );
        document.apply(Intent::Undo, normal());
        assert_eq!(document.formula_sheet(), None);
        assert_eq!(document.widths.columns().len(), 4);
    }

    #[test]
    fn a_multiline_header_gives_the_same_result_after_formula_import() {
        let rows = table(&[&["売上\n金額", "売上 金額", "#1"], &["10", "90", "30"]]);
        let open = || {
            let mut document = closed(opened_with(&rows));
            document.report(JobReport::Finished(IndexSummary::new(2, None)));
            document.apply(moving(CursorStep::Right), normal());
            document
        };
        let mut document = open();
        document.formula_column(0, (&rows, &[]), "計 = [#01]*2");
        assert_eq!(written_in(&document, 2, 2), [Some("計"), Some("20")]);
        let (_, sheet) = document.formula_sheet().unwrap();
        let mut other = open();
        other.formula_sheet_columns(0, (&rows, &[]), &sheet);
        assert_eq!(written_in(&other, 3, 2), [Some("計"), Some("20")]);
    }

    /// 式で作った列の名前と式を、作った順に式のファイルの形で出せる。別の表でそれを読み込むと、右の端に同じ列ができ、
    /// 後の式は前の式の列を読む。Ctrl+Z 1 回で全部戻る（ADR 0046 の補足 3）。
    #[test]
    fn formulas_are_written_out_and_read_back_into_another_table() {
        let (mut document, rows) = sales();
        assert_eq!(document.formula_sheet(), None);
        text_at(
            &document.frame(normal(), palette()),
            "式で作った列がありません",
        );
        // 番号で書いた式は、名前に直して覚える。2 つめの列を 1 つめより左に作っても、書き出す順は作った順。
        document.formula_column(0, (&rows, &[]), "金額 = [#2]*[#3]");
        document.apply(moving(CursorStep::Left), normal());
        document.formula_column(0, (&rows, &[]), "税込 = ROUNDDOWN([金額]*1.1, 0)");
        assert_eq!(document.column_name(2).as_deref(), Some("税込"));
        let (count, sheet) = document.formula_sheet().unwrap();
        assert_eq!(count, 2);
        assert_eq!(
            sheet,
            "# NeNe Ledger formulas 1\n金額 = [単価]*[数量]\n税込 = ROUNDDOWN([金額]*1.1, 0)\n"
        );
        let (mut other, source) = sales();
        other.formula_sheet_columns(0, (&source, &[]), &sheet);
        assert_eq!(other.widths.columns().len(), 6);
        assert_eq!(
            written_in(&other, 4, 5),
            [Some("金額"), Some("3600"), None, None, None]
        );
        assert_eq!(
            written_in(&other, 5, 5),
            [Some("税込"), Some("3960"), None, None, None]
        );
        text_at(
            &other.frame(normal(), palette()),
            "式のファイルから 2 列を足しました（Ctrl+Z で戻す）",
        );
        assert_eq!(other.formula_sheet(), Some((2, sheet)));
        other.apply(Intent::Undo, normal());
        assert_eq!(other.widths.columns().len(), 4);
    }

    #[test]
    fn sheet_dependencies_preserve_column_numbers_and_ignore_quoted_references() {
        let (mut document, rows) = sales();
        let sheet = "計 = [#6]+[@数]+[#3]\n額 = [数]*2\n数 = 4\n[#3] = 99\n記号 = \"[記号]\"";
        document.formula_sheet_columns(0, (&rows, &[]), sheet);
        assert_eq!(written_in(&document, 4, 2), [Some("計"), Some("15")]);
        assert_eq!(written_in(&document, 5, 2), [Some("額"), Some("8")]);
        assert_eq!(written_in(&document, 8, 2), [Some("記号"), Some("[記号]")]);
        let (_, saved) = document.formula_sheet().unwrap();
        let (mut other, source) = sales();
        other.formula_sheet_columns(0, (&source, &[]), &saved);
        assert_eq!(written_in(&other, 4, 2), [Some("計"), Some("15")]);
    }

    #[test]
    fn rewritten_dependency_round_trips_in_file_order() {
        let (mut document, rows) = sales();
        let input = "金額 = [単価]*[数量]\n税 = [金額]*0.1\n税込 = [金額]+[税]";
        document.formula_sheet_columns(0, (&rows, &[]), input);
        assert_eq!(document.column_name(4).as_deref(), Some("金額"));
        document.formula_rewrite(0, (&rows, &[]), "[単価]*[数量]*0.9");
        let (_, sheet) = document.formula_sheet().unwrap();
        assert!(sheet.ends_with("金額 = [単価]*[数量]*0.9\n"), "{sheet}");
        let (mut other, source) = sales();
        other.formula_sheet_columns(0, (&source, &[]), &sheet);
        assert_eq!(other.widths.columns().len(), 7);
        assert_eq!(written_in(&other, 4, 2), [Some("税"), Some("324")]);
        assert_eq!(written_in(&other, 5, 2), [Some("税込"), Some("3564")]);
        assert_eq!(written_in(&other, 6, 2), [Some("金額"), Some("3240")]);
        assert_eq!(other.formula_sheet(), Some((3, sheet)));
        other.apply(Intent::Undo, normal());
        assert_eq!(other.widths.columns().len(), 4);
    }

    /// 式のファイルに読めない行が 1 つでもあれば、行の番号と理由を知らせて、列を 1 つも足さない（ADR 0046 の補足 3）。
    #[test]
    fn an_unreadable_formula_file_adds_nothing_and_names_the_line() {
        let cases = [
            ("# 注だけ\n", "式のファイルに式がありません"),
            (
                "# 注\n\nA = [A]",
                "式のファイルの 3 行目で参照が循環しています [A]",
            ),
            (
                "利用 = [A]\nA = [B]\nB = [A]",
                "式のファイルの 2 行目で参照が循環しています [A]",
            ),
            (
                "A = [#6]\nB = [#5]",
                "式のファイルの 1 行目で参照が循環しています [A]",
            ),
            (
                "a = 1\nbad\n",
                "式のファイルの 2 行目を読めません（「名前 = 式」の形にしてください）",
            ),
            (
                "品名 = 1\n",
                "式のファイルの 1 行目: その名前の列は既にあります",
            ),
            (
                "a = 1\na = 2\n",
                "式のファイルの 2 行目: その名前の列は既にあります",
            ),
            (
                "a = 1\n\nb = [無い]\n",
                "式のファイルの 3 行目の式を読めません: その名前の列がありません（[#3] のように番号でも指せます） [無い]",
            ),
        ];
        for (sheet, notice) in cases {
            let (mut document, rows) = sales();
            let effect = document.formula_sheet_columns(0, (&rows, &[]), sheet);
            assert_eq!(effect, DocumentEffect::Stay, "{sheet}");
            assert_eq!(document.widths.columns().len(), 4, "{sheet}");
            text_at(&document.frame(normal(), palette()), notice);
        }
    }

    /// 書き直すときは、番号で指した列を、書き直す列を除いて数える（`[#3]` は作ったときと同じ「数量」で、計算1 そのもの
    /// ではない）。書き直す列を名前で読む式と、読めない式では書き直さない（ADR 0046 の補足）。
    #[test]
    fn rewriting_counts_columns_without_the_rewritten_one() {
        let (mut document, rows) = sales();
        document.formula_column(0, (&rows, &[]), "[#2]*[#3]");
        document.formula_rewrite(0, (&rows, &[]), "[#2]*[#3]+1");
        assert_eq!(written_in(&document, 2, 2).get(1), Some(&Some("3601")));
        assert!(!document.reads_formula("[計算1]*2", FormulaPlace::Rewrite));
        assert!(document.reads_formula("[計算1]*2", FormulaPlace::Beside));
        document.formula_rewrite(0, (&rows, &[]), "[単価]^2");
        assert_eq!(written_in(&document, 2, 2).get(1), Some(&Some("3601")));
    }

    fn formula_suffix_position(
        panel: &crate::command_palette::CommandPalette,
    ) -> Option<(nene_ledger_core::color::Color, u32)> {
        panel
            .paint(normal(), palette(), DetailPane::Closed)
            .into_iter()
            .find_map(|command| {
                let DrawCommand::Text {
                    text,
                    color,
                    baseline,
                    ..
                } = command
                else {
                    return None;
                };
                (text == "価]").then_some((color, baseline.x()))
            })
    }

    #[test]
    fn formula_ghost_keeps_the_caret_and_hides_during_composition() {
        use crate::command_palette::CommandPalette;
        use nene_ledger_core::preedit::Preedit;

        let (document, _) = sales();
        let mut stage = CommandPalette::open();
        stage.enter_formula(FormulaPlace::Right, Vec::new(), "[単");
        let caret = |panel: &CommandPalette| panel.input_area(normal(), palette(), &|_| None);
        let before = caret(&stage).unwrap();
        stage.sync_formula(&document, FormulaPlace::Right, 3);
        assert_eq!(caret(&stage), Some(before));
        assert_eq!(
            formula_suffix_position(&stage),
            Some((
                palette().gutter_text(),
                before.origin().x() + before.size().width()
            ))
        );
        stage.compose(Some(Preedit::new("か", 1)));
        assert_eq!(formula_suffix_position(&stage), None);
        stage.compose(None);
        assert!(formula_suffix_position(&stage).is_some());
        stage.enter_formula(
            FormulaPlace::Right,
            Vec::new(),
            &format!("{}[単", "1+".repeat(80)),
        );
        stage.sync_formula(&document, FormulaPlace::Right, 3);
        assert_eq!(stage.formula_ghost(), Some("価]"));
        assert_eq!(formula_suffix_position(&stage), None);
    }

    #[test]
    fn formula_templates_leave_rates_and_the_other_column_to_the_writer() {
        use crate::command_palette::CommandPalette;

        let (mut document, _) = sales();
        let place = FormulaPlace::Right;
        let mut stage = CommandPalette::open();
        for (steps, suffix, tail) in [
            (0_usize, "*(1+", "10%)"),
            (1, "*", "80%"),
            (2, "&[", "数量]"),
        ] {
            stage.enter_formula(place, Vec::new(), "計 = [単価]？");
            stage.sync_formula(&document, place, 3);
            assert_eq!(
                stage.preview(),
                ["税込 · *(1+", "掛け率 · *", "2 列をつなぐ · &["]
            );
            for _ in 0..steps {
                stage.handle(moving(CursorStep::Down), 0);
                stage.sync_formula(&document, place, 3);
            }
            stage.handle(Intent::Advance(CursorStep::Right), 0);
            assert_eq!(stage.query(), format!("計 = [単価]{suffix}"));
            assert!(!document.reads_formula(stage.query(), place));
            stage.insert_text(tail);
            assert!(document.reads_formula(stage.query(), place));
        }
    }

    #[test]
    fn formula_templates_require_one_resolved_column() {
        let (document, _) = sales();
        let preview = |text| {
            document
                .formula_preview((text, FormulaPlace::Right), 3, (0, 0))
                .1
        };
        assert_eq!(preview("[#2]?"), Some((String::from("[#2]*(1+"), 3)));
        for text in [
            "?",
            "[不明]?",
            "[単価]+[数量]?",
            r#""[単価]?""#,
            "[単価?",
            "数量 = [単価]?",
        ] {
            assert_eq!(preview(text), None, "{text}");
        }
    }

    #[test]
    fn formula_function_selection_inserts_the_call_then_offers_columns() {
        use crate::command_palette::CommandPalette;

        let (document, _) = sales();
        let mut palette = CommandPalette::open();
        let place = FormulaPlace::Right;
        palette.enter_formula(place, Vec::new(), "税込 = ｒＯ");
        palette.sync_formula(&document, place, 3);
        assert_eq!(palette.preview(), ["ROUND(", "ROUNDDOWN(", "ROUNDUP("]);
        palette.handle(moving(CursorStep::Down), 0);
        palette.sync_formula(&document, place, 3);
        assert_eq!(palette.selected(), 1);
        assert_eq!(palette.completion_position(), Some((2, 3)));
        assert_eq!(palette.preview(), ["ROUND(", "ROUNDDOWN(", "ROUNDUP("]);
        let tab = Intent::Advance(CursorStep::Right);
        palette.handle(tab, 0);
        assert_eq!(palette.query(), "税込 = ROUNDDOWN(");
        palette.insert_text("[単");
        palette.sync_formula(&document, place, 3);
        palette.handle(tab, 0);
        assert_eq!(palette.query(), "税込 = ROUNDDOWN([単価]");
    }

    #[test]
    fn formula_header_uses_visible_order_and_completes_open_brackets() {
        let mut document = three();
        document.apply(Intent::MoveColumns(ColumnShift::Right), normal());
        let at = inside_cell(&document, 0, 0);
        for (input, expected) in [("2*", "2*[b]"), ("2*[a", "2*[b]"), ("［", "［b]")] {
            assert_eq!(
                document
                    .formula_header((input, FormulaPlace::Right), at, normal())
                    .as_deref(),
                Some(expected)
            );
        }
        assert_eq!(
            document.formula_header(
                ("", FormulaPlace::Right),
                inside_cell(&document, 1, 0),
                normal()
            ),
            None
        );
    }

    #[test]
    fn formula_header_renumbers_duplicates_after_the_rewritten_column() {
        let rows = table(&[&["a", "b", "b"], &["1", "2", "3"]]);
        let document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows,
        ));
        let clicked = |place, column| {
            document.formula_header(("1+", place), inside_cell(&document, 0, column), normal())
        };
        assert_eq!(clicked(FormulaPlace::Right, 2).as_deref(), Some("1+[#3]"));
        assert_eq!(clicked(FormulaPlace::Rewrite, 2).as_deref(), Some("1+[#2]"));
        assert_eq!(clicked(FormulaPlace::Rewrite, 0).as_deref(), Some("1+"));
    }

    #[test]
    fn formula_candidates_take_priority_over_history_and_reset_after_input() {
        use crate::command_palette::CommandPalette;

        let (document, _) = sales();
        let mut palette = CommandPalette::open();
        let place = FormulaPlace::Right;
        palette.enter_formula(place, Vec::from([String::from("42")]), "[");
        palette.sync_formula(&document, place, 2);
        let up = moving(CursorStep::Up);
        let down = moving(CursorStep::Down);
        for (key, selected, names) in [
            (up, 0, ["[品名]", "[単価]"]),
            (down, 1, ["[品名]", "[単価]"]),
            (down, 1, ["[単価]", "[数量]"]),
            (down, 1, ["[数量]", "[税率]"]),
            (down, 1, ["[数量]", "[税率]"]),
            (up, 0, ["[数量]", "[税率]"]),
        ] {
            palette.handle(key, 0);
            palette.sync_formula(&document, place, 2);
            assert_eq!(palette.query(), "[");
            assert_eq!(palette.selected(), selected);
            assert_eq!(palette.preview(), names);
        }
        palette.insert_text("単");
        palette.sync_formula(&document, place, 2);
        assert_eq!(palette.preview()[0], "[単価]");
        palette.handle(Intent::Erase, 0);
        palette.sync_formula(&document, place, 2);
        assert_eq!(palette.preview()[0], "[品名]");
        palette.handle(down, 0);
        palette.sync_formula(&document, place, 2);
        palette.handle(Intent::Advance(CursorStep::Right), 0);
        palette.sync_formula(&document, place, 2);
        assert_eq!(palette.query(), "[単価]");
        palette.handle(up, 0);
        assert_eq!(palette.query(), "42");
        palette.handle(down, 0);
        assert_eq!(palette.query(), "[単価]");
    }

    /// 列の名前を打っている途中は、見本の所に列の候補が出て、選んだ候補を入れた式が返る。書き直すときは、その列を
    /// 候補に出さない（ADR 0046 の補足 1）。
    #[test]
    fn typing_a_column_name_offers_candidates() {
        let (mut document, rows) = sales();
        let right = FormulaPlace::Right;
        assert_eq!(
            document.formula_preview(("[単価]*[", right), 3, (0, 0)).0,
            ["[品名]", "[単価]", "[数量]"]
        );
        assert_eq!(
            document.formula_preview(("[単価]*[数", right), 6, (0, 0)).0,
            ["[数量]"]
        );
        assert_eq!(
            document
                .formula_preview(("[単価]*[数", right), 6, (0, 0))
                .1
                .map(|(text, _)| text)
                .as_deref(),
            Some("[単価]*[数量]")
        );
        assert_eq!(
            document.formula_preview(("[金", right), 6, (0, 0)).0,
            ["その名前の列がありません（[#3] のように番号でも指せます）"]
        );
        assert_eq!(document.formula_preview(("[金", right), 6, (0, 0)).1, None);
        assert_eq!(
            document.formula_preview(("[単価]*2", right), 6, (0, 0)).1,
            None
        );
        document.formula_column(0, (&rows, &[]), "[単価]*2");
        assert_eq!(
            document
                .formula_preview(("[計", FormulaPlace::Beside), 6, (0, 0))
                .0,
            ["[計算1]"]
        );
        assert_eq!(
            document
                .formula_preview(("[計", FormulaPlace::Rewrite), 6, (0, 0))
                .1,
            None
        );
    }

    /// 新しい列の見出しは、どの表示言語でも `=` `+` `-` `@` で始まらない（表計算ソフトが式として読まない・SEC-01）。
    #[test]
    fn the_new_column_name_never_starts_like_a_formula() {
        for language in Language::ALL {
            let (mut document, rows) = sales();
            document.set_language(language);
            document.formula_column(0, (&rows, &[]), "1+1");
            let name = written_in(&document, 2, 1)
                .first()
                .copied()
                .flatten()
                .unwrap();
            assert!(!name.starts_with(['=', '+', '-', '@']), "{language:?}");
            assert!(name.ends_with('1'), "{language:?} {name}");
            assert_eq!(written_in(&document, 2, 2).get(1), Some(&Some("2")));
        }
    }

    /// 列の結合は、選んだ続いた列の値を区切りでつないで、すぐ右の 1 列に書く。「セルが無い」所は飛ばし、空のセルは空の値
    /// としてつなぐ。見出しは名前を ＋ でつなぐ。元の列は残り、Ctrl+Z 1 回で戻る（ADR 0037 の決定 4・5）。
    #[test]
    fn joining_columns_writes_one_column_to_the_right() {
        let (mut document, rows) = people();
        assert_eq!(document.join_columns_request(), None);
        text_at(
            &document.frame(normal(), palette()),
            "つなぐ列を、続けて 2 列以上選んでください（列の見出しを押してから Shift を押しながら隣を押す）",
        );
        document.apply(moving(CursorStep::Right), normal());
        document.apply(Intent::SelectColumns, normal());
        document.apply(
            Intent::Move {
                step: CursorStep::Right,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        let (first_line, _) = document.join_columns_request().unwrap();
        document.join_columns(first_line, (&rows, &[]), "-");
        assert_eq!(document.widths.columns().len(), 4);
        assert_eq!(
            written_in(&document, 3, 4),
            [
                Some("氏名 ＋ 市"),
                Some("山田 太郎-東京"),
                Some("鈴木 花子 ジュニア-"),
                Some("佐藤")
            ]
        );
        assert_eq!(written_in(&document, 1, 4), [None; 4]);
        assert_eq!(written_in(&document, 2, 4), [None; 4]);
        text_at(
            &document.frame(normal(), palette()),
            "2 列をつないで、右に 1 列を足しました（元の列は残っています · Ctrl+Z で戻す）",
        );
        document.apply(Intent::Undo, normal());
        assert_eq!(document.widths.columns().len(), 3);
        assert!(document.edits().is_empty());
    }

    /// 列移動で途中になった欠落は空、明示的Absentは欠落、追加列は空セルとして結合する。
    #[test]
    fn projected_join_keeps_moved_missing_empty_added_and_edited_cells() {
        let rows = table(&[&["a"], &["b", ""], &["c", "d"], &[]]);
        let mut document = closed(Document::open(
            String::from("join"),
            summary(),
            None,
            rows.clone(),
        ));
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        let moved = document.columns.remove(2, 1);
        document.columns.restore(0, moved);
        // 表は [S1, A0, S0]。最終行のS0は末尾欠落、先頭行のS1は中間空欄。
        for (line, id, value) in [
            (1, ColumnId::Source(0), CellValue::Absent),
            (
                2,
                ColumnId::Source(1),
                CellValue::Text(String::from("edited")),
            ),
            (2, ColumnId::Added(0), CellValue::Text(String::from("add"))),
            (
                3,
                ColumnId::Source(1),
                CellValue::Text(String::from("tail")),
            ),
        ] {
            document.edits.set(RowId::Source(line), id, value);
        }
        let before = document.edits.clone();
        document.selection = Selection::at(CellPosition::new(0, 0));
        document.apply(Intent::SelectColumns, normal());
        for _ in 0_usize..2 {
            document.apply(
                Intent::Move {
                    step: CursorStep::Right,
                    mode: SelectionMode::Extend,
                },
                normal(),
            );
        }
        assert_eq!(document.join_columns_request(), Some((0, 4)));
        document.join_columns(0, (&rows, &[]), "-");
        assert_eq!(
            written_in(&document, 3, 4),
            [Some("--a"), Some("-"), Some("edited-add-c"), Some("tail-")]
        );
        document.apply(Intent::Undo, normal());
        assert_eq!(document.edits, before);
        document.apply(Intent::Redo, normal());
        assert_eq!(
            written_in(&document, 3, 4),
            [Some("--a"), Some("-"), Some("edited-add-c"), Some("tail-")]
        );
    }

    /// 選択外の大きな原本/差分を変えず、対象の編集値を分割し、一手で戻す。
    #[test]
    fn projected_split_keeps_unselected_values_and_uses_the_selected_edit() {
        let large = "x".repeat(65536);
        let rows = [CellRow::new(&[large.as_str(), "raw value", "tail"])];
        let mut document = closed(Document::open(
            String::from("split"),
            summary(),
            None,
            rows.to_vec(),
        ));
        document.report(JobReport::Finished(IndexSummary::new(1, None)));
        document.apply(moving(CursorStep::Right), normal());
        for (column, value) in [(0, large.as_str()), (1, "edited value")] {
            document.edits.set(
                RowId::Source(0),
                ColumnId::Source(column),
                CellValue::Text(String::from(value)),
            );
        }
        let before = document.edits.clone();
        let splitter = Splitter::parse(SplitKind::Literal, " ").unwrap();
        assert_eq!(
            document.split_preview(&splitter, 1),
            ["edited value → edited ｜ value"]
        );
        assert_eq!(document.split_column_request(), Some((0, 1)));
        document.split_column(0, (&rows, &[]), &splitter);
        assert_eq!(written_in(&document, 2, 1), [Some("edited")]);
        assert_eq!(written_in(&document, 3, 1), [Some("value")]);
        document.apply(Intent::Undo, normal());
        assert_eq!(document.edits, before);
        document.apply(Intent::Redo, normal());
        assert_eq!(written_in(&document, 2, 1), [Some("edited")]);
        assert_eq!(rows[0].get(0), Some(large.as_str()));
    }

    /// 読み取り専用なら行を複製しない（読ませもしない・GitHub Issue #486）。
    #[test]
    fn duplicating_rows_is_refused_when_read_only() {
        let mut document = editable();
        document.apply(Intent::ToggleReadOnly, normal());
        assert_eq!(duplicate_from_editable(&mut document), None);
        assert!(document.rows.is_whole());
    }

    #[test]
    fn appending_waits_for_the_index_and_then_adds_at_the_end() {
        let mut document = editable();
        document.apply(Intent::InsertRows(RowPlace::End), normal());
        assert!(document.rows.is_whole());
        text_at(
            &document.frame(normal(), palette()),
            "表の末尾は、行の数が分かってから扱えます（索引を作っています）",
        );
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.apply(Intent::InsertRows(RowPlace::End), normal());
        reread(&mut document, &editable_rows());
        assert_eq!(first_cells(&document), ["0012", "b1", "c1", ""]);
        assert_eq!(document.selection().cursor().body(), 3);
        // 状態の行の行の数も、足した後の数。
        assert!(document.status().starts_with("4 行"));
        // 足した行に書いて保存の計画に渡す差分は、足した行と並び。
        typed(&mut document, "d1");
        document.apply(Intent::Confirm, normal());
        let changes = document.changes();
        assert_eq!(changes.order().len(3), 4);
        assert_eq!(changes.shape().columns(), 2);
    }

    #[test]
    fn removing_rows_keeps_their_edits_for_undo_and_saving_drops_the_history() {
        let mut document = editable();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.apply(moving(CursorStep::Down), normal());
        typed(&mut document, "B");
        document.apply(Intent::Cancel, normal());
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        typed(&mut document, "!");
        document.apply(Intent::Advance(CursorStep::Left), normal());
        document.apply(Intent::RemoveRows, normal());
        reread(&mut document, &editable_rows());
        assert_eq!(first_cells(&document), ["0012", "c1"]);
        text_at(
            &document.frame(normal(), palette()),
            "1 行を消しました（Ctrl+Z で戻す）",
        );
        // 消した行の書き換えは残り、戻せば見える。
        assert_eq!(
            edited(&document, 1, 0),
            Some(&CellValue::Text(String::from("b1!")))
        );
        document.apply(Intent::Undo, normal());
        reread(&mut document, &editable_rows());
        assert_eq!(first_cells(&document), ["0012", "b1", "c1"]);
        text_at(&document.frame(normal(), palette()), "b1!");
        // 行を足し消しした手があると、保存の後は履歴を残さない（原本のレコードの番号が変わる）。
        document.apply(Intent::Redo, normal());
        document.begin_saving();
        document.saved(document.edits().clone());
        assert!(document.rows.is_whole());
        document.apply(Intent::Undo, normal());
        text_at(
            &document.frame(normal(), palette()),
            "元に戻すものがありません",
        );
    }

    #[test]
    fn removing_every_row_leaves_an_empty_table() {
        let mut document = editable();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.apply(Intent::SelectAll, normal());
        document.apply(Intent::RemoveRows, normal());
        reread(&mut document, &editable_rows());
        assert!(document.view().rows().is_empty());
        text_at(
            &document.frame(normal(), palette()),
            "3 行を消しました（Ctrl+Z で戻す）",
        );
        document.apply(Intent::Undo, normal());
        reread(&mut document, &editable_rows());
        assert_eq!(first_cells(&document), ["0012", "b1", "c1"]);
    }

    fn three_rows() -> Vec<CellRow> {
        table(&[&["a", "b", "c"], &["1", "2", "3"], &["4"]])
    }

    fn header_cells(document: &Document) -> Vec<String> {
        document
            .header()
            .first()
            .map(|row| row.cells().to_strings())
            .unwrap_or_default()
    }

    #[test]
    fn columns_are_inserted_left_and_right_and_undo_takes_them_back() {
        let mut document = three();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        // カーソルは「b」の列。左に 1 列足す。
        document.apply(moving(CursorStep::Right), normal());
        let effect = document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        assert!(matches!(effect, DocumentEffect::Read { .. }));
        reread(&mut document, &three_rows());
        assert_eq!(header_cells(&document), ["a", "", "b", "c"]);
        assert_eq!(
            document.view().rows()[0].cells().to_strings(),
            ["1", "", "2", "3"]
        );
        // 短い行は「セルが無い」のまま。足した列までは空のセル。
        assert_eq!(document.view().rows()[1].cells().to_strings(), ["4", ""]);
        assert_eq!(document.widths.columns().len(), 4);
        assert_eq!(document.selection().cursor().column(), 1);
        text_at(&document.frame(normal(), palette()), "1 列を足しました");
        // 足した列のセルに書く。差分は足した列の同一性に付く。
        typed(&mut document, "x");
        document.apply(Intent::Confirm, normal());
        assert_eq!(
            document.edits().get(RowId::Source(1), ColumnId::Added(0)),
            Some(&CellValue::Text(String::from("x")))
        );
        text_at(&document.frame(normal(), palette()), "x");
    }

    #[test]
    fn inserted_columns_are_undone_and_redone_back_to_the_opened_table() {
        let mut document = three();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.apply(moving(CursorStep::Right), normal());
        document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        typed(&mut document, "x");
        document.apply(Intent::Confirm, normal());
        document.apply(moving(CursorStep::Up), normal());
        // 右に足す。
        document.apply(Intent::InsertColumns(ColumnPlace::Right), normal());
        reread(&mut document, &three_rows());
        assert_eq!(header_cells(&document), ["a", "", "", "b", "c"]);
        document.apply(Intent::Undo, normal());
        reread(&mut document, &three_rows());
        assert_eq!(header_cells(&document), ["a", "", "b", "c"]);
        text_at(
            &document.frame(normal(), palette()),
            "元に戻しました（1 列）",
        );
        // 書いたセルと最初に足した列を戻すと、開いた直後の形。
        document.apply(Intent::Undo, normal());
        document.apply(Intent::Undo, normal());
        reread(&mut document, &three_rows());
        assert!(document.columns.is_whole());
        assert_eq!(header_cells(&document), ["a", "b", "c"]);
        assert_eq!(document.widths.columns().len(), 3);
    }

    #[test]
    fn columns_are_removed_with_their_widths_and_one_column_is_kept() {
        let mut document = three();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.apply(Intent::RemoveColumns, normal());
        reread(&mut document, &three_rows());
        assert_eq!(header_cells(&document), ["b", "c"]);
        assert_eq!(document.view().rows()[0].cells().to_strings(), ["2", "3"]);
        // 「4」だけの行は、最初の列を消すとセルが無い。
        assert!(document.view().rows()[1].cells().is_empty());
        text_at(
            &document.frame(normal(), palette()),
            "1 列を消しました（Ctrl+Z で戻す）",
        );
        // コピーも並べ直した値。
        document.apply(Intent::SelectAll, normal());
        let rows = three_rows();
        let copied = document
            .copy_text(0, &rows, &[])
            .map(|text| String::from(text.as_str()));
        assert_eq!(copied, Some(String::from("2\t3\r\n\t\r\n")));
        // すべての列は消せない（すべてを選ぶと列全体の選択）。
        document.apply(Intent::SelectAll, normal());
        document.apply(Intent::RemoveColumns, normal());
        text_at(
            &document.frame(normal(), palette()),
            "列を全部は消せません（1 列は残してください）",
        );
        document.apply(Intent::Undo, normal());
        reread(&mut document, &three_rows());
        assert_eq!(header_cells(&document), ["a", "b", "c"]);
        assert_eq!(document.widths.columns().len(), 3);
    }

    #[test]
    fn control_plus_and_minus_act_on_columns_only_when_whole_columns_are_chosen() {
        let mut document = three();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        // セルだけを選んでいれば行（カーソルの行の上に足す・その行を消す）。
        document.apply(Intent::InsertHere, normal());
        assert!(!document.rows.is_whole());
        assert!(document.columns.is_whole());
        document.apply(Intent::RemoveHere, normal());
        assert!(document.rows.is_whole());
        // 列全体を選んでいれば列。
        document.apply(Intent::SelectColumns, normal());
        document.apply(Intent::InsertHere, normal());
        assert!(!document.columns.is_whole());
        document.apply(Intent::SelectColumns, normal());
        document.apply(Intent::RemoveHere, normal());
        assert!(document.columns.is_whole());
        // すべてを選んでいれば行。
        document.apply(Intent::SelectAll, normal());
        document.apply(Intent::RemoveHere, normal());
        text_at(
            &document.frame(normal(), palette()),
            "2 行を消しました（Ctrl+Z で戻す）",
        );
    }

    /// Ctrl+Shift+Insert（#1497）：セルだけを選んでいれば下に行、列全体を選んでいれば右に列。パレットの「下に行を足す」は
    /// 列を選んでいても行。
    #[test]
    fn control_shift_insert_adds_a_column_to_the_right_only_when_whole_columns_are_chosen() {
        let mut document = three();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.apply(Intent::InsertAfterHere, normal());
        assert!(!document.rows.is_whole());
        assert_eq!(document.widths.columns().len(), 3);
        document.apply(Intent::Undo, normal());
        document.apply(Intent::SelectColumns, normal());
        document.apply(Intent::InsertAfterHere, normal());
        assert!(document.rows.is_whole());
        assert_eq!(document.widths.columns().len(), 4);
        assert_eq!(header_cells(&document), ["a", "", "b", "c"]);
        document.apply(Intent::Undo, normal());
        document.apply(Intent::SelectColumns, normal());
        document.apply(Intent::InsertRows(RowPlace::Below), normal());
        assert!(!document.rows.is_whole());
        assert_eq!(document.widths.columns().len(), 3);
    }

    #[test]
    fn saving_after_column_changes_hands_over_the_order_and_drops_the_history() {
        let mut document = three();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.apply(Intent::InsertColumns(ColumnPlace::Right), normal());
        let changes = document.changes();
        assert_eq!(changes.shape().columns(), 4);
        assert_eq!(
            changes.columns().columns(4),
            [
                ColumnId::Source(0),
                ColumnId::Added(0),
                ColumnId::Source(1),
                ColumnId::Source(2)
            ]
        );
        document.begin_saving();
        document.saved(document.edits().clone());
        assert!(document.columns.is_whole());
        // 保存したファイルの見出しは、今の列の順。
        assert_eq!(
            document.header_source,
            vec![table(&[&["a", "", "b", "c"]]).remove(0).to_strings()]
        );
        document.apply(Intent::Undo, normal());
        text_at(
            &document.frame(normal(), palette()),
            "元に戻すものがありません",
        );
    }

    #[test]
    fn rows_follow_the_row_order_and_an_added_row_can_be_written() {
        let mut document = editable();
        // 2 行目の前に 1 行足す（画面の操作は次の Issue。ここでは並びを直に変える）。
        let added = document.rows.insert(1, 1);
        assert_eq!(
            document.runs_from(0, 4),
            vec![
                OrderRun::Source {
                    first: 0,
                    count: Some(1)
                },
                OrderRun::Added(vec![0]),
                OrderRun::Source {
                    first: 1,
                    count: Some(2)
                },
            ]
        );
        // 合成ルートは区間ごとに読み、足した行はセルの無い行で渡す。
        let rows = vec![
            vec![String::from("0012"), String::from("東京")],
            Vec::new(),
            vec![String::from("b1"), String::from("b2")],
        ];
        document.show(0, cell_rows(&rows));
        let ids: Vec<RowId> = document.view().rows().iter().map(ViewRow::row).collect();
        assert_eq!(ids, vec![RowId::Source(0), added[0], RowId::Source(1)]);
        // 足した行は表の幅まで空のセル。番号は上から通し番号（ADR 0027 の決定 1）。
        assert_eq!(
            document.view().rows()[1].cells().to_strings(),
            &[String::new(), String::new()]
        );
        assert_eq!(document.view().rows()[2].line(), 2);
        document.apply(moving(CursorStep::Down), normal());
        typed(&mut document, "new");
        document.apply(Intent::Confirm, normal());
        assert_eq!(
            document.edits().get(added[0], ColumnId::Source(0)),
            Some(&CellValue::Text(String::from("new")))
        );
        // 2 行目の「b1」は原本のレコード 1 のまま（位置は 2）。
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        typed(&mut document, "!");
        document.apply(Intent::Confirm, normal());
        assert_eq!(
            edited(&document, 1, 0),
            Some(&CellValue::Text(String::from("b1!")))
        );
        // 2 回の確定でカーソルは 4 行目（原本のレコード 2）へ。
        assert!(document.status().contains("4 行目"));
    }

    #[test]
    fn arrows_commit_and_move_while_entering() {
        let mut document = editable();
        typed(&mut document, "z");
        document.apply(moving(CursorStep::Right), normal());
        assert_eq!(document.editor(), None);
        assert_eq!(
            edited(&document, 0, 0),
            Some(&CellValue::Text(String::from("z")))
        );
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 1));
    }

    #[test]
    fn typing_the_source_value_back_removes_the_edit() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(Intent::Confirm, normal());
        document.apply(moving(CursorStep::Up), normal());
        typed(&mut document, "0012");
        document.apply(Intent::Confirm, normal());
        assert!(document.edits().is_empty());
        let frame = document.frame(normal(), palette());
        text_at(&frame, "e.csv — NeNe Ledger");
    }

    #[test]
    fn delete_empties_the_cursor_cell_and_alt_enter_breaks_the_line() {
        let mut document = editable();
        document.apply(Intent::Delete, normal());
        assert_eq!(
            edited(&document, 0, 0),
            Some(&CellValue::Text(String::new()))
        );
        document.apply(moving(CursorStep::Right), normal());
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        document.apply(Intent::BreakLine, normal());
        typed(&mut document, "区");
        document.apply(Intent::Confirm, normal());
        assert_eq!(
            edited(&document, 0, 1),
            Some(&CellValue::Text(String::from("東京\n区")))
        );
    }

    #[test]
    fn a_missing_cell_is_written_and_a_cut_record_is_not_edited() {
        let mut document = editable();
        document.apply(
            GoToTarget::parse("3,2").map_or(Intent::Cancel, Intent::GoTo),
            normal(),
        );
        assert_eq!(document.selection().cursor(), CellPosition::new(2, 1));
        // 空のまま確定しても差分にしない（ファイルの値と同じ）。
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        assert_eq!(document.editor().map(CellEditor::shown), Some(""));
        document.apply(Intent::Cancel, normal());
        typed(&mut document, "");
        document.apply(Intent::Delete, normal());
        assert!(document.edits().is_empty());
        // 原本の行に無いセルにも書ける（GitHub Issue #83）。表・コピーに重なる。
        typed(&mut document, "c2");
        document.apply(Intent::Confirm, normal());
        assert_eq!(
            edited(&document, 2, 1),
            Some(&CellValue::Text(String::from("c2")))
        );
        text_at(&document.frame(normal(), palette()), "c2");
        document.apply(
            GoToTarget::parse("3,1").map_or(Intent::Cancel, Intent::GoTo),
            normal(),
        );
        document.apply(Intent::SelectRows, normal());
        let rows = vec![vec![String::from("c1")]];
        assert_eq!(
            document
                .copy_text(2, &cell_rows(&rows), &[])
                .map(|text| String::from(text.as_str())),
            Some(String::from("c1\tc2\r\n"))
        );
        document.mark_cut(vec![CutRecord::new(1, None)]);
        document.apply(moving(CursorStep::Up), normal());
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        assert_eq!(document.editor(), None);
        assert_eq!(edited(&document, 1, 0), None);
    }

    #[test]
    fn transform_copy_and_totals_follow_undo() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut doc = indexed_editable();
        let rows = table(&[&["  ", "0"], &["  <a>  ", "1"]]);
        doc.show(0, rows.clone());
        extend(&mut doc, CursorStep::Down);
        doc.history.record_transform(
            ColumnTransform {
                column: ColumnId::Source(0),
                header: None,
                rule: Transform::Trim,
            },
            &mut doc.edits,
        );
        let copied = copy_from(&mut doc, &rows).unwrap();
        assert_eq!(copied.as_str(), "\r\n<a>\r\n");
        assert!(copied.html().unwrap().contains("x:str=\"&lt;a&gt;\""));
        doc.refresh_totals();
        let SelectionTotals::Counted(stats) = doc.totals else {
            panic!()
        };
        assert_eq!(stats.empties(), 1);
        doc.apply(Intent::Undo, normal());
        doc.refresh_totals();
        let SelectionTotals::Counted(restored) = doc.totals else {
            panic!()
        };
        assert_eq!(restored.empties(), 0);
        assert_eq!(
            copy_from(&mut doc, &rows).unwrap().as_str(),
            "  \r\n  <a>  \r\n"
        );
    }

    #[test]
    fn copying_takes_the_edited_values() {
        let mut document = editable();
        typed(&mut document, "新");
        document.apply(Intent::Confirm, normal());
        document.apply(moving(CursorStep::Up), normal());
        let rows: Vec<Vec<String>> = vec![vec![String::from("0012"), String::from("東京")]];
        let copied = copy_from(&mut document, &cell_rows(&rows));
        assert_eq!(copied.as_ref().map(ClipboardText::as_str), Some("新\r\n"));
    }

    #[test]
    fn html_copy_and_cut_use_the_edited_cells_without_changing_the_document() {
        let mut document = editable();
        typed(&mut document, "<0012>&日本語");
        document.apply(Intent::Confirm, normal());
        document.apply(moving(CursorStep::Up), normal());
        let revision = document.history.revision();
        let rows = editable_rows();
        for intent in [Intent::Copy, Intent::Cut] {
            let DocumentEffect::Copy { first_line, count } = document.apply(intent, normal())
            else {
                panic!("表を読ませるはず");
            };
            let start = usize::try_from(first_line).unwrap();
            let end = start + usize::try_from(count).unwrap();
            let copied = document
                .copy_text(first_line, &rows[start..end], &[])
                .unwrap();
            assert_eq!(copied.as_str(), "<0012>&日本語\r\n");
            let html = copied.html().unwrap();
            assert!(html.contains("&lt;0012&gt;&amp;日本語"));
            assert_eq!(html.matches("<td ").count(), 1);
            assert_eq!(document.history.revision(), revision);
        }
        assert!(document.cut.is_some());
    }

    /// 選択外の原本値と編集値が上限より大きくても、小さい選択だけを両形式へ出す。
    #[test]
    fn projected_copy_skips_large_unselected_source_and_edit_values() {
        let large = "x".repeat(MAX_COPY_BYTES * 2);
        let rows = [CellRow::new(&[large.as_str(), "tiny"])];
        let mut document = indexed_editable();
        document.selection = Selection::at(CellPosition::new(0, 1));
        for edited in [false, true] {
            if edited {
                document.edits.set(
                    RowId::Source(0),
                    ColumnId::Source(0),
                    CellValue::Text(large.clone()),
                );
            }
            let revision = document.content_revision();
            let copied = document.copy_text(0, &rows, &[]).unwrap();
            assert_eq!(copied.as_str(), "tiny\r\n");
            let html = copied.html().unwrap();
            assert_eq!(html.matches("<td ").count(), 1);
            assert!(html.contains("x:str=\"tiny\""));
            assert_eq!(document.content_revision(), revision);
            assert_eq!(rows[0].get(0), Some(large.as_str()));
        }
        assert_eq!(
            document.edits.get(RowId::Source(0), ColumnId::Source(0)),
            Some(&CellValue::Text(large))
        );
    }

    /// 表位置と原本IDは別。物理移動に表示順を重ね、追加・Absent・短い行を含めて確かめる。
    #[test]
    fn projected_copy_resolves_column_ids_and_added_rows_before_both_formats() {
        let mut document = indexed_editable();
        document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        let added_column = document.column_id(0);
        let moved = document.columns.remove(2, 1);
        document.columns.restore(0, moved);
        // 表 [S1, A, S0]、表示 [A, S0, S1]。
        document.order = vec![1, 2, 0];
        let added_row = document.rows.insert(0, 1)[0];
        for (row, column, value) in [
            (added_row, added_column, "new"),
            (RowId::Source(0), added_column, "<added>"),
            (RowId::Source(0), ColumnId::Source(1), "edited"),
        ] {
            document
                .edits
                .set(row, column, CellValue::Text(String::from(value)));
        }
        document
            .edits
            .set(RowId::Source(0), ColumnId::Source(0), CellValue::Absent);
        let rows = [
            CellRow::new::<&str>(&[]),
            CellRow::new(&["original", "second"]),
            CellRow::new(&["short"]),
        ];
        document.selection = Selection::at(CellPosition::new(0, 0))
            .moved(CellPosition::new(2, 2), SelectionMode::Extend);
        let copied = document.copy_text(0, &rows, &[]).unwrap();
        assert_eq!(
            copied.as_str(),
            "new\t\t\r\n<added>\t\tedited\r\n\tshort\t\r\n"
        );
        let html = copied.html().unwrap();
        assert_eq!(html.matches("<td ").count(), 9);
        assert!(html.find("&lt;added&gt;").unwrap() < html.find("edited").unwrap());
        assert!(!html.contains("original"));
        assert!(!html.contains("second"));
        assert_eq!(
            document.edits.get(RowId::Source(0), ColumnId::Source(0)),
            Some(&CellValue::Absent)
        );
        document.apply(Intent::Cut, normal());
        assert_eq!(document.copy_text(0, &rows, &[]).unwrap(), copied);
        let clears = document.cut.take().unwrap().into_clears();
        let originals: Vec<(&str, &str)> = clears
            .iter()
            .map(|(change, original)| (change.before(), original.as_str()))
            .collect();
        assert_eq!(
            originals,
            [
                ("new", ""),
                ("<added>", ""),
                ("edited", "second"),
                ("short", "short")
            ]
        );
    }

    #[test]
    fn projected_cut_retains_only_selected_nonempty_cells() {
        let large = "x".repeat(MAX_COPY_BYTES * 2);
        let rows = [CellRow::new(&[large.as_str(), "tiny"])];
        let mut document = indexed_editable();
        document.selection = Selection::at(CellPosition::new(0, 1));
        document.apply(Intent::Cut, normal());
        assert_eq!(
            document.copy_text(0, &rows, &[]).unwrap().as_str(),
            "tiny\r\n"
        );
        let clears = document.cut.take().unwrap().into_clears();
        assert_eq!(clears.len(), 1);
        assert_eq!(clears[0].0.column(), ColumnId::Source(1));
        assert_eq!(clears[0].0.before(), "tiny");
        assert_eq!(clears[0].1, "tiny");
        assert!(document.edits.is_empty());
        assert_eq!(rows[0].get(0), Some(large.as_str()));
    }

    /// 選んだセルの元が大きいときはUndo用の原本を省略しない。Absentと空値は消す対象にしない。
    #[test]
    fn projected_cut_keeps_large_original_for_small_edit_but_not_absent_or_empty() {
        let large = "x".repeat(MAX_COPY_BYTES * 2);
        let rows = [CellRow::new(&[large.as_str()])];
        let mut document = indexed_editable();
        for value in [
            CellValue::Text(String::from("small")),
            CellValue::Absent,
            CellValue::Text(String::new()),
        ] {
            document
                .edits
                .set(RowId::Source(0), ColumnId::Source(0), value.clone());
            document.apply(Intent::Cut, normal());
            let copied = document.copy_text(0, &rows, &[]).unwrap();
            let clears = document.cut.take().unwrap().into_clears();
            if copied.as_str() == "small\r\n" {
                assert_eq!(clears.len(), 1);
                assert_eq!(clears[0].0.before(), "small");
                assert_eq!(clears[0].1, large);
            } else {
                assert_eq!(copied.as_str(), "\r\n");
                assert!(clears.is_empty());
            }
            assert_eq!(
                document.edits.get(RowId::Source(0), ColumnId::Source(0)),
                Some(&value)
            );
        }
    }

    #[test]
    fn html_copy_over_limit_is_refused_but_internal_drag_keeps_the_tsv_limit() {
        let mut document = editable();
        let rows = cell_rows(&[vec!["&".repeat(MAX_COPY_BYTES / 4)]]);
        assert!(document.copy_text(0, &rows, &[]).is_none());
        assert_eq!(document.notice, Some(Notice::TooLargeToCopy));
        assert!(document.cut.is_none());
        document.frame = FrameDrag::Dropping(CellPosition::new(1, 0));
        assert!(document.copy_text(0, &rows, &[]).is_none());
        let Some((target, text)) = document.frame.take_dropped() else {
            panic!("内部ドラッグはHTMLを作らない");
        };
        assert_eq!(target, CellPosition::new(1, 0));
        assert_eq!(text.len(), MAX_COPY_BYTES / 4 + 2);
        assert_eq!(document.notice, None);
        assert_eq!(ClipboardText::new(String::from("field")).html(), None);
    }

    #[test]
    fn the_editing_cell_draws_its_field_and_a_caret() {
        let mut document = editable();
        typed(&mut document, "ab");
        let frame = document.frame(normal(), palette());
        text_at(&frame, "ab");
        assert!(
            document
                .editing_cell()
                .is_some_and(|cell| cell.caret() == 2)
        );
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        document.apply(moving(CursorStep::Left), normal());
        assert!(
            document
                .editing_cell()
                .is_some_and(|cell| cell.caret() == 1)
        );
    }

    #[test]
    fn saving_commits_the_open_edit_and_asks_the_composition_root_to_save() {
        let mut document = editable();
        assert_eq!(document.apply(Intent::Save, normal()), DocumentEffect::Stay);
        let frame = document.frame(normal(), palette());
        text_at(&frame, "変えた所が無いので保存しませんでした");
        typed(&mut document, "x");
        assert_eq!(document.apply(Intent::Save, normal()), DocumentEffect::Save);
        assert_eq!(document.editor(), None);
        assert_eq!(
            edited(&document, 0, 0),
            Some(&CellValue::Text(String::from("x")))
        );
    }

    #[test]
    fn a_save_warning_keeps_only_an_accepted_close_request() {
        for state in [
            CloseState::Open,
            CloseState::Asking,
            CloseState::AfterSave,
            CloseState::Finished,
        ] {
            let mut document = editable();
            document.closing = state;
            assert!(!document.await_save_confirmation());
            assert_eq!(document.close_state(), state);
            document.begin_saving();
            assert_eq!(
                document.await_save_confirmation(),
                state != CloseState::Finished
            );
            let wanted = if state == CloseState::Asking {
                CloseState::Open
            } else {
                state
            };
            assert_eq!(document.close_state(), wanted);
            assert_eq!(document.is_saving(), state != CloseState::Finished);
        }
    }

    #[test]
    fn escape_cancels_saving_while_waiting_to_close_and_preserves_edits() {
        let mut document = editable();
        typed(&mut document, "keep my edit");
        document.apply(Intent::Confirm, normal());
        let edits = document.edits().clone();
        document.ask_close();
        assert_eq!(
            document.apply(Intent::Confirm, normal()),
            DocumentEffect::Save
        );
        document.begin_saving();
        assert_eq!(
            document.apply(Intent::Cancel, normal()),
            DocumentEffect::StopSaving
        );
        document.save_failed(SaveProblem::Cancelled);
        assert_eq!(
            (document.close_state(), document.is_saving()),
            (CloseState::Open, false)
        );
        assert_eq!(document.edits(), &edits);
        assert!(document.has_unsaved());
    }

    #[test]
    fn while_saving_edits_are_refused_and_the_status_says_so() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(Intent::Save, normal());
        document.begin_saving();
        assert!(document.is_saving());
        text_at(
            &document.frame(normal(), palette()),
            "保存しています…（Esc でやめる）",
        );
        typed(&mut document, "y");
        assert_eq!(document.editor(), None);
        text_at(
            &document.frame(normal(), palette()),
            "保存しています。終わるまで直せません",
        );
        // 動くことはできる。
        document.apply(moving(CursorStep::Down), normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
    }

    #[test]
    fn a_finished_save_clears_the_edits_and_rereads_the_same_place() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(Intent::Save, normal());
        document.begin_saving();
        assert_eq!(
            document.saved(document.edits().clone()),
            DocumentEffect::Read { first_body: 0 }
        );
        assert!(!document.is_saving());
        assert!(document.edits().is_empty());
        assert_eq!(document.index(), JobState::Waiting);
        let frame = document.frame(normal(), palette());
        // 書き換えたセルの数と、開いたときのままの読み方を言う（GitHub Issue #397）。
        text_at(
            &frame,
            "保存しました（1 セル · UTF-8 · カンマ区切り · LF のまま）",
        );
        text_at(&frame, "e.csv — NeNe Ledger");
    }

    /// 保存に入らない削除済み行・列の編集を、成功通知へ含めない（GitHub Issue #647）。
    #[test]
    fn saved_cell_count_uses_only_edits_remaining_in_the_table() {
        let cases: &[(&[Intent], u64, bool)] = &[
            (&[], 4, false),
            (&[Intent::RemoveRows], 2, true),
            (&[Intent::RemoveColumns], 2, true),
            (&[Intent::RemoveRows, Intent::Undo], 4, false),
            (&[Intent::RemoveColumns, Intent::Undo], 4, false),
            (&[Intent::RemoveRows, Intent::RemoveColumns], 1, true),
            (&[Intent::RemoveRows, Intent::RemoveRows], 0, true),
        ];
        for &(steps, cells, arranged) in cases {
            let mut document = editable();
            for (row, column) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                document.edits.set(
                    RowId::Source(row),
                    ColumnId::Source(column),
                    CellValue::Text(String::from("changed")),
                );
            }
            document
                .edits
                .set(RowId::Source(1), ColumnId::Source(1), CellValue::Absent);
            for &step in steps {
                document.apply(step, normal());
            }
            document.begin_saving();
            assert_eq!(
                document.saved(document.edits().clone()),
                DocumentEffect::Read { first_body: 0 }
            );
            assert_eq!(
                document.notice,
                Some(Notice::Saved {
                    cells,
                    arranged,
                    format: summary(),
                }),
                "{steps:?}"
            );
            assert!(document.edits.is_empty());
        }
    }

    /// 原本が外から変わったら、読み直すまで言い続け、表を動かさない。閉じるかの答えと Esc は受ける（ADR 0039 の決定 2）。
    #[test]
    fn a_table_changed_outside_stays_put_until_it_is_reloaded() {
        let mut document = editable();
        document.set_outside(Some(OutsideChange::Changed));
        let stale = "ファイルが外で変わりました · F5 で読み直す";
        text_at(&document.frame(normal(), palette()), stale);
        let moved = document.apply(moving(CursorStep::Down), normal());
        assert_eq!(moved, DocumentEffect::Stay);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        typed(&mut document, "x");
        assert_eq!(document.editor(), None);
        assert_eq!(document.apply(Intent::Save, normal()), DocumentEffect::Stay);
        text_at(&document.frame(normal(), palette()), stale);
        // 読み直してよいかは、書き換えが無ければすぐ。
        assert!(document.reload_requested());
        // 印が元に戻れば（合成ルートが比べ直す）、また動かせる。
        document.set_outside(None);
        document.apply(moving(CursorStep::Down), normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        document.set_outside(Some(OutsideChange::Missing));
        document.apply(moving(CursorStep::Down), normal());
        text_at(
            &document.frame(normal(), palette()),
            "ファイルが見つかりません（消されたか動かされました）· 戻したら F5 で読み直す",
        );
    }

    #[test]
    fn outside_rescue_confirms_the_pending_edit_without_reading_old_rows() {
        let mut document = editable();
        typed(&mut document, "rescue");
        document.set_outside_rescue(Some(OutsideChange::Changed), true);
        assert!(document.outside_question());
        assert_eq!(
            document.apply(Intent::Confirm, normal()),
            DocumentEffect::SaveAs
        );
        assert!(!document.outside_question());
        assert!(document.editor().is_none());
        assert!(document.has_unsaved());
        assert_eq!(
            document.apply(moving(CursorStep::Down), normal()),
            DocumentEffect::Stay
        );
        assert_eq!(
            document.apply(Intent::SaveAs, normal()),
            DocumentEffect::SaveAs
        );
    }

    #[test]
    fn outside_rescue_closing_uses_save_as_for_the_retained_source() {
        let mut document = editable();
        typed(&mut document, "keep");
        document.set_outside_rescue(Some(OutsideChange::Changed), true);
        assert!(!document.ask_close());
        assert_eq!(
            document.apply(Intent::Confirm, normal()),
            DocumentEffect::SaveAs
        );
        assert_eq!(document.close_state(), CloseState::AfterSave);
    }

    #[test]
    fn outside_rescue_cancel_keeps_edits_and_discard_uses_the_reload_path() {
        let mut document = editable();
        typed(&mut document, "keep");
        document.set_outside_rescue(Some(OutsideChange::Changed), true);
        assert_eq!(
            document.apply(Intent::Cancel, normal()),
            DocumentEffect::Stay
        );
        assert!(!document.outside_question());
        assert_eq!(document.editor().unwrap().field().text(), "keep");
        document.set_outside_rescue(Some(OutsideChange::Changed), true);
        assert!(!document.outside_question());
        assert_eq!(document.apply(Intent::Save, normal()), DocumentEffect::Stay);
        assert_eq!(
            document.apply(Intent::Type('d'), normal()),
            DocumentEffect::Reload(normal())
        );
        assert!(document.reload_requested());
        assert_eq!(document.editor().unwrap().field().text(), "keep");
        assert_eq!(document.close_state(), CloseState::Open);
    }

    #[test]
    fn outside_rescue_unavailable_never_saves_or_discards_on_enter() {
        let mut document = editable();
        typed(&mut document, "keep");
        document.set_outside_rescue(Some(OutsideChange::Changed), false);
        assert_eq!(
            document.apply(Intent::Type('s'), normal()),
            DocumentEffect::Stay
        );
        assert!(document.outside_question());
        assert_eq!(
            document.apply(Intent::Confirm, normal()),
            DocumentEffect::Stay
        );
        assert!(!document.outside_question());
        assert_eq!(document.editor().unwrap().field().text(), "keep");
        assert_eq!(
            document.apply(Intent::SaveAs, normal()),
            DocumentEffect::Stay
        );
        document.apply(Intent::Save, normal());
        let (choice, rect) = ClosePrompt::outside(normal(), false).buttons()[0];
        assert_eq!(choice, CloseChoice::Discard);
        let effect = document.apply(
            Intent::Point {
                at: rect.origin(),
                mode: SelectionMode::Collapse,
            },
            normal(),
        );
        assert_eq!(effect, DocumentEffect::Reload(normal()));
        assert!(document.reload_requested());
    }

    /// 書き換えがあれば、読み直しは一度尋ね、続けてもう一度求められたら捨てて読み直す。ほかの操作が挟まれば尋ね直す
    /// （ADR 0039 の決定 3 の「書き換えを捨てて読み直す」）。
    #[test]
    fn reloading_over_edits_needs_a_second_request() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(moving(CursorStep::Down), normal());
        assert_eq!(document.cursor_target(), GoToTarget::at_cell(1, 0));
        document.set_outside(Some(OutsideChange::Changed));
        text_at(
            &document.frame(normal(), palette()),
            "ファイルが外で変わりました · 直した値は残っています · 捨てて読み直すなら F5",
        );
        assert!(!document.reload_requested());
        text_at(
            &document.frame(normal(), palette()),
            "直した値を捨てて読み直すなら、もう一度 F5（ほかのキーでやめる）",
        );
        // ほかのキーでやめる。
        document.apply(moving(CursorStep::Down), normal());
        assert!(!document.reload_requested());
        assert!(document.reload_requested());
        assert!(document.has_unsaved());
    }

    /// 書き出しの間は直せず、終わっても題名・未保存の印・書き換えはそのまま（ADR 0036 の決定 3）。
    #[test]
    fn exporting_blocks_edits_and_leaves_the_edits_and_the_title_alone() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(moving(CursorStep::Down), normal());
        let edits = document.edits().clone();
        assert!(!edits.is_empty());
        document.begin_exporting();
        assert!(document.is_saving());
        text_at(
            &document.frame(normal(), palette()),
            "書き出しています…（Esc でやめる）",
        );
        // 調べている間（まだ書いていない）は割合を出さず、書き始めたら出す。
        document.save_progress(0, 1_000);
        text_at(
            &document.frame(normal(), palette()),
            "書き出しています…（Esc でやめる）",
        );
        document.save_progress(450, 1_000);
        text_at(
            &document.frame(normal(), palette()),
            "書き出しています… 45%（Esc でやめる）",
        );
        typed(&mut document, "y");
        text_at(
            &document.frame(normal(), palette()),
            "書き出しています。終わるまで直せません",
        );
        let format = ExportFormat::starting(summary().format(), None);
        document.exported(format);
        assert!(!document.is_saving());
        assert_eq!(document.edits(), &edits);
        assert!(document.has_unsaved());
        let frame = document.frame(normal(), palette());
        text_at(
            &frame,
            "書き出しました（UTF-8 · カンマ · CRLF · 引用符 必要なときだけ）· 今のファイルはそのままです",
        );
        text_at(&frame, "● e.csv — NeNe Ledger");
    }

    /// 書き出しの失敗・取消後に、閉じる待機で操作を塞がない（GitHub Issue #566）。
    #[test]
    fn closing_during_export_failure_preserves_edits_and_releases_the_wait() {
        for problem in [SaveProblem::Cancelled, SaveProblem::Locked] {
            let mut document = editable();
            typed(&mut document, "x");
            document.apply(Intent::Confirm, normal());
            let edits = document.edits().clone();
            document.begin_exporting();
            assert!(!document.ask_close());
            assert_eq!(
                document.apply(Intent::Confirm, normal()),
                DocumentEffect::Stay
            );
            document.export_failed(ExportNotice::Failed(problem), None, normal());
            assert_eq!(document.close_state(), CloseState::Open);
            assert!(!document.is_saving());
            assert_eq!(document.edits(), &edits);
            assert!(document.has_unsaved());
        }
    }

    #[test]
    fn closing_during_export_success_saves_the_source_before_finishing() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(Intent::Confirm, normal());
        let edits = document.edits().clone();
        document.begin_exporting();
        assert!(!document.ask_close());
        document.apply(Intent::Confirm, normal());
        let format = ExportFormat::starting(summary().format(), None);
        assert_eq!(document.exported(format), DocumentEffect::Save);
        assert_eq!(document.close_state(), CloseState::AfterSave);
        assert_eq!(document.edits(), &edits);
        document.begin_saving();
        document.saved(document.edits().clone());
        assert_eq!(document.close_state(), CloseState::Finished);
    }

    #[test]
    fn closing_during_export_of_an_untitled_table_asks_for_its_save_target() {
        let mut document = closed(Document::blank(Language::Japanese, summary()));
        reread(&mut document, &[]);
        typed(&mut document, "x");
        document.apply(Intent::Confirm, normal());
        document.begin_exporting();
        document.ask_close();
        document.apply(Intent::Confirm, normal());
        let format = ExportFormat::starting(summary().format(), None);
        assert_eq!(document.exported(format), DocumentEffect::SaveAs);
        assert!(document.has_unsaved());
        document.save_as_cancelled();
        assert_eq!(document.close_state(), CloseState::Open);
        assert!(document.has_unsaved());
    }

    #[test]
    fn closing_during_export_keeps_cancel_discard_and_clean_close_distinct() {
        let format = ExportFormat::starting(summary().format(), None);
        let mut clean = editable();
        clean.begin_exporting();
        clean.ask_close();
        clean.apply(Intent::Confirm, normal());
        assert_eq!(clean.exported(format), DocumentEffect::Stay);
        assert_eq!(clean.close_state(), CloseState::Finished);
        for (choice, expected) in [
            (Intent::Cancel, CloseState::Open),
            (Intent::Type('d'), CloseState::Finished),
        ] {
            let mut document = editable();
            typed(&mut document, "x");
            document.apply(Intent::Confirm, normal());
            document.begin_exporting();
            document.ask_close();
            document.apply(choice, normal());
            assert_eq!(document.exported(format), DocumentEffect::Stay);
            assert_eq!(document.close_state(), expected);
            assert!(document.has_unsaved());
            document.export_failed(ExportNotice::Failed(SaveProblem::Cancelled), None, normal());
            assert_eq!(document.close_state(), expected);
        }
    }

    /// 表せない字のあるセルがあって書き出せなければ、最初のセルへ移って数を言う（ADR 0036 の決定 5）。
    #[test]
    fn a_refused_export_moves_to_the_first_unrepresentable_cell() {
        let mut document = editable();
        document.begin_exporting();
        let notice = ExportNotice::Unrepresentable {
            encoding: nene_ledger_core::text_encoding::TextEncoding::ShiftJis,
            cells: 2,
        };
        let moved = document.export_failed(notice, Some((2, 0)), normal());
        assert_eq!(moved, DocumentEffect::Stay);
        assert!(!document.is_saving());
        assert_eq!(document.selection().cursor(), CellPosition::new(2, 0));
        text_at(
            &document.frame(normal(), palette()),
            "Shift_JIS（CP932） で表せない字のセルが 2 個あるので、書き出しませんでした（最初のセルへ移りました）",
        );
        // 今のファイルと同じ先の知らせは、先を打ち直すと消える。ほかの知らせは消さない。
        document.notify(Notice::Export(ExportNotice::SameFile));
        document.export_retargeted();
        document.notify(Notice::Export(ExportNotice::Failed(SaveProblem::Cancelled)));
        document.export_retargeted();
        text_at(
            &document.frame(normal(), palette()),
            "書き出しをやめました。書き出す先は作っていません",
        );
    }

    /// 表せない字のある書き換えたセルを、いちばん上の位置とセルの数で言う（GitHub Issue #393）。
    #[test]
    fn an_unrepresentable_character_is_placed_in_the_edited_cells() {
        let mut document = editable();
        document.apply(moving(CursorStep::Down), normal());
        typed(&mut document, "𠮷田");
        document.apply(moving(CursorStep::Down), normal());
        typed(&mut document, "𠮷");
        document.apply(Intent::Save, normal());
        document.begin_saving();
        document.save_failed(SaveProblem::Unrepresentable('𠮷'));
        let frame = document.frame(normal(), palette());
        text_at(
            &frame,
            "2 行目 · 1 列目 の「𠮷」U+20BB7 は UTF-8 で表せないので保存できませんでした（この字のセル 2 · 字を替えてから Ctrl+S · 直した値は残っています）",
        );
    }

    /// Undo用に残る編集でも、削除済みの行・列は保存対象でなく警告の件数へ含めない（GitHub Issue #645）。
    #[test]
    fn removed_cells_do_not_inflate_the_unrepresentable_notice() {
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::text_encoding::TextEncoding;
        use nene_ledger_core::text_format::TextFormat;
        let mut document = editable();
        document.format = FormatSummary::new(
            TextFormat::new(TextEncoding::ShiftJis, Dialect::rfc4180()),
            summary().line_endings(),
        );
        for (row, column) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            document.edits.set(
                RowId::Source(row),
                ColumnId::Source(column),
                CellValue::Text(String::from("𠮷𠮷")),
            );
        }
        let check = |state: &mut Document, cells| {
            state.save_failed(SaveProblem::Unrepresentable('𠮷'));
            assert_eq!(
                state.notice,
                Some(Notice::Unrepresentable(UnrepresentableNotice {
                    character: '𠮷',
                    encoding: TextEncoding::ShiftJis,
                    line: 0,
                    column: 0,
                    cells,
                }))
            );
        };
        check(&mut document, 4);
        document.apply(Intent::RemoveRows, normal());
        check(&mut document, 2);
        document.apply(Intent::Undo, normal());
        check(&mut document, 4);
        document.apply(Intent::RemoveColumns, normal());
        check(&mut document, 2);
        document.apply(Intent::Undo, normal());
        check(&mut document, 4);
        document.apply(Intent::RemoveRows, normal());
        document.apply(Intent::RemoveColumns, normal());
        check(&mut document, 1);
        document.apply(Intent::RemoveRows, normal());
        assert_eq!(document.unrepresentable('𠮷'), None);
        assert!(
            document
                .edits
                .get(RowId::Source(0), ColumnId::Source(0))
                .is_some()
        );
    }

    #[test]
    fn a_failed_save_keeps_the_edits_and_says_why() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(Intent::Save, normal());
        document.begin_saving();
        document.save_failed(SaveProblem::Unrepresentable('😀'));
        assert!(!document.is_saving());
        assert!(!document.edits().is_empty());
        let frame = document.frame(normal(), palette());
        text_at(
            &frame,
            "「😀」はファイルの文字コードで表せないので保存できませんでした（直した値は残っています）",
        );
        text_at(&frame, "● e.csv — NeNe Ledger");
    }

    #[test]
    fn closing_without_edits_closes_at_once() {
        let mut document = editable();
        assert!(document.ask_close());
        assert_eq!(document.close_state(), CloseState::Finished);
    }

    #[test]
    fn closing_with_edits_asks_and_escape_keeps_the_window() {
        let mut document = editable();
        typed(&mut document, "x");
        // 編集中の値も、閉じる前に確定する。
        assert!(!document.ask_close());
        assert_eq!(document.close_state(), CloseState::Asking);
        assert!(!document.edits().is_empty());
        let frame = document.frame(normal(), palette());
        text_at(&frame, "保存しないで閉じる (D)");
        // 尋ねている間は表を動かさない。
        document.apply(moving(CursorStep::Down), normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        document.apply(Intent::Cancel, normal());
        assert_eq!(document.close_state(), CloseState::Open);
        assert!(!document.edits().is_empty());
    }

    #[test]
    fn choosing_discard_finishes_and_choosing_save_waits_for_the_save() {
        let mut discarding = editable();
        typed(&mut discarding, "x");
        discarding.ask_close();
        discarding.apply(Intent::Type('d'), normal());
        assert_eq!(discarding.close_state(), CloseState::Finished);

        let mut saving = editable();
        typed(&mut saving, "x");
        saving.ask_close();
        assert_eq!(
            saving.apply(Intent::Confirm, normal()),
            DocumentEffect::Save
        );
        assert_eq!(saving.close_state(), CloseState::AfterSave);
        saving.begin_saving();
        text_at(&saving.frame(normal(), palette()), "保存してから閉じます…");
        saving.saved(saving.edits().clone());
        assert_eq!(saving.close_state(), CloseState::Finished);
    }

    #[test]
    fn a_failed_save_does_not_close() {
        let mut document = editable();
        typed(&mut document, "x");
        document.ask_close();
        assert_eq!(
            document.apply(Intent::Type('S'), normal()),
            DocumentEffect::Save
        );
        document.begin_saving();
        document.save_failed(SaveProblem::Locked);
        assert_eq!(document.close_state(), CloseState::Open);
        assert!(!document.edits().is_empty());
    }

    #[test]
    fn the_buttons_of_the_prompt_can_be_pressed() {
        let mut document = editable();
        typed(&mut document, "x");
        document.ask_close();
        let window = normal();
        let (_, discard) = ClosePrompt::new(window).buttons()[1];
        let at = PixelPoint::new(
            discard.origin().x() + discard.size().width() / 2,
            discard.origin().y() + discard.size().height() / 2,
        );
        document.apply(
            Intent::Point {
                at,
                mode: SelectionMode::Collapse,
            },
            window,
        );
        assert_eq!(document.close_state(), CloseState::Finished);
    }

    #[test]
    fn closing_while_saving_asks_and_save_closes_after_it() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(Intent::Save, normal());
        document.begin_saving();
        assert!(!document.ask_close());
        assert_eq!(
            document.apply(Intent::Confirm, normal()),
            DocumentEffect::Stay
        );
        assert_eq!(document.close_state(), CloseState::AfterSave);
        document.saved(document.edits().clone());
        assert_eq!(document.close_state(), CloseState::Finished);
    }

    #[test]
    fn undo_and_redo_move_to_the_cell_and_back_to_the_file_value_removes_the_edit() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(Intent::Advance(CursorStep::Right), normal());
        typed(&mut document, "y");
        document.apply(Intent::Confirm, normal());
        // Enter は入力開始列、Undo は実際に直した列へ戻る。
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        document.apply(Intent::Undo, normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 1));
        assert_eq!(edited(&document, 0, 1), None);
        text_at(
            &document.frame(normal(), palette()),
            "元に戻しました（1 セル）",
        );
        document.apply(Intent::Undo, normal());
        assert!(document.edits().is_empty());
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        document.apply(Intent::Undo, normal());
        text_at(
            &document.frame(normal(), palette()),
            "元に戻すものがありません",
        );
        document.apply(Intent::Redo, normal());
        document.apply(Intent::Redo, normal());
        assert_eq!(
            edited(&document, 0, 1),
            Some(&CellValue::Text(String::from("y")))
        );
    }

    #[test]
    fn undo_while_editing_only_drops_the_edit() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(Intent::Confirm, normal());
        typed(&mut document, "z");
        document.apply(Intent::Undo, normal());
        assert_eq!(document.editor(), None);
        assert_eq!(
            edited(&document, 0, 0),
            Some(&CellValue::Text(String::from("x")))
        );
    }

    #[test]
    fn transform_history_takes_one_step_and_keeps_the_edited_value() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut doc = editable();
        typed(&mut doc, "abc");
        doc.commit_edit();
        let column = ColumnId::Source(0);
        let step = ColumnTransform {
            column,
            header: None,
            rule: Transform::Upper,
        };
        let revision = doc.content_revision();
        doc.history.record_transform(step, &mut doc.edits);
        assert_ne!(doc.content_revision(), revision);
        assert_eq!(doc.history.undo_count(), 2);
        let current = |current_doc: &Document| {
            current_doc
                .edits
                .effective(RowId::Source(0), column, Some("0012"))
                .unwrap()
                .into_owned()
        };
        assert_eq!(current(&doc), "ABC");
        doc.apply(Intent::Undo, normal());
        assert_eq!(current(&doc), "abc");
        doc.apply(Intent::Undo, normal());
        assert!(!doc.has_unsaved());
        doc.apply(Intent::Redo, normal());
        doc.apply(Intent::Redo, normal());
        assert_eq!(current(&doc), "ABC");
        doc.apply(Intent::Undo, normal());
        typed(&mut doc, "different");
        doc.commit_edit();
        assert_eq!(doc.history.redo_count(), 0);
    }

    #[test]
    fn transform_history_only_discards_previous_source_when_applied_at_save() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        for undo in [false, true] {
            let mut doc = editable();
            typed(&mut doc, "abc");
            doc.commit_edit();
            let step = ColumnTransform {
                column: ColumnId::Source(0),
                header: None,
                rule: Transform::Upper,
            };
            doc.history.record_transform(step, &mut doc.edits);
            if undo {
                doc.apply(Intent::Undo, normal());
            }
            doc.begin_saving();
            doc.saved(doc.edits().clone());
            assert!(!doc.has_unsaved());
            assert_eq!(doc.history.undo_count(), usize::from(undo));
            assert_eq!(doc.history.redo_count(), usize::from(undo));
        }
    }

    #[test]
    fn undo_still_works_after_saving() {
        let mut document = editable();
        typed(&mut document, "x");
        document.apply(Intent::Save, normal());
        document.begin_saving();
        document.saved(document.edits().clone());
        assert!(document.edits().is_empty());
        // 開き直した後の表示（保存した値）。
        document.show(0, table(&[&["x", "東京"], &["b1", "b2"]]));
        document.apply(Intent::Undo, normal());
        assert_eq!(
            edited(&document, 0, 0),
            Some(&CellValue::Text(String::from("0012")))
        );
        document.apply(Intent::Redo, normal());
        assert!(document.edits().is_empty());
    }

    /// 行か列を足し消ししただけ（セルは書き換えていない）でも未保存。保存・閉じるときの確認・題名の印が効き、
    /// 戻せば未保存でなくなる（GitHub Issue #107。直す前は Ctrl+S が「保存しませんでした」で、尋ねずに閉じた）。
    #[test]
    fn adding_or_removing_rows_and_columns_alone_is_unsaved() {
        for intent in [
            Intent::InsertRows(RowPlace::Above),
            Intent::RemoveRows,
            Intent::InsertColumns(ColumnPlace::Left),
            Intent::RemoveColumns,
        ] {
            let mut document = editable();
            assert!(!document.has_unsaved());
            document.apply(intent, normal());
            assert!(document.edits().is_empty(), "{intent:?}");
            assert!(document.has_unsaved(), "{intent:?}");
            text_at(
                &document.frame(normal(), palette()),
                "● e.csv — NeNe Ledger",
            );
            let mut closing = document.clone();
            assert!(!closing.ask_close(), "{intent:?}");
            assert_eq!(closing.close_state(), CloseState::Asking);
            let mut saving = document.clone();
            assert_eq!(
                saving.apply(Intent::Save, normal()),
                DocumentEffect::Save,
                "{intent:?}"
            );
            document.apply(Intent::Undo, normal());
            assert!(!document.has_unsaved(), "{intent:?}");
            assert!(document.ask_close(), "{intent:?}");
        }
    }

    #[test]
    fn untitled_language_follows_preview_cancel_and_unsaved_edits() {
        let mut document = closed(Document::blank(Language::English, summary()));
        assert_eq!(document.title(), "Untitled — NeNe Ledger");
        document.set_language(Language::Japanese);
        assert_eq!(document.window_name(), "無題 — NeNe Ledger");
        document.set_language(Language::English);
        assert_eq!(document.window_name(), "Untitled — NeNe Ledger");
        reread(&mut document, &[]);
        typed(&mut document, "x");
        document.apply(Intent::Confirm, normal());
        document.set_language(Language::Korean);
        assert_eq!(document.window_name(), "● 제목 없음 — NeNe Ledger");
        text_at(
            &document.frame(normal(), palette()),
            "● 제목 없음 — NeNe Ledger",
        );
    }

    /// 新しい表は 1 行 × 3 列・見出し無し。何も打たなければ未保存でなく、Undo で消えない。打てば未保存（ADR 0028 の決定 2）。
    #[test]
    fn a_blank_table_opens_with_one_row_of_three_empty_cells() {
        let mut document = closed(Document::blank(Language::Japanese, summary()));
        reread(&mut document, &[]);
        assert!(document.header().is_empty());
        assert_eq!(document.view().rows().len(), 1);
        assert_eq!(document.view().rows()[0].cells().to_strings(), ["", "", ""]);
        assert_eq!(document.widths().columns().len(), 3);
        assert!(!document.has_unsaved());
        text_at(&document.frame(normal(), palette()), "無題 — NeNe Ledger");
        document.apply(Intent::Undo, normal());
        reread(&mut document, &[]);
        assert_eq!(document.view().rows().len(), 1);
        assert!(document.ask_close());
    }

    /// 新しい表に打てば未保存。列を足しても未保存で、戻せば開いた直後（ADR 0028 の決定 2）。
    #[test]
    fn a_blank_table_becomes_unsaved_only_when_changed() {
        let mut typing = closed(Document::blank(Language::Japanese, summary()));
        reread(&mut typing, &[]);
        typed(&mut typing, "x");
        typing.apply(Intent::Confirm, normal());
        assert!(typing.has_unsaved());
        assert!(!typing.ask_close());
        // 列を足せば未保存。戻せば開いた直後。
        let mut wider = closed(Document::blank(Language::Japanese, summary()));
        wider.apply(Intent::InsertColumns(ColumnPlace::Right), normal());
        assert!(wider.has_unsaved());
        wider.apply(Intent::Undo, normal());
        assert!(!wider.has_unsaved());
    }

    /// 新しい表の Ctrl+S と、どの表でも Ctrl+Shift+S は名前を付けて保存。保存して閉じるを選んで保存先を選ばずにやめれば
    /// 閉じない。名前を付けて保存した後は題名が替わり、Ctrl+S は普通の保存（ADR 0028 の決定 4・5）。
    #[test]
    fn untitled_tables_save_as_and_take_the_new_name() {
        let mut document = closed(Document::blank(Language::Japanese, summary()));
        reread(&mut document, &[]);
        assert!(document.is_untitled());
        assert_eq!(
            document.apply(Intent::Save, normal()),
            DocumentEffect::SaveAs
        );
        typed(&mut document, "x");
        assert!(!document.ask_close());
        let effect = document.apply(Intent::Type('s'), normal());
        assert_eq!(effect, DocumentEffect::SaveAs);
        assert_eq!(document.close_state(), CloseState::AfterSave);
        document.save_as_cancelled();
        assert_eq!(document.close_state(), CloseState::Open);
    }

    /// 名前を付けて保存した後は題名と改行の内訳が替わり、Ctrl+S は普通の保存（ADR 0028 の決定 5）。
    #[test]
    fn saving_as_takes_the_new_name_and_line_endings() {
        let mut document = closed(Document::blank(Language::Japanese, summary()));
        reread(&mut document, &[]);
        typed(&mut document, "x");
        assert_eq!(
            document.apply(Intent::SaveAs, normal()),
            DocumentEffect::SaveAs
        );
        document.begin_saving();
        let crlf = LineEndingCounts::tally([LineEnding::CrLf].into_iter());
        let _reread = document.saved_as(
            String::from("a.csv — NeNe Ledger"),
            crlf,
            document.edits().clone(),
        );
        assert_eq!(
            document.format_summary().line_endings().dominant(),
            Some(LineEnding::CrLf)
        );
        assert!(!document.is_untitled());
        assert!(!document.has_unsaved());
        document.set_language(Language::English);
        assert_eq!(document.title(), "a.csv — NeNe Ledger");
        typed(&mut document, "y");
        assert_eq!(document.apply(Intent::Save, normal()), DocumentEffect::Save);
        // ファイルのある表でも Ctrl+Shift+S は名前を付けて保存（変えていなくても写しを書ける）。
        let mut opened = editable();
        assert_eq!(
            opened.apply(Intent::SaveAs, normal()),
            DocumentEffect::SaveAs
        );
    }

    /// 1 つのセルの貼り付けは、カーソルのセルの値になり（1 手として戻せる）、編集中は欄に挿す。値は変えない（CLIP-01）。
    #[test]
    fn pasting_one_cell_sets_the_cursor_cell_or_goes_into_the_field() {
        let mut document = editable();
        pasted(&mut document, "0099\r\n");
        assert_eq!(
            edited(&document, 0, 0),
            Some(&CellValue::Text(String::from("0099")))
        );
        assert_eq!(document.editor(), None);
        document.apply(Intent::Undo, normal());
        assert_eq!(edited(&document, 0, 0), None);
        // 引用した 1 つのセル（中に改行）も 1 つの値。
        pasted(&mut document, "\"a\nb\"\r\n");
        assert_eq!(
            edited(&document, 0, 0),
            Some(&CellValue::Text(String::from("a\nb")))
        );
        // 編集中は欄のカーソルに挿す。
        let mut editing = editable();
        editing.apply(Intent::Edit(EditTarget::Cell), normal());
        assert_eq!(editing.paste("-1\r\n"), PasteRequest::Done);
        assert!(
            editing
                .editor()
                .is_some_and(|editor| editor.field().text() == "0012-1")
        );
    }

    /// 貼り付けの 2 段を、表 `editable_rows` の原本から行を読んで済ませる（合成ルートの代わり）。
    fn pasted(document: &mut Document, text: &str) -> DocumentEffect {
        match document.paste(text) {
            PasteRequest::Done => DocumentEffect::Stay,
            PasteRequest::Read { first_line, count } => {
                let rows: Vec<CellRow> = editable_rows()
                    .into_iter()
                    .skip(usize::try_from(first_line).unwrap())
                    .take(usize::try_from(count).unwrap())
                    .collect();
                document.paste_rows(first_line, (&rows, &[]), normal())
            }
        }
    }

    fn indexed_editable() -> Document {
        let mut document = editable();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document
    }

    fn text_of(document: &Document, row: RowId, column: ColumnId) -> Option<&str> {
        match document.edits().get(row, column) {
            Some(CellValue::Text(value)) => Some(value),
            Some(CellValue::Absent) | None => None,
        }
    }

    /// 複数のセルは、選んだ所の左上から束のまま書き（列の数が足りない行にも書く）、貼った範囲を選ぶ。1 手で戻り、やり直せる
    /// （ADR 0029 の決定 1・3）。束の短い行は、その先のセルを書かない。
    #[test]
    fn pasting_many_cells_writes_from_the_top_left_as_one_step() {
        let mut document = indexed_editable();
        document.apply(moving(CursorStep::Down), normal());
        pasted(&mut document, "x\ty\r\nz\r\n");
        let cell = |row: u64, column: usize| (RowId::Source(row), ColumnId::Source(column));
        let (b1, b2, c1, c2) = (cell(1, 0), cell(1, 1), cell(2, 0), cell(2, 1));
        assert_eq!(text_of(&document, b1.0, b1.1), Some("x"));
        assert_eq!(text_of(&document, b2.0, b2.1), Some("y"));
        assert_eq!(text_of(&document, c1.0, c1.1), Some("z"));
        assert_eq!(text_of(&document, c2.0, c2.1), None);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        assert_eq!(document.selection().bottom_right(), CellPosition::new(2, 1));
        text_at(
            &document.frame(normal(), palette()),
            "2 行 × 2 列を貼りました",
        );
        document.apply(Intent::Undo, normal());
        assert!(document.edits().is_empty());
        assert!(!document.has_unsaved());
        text_at(
            &document.frame(normal(), palette()),
            "元に戻しました（3 セル）",
        );
        document.apply(Intent::Redo, normal());
        assert_eq!(text_of(&document, c1.0, c1.1), Some("z"));
    }

    /// 貼った値は変えない（先頭の 0・日付に見える値・指数表記・KEEP-01）。
    #[test]
    fn pasted_values_are_kept_as_text() {
        let mut document = indexed_editable();
        pasted(&mut document, "007\t2026/1/2\r\n1E5\r\n");
        let value = |row: u64, column: usize| {
            text_of(&document, RowId::Source(row), ColumnId::Source(column)).map(String::from)
        };
        assert_eq!(
            [value(0, 0), value(0, 1), value(1, 0)],
            [
                Some(String::from("007")),
                Some(String::from("2026/1/2")),
                Some(String::from("1E5"))
            ]
        );
    }

    /// 表の右下のセルから 2 行 × 2 列を貼った表（1 行と 1 列が足りない）。
    fn pasted_past_the_edges() -> Document {
        let mut document = indexed_editable();
        document.apply(moving(CursorStep::Down), normal());
        document.apply(moving(CursorStep::Down), normal());
        document.apply(moving(CursorStep::Right), normal());
        pasted(&mut document, "p\tq\r\nr\ts\r\n");
        document
    }

    /// 束が表の下と右の端を越えれば、足りない行と列を足して書き、貼った範囲を選ぶ（ADR 0029 の決定 2）。
    #[test]
    fn pasting_past_the_edges_adds_rows_and_columns() {
        let document = pasted_past_the_edges();
        assert_eq!(document.widths().columns().len(), 3);
        text_at(
            &document.frame(normal(), palette()),
            "2 行 × 2 列を貼りました（1 行と 1 列を足しました）",
        );
        let changes = document.changes();
        let added_row = changes.order().row_at(3).unwrap();
        let added_column = changes.columns().column_at(2).unwrap();
        assert!(matches!(
            (added_row, added_column),
            (RowId::Added(_), ColumnId::Added(_))
        ));
        let values = [
            text_of(&document, RowId::Source(2), ColumnId::Source(1)),
            text_of(&document, RowId::Source(2), added_column),
            text_of(&document, added_row, ColumnId::Source(1)),
            text_of(&document, added_row, added_column),
        ];
        assert_eq!(values, [Some("p"), Some("q"), Some("r"), Some("s")]);
        assert_eq!(
            (
                document.selection().cursor(),
                document.selection().bottom_right()
            ),
            (CellPosition::new(2, 1), CellPosition::new(3, 2))
        );
    }

    /// まだ見ていない幅広行の余分な原本セルを、新しいAdded列の元の値と取り違えない。
    #[test]
    fn pasting_into_added_column_keeps_equal_hidden_source_value_separate() {
        let mut document = indexed_editable();
        assert_eq!(document.widths.columns().len(), 2);
        let rows = [CellRow::new(&["original", "tiny", "hidden"])];
        document.selection = Selection::at(CellPosition::new(0, 1));
        assert!(matches!(
            document.paste("x\thidden"),
            PasteRequest::Read { .. }
        ));
        document.paste_rows(0, (&rows, &[]), normal());
        let added = document.column_id(2);
        assert_hidden_paste(&document, added);
        document.apply(Intent::Undo, normal());
        assert!(document.edits.is_empty());
        assert_eq!(document.column_id(2), ColumnId::Source(2));
        document.apply(Intent::Redo, normal());
        assert_hidden_paste(&document, added);
        assert_eq!(rows[0].get(2), Some("hidden"));
    }

    fn assert_hidden_paste(document: &Document, added: ColumnId) {
        assert!(matches!(added, ColumnId::Added(_)));
        assert_eq!(document.column_id(2), added);
        assert_eq!(document.column_id(3), ColumnId::Source(2));
        assert_eq!(text_of(document, RowId::Source(0), added), Some("hidden"));
        assert_eq!(
            document.edits.get(RowId::Source(0), ColumnId::Source(2)),
            None
        );
    }

    #[test]
    fn pasting_next_to_large_source_keeps_it_and_restores_only_the_target() {
        let large = "x".repeat(MAX_COPY_BYTES * 2);
        let rows = [CellRow::new(&[large.as_str(), "tiny"])];
        let mut document = indexed_editable();
        document.selection = Selection::at(CellPosition::new(0, 1));
        for value in ["new", "new"] {
            assert!(matches!(document.paste(value), PasteRequest::Read { .. }));
            document.paste_rows(0, (&rows, &[]), normal());
            assert_eq!(
                text_of(&document, RowId::Source(0), ColumnId::Source(1)),
                Some("new")
            );
            assert_eq!(
                document.edits.get(RowId::Source(0), ColumnId::Source(0)),
                None
            );
        }
        document.apply(Intent::Undo, normal());
        assert!(document.edits.is_empty());
        document.apply(Intent::Redo, normal());
        assert_eq!(
            text_of(&document, RowId::Source(0), ColumnId::Source(1)),
            Some("new")
        );
        assert_eq!(rows[0].get(0), Some(large.as_str()));
    }

    /// 端を越えた貼り付けは、Ctrl+Z 1 回で書き換えも足した行と列も戻り、Ctrl+Y でまた全部になる（ADR 0029 の決定 3）。
    #[test]
    fn one_undo_takes_back_a_paste_with_its_added_rows_and_columns() {
        let mut document = pasted_past_the_edges();
        assert!(document.has_unsaved());
        document.apply(Intent::Undo, normal());
        assert_eq!(document.notice, Some(Notice::Undone(4)));
        assert!(document.edits().is_empty());
        assert_eq!(document.widths().columns().len(), 2);
        assert!(!document.has_unsaved());
        // カーソルは貼った左上（消えた行と列ではない）。
        assert_eq!(document.selection().cursor(), CellPosition::new(2, 1));
        document.apply(Intent::Redo, normal());
        assert_eq!(document.notice, Some(Notice::Redone(4)));
        assert_eq!(document.widths().columns().len(), 3);
        let changes = document.changes();
        let corner = (
            changes.order().row_at(3).unwrap(),
            changes.columns().column_at(2).unwrap(),
        );
        assert_eq!(text_of(&document, corner.0, corner.1), Some("s"));
    }

    /// Ctrl+Enter の一括の入力を、貼り付けと同じく読ませた行に書く。
    fn filled(document: &mut Document) -> DocumentEffect {
        let effect = document.apply(Intent::FillSelection, normal());
        if let DocumentEffect::ReadPasted { first_line, count } = effect {
            let rows: Vec<CellRow> = editable_rows()
                .into_iter()
                .skip(usize::try_from(first_line).unwrap_or(usize::MAX))
                .take(usize::try_from(count).unwrap_or(0))
                .collect();
            return document.paste_rows(first_line, (&rows, &[]), normal());
        }
        effect
    }

    /// 範囲を選んで打ち始め、Ctrl+Enter で範囲のすべてのセルに同じ値を書く。改行を含む欄も 1 つの値のまま（分けない）。
    /// 1 手で戻る（EDIT-02・GitHub Issue #203・ADR 0029 の決定 1 と同じ道）。
    #[test]
    fn ctrl_enter_fills_the_selected_range_with_the_typed_value() {
        let mut document = indexed_editable();
        for step in [CursorStep::Down, CursorStep::Right] {
            document.apply(
                Intent::Move {
                    step,
                    mode: SelectionMode::Extend,
                },
                normal(),
            );
        }
        for intent in [Intent::Type('a'), Intent::BreakLine, Intent::Type('b')] {
            document.apply(intent, normal());
        }
        filled(&mut document);
        for (row, column) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            assert_eq!(
                text_of(&document, RowId::Source(row), ColumnId::Source(column)),
                Some("a\nb"),
                "{row} {column}"
            );
        }
        assert_eq!(
            text_of(&document, RowId::Source(2), ColumnId::Source(0)),
            None
        );
        assert!(document.editing_cell().is_none(), "欄は閉じる");
        document.apply(Intent::Undo, normal());
        assert!(document.edits().is_empty(), "1 手で戻る");
    }

    #[test]
    fn ctrl_enter_rejects_more_than_64_mib_and_keeps_the_field() {
        let mut document = indexed_editable();
        document.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        document.apply(Intent::Type('x'), normal());
        let value = "a".repeat(MAX_PASTE_BYTES);
        document.editor.as_mut().unwrap().insert(&value);
        let revision = document.history.revision();
        assert_eq!(
            document.editor().unwrap().field().text().len(),
            MAX_PASTE_BYTES + 1
        );
        assert_eq!(
            document.apply(Intent::FillSelection, normal()),
            DocumentEffect::Stay
        );
        assert_eq!(
            document.editor().unwrap().field().text().len(),
            MAX_PASTE_BYTES + 1
        );
        assert_eq!(document.history.revision(), revision);
        assert!(document.edits().is_empty());
        assert!(document.pasting.is_none());
        assert!(document.filling.is_none());
        assert_eq!(document.notice, Some(Notice::Paste(PasteNotice::TooLarge)));
    }

    #[test]
    fn ctrl_enter_accepts_exactly_64_mib_and_returns_the_field_if_reading_fails() {
        let mut document = indexed_editable();
        document.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        document.apply(Intent::Type('x'), normal());
        let value = "a".repeat(MAX_PASTE_BYTES - 1);
        document.editor.as_mut().unwrap().insert(&value);
        assert_eq!(
            document.apply(Intent::FillSelection, normal()),
            DocumentEffect::ReadPasted {
                first_line: 0,
                count: 2
            }
        );
        assert!(document.editor().is_none());
        assert!(document.edits().is_empty());
        document.paste_unread();
        assert_eq!(
            document.editor().unwrap().field().text().len(),
            MAX_PASTE_BYTES
        );
        assert!(document.edits().is_empty());
    }

    #[test]
    fn ctrl_enter_limits_utf8_bytes_instead_of_character_count() {
        let mut document = indexed_editable();
        document.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        document.apply(Intent::Type('漢'), normal());
        let value = "漢".repeat(MAX_PASTE_BYTES / 3);
        document.editor.as_mut().unwrap().insert(&value);
        assert_eq!(
            document.apply(Intent::FillSelection, normal()),
            DocumentEffect::Stay
        );
        let field = document.editor().unwrap().field().text();
        assert!(field.len() > MAX_PASTE_BYTES);
        assert!(field.chars().count() < MAX_PASTE_BYTES);
        assert!(document.edits().is_empty());
        assert!(document.pasting.is_none());
        assert_eq!(document.notice, Some(Notice::Paste(PasteNotice::TooLarge)));
    }

    /// 1 つのセルなら動かずに確定するだけ。編集していなければ何もしない。
    #[test]
    fn ctrl_enter_on_one_cell_commits_in_place_and_does_nothing_without_editing() {
        let mut document = indexed_editable();
        assert_eq!(filled(&mut document), DocumentEffect::Stay);
        assert!(document.edits().is_empty());
        document.apply(Intent::Type('q'), normal());
        assert_eq!(filled(&mut document), DocumentEffect::Stay);
        assert_eq!(
            text_of(&document, RowId::Source(0), ColumnId::Source(0)),
            Some("q")
        );
        assert_eq!(
            document.selection().cursor(),
            CellPosition::new(0, 0),
            "動かない"
        );
    }

    /// 書けなかったら（読めなかった）欄を戻して、打った字を失わない。書く範囲はカーソルのある今の範囲（離れた範囲の
    /// 古いほうではない）。
    #[test]
    fn ctrl_enter_keeps_the_field_when_nothing_is_written_and_fills_the_active_range() {
        let mut document = indexed_editable();
        document.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        document.apply(Intent::Type('k'), normal());
        let DocumentEffect::ReadPasted { .. } = document.apply(Intent::FillSelection, normal())
        else {
            panic!("行を読ませる");
        };
        assert!(
            document.editing_cell().is_none(),
            "読んでいる間は欄を閉じる"
        );
        document.paste_unread();
        assert!(document.editing_cell().is_some(), "読めなければ欄を戻す");
        assert!(document.edits().is_empty());

        // 離れた範囲: 先に (0,0)〜(1,0)、次に Ctrl+クリックで (0,1)〜(1,1) を選んで打つと、書くのは後の範囲。
        let mut ranges = indexed_editable();
        ranges.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        ranges.apply(pointing(100, 58, SelectionMode::Add), normal());
        ranges.apply(Intent::Release, normal());
        ranges.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        assert!(ranges.ranges().is_multiple());
        assert_eq!(ranges.selection().cursor(), CellPosition::new(1, 1));
        ranges.apply(Intent::Type('z'), normal());
        filled(&mut ranges);
        assert_eq!(
            text_of(&ranges, RowId::Source(0), ColumnId::Source(1)),
            Some("z")
        );
        assert_eq!(
            text_of(&ranges, RowId::Source(1), ColumnId::Source(1)),
            Some("z")
        );
        assert_eq!(
            text_of(&ranges, RowId::Source(1), ColumnId::Source(0)),
            None
        );
    }

    /// 1 つの値を広い範囲に貼れば、範囲のすべてのセルになる（Excel と同じ・ADR 0029 の決定 1）。
    #[test]
    fn pasting_one_value_over_a_range_fills_it() {
        let mut document = indexed_editable();
        document.apply(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        document.apply(
            Intent::Move {
                step: CursorStep::Right,
                mode: SelectionMode::Extend,
            },
            normal(),
        );
        pasted(&mut document, "z\r\n");
        for (row, column) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            assert_eq!(
                text_of(&document, RowId::Source(row), ColumnId::Source(column)),
                Some("z")
            );
        }
        assert_eq!(
            text_of(&document, RowId::Source(2), ColumnId::Source(0)),
            None
        );
        document.apply(Intent::Undo, normal());
        assert!(document.edits().is_empty());
    }

    /// 索引を作っている間に今読める所より下へ届く貼り付け・上限を超える貼り付け・切り詰めた行への貼り付けは、何も書かずに
    /// 知らせる（ADR 0029 の決定 2・4）。空は何もしない。
    #[test]
    fn pastes_that_cannot_be_written_change_nothing() {
        let mut document = editable();
        document.apply(moving(CursorStep::Down), normal());
        document.apply(moving(CursorStep::Down), normal());
        assert_eq!(document.paste("a\r\nb\r\n"), PasteRequest::Done);
        assert!(document.edits().is_empty());
        text_at(
            &document.frame(normal(), palette()),
            "表の終わりを越えるかもしれないので、行を数え終えてから貼ってください（今は見えている所までしか数えていません）",
        );
        assert_eq!(document.paste(""), PasteRequest::Done);
        // 列全体を選んで 1 つの値を貼ると、200 万行を埋めることになる。
        let mut large = editable();
        large.report(JobReport::Finished(IndexSummary::new(2_000_000, None)));
        large.apply(Intent::SelectColumns, normal());
        assert_eq!(large.paste("z"), PasteRequest::Done);
        text_at(
            &large.frame(normal(), palette()),
            "貼り付けが大きすぎるので貼りませんでした（100 万セル・64 MiB まで）",
        );
        // 切り詰めたレコードにかかれば書かない。
        let mut cut = indexed_editable();
        let PasteRequest::Read { first_line, count } = cut.paste("a\tb\r\n") else {
            panic!("読ませるはず");
        };
        assert_eq!((first_line, count), (0, 1));
        cut.paste_rows(
            0,
            (&editable_rows()[..1], &[CutRecord::new(0, Some(1))]),
            normal(),
        );
        assert!(cut.edits().is_empty());
        // 編集中は字のまま欄に挿す（複数のセルでも）。
        let mut editing = editable();
        editing.apply(Intent::Edit(EditTarget::Cell), normal());
        assert_eq!(editing.paste("a\tb\r\n"), PasteRequest::Done);
        assert!(
            editing
                .editor()
                .is_some_and(|editor| editor.field().text() == "0012a\tb")
        );
    }

    /// ダブルクリックは、押したセルを編集の状態（元の値・カーソルは末尾）で直し始める。見出しの上では 1 度押したのと同じ
    /// （ADR 0026 の決定 1）。
    #[test]
    fn double_clicking_a_cell_edits_it_from_the_end() {
        let window = normal();
        let mut document = editable();
        let layout = document.layout(0, window.content_metrics());
        let body = document.bars(window).body();
        let inside = |row: usize, column: usize| {
            let rect = layout.cell_rect(row, column).unwrap();
            PixelPoint::new(
                body.origin().x() + rect.origin().x() + 3,
                body.origin().y() + rect.origin().y() + 3,
            )
        };
        // 2 行目の 2 列目（b2）を 1 度押して離し、2 度目。
        document.apply(pressing(inside(2, 1), SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(
            Intent::DoubleClick {
                at: inside(2, 1),
                count: ClickCount::Second,
            },
            window,
        );
        document.apply(Intent::Release, window);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        assert!(
            document
                .editor()
                .is_some_and(|editor| editor.field().text() == "b2")
        );
        typed(&mut document, "x");
        document.apply(Intent::Confirm, window);
        assert_eq!(
            edited(&document, 1, 1),
            Some(&CellValue::Text(String::from("b2x")))
        );
        // 列の番号の行（固定した上の行）のダブルクリックは、列を選ぶだけで直し始めない。
        document.apply(
            Intent::DoubleClick {
                at: inside(0, 0),
                count: ClickCount::Second,
            },
            window,
        );
        document.apply(Intent::Release, window);
        assert_eq!(document.editor(), None);
    }

    /// 窓の中の、上から `slot` 番目の行（上に固定した行から数える）の表示の列 `column` のセルの中の点。
    fn inside_cell(document: &Document, slot: usize, column: usize) -> PixelPoint {
        let window = normal();
        let layout = document.layout(0, window.content_metrics());
        let body = document.bars(window).body();
        // 真ん中（左右の端は、列の幅を変える境目）。
        let at = center(layout.cell_rect(slot, column).unwrap());
        PixelPoint::new(body.origin().x() + at.x(), body.origin().y() + at.y())
    }

    /// 見出しのセルを 1 度押して離し、2 度目を押して離す。
    fn double_click_header(document: &mut Document, slot: usize, column: usize) {
        let at = inside_cell(document, slot, column);
        document.apply(pressing(at, SelectionMode::Collapse), normal());
        document.apply(Intent::Release, normal());
        document.apply(
            Intent::DoubleClick {
                at,
                count: ClickCount::Second,
            },
            normal(),
        );
        document.apply(Intent::Release, normal());
    }

    fn field_text(document: &Document) -> Option<&str> {
        document.editor().map(|editor| editor.field().text())
    }

    /// 見出しのセルのダブルクリックは、その名前を欄にして直し始める（全部を選んであるので、打てば置き換わる）。Enter で
    /// 確定し、本体のカーソルは動かない。Ctrl+Z で戻る（EDIT-04・GitHub Issue #496）。
    #[test]
    fn double_clicking_a_header_cell_renames_the_column_and_undo_takes_it_back() {
        let mut document = headed();
        double_click_header(&mut document, 0, 1);
        assert_eq!(field_text(&document), Some("name"));
        assert_eq!(document.renaming(), Some((0, 1)));
        // 欄は見出しのセルの上（IME の候補の窓を置く所）。
        let area = document.composition_area(normal()).unwrap();
        let at = inside_cell(&document, 0, 1);
        assert!(area.origin().y() < at.y() && at.y() < area.origin().y() + area.size().height());
        let cursor = document.selection().cursor();
        typed(&mut document, "氏名");
        assert_eq!(field_text(&document), Some("氏名"));
        // 詳細ペインは、カーソルのセルのまま（見出しの欄の字を出さない）。
        assert_eq!(
            document.detail_content(&mut None),
            DetailContent::Value("a")
        );
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.editor(), None);
        assert_eq!(document.selection().cursor(), cursor);
        renamed_and_undone(&mut document);
    }

    /// 保存の後も、直した見出しの名前が画面と列の名前に残る（書き換えを空にするときに原本の見出しへ写す）。
    #[test]
    fn a_renamed_header_stays_on_screen_after_saving() {
        let mut document = headed();
        double_click_header(&mut document, 0, 1);
        typed(&mut document, "氏名");
        document.apply(Intent::Confirm, normal());
        let _reread = document.saved(document.edits().clone());
        assert!(document.edits().is_empty());
        assert_eq!(document.column_name(1).as_deref(), Some("氏名"));
        let header = document.header().first().unwrap();
        assert_eq!(header.cells().get(0), Some("id"));
        assert_eq!(header.cells().get(1), Some("氏名"));
    }

    /// `headed` の 2 列目の名前を「氏名」に直した後。Ctrl+Z で戻り、Ctrl+Y でやり直せる。
    fn renamed_and_undone(document: &mut Document) {
        assert_eq!(
            edited(document, 0, 1),
            Some(&CellValue::Text(String::from("氏名")))
        );
        assert_eq!(document.column_name(1).as_deref(), Some("氏名"));
        document.apply(Intent::Undo, normal());
        assert_eq!(edited(document, 0, 1), None);
        assert_eq!(document.column_name(1).as_deref(), Some("name"));
        document.apply(Intent::Redo, normal());
        assert_eq!(document.column_name(1).as_deref(), Some("氏名"));
    }

    /// 名前を直している間の Esc はやめる。Ctrl+Enter は確定するだけ（選んだ範囲には書かない）。
    #[test]
    fn renaming_cancels_with_escape_and_ctrl_enter_only_commits() {
        let mut document = headed();
        double_click_header(&mut document, 0, 0);
        typed(&mut document, "x");
        document.apply(Intent::Cancel, normal());
        assert_eq!(document.editor(), None);
        assert!(document.edits().is_empty());
        double_click_header(&mut document, 0, 0);
        typed(&mut document, "y");
        document.apply(Intent::FillSelection, normal());
        assert_eq!(document.editor(), None);
        assert!(!document.edits().is_empty());
        assert_eq!(document.column_name(0).as_deref(), Some("y"));
    }

    /// 名前を直している間：Tab と Shift+Tab は確定して隣の列の名前を続けて直す（端では確定するだけ）。
    /// 矢印は欄の中で動き、F6 は打つ先を変えない。
    #[test]
    fn tab_goes_on_to_rename_the_next_column() {
        let mut document = headed();
        double_click_header(&mut document, 0, 0);
        typed(&mut document, "番号");
        document.apply(Intent::Detail(DetailKey::SwitchTyping), normal());
        assert_eq!(
            document.editor().map(CellEditor::surface),
            Some(EditSurface::Cell)
        );
        document.apply(Intent::Advance(CursorStep::Right), normal());
        assert_eq!(document.renaming(), Some((0, 1)));
        assert_eq!(field_text(&document), Some("name"));
        // 左の矢印は欄の中（選択を畳んで頭へ）。確定しない。
        document.apply(
            Intent::Move {
                step: CursorStep::Left,
                mode: SelectionMode::Collapse,
            },
            normal(),
        );
        assert_eq!(document.renaming(), Some((0, 1)));
        // 右の端の列の Tab は確定するだけ。
        document.apply(Intent::Advance(CursorStep::Right), normal());
        assert_eq!(document.editor(), None);
        document.apply(Intent::Edit(EditTarget::Header), normal());
        document.apply(Intent::Advance(CursorStep::Left), normal());
        assert_eq!(document.editor(), None);
        assert_eq!(document.column_name(0).as_deref(), Some("番号"));
        assert_eq!(document.column_name(1).as_deref(), Some("name"));
    }

    /// パレット「列の名前を変える」は、カーソルの列の見出しを直し始める。見出しが 2 行なら下の行（ADR 0034）。
    /// ダブルクリックは押した行。
    #[test]
    fn the_palette_renames_the_bottom_header_row_of_the_cursor_column() {
        let (mut document, _) = two_header_rows();
        document.apply(plain_move(CursorStep::Right), normal());
        document.apply(Intent::Edit(EditTarget::Header), normal());
        assert_eq!(document.renaming(), Some((1, 1)));
        assert_eq!(field_text(&document), Some("円"));
        typed(&mut document, "ドル");
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.column_name(1).as_deref(), Some("n / ドル"));
        double_click_header(&mut document, 0, 1);
        assert_eq!(document.renaming(), Some((0, 1)));
        assert_eq!(field_text(&document), Some("n"));
        // 直している間にもう一度パレットから：確定して、カーソルの列の下の行を直し始める。
        typed(&mut document, "数");
        document.apply(Intent::Edit(EditTarget::Header), normal());
        assert_eq!(document.column_name(1).as_deref(), Some("数 / ドル"));
        assert_eq!(document.renaming(), Some((1, 1)));
    }

    /// 見出しの無い表と読み取り専用では、名前を直し始めずに知らせる。
    #[test]
    fn renaming_is_refused_without_a_header_or_when_read_only() {
        let mut document = editable();
        document.apply(Intent::Edit(EditTarget::Header), normal());
        assert_eq!(document.editor(), None);
        assert_eq!(document.notice, Some(Notice::NoHeaderToRename));
        double_click_header(&mut document, 0, 1);
        assert_eq!(document.editor(), None);
        assert_eq!(document.notice, Some(Notice::NoHeaderToRename));

        let mut locked = headed();
        locked.apply(Intent::ToggleReadOnly, normal());
        double_click_header(&mut locked, 0, 1);
        assert_eq!(locked.editor(), None);
        assert_eq!(
            locked.notice,
            Some(Notice::ReadOnly(ReadOnlyNotice::Refused))
        );
    }

    /// 見出しの名前を直している欄は、見出しのセルに描く（カーソルのセルは値のまま）。
    #[test]
    fn the_renaming_field_is_painted_in_the_header_cell() {
        let mut document = headed();
        double_click_header(&mut document, 0, 1);
        typed(&mut document, "新しい名前");
        let frame = document.frame(normal(), palette());
        let texts = shown_texts(&frame);
        assert!(texts.contains(&"新しい名前"));
        assert!(!texts.contains(&"name"));
        assert!(texts.contains(&"a"));
    }

    /// Ctrl+X の 2 段を、表 `editable_rows` の原本から行を読んで済ませ、クリップボードに置く文字列を返す。
    fn cut_text(document: &mut Document) -> String {
        let DocumentEffect::Copy { first_line, count } = document.apply(Intent::Cut, normal())
        else {
            panic!("切り取りは行を読ませるはず");
        };
        let rows: Vec<CellRow> = editable_rows()
            .into_iter()
            .skip(usize::try_from(first_line).unwrap())
            .take(usize::try_from(count).unwrap())
            .collect();
        String::from(document.copy_text(first_line, &rows, &[]).unwrap().as_str())
    }

    fn cell_text(document: &Document, row: u64, column: usize) -> Option<&str> {
        text_of(document, RowId::Source(row), ColumnId::Source(column))
    }

    /// 本体のセル（`body` 行・`column` 列）の下の辺のすぐ内側（範囲の枠の上）の点。
    fn bottom_edge(document: &Document, body: u64, column: usize) -> PixelPoint {
        let rect = document
            .shown_cell_rect(CellPosition::new(body, column), normal())
            .unwrap();
        PixelPoint::new(
            rect.origin().x() + rect.size().width() / 2,
            rect.origin().y() + rect.size().height() - 1,
        )
    }

    /// 本体のセルの真ん中の点。
    fn middle(document: &Document, body: u64, column: usize) -> PixelPoint {
        center(
            document
                .shown_cell_rect(CellPosition::new(body, column), normal())
                .unwrap(),
        )
    }

    /// `from` を押し（`mode`）、`to` まで動かして離す。
    fn dragged(
        document: &mut Document,
        (from, to): (PixelPoint, PixelPoint),
        mode: SelectionMode,
    ) -> DocumentEffect {
        document.apply(pressing(from, mode), normal());
        document.apply(Intent::Drag { at: pointer_of(to) }, normal());
        document.apply(Intent::Release, normal())
    }

    /// 枠のドラッグの後の 2 段（範囲の行を読んで渡し、落とした先に貼る）を、表 `editable_rows` の原本で済ませる。
    fn dropped(document: &mut Document, effect: DocumentEffect) {
        let DocumentEffect::Copy { first_line, count } = effect else {
            panic!("枠のドラッグは範囲の行を読ませるはず");
        };
        let lines = |first: u64, rows: u64| -> Vec<CellRow> {
            editable_rows()
                .into_iter()
                .skip(usize::try_from(first).unwrap())
                .take(usize::try_from(rows).unwrap())
                .collect()
        };
        // OS のクリップボードには置かない。
        assert!(
            document
                .copy_text(first_line, &lines(first_line, count), &[])
                .is_none()
        );
        if let Some(PasteRequest::Read {
            first_line: target,
            count: height,
        }) = document.take_drop()
        {
            document.paste_rows(target, (&lines(target, height), &[]), normal());
        }
        document.end_drop();
    }

    /// 選んだ範囲の枠の上では、カーソルが「動かす」形になる。枠を押してドラッグして離すと、値を落とした先へ動かし
    /// （元は空のセル）、落とした先を選ぶ。Ctrl+Z 1 回で戻る（EDIT-17・GitHub Issue #498）。
    #[test]
    fn dragging_the_frame_of_the_range_moves_its_values_as_one_step() {
        let mut document = indexed_editable();
        let edge = bottom_edge(&document, 0, 0);
        document.hover(Some(edge), normal());
        assert_eq!(document.pointer_shape(), PointerShape::Move);
        document.hover(Some(middle(&document, 0, 0)), normal());
        assert_eq!(document.pointer_shape(), PointerShape::Arrow);
        let to = middle(&document, 1, 1);
        let effect = dragged(&mut document, (edge, to), SelectionMode::Collapse);
        dropped(&mut document, effect);
        assert_eq!(cell_text(&document, 0, 0), Some(""));
        assert_eq!(cell_text(&document, 1, 1), Some("0012"));
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        assert_eq!(document.live_cut(), None);
        document.apply(Intent::Undo, normal());
        assert!(document.edits().is_empty());
    }

    /// Ctrl を押して枠をドラッグすると、値を写す（元は残る）。動かさずに離せば、ふつうの押しと同じ。
    #[test]
    fn dragging_the_frame_with_ctrl_copies_and_a_plain_click_on_it_selects() {
        let mut document = indexed_editable();
        document.apply(extending(CursorStep::Right), normal());
        let edge = bottom_edge(&document, 0, 1);
        let to = middle(&document, 1, 1);
        let effect = dragged(&mut document, (edge, to), SelectionMode::Add);
        dropped(&mut document, effect);
        // 掴んだのは 2 列目なので、範囲は 1 行下へ（左上は 2 行目の 1 列目）。
        assert_eq!(cell_text(&document, 1, 0), Some("0012"));
        assert_eq!(cell_text(&document, 1, 1), Some("東京"));
        assert_eq!(cell_text(&document, 0, 0), None);
        assert_eq!(cell_text(&document, 0, 1), None);
        // 動かさずに離す：押したセルを選ぶだけ。
        let click = bottom_edge(&document, 1, 1);
        document.apply(pressing(click, SelectionMode::Collapse), normal());
        let released = document.apply(Intent::Release, normal());
        assert_eq!(released, DocumentEffect::Stay);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        assert_eq!(
            document.selection().top_left(),
            document.selection().bottom_right()
        );
    }

    /// ドラッグの途中は、落とす先の範囲を枠で見せる（選択は変えない）。元の位置に落とせば何もしない。Esc はドラッグを
    /// やめる（カーソルの形も戻る）。
    #[test]
    fn the_drop_target_is_framed_and_escape_or_the_same_place_does_nothing() {
        let mut document = indexed_editable();
        let edge = bottom_edge(&document, 0, 0);
        let to = middle(&document, 1, 1);
        document.apply(pressing(edge, SelectionMode::Collapse), normal());
        document.apply(Intent::Drag { at: pointer_of(to) }, normal());
        let framed = document.drop_range(normal()).unwrap();
        assert_eq!(framed.top_left(), CellPosition::new(1, 1));
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        document.apply(
            Intent::Drag {
                at: pointer_of(edge),
            },
            normal(),
        );
        assert_eq!(
            document.apply(Intent::Release, normal()),
            DocumentEffect::Stay
        );
        document.apply(pressing(edge, SelectionMode::Collapse), normal());
        document.apply(Intent::Drag { at: pointer_of(to) }, normal());
        document.apply(Intent::Cancel, normal());
        assert_eq!(document.drop_range(normal()), None);
        document.hover(Some(to), normal());
        assert_eq!(document.pointer_shape(), PointerShape::Arrow);
        assert!(document.edits().is_empty());
    }

    /// ドラッグの途中で字を打って直し始めたら、離しても落とさない（範囲の値を欄に流し込まない・GitHub Issue #526）。
    #[test]
    fn typing_during_a_frame_drag_cancels_the_drop() {
        let mut document = indexed_editable();
        let edge = bottom_edge(&document, 0, 0);
        let to = middle(&document, 1, 1);
        document.apply(pressing(edge, SelectionMode::Collapse), normal());
        document.apply(Intent::Drag { at: pointer_of(to) }, normal());
        typed(&mut document, "x");
        assert_eq!(
            document.apply(Intent::Release, normal()),
            DocumentEffect::Stay
        );
        assert_eq!(document.take_drop(), None);
        assert_eq!(field_text(&document), Some("x"));
        assert!(document.edits().is_empty());
    }

    /// 貼れなかった（読めなかった）ら、範囲を落とす前に戻し、切り取りの枠を残さない。読み取り専用では枠を掴めない。
    #[test]
    fn a_refused_drop_restores_the_range_and_read_only_tables_have_no_frame_grip() {
        let mut document = indexed_editable();
        let edge = bottom_edge(&document, 0, 0);
        let to = middle(&document, 1, 1);
        let effect = dragged(&mut document, (edge, to), SelectionMode::Collapse);
        let DocumentEffect::Copy { first_line, .. } = effect else {
            panic!("枠のドラッグは範囲の行を読ませるはず");
        };
        let rows: Vec<CellRow> = editable_rows().into_iter().take(1).collect();
        assert!(document.copy_text(first_line, &rows, &[]).is_none());
        assert!(document.take_drop().is_some());
        document.paste_unread();
        document.end_drop();
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
        assert_eq!(document.live_cut(), None);
        assert!(document.edits().is_empty());
        document.apply(Intent::ToggleReadOnly, normal());
        document.hover(Some(edge), normal());
        assert_eq!(document.pointer_shape(), PointerShape::Arrow);
    }

    fn extending(step: CursorStep) -> Intent {
        Intent::Move {
            step,
            mode: SelectionMode::Extend,
        }
    }

    /// 切り取って同じ窓で貼ると、貼った後に元が空になり、1 手で戻る（ADR 0029 の決定 5）。切り取っただけでは元は残る。
    #[test]
    fn cutting_and_pasting_in_the_window_moves_the_values_in_one_step() {
        let mut document = indexed_editable();
        document.apply(extending(CursorStep::Right), normal());
        let text = cut_text(&mut document);
        assert_eq!(text, "0012\t東京\r\n");
        assert!(document.edits().is_empty());
        assert!(document.live_cut().is_some());
        text_at(
            &document.frame(normal(), palette()),
            "1 行 × 2 列を切り取りました（貼るまで元は残ります・Esc でやめる）",
        );
        document.apply(moving(CursorStep::Left), normal());
        document.apply(moving(CursorStep::Down), normal());
        document.apply(moving(CursorStep::Down), normal());
        pasted(&mut document, &text);
        assert_eq!(
            [cell_text(&document, 2, 0), cell_text(&document, 2, 1)],
            [Some("0012"), Some("東京")]
        );
        assert_eq!(
            [cell_text(&document, 0, 0), cell_text(&document, 0, 1)],
            [Some(""), Some("")]
        );
        assert!(document.live_cut().is_none());
        text_at(
            &document.frame(normal(), palette()),
            "1 行 × 2 列を移しました",
        );
        document.apply(Intent::Undo, normal());
        assert!(document.edits().is_empty());
    }

    /// 元と貼る先が重なれば、重なった所は貼った値になる（ADR 0029 の決定 5）。
    #[test]
    fn a_moved_range_that_overlaps_keeps_the_pasted_values() {
        let mut document = indexed_editable();
        document.apply(extending(CursorStep::Down), normal());
        let text = cut_text(&mut document);
        // 範囲を広げた後のカーソルは下の端（2 行目）。畳んで 1 つ下（2 行目）から貼る。
        document.apply(moving(CursorStep::Up), normal());
        document.apply(moving(CursorStep::Down), normal());
        pasted(&mut document, &text);
        assert_eq!(
            [
                cell_text(&document, 0, 0),
                cell_text(&document, 1, 0),
                cell_text(&document, 2, 0)
            ],
            [Some(""), Some("0012"), Some("b1")]
        );
    }

    /// Esc・直し始め・表を変える操作・ほかで置いた文字列では、貼っても元を消さない（ただのコピーとして貼る）。
    #[test]
    fn a_cut_that_was_dropped_pastes_as_a_copy() {
        let drops: [fn(&mut Document); 3] = [
            |document| {
                document.apply(Intent::Cancel, normal());
            },
            |document| {
                typed(document, "x");
                document.apply(Intent::Cancel, normal());
            },
            |document| {
                document.apply(Intent::InsertRows(RowPlace::End), normal());
            },
        ];
        for drop in drops {
            let mut document = indexed_editable();
            let text = cut_text(&mut document);
            drop(&mut document);
            assert!(document.live_cut().is_none());
            document.apply(moving(CursorStep::Top), normal());
            document.apply(moving(CursorStep::Down), normal());
            pasted(&mut document, &text);
            assert_eq!(cell_text(&document, 0, 0), None);
            assert_eq!(cell_text(&document, 1, 0), Some("0012"));
        }
        // ほかのアプリが置いた文字列（切り取りの文字列と違う）なら、枠があっても元を消さない。
        let mut document = indexed_editable();
        let _text = cut_text(&mut document);
        document.apply(moving(CursorStep::Down), normal());
        pasted(&mut document, "other\r\n");
        assert_eq!(cell_text(&document, 0, 0), None);
        assert_eq!(cell_text(&document, 1, 0), Some("other"));
    }

    /// 離れた範囲は切り取らずに知らせる（Excel と同じ）。
    #[test]
    fn many_ranges_are_not_cut() {
        let mut document = indexed_editable();
        document.others.push(document.selection);
        assert_eq!(document.apply(Intent::Cut, normal()), DocumentEffect::Stay);
        text_at(
            &document.frame(normal(), palette()),
            "離れた範囲は切り取れません（1 つの範囲を選んでください）",
        );
    }

    /// 列を足した後の切り取りは、元のセルを正しい列から読む。元が空になり、戻した後に隣の列の値を打っても書き換えが
    /// 残る（GitHub Issue #153 の 1）。
    #[test]
    fn cutting_after_a_column_insert_reads_the_right_source_column() {
        // 合成ルートと同じく、列を足し消しした後・貼った後・戻した後に見えている行を読み直す。
        let reread = |document: &mut Document| document.show(0, editable_rows());
        let mut document = indexed_editable();
        document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        reread(&mut document);
        document.apply(moving(CursorStep::Top), normal());
        document.apply(moving(CursorStep::Right), normal());
        document.apply(moving(CursorStep::Right), normal());
        // 表は [足した列, S0, S1]。S1 の 0 行目（東京）を切り取って 2 行目へ。
        let text = cut_text(&mut document);
        assert_eq!(text, "東京\r\n");
        document.apply(moving(CursorStep::Down), normal());
        document.apply(moving(CursorStep::Down), normal());
        pasted(&mut document, &text);
        assert_eq!(cell_text(&document, 0, 1), Some(""));
        assert_eq!(cell_text(&document, 2, 1), Some("東京"));
        document.apply(Intent::Undo, normal());
        reread(&mut document);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 2));
        typed(&mut document, "0012");
        document.apply(Intent::Confirm, normal());
        assert_eq!(cell_text(&document, 0, 1), Some("0012"));
        // S0（表示の 1 列目）も、切り取って貼れば元が空になる。
        let mut first = indexed_editable();
        first.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        reread(&mut first);
        first.apply(moving(CursorStep::Top), normal());
        first.apply(moving(CursorStep::Right), normal());
        let first_text = cut_text(&mut first);
        first.apply(moving(CursorStep::Down), normal());
        first.apply(moving(CursorStep::Down), normal());
        pasted(&mut first, &first_text);
        assert_eq!(
            [cell_text(&first, 0, 0), cell_text(&first, 2, 0)],
            [Some(""), Some("0012")]
        );
    }

    /// 表示だけの列の入れ替えの後に右の端を越えて貼っても、見えていた順に p q r と並ぶ（GitHub Issue #153 の 2）。
    #[test]
    fn pasting_past_the_right_edge_keeps_the_shown_column_order() {
        let mut document = indexed_editable();
        document.apply(Intent::SelectColumns, normal());
        document.apply(Intent::MoveColumns(ColumnShift::Right), normal());
        document.apply(moving(CursorStep::Top), normal());
        document.apply(moving(CursorStep::Left), normal());
        document.apply(moving(CursorStep::Left), normal());
        pasted(&mut document, "p\tq\tr\r\n");
        let added = document.changes().columns().column_at(2).unwrap();
        // 表示の順は S1・S0・足した列のまま。
        assert_eq!(document.order, vec![1, 0, 2]);
        assert_eq!(
            [
                text_of(&document, RowId::Source(0), ColumnId::Source(1)),
                text_of(&document, RowId::Source(0), ColumnId::Source(0)),
                text_of(&document, RowId::Source(0), added),
            ],
            [Some("p"), Some("q"), Some("r")]
        );
    }

    /// 行を足した貼り付けを戻すと、カーソルは貼った左上（GitHub Issue #153 の 4）。断った貼り付けは切り取りの枠を残す（5）。
    #[test]
    fn undo_returns_to_the_pasted_corner_and_a_refused_paste_keeps_the_cut() {
        let mut document = indexed_editable();
        document.apply(moving(CursorStep::Down), normal());
        pasted(&mut document, "a\r\nb\r\nc\r\nd\r\ne\r\n");
        document.apply(Intent::Undo, normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        let mut cut = editable();
        let _text = cut_text(&mut cut);
        cut.apply(moving(CursorStep::Down), normal());
        cut.apply(moving(CursorStep::Down), normal());
        // 索引を作り終えていないので、表の終わりを越える貼り付けは断る。枠は残る。
        assert_eq!(cut.paste("x\r\ny\r\n"), PasteRequest::Done);
        assert!(cut.live_cut().is_some());
    }

    /// 上限：行（コピーと同じ 10 万行）・列（16,384 列）・分ける前の区切りの数（GitHub Issue #153 の 3）。
    #[test]
    fn pastes_beyond_the_row_and_column_limits_are_refused_early() {
        let mut document = indexed_editable();
        let many_columns = "x\t".repeat(MAX_PASTE_COLUMNS);
        assert_eq!(document.paste(&many_columns), PasteRequest::Done);
        let mut tall = editable();
        tall.report(JobReport::Finished(IndexSummary::new(500_000, None)));
        tall.apply(Intent::SelectColumns, normal());
        assert_eq!(tall.paste("z"), PasteRequest::Done);
        let tabs = "\t".repeat(2_000_001);
        assert_eq!(document.paste(&tabs), PasteRequest::Done);
        text_at(
            &document.frame(normal(), palette()),
            "貼り付けが大きすぎるので貼りませんでした（100 万セル・64 MiB まで）",
        );
    }

    /// 原本の答えに背景の仕上げを適用して渡す、合成ルートの試験用代役。
    fn deliver_found(
        document: &mut Document,
        source: Option<(u64, usize)>,
        window: WindowView,
    ) -> DocumentEffect {
        let run = document.finding.as_ref().unwrap();
        let plan = document.find_completion(run);
        let source = source.and_then(|(record, column)| {
            document
                .rows
                .position_of(RowId::Source(record))
                .map(|line| (line, column))
        });
        let ControlFlow::Continue(found) = plan.finish(run.scope(), source, &mut || false) else {
            panic!("unexpected cancellation");
        };
        document.found(found, window)
    }

    /// 裏の検索の 1 回分を、表 `editable_rows` の原本で済ませる（合成ルートと app の `FindFold` の代わり）。
    fn finish_finding(document: &mut Document, first: DocumentEffect) -> DocumentEffect {
        let mut effect = first;
        while effect == DocumentEffect::Find {
            let (scope, pass, _completion) = document.take_find_pass().unwrap();
            let found = scan_pass(document, &scope, pass);
            effect = deliver_found(document, found, normal());
        }
        effect
    }

    /// 1 回分 `pass` の範囲のレコードを順に照らす（前へは最初、後ろへは最後の当たり）。
    fn scan_pass(document: &Document, scope: &FindScope, pass: FindPass) -> Option<(u64, usize)> {
        let rows = editable_rows();
        let end = pass
            .first()
            .saturating_add(pass.count())
            .min(u64::try_from(rows.len()).unwrap());
        let hits = (pass.first()..end)
            .filter(|&record| document.rows.position_of(RowId::Source(record)).is_some())
            .filter_map(|record| {
                let cells = rows[usize::try_from(record).unwrap()].to_strings();
                record_hit(scope, pass.bound(), record, &cells).map(|column| (record, column))
            });
        match pass.bound() {
            FindBound::After(_) => hits.min(),
            FindBound::Before(_) => hits.max(),
        }
    }

    /// レコード `record`（セル `cells`）で、境 `bound` の内側で当たる列。
    fn record_hit(
        scope: &FindScope,
        bound: FindBound,
        record: u64,
        cells: &[String],
    ) -> Option<usize> {
        let row = RowId::Source(record);
        let source = |index: usize| cells.get(index).cloned();
        let width = scope.width();
        match bound {
            FindBound::After(after) => {
                let from = after
                    .filter(|&(at, _)| at == record)
                    .map_or(0, |(_, column)| column + 1);
                scope.first_in_row(row, from..width, source)
            }
            FindBound::Before(before) => {
                let to = before
                    .filter(|&(at, _)| at == record)
                    .map_or(width, |(_, column)| column);
                scope.last_in_row(row, 0..to, source)
            }
        }
    }

    fn finding(document: &mut Document, text: &str, forward: bool) {
        let query = FindQuery::new(text, FindOptions::standard());
        let effect = document.find(query, forward);
        finish_finding(document, effect);
    }

    fn again(document: &mut Document, forward: bool) {
        let effect = document.apply(Intent::FindAgain { forward }, normal());
        finish_finding(document, effect);
    }

    /// 書き換えたセルは、左の端に済んだの色（緑）の縦の帯が付く。書き換えていなければ無い（GitHub Issue #323・#331）。
    #[test]
    fn edited_cells_get_a_small_mark() {
        let mut document = indexed_editable();
        let marks = |shown: &Document| {
            let frame = shown.frame(normal(), palette());
            frame
                .commands()
                .iter()
                .filter(|command| match command {
                    DrawCommand::Fill { rect, color } => {
                        *color == palette().success()
                            && rect.size().width() == 3
                            && rect.size().height() > 3
                    }
                    DrawCommand::Text { .. }
                    | DrawCommand::Line { .. }
                    | DrawCommand::TextSpan { .. } => false,
                })
                .count()
        };
        assert_eq!(marks(&document), 0);
        typed(&mut document, "edited");
        document.apply(Intent::Confirm, normal());
        assert_eq!(marks(&document), 1);
    }

    /// 列の数が見出しと違う行にカーソルがあれば、詳細ペインの見出しにそう出す（GitHub Issue #317）。
    #[test]
    fn the_detail_pane_says_when_a_row_has_another_number_of_cells() {
        let rows = table(&[&["id", "name"], &["1", "a"], &["2", "b", "extra"]]);
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(0)),
            rows,
        ));
        let says = |frame: &Frame| {
            frame.commands().iter().any(|command| match command {
                DrawCommand::Text { text, .. } => text.contains(
                    "3 行目（3 列・見出しは 2 列 · Ctrl+Shift+P「余計なセル」で消せます）",
                ),
                DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => false,
            })
        };
        document.detail = DetailPane::Open;
        assert!(!says(&document.frame(normal(), palette())));
        document.apply(moving(CursorStep::Down), normal());
        assert!(says(&document.frame(normal(), palette())));
    }

    /// 見つけたセルが表に重なった面（開いている検索の箱）の下に入るなら、面の下へ出るまで表を送る。面と横に重ならない
    /// 列は送らない。表の先頭で送れなければ知らせる（GitHub Issue #286）。
    #[test]
    fn a_found_cell_is_not_left_under_the_cover() {
        let mut document = tall();
        let window = normal();
        let page = document.page_rows(window);
        let body = document.bars(window).body();
        let row = document.layout(0, window.content_metrics()).row_height();
        let rows_top = body.origin().y() + row * document.fixed_rows();
        // 面は窓の全幅で、本体の上の 3 行を覆う（3 行目の途中まで）。
        let cover = PixelRect::new(
            PixelPoint::new(0, 0),
            PixelSize::new(window.size().width(), rows_top + row * 2 + 1),
        );
        document.set_cover(Some(cover));
        assert_eq!(document.covered_rows(0, window), (3, 0));
        let looking = |shown: &mut Document, record: u64| {
            let query = FindQuery::new("x", FindOptions::standard());
            assert_eq!(shown.find(query, true), DocumentEffect::Find);
            deliver_found(shown, Some((record, 0)), window)
        };
        // 表示の先頭を 40 に。本体の 41 行目（レコード 42）は面の下に入るので、面のすぐ下へ。
        document.show(41, cell_rows(&vec![vec![String::from("x")]; 20]));
        assert_eq!(document.view().first_body(), 40);
        assert_eq!(
            looking(&mut document, 42),
            DocumentEffect::Read { first_body: 38 }
        );
        assert!(!document.cover_hides_cursor(window));
        // 面の下でない行は動かさない。
        assert_eq!(looking(&mut document, 45), DocumentEffect::Stay);
        assert!(page > 4);
        // 表の先頭の行は送れないので、面の下に残ると分かる。
        document.show(1, cell_rows(&vec![vec![String::from("x")]; 20]));
        assert_eq!(looking(&mut document, 2), DocumentEffect::Stay);
        assert!(document.cover_hides_cursor(window));
    }

    /// 箱を開いたとき、カーソルのセルが箱の下にあれば箱の外へ送る。箱の下でなければ動かさない（GitHub Issue #300）。
    #[test]
    fn opening_the_cover_reveals_the_cursor() {
        let mut document = tall();
        let window = normal();
        let body = document.bars(window).body();
        let row = document.layout(0, window.content_metrics()).row_height();
        let rows_top = body.origin().y() + row * document.fixed_rows();
        document.show(41, cell_rows(&vec![vec![String::from("x")]; 20]));
        document.select(CellPosition::new(41, 0), SelectionMode::Collapse);
        assert_eq!(document.reveal_cursor(window), DocumentEffect::Stay);
        document.set_cover(Some(PixelRect::new(
            PixelPoint::new(0, 0),
            PixelSize::new(window.size().width(), rows_top + row * 2 + 1),
        )));
        // 本体の 41 行目は先頭 40 から 2 行目で、上の 3 行の下。箱のすぐ下へ。
        assert_eq!(
            document.reveal_cursor(window),
            DocumentEffect::Read { first_body: 38 }
        );
        document.select(CellPosition::new(45, 0), SelectionMode::Collapse);
        assert_eq!(document.reveal_cursor(window), DocumentEffect::Stay);
    }

    /// 面と横に重ならない列は覆われず、面が無ければ覆われない（GitHub Issue #286）。
    #[test]
    fn only_columns_beside_the_cover_are_covered() {
        let mut document = tall();
        let window = normal();
        document.set_cover(Some(PixelRect::new(
            PixelPoint::new(window.size().width() - 1, 0),
            PixelSize::new(1, window.size().height()),
        )));
        assert_eq!(document.covered_rows(0, window), (0, 0));
        // 下に寄せた面は、本体の下の行を覆う。その行の当たりは面の上へ出す。
        let body = document.bars(window).body();
        let row = document.layout(0, window.content_metrics()).row_height();
        let bottom = body.origin().y() + body.size().height();
        document.set_cover(Some(PixelRect::new(
            PixelPoint::new(0, bottom - row * 2),
            PixelSize::new(window.size().width(), row * 2),
        )));
        assert_eq!(document.covered_rows(0, window), (0, 2));
        let page = document.page_rows(window);
        let query = FindQuery::new("x", FindOptions::standard());
        assert_eq!(document.find(query, true), DocumentEffect::Find);
        // 本体の page - 1 行目（面の下）は、面の上の端の行へ。
        assert_eq!(
            deliver_found(&mut document, Some((page, 0)), window),
            DocumentEffect::Read { first_body: 2 }
        );
        // 表の末尾の行は上へ送れないので、下の面の下に残ると分かる。
        assert_eq!(
            document.find(FindQuery::new("x", FindOptions::standard()), true),
            DocumentEffect::Find
        );
        let _effect = deliver_found(&mut document, Some((99, 0)), window);
        assert_eq!(document.selection().cursor(), CellPosition::new(98, 0));
        assert!(document.cover_hides_cursor(window));
        // 面が無ければ今までどおり。
        document.set_cover(None);
        assert_eq!(document.covered_rows(0, window), (0, 0));
    }

    #[test]
    fn projected_added_rows_find_and_replace_only_visible_hits() {
        let mut document = headed();
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        let added = document.rows.insert(1, 4096);
        for index in [0_usize, 4092, 4095] {
            document.edits.set(
                added[index],
                ColumnId::Source(0),
                CellValue::Text(String::from("hit")),
            );
        }
        let view = crate::query_results::QueryResults::new(
            String::from(":sort 1 num desc"),
            (1_u64..=4096_u64).rev().filter(|at| at % 2 == 1).collect(),
            0,
            None,
        );
        document.project(Some(view));
        let query = FindQuery::new("hit", FindOptions::standard());
        assert_eq!(document.find(query.clone(), true), DocumentEffect::Find);
        let (scope, _, finish) = document.take_find_pass().unwrap();
        let ControlFlow::Continue(found) = finish.finish(&scope, None, &mut || false) else {
            panic!("unexpected cancellation");
        };
        assert_eq!(found.cell(), Some((2, 0)));
        assert_eq!(document.replace_all(query, "new"), DocumentEffect::Replace);
        let (replace_scope, replacement, count) = document.take_replace_pass().unwrap();
        let ControlFlow::Continue(prepared) = count.finish(
            (&replace_scope, &replacement),
            ((Vec::new(), 0), false),
            &mut || false,
        ) else {
            panic!("unexpected cancellation");
        };
        let ReplacementOutcome::Ready { changes, .. } = prepared.into_outcome() else {
            panic!("expected visible changes");
        };
        assert_eq!(changes.len(), 2);
        assert_eq!(changes[0].0.row(), added[0]);
        assert_eq!(changes[1].0.row(), added[4092]);
    }

    #[test]
    fn projected_problem_pass_keeps_its_positions_when_the_view_changes() {
        let mut document = headed();
        let size = 100_000_u64;
        document.report(JobReport::Finished(IndexSummary::new(size + 1, None)));
        let view = crate::query_results::QueryResults::new(
            String::from(":sort 1 num desc"),
            (1..=size).rev().collect(),
            0,
            None,
        );
        document.project(Some(view));
        assert_eq!(document.find_ragged(true), DocumentEffect::Find);
        let (scope, _, _) = document.take_find_pass().unwrap();
        assert_eq!(scope.projected_line(RowId::Source(size)), Some(1));
        drop(scope);
        assert_eq!(
            deliver_found(&mut document, None, normal()),
            DocumentEffect::Find
        );
        let (wrapped, _, _) = document.take_find_pass().unwrap();
        document.project(None);
        assert_eq!(wrapped.projected_line(RowId::Source(1)), Some(size));
        assert_eq!(wrapped.projected_line(RowId::Source(0)), Some(0));
        assert!(!document.projected());
    }

    /// 列の数が見出しと違う次の行へは、検索と同じ裏の仕事を始める。見出しが無ければ比べられないと知らせる。前に探した値の
    /// 問いは変えない。見つからなければ壊れた行が無いと言う（GitHub Issue #338）。
    #[test]
    fn the_next_ragged_row_is_searched_like_a_find() {
        let mut document = tall();
        assert_eq!(document.find_ragged(true), DocumentEffect::Find);
        let (scope, _, _completion) = document.take_find_pass().unwrap();
        assert_eq!(scope.expected_cells(), Some(2));
        assert_eq!(document.find_query(), None);
        // 一周して無ければ「ありません」。
        let mut effect = deliver_found(&mut document, None, normal());
        while effect == DocumentEffect::Find {
            effect = deliver_found(&mut document, None, normal());
        }
        assert_eq!(
            document.replace_guide().as_deref(),
            Some("列の数が違う行は見つかりませんでした")
        );
        // 見出しが無ければ比べられない。
        let mut plain = indexed_editable();
        assert_eq!(plain.find_ragged(true), DocumentEffect::Stay);
        assert_eq!(
            plain.replace_guide().as_deref(),
            Some("見出しの列の数が分かりません")
        );
    }

    /// 次を探し、F3 で続け、表の終わりから頭へ回って知らせる。前へも探せる（ADR 0030 の決定 1）。
    #[test]
    fn finding_moves_to_the_next_match_and_wraps_around() {
        let mut document = indexed_editable();
        finding(&mut document, "B", true);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        again(&mut document, true);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        again(&mut document, true);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        text_at(
            &document.frame(normal(), palette()),
            "表の端まで探して、反対の端から続けて見つけました",
        );
        again(&mut document, false);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        finding(&mut document, "zzz", true);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        text_at(&document.frame(normal(), palette()), "見つかりませんでした");
    }

    /// 書き換えた値で探し、元の値では見つからない。足した行の中も探す（ADR 0030 の決定 2）。
    #[test]
    fn finding_uses_edited_values_and_added_rows() {
        let mut document = indexed_editable();
        document.apply(moving(CursorStep::Down), normal());
        document.apply(moving(CursorStep::Down), normal());
        typed(&mut document, "edited");
        document.apply(Intent::Confirm, normal());
        document.apply(moving(CursorStep::Top), normal());
        finding(&mut document, "c1", true);
        text_at(&document.frame(normal(), palette()), "見つかりませんでした");
        finding(&mut document, "EDIT", true);
        assert_eq!(document.selection().cursor(), CellPosition::new(2, 0));
        document.apply(Intent::InsertRows(RowPlace::End), normal());
        // 合成ルートは足した行を含めて読み直す（足した行はセルの無い行）。
        let mut shown = editable_rows();
        shown.push(CellRow::empty());
        document.show(0, shown.clone());
        typed(&mut document, "tail");
        document.apply(Intent::Confirm, normal());
        document.apply(moving(CursorStep::Top), normal());
        finding(&mut document, "tai", true);
        assert_eq!(document.selection().cursor(), CellPosition::new(3, 0));
        // 前へ探しても、足した行から原本の行へ戻れる。
        finding(&mut document, "0012", false);
        assert_eq!(document.selection().cursor(), CellPosition::new(0, 0));
    }

    /// F3 はまだ探していなければ知らせ、探している間の Esc は止める。
    #[test]
    fn find_again_needs_a_query_and_escape_stops_a_search() {
        let mut document = indexed_editable();
        assert_eq!(
            document.apply(Intent::FindAgain { forward: true }, normal()),
            DocumentEffect::Stay
        );
        text_at(
            &document.frame(normal(), palette()),
            "続けて探すものがありません（Ctrl+F で探す）",
        );
        let query = FindQuery::new("b", FindOptions::standard());
        assert_eq!(document.find(query, true), DocumentEffect::Find);
        assert!(document.take_find_pass().is_some());
        assert_eq!(
            document.apply(Intent::Cancel, normal()),
            DocumentEffect::StopFinding
        );
        document.find_stopped(false);
        text_at(&document.frame(normal(), palette()), "探すのをやめました");
    }

    /// 合成ルートの裏の数えの代わり：原本の行を並びの順に照らして、置き換える書き換えを集める。
    fn counted_replacements(document: &mut Document) -> PreparedReplacement {
        let (scope, replacement, completion) = document.take_replace_pass().unwrap();
        assert!(document.take_replace_pass().is_none(), "1 度だけ渡す");
        let changes = editable_rows()
            .iter()
            .zip(0_u64..)
            .filter(|&(_, record)| document.rows.position_of(RowId::Source(record)).is_some())
            .flat_map(|(cells, record)| {
                let source = |index: usize| cells.get(index).map(String::from);
                (0..scope.width())
                    .filter_map(|display| {
                        scope.replaced_cell((RowId::Source(record), display), &source, &replacement)
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let ControlFlow::Continue(prepared) =
            completion.finish((&scope, &replacement), ((changes, 0), false), &mut || false)
        else {
            panic!("unexpected cancellation");
        };
        prepared
    }

    #[test]
    fn large_replace_pass_keeps_the_initial_edit_and_leaves_no_second_request() {
        let mut document = indexed_editable();
        let row = RowId::Source(1);
        let column = ColumnId::Source(0);
        document
            .edits
            .set(row, column, CellValue::Text("x".repeat(8 << 20)));
        let query = FindQuery::new("x", FindOptions::standard());
        let replacement = "y".repeat(1 << 20);
        assert_eq!(
            document.replace_all(query, &replacement),
            DocumentEffect::Replace
        );
        let (scope, text, _) = document.take_replace_pass().unwrap();
        assert!(document.take_replace_pass().is_none());
        assert_eq!(text, replacement);
        document
            .edits
            .set(row, column, CellValue::Text(String::from("changed")));
        assert_eq!(scope.first_in_row(row, 0..1, |_| None), Some(0));
        document.replace_stopped(false);
        assert!(document.replacing.is_none());
    }

    #[test]
    fn a_replace_completion_from_before_structural_save_is_discarded() {
        let mut document = indexed_editable();
        document.replace_all(FindQuery::new("1", FindOptions::standard()), "old");
        let old = counted_replacements(&mut document);
        document.apply(Intent::InsertRows(RowPlace::Above), normal());
        document.begin_saving();
        document.saved(document.edits().clone());
        document.replace_counted(old);
        assert!(
            document.replace_detail().is_empty(),
            "old replacements must not be offered against new source identities"
        );
        assert!(document.replacing.is_none());
        assert_eq!(
            document.notice,
            Some(Notice::Replace(ReplaceNotice::Changed))
        );
        document.apply(Intent::Confirm, normal());
        assert!(document.edits().is_empty());
    }

    #[test]
    fn a_find_completion_from_before_structural_save_is_discarded() {
        let mut document = indexed_editable();
        document.find(FindQuery::new("b", FindOptions::standard()), true);
        let (scope, _pass, completion) = document.take_find_pass().unwrap();
        let ControlFlow::Continue(old) = completion.finish(&scope, Some((1, 0)), &mut || false)
        else {
            panic!("unexpected cancellation");
        };
        document.apply(Intent::InsertRows(RowPlace::Above), normal());
        document.begin_saving();
        document.saved(document.edits().clone());
        let cursor = document.selection().cursor();
        document.found(old, normal());
        assert_eq!(
            document.selection().cursor(),
            cursor,
            "the old display position must not select a different saved row"
        );
    }

    #[test]
    fn an_old_find_completion_cannot_consume_a_new_request_at_the_same_revision() {
        let mut document = indexed_editable();
        document.find(FindQuery::new("b", FindOptions::standard()), true);
        let (scope, _pass, completion) = document.take_find_pass().unwrap();
        let ControlFlow::Continue(old) = completion.finish(&scope, Some((1, 0)), &mut || false)
        else {
            panic!("unexpected cancellation");
        };
        document.find(FindQuery::new("c", FindOptions::standard()), true);
        let stamp = document.finding.as_ref().unwrap().stamp();
        let before = document.selection().cursor();
        assert_eq!(document.found(old, normal()), DocumentEffect::Stay);
        assert_eq!(document.selection().cursor(), before);
        assert_eq!(document.finding.as_ref().unwrap().stamp(), stamp);
        assert_eq!(
            finish_finding(&mut document, DocumentEffect::Find),
            DocumentEffect::Stay
        );
        assert_eq!(document.selection().cursor(), CellPosition::new(2, 0));
    }

    #[test]
    fn an_old_replace_completion_cannot_consume_a_new_request_at_the_same_revision() {
        let mut document = indexed_editable();
        document.replace_all(FindQuery::new("1", FindOptions::standard()), "old");
        let old = counted_replacements(&mut document);
        document.replace_all(FindQuery::new("b", FindOptions::standard()), "new");
        let stamp = document.replacing.as_ref().unwrap().stamp();
        document.replace_counted(old);
        assert_eq!(document.replacing.as_ref().unwrap().stamp(), stamp);
        assert!(document.replace_detail().is_empty());
        let current = counted_replacements(&mut document);
        document.replace_counted(current);
        document.apply(Intent::Confirm, normal());
        assert_eq!(cell_text(&document, 1, 0), Some("new1"));
        assert_eq!(cell_text(&document, 0, 0), None);
    }

    fn replacing_all(document: &mut Document, text: &str, replacement: &str) {
        let query = FindQuery::new(text, FindOptions::standard());
        assert_eq!(
            document.replace_all(query, replacement),
            DocumentEffect::Replace
        );
        let changes = counted_replacements(document);
        document.replace_counted(changes);
    }

    /// 全部の置換は件数を見せてから Enter で 1 手の束として書き、Ctrl+Z 1 回ですべて戻る（ADR 0030 の決定 6・強制）。
    #[test]
    fn replacing_all_shows_the_count_first_and_undoes_in_one_step() {
        let mut document = indexed_editable();
        replacing_all(&mut document, "1", "#");
        text_at(
            &document.frame(normal(), palette()),
            "3 セルを置き換えます（Enter で置き換える・Esc でやめる）",
        );
        assert_eq!(cell_text(&document, 0, 0), None, "数えただけでは書かない");
        assert_eq!(
            document.apply(Intent::Confirm, normal()),
            DocumentEffect::Stay
        );
        assert_eq!(cell_text(&document, 0, 0), Some("00#2"));
        assert_eq!(cell_text(&document, 1, 0), Some("b#"));
        assert_eq!(cell_text(&document, 2, 0), Some("c#"));
        text_at(
            &document.frame(normal(), palette()),
            "3 セルを置き換えました（Ctrl+Z で戻す）",
        );
        document.apply(Intent::Undo, normal());
        for (row, column) in [(0, 0), (1, 0), (2, 0)] {
            assert_eq!(cell_text(&document, row, column), None);
        }
        document.apply(Intent::Redo, normal());
        assert_eq!(cell_text(&document, 1, 0), Some("b#"));
    }

    /// 見つからない・置き換えなかったことは、欄の中でその場に、絞り込む条件のうちオンのものを添えて言う。パレットを開き
    /// 直せば古い知らせは消える（GitHub Issue #291）。
    #[test]
    fn nothing_found_is_said_in_place_with_the_narrowing_conditions() {
        let mut document = indexed_editable();
        finding(&mut document, "zzz", true);
        assert_eq!(document.replace_guide().as_deref(), Some("見つかりません"));
        let strict = FindOptions::standard().toggled_case().toggled_whole_cell();
        let effect = document.find(FindQuery::new("B1", strict), true);
        finish_finding(&mut document, effect);
        assert_eq!(
            document.replace_guide().as_deref(),
            Some("見つかりません（オン: 大小を区別・セル全体）")
        );
        document.end_replace_note();
        assert_eq!(document.replace_guide(), None);
        text_at(&document.frame(normal(), palette()), "F1");
    }

    /// 表示言語を替えると、状態の行の右の案内・押せる範囲・行へ飛ぶ段と検索の知らせ・窓の名前が、その言語の文言になる
    /// （GitHub Issue #794）。
    #[test]
    fn the_table_wording_follows_the_display_language() {
        let mut document = indexed_editable();
        document.set_language(Language::English);
        let hint = "F1 · Ctrl+Shift+P for all commands";
        assert_eq!(document.right_status(), hint);
        // 押せる範囲は、描いた英語の文言の幅で決まる（日本語の文言の幅ではない）。
        let wide = view(1000, 300, WindowPlacement::Normal);
        let frame = document.frame(wide, palette());
        let (_, clip) = text_at(&frame, hint);
        let (left, top) = (clip.origin().x(), clip.origin().y());
        assert!(document.palette_hint_hit(PixelPoint::new(left + 1, top + 1), wide));
        assert!(!document.palette_hint_hit(PixelPoint::new(left - 1, top + 1), wide));
        text_at(&frame, "≡ Menu");
        assert_eq!(
            document.go_to_note("").map(|note| note.0).as_deref(),
            Some("Rows 1–3 · Columns 1–2")
        );
        let strict = FindOptions::standard().toggled_case().toggled_whole_cell();
        let effect = document.find(FindQuery::new("B1", strict), true);
        finish_finding(&mut document, effect);
        assert_eq!(
            document.replace_guide().as_deref(),
            Some("Not found (on: match case, whole cell)")
        );
        document.set_language(Language::SimplifiedChinese);
        assert_eq!(
            document.replace_guide().as_deref(),
            Some("未找到（已开启：区分大小写、整个单元格）")
        );
        document.apply(Intent::ToggleReadOnly, normal());
        assert!(document.window_name().contains("（只读）"));
    }

    /// 行へ飛ぶ段は、打つ前に表の行と列の範囲と書き方を、範囲の外の番号にはどこまでかを言う（GitHub Issue #307）。
    #[test]
    fn going_to_says_the_range_and_numbers_outside_it() {
        let document = indexed_editable();
        assert_eq!(
            document.go_to_note(""),
            Some((String::from("1〜3 行 · 1〜2 列"), NoteTone::Prompt))
        );
        assert_eq!(document.go_to_note("2"), None);
        assert_eq!(document.go_to_note("2,2"), None);
        assert_eq!(document.go_to_note("abc"), None);
        assert_eq!(
            document.go_to_note("4").map(|note| note.1),
            Some(NoteTone::Problem)
        );
        assert_eq!(
            document.go_to_note("1,3"),
            Some((
                String::from("2 列までです（Enter で右端の列へ）"),
                NoteTone::Problem
            ))
        );
        assert_eq!(
            editable().go_to_note("").map(|note| note.0),
            Some(String::from("行の数を数えています · 1〜2 列"))
        );
    }

    /// 欄の知らせの種類：数えている間と確かめは強調、置き換えたは緑、見つからない・置き換えなかったは赤（GitHub Issue #305）。
    #[test]
    fn the_guide_tone_tells_prompts_results_and_problems_apart() {
        let mut document = indexed_editable();
        assert_eq!(document.replace_guide_tone(), NoteTone::Prompt);
        replacing_all(&mut document, "1", "#");
        assert_eq!(document.replace_guide_tone(), NoteTone::Prompt);
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.replace_guide_tone(), NoteTone::Done);
        finding(&mut document, "zzz", true);
        assert_eq!(document.replace_guide_tone(), NoteTone::Problem);
    }

    #[test]
    fn replacement_details_follow_language_before_and_after_delivery() {
        let mut document = indexed_editable();
        let query = FindQuery::new("1", FindOptions::standard());
        assert_eq!(document.replace_all(query, "#"), DocumentEffect::Replace);
        let prepared = counted_replacements(&mut document);
        document.set_language(Language::English);
        document.replace_counted(prepared);
        let english = document.replace_detail().to_vec();
        assert_eq!(
            english,
            vec![(
                String::from("Cells only partly changed: 3, e.g. “0012”→“00#2”"),
                true
            )]
        );
        for language in Language::ALL {
            document.set_language(language);
            let detail = &document.replace_detail()[0].0;
            assert!(detail.contains("0012") && detail.contains("00#2"));
            assert!(document.replace_detail()[0].1);
        }
        document.set_language(Language::English);
        assert_eq!(document.replace_detail(), english);
        assert!(document.take_replace_pass().is_none());
        assert_eq!(cell_text(&document, 0, 0), None);
        document.apply(Intent::Confirm, normal());
        assert_eq!(cell_text(&document, 0, 0), Some("00#2"));
    }

    /// 件数を見せている間は、何が何に変わるかの内訳と、部分一致の注意を出す。置き換えれば消える（GitHub Issue #289）。
    #[test]
    fn replacing_transformed_value_shows_effect_and_restores_original_on_undo() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut doc = indexed_editable();
        let rule = ColumnTransform {
            column: ColumnId::Source(0),
            header: None,
            rule: Transform::Upper,
        };
        doc.history.record_transform(rule, &mut doc.edits);
        replacing_all(&mut doc, "b1", "xyz");
        let lines = doc.replace_detail();
        assert!(
            lines
                .iter()
                .any(|(line, _)| line.contains("B1") && line.contains("XYZ")),
            "{lines:?}"
        );
        doc.apply(Intent::Confirm, normal());
        assert_eq!(cell_text(&doc, 1, 0), Some("xyz"));
        doc.apply(Intent::Undo, normal());
        assert_eq!(cell_text(&doc, 1, 0), None);
        doc.apply(Intent::Undo, normal());
        assert!(!doc.has_unsaved());
    }

    #[test]
    fn replacing_all_with_identical_text_does_not_multiply_column_transform() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut doc = indexed_editable();
        let pattern = FindQuery::new("b", FindOptions::standard());
        let rule = ColumnTransform {
            column: ColumnId::Source(0),
            header: None,
            rule: Transform::Replace((pattern, String::from("bb")).into()),
        };
        doc.history.record_transform(rule, &mut doc.edits);
        replacing_all(&mut doc, "1", "1");
        assert!(doc.replace_detail().is_empty());
        doc.apply(Intent::Undo, normal());
        assert!(!doc.has_unsaved());
    }

    #[test]
    fn replacing_all_shows_what_changes_into_what() {
        let mut document = indexed_editable();
        assert!(document.replace_detail().is_empty());
        replacing_all(&mut document, "1", "#");
        let detail = document.replace_detail();
        // 1 を # に：どのセルも一部だけ変わる（0012・b1・c1）。
        assert_eq!(
            detail,
            vec![(
                String::from("一部だけ変わる 3 セル: “0012”→“00#2” など"),
                true
            )]
        );
        document.apply(Intent::Confirm, normal());
        assert!(document.replace_detail().is_empty());
    }

    /// 置換の欄が開いている間に数えている（GitHub Issue #189）：案内の 1 行に進み具合を出し、Enter は何もせず、Esc は
    /// 数えをやめ、ほかの意図（欄に打つ）は数えをやめて欄が受け取る。全部の置換が無ければ確かめの意図は無い。
    #[test]
    fn counting_inside_the_open_field_waits_for_the_count() {
        let mut document = indexed_editable();
        let query = FindQuery::new("1", FindOptions::standard());
        assert_eq!(
            document.replace_prompt_intent(Intent::Confirm),
            None,
            "置換が無い"
        );
        assert_eq!(
            document.replace_all(query.clone(), "#"),
            DocumentEffect::Replace
        );
        assert_eq!(
            document.replace_guide().as_deref(),
            Some("置き換えるセルを数えています… · Esc やめる")
        );
        for (intent, answer) in [
            (Intent::Confirm, (DocumentEffect::Stay, true)),
            // 表を眺めても数えはやめない。
            (
                Intent::Scroll(Scroll::Down { rows: 1 }),
                (DocumentEffect::Stay, false),
            ),
            (Intent::Cancel, (DocumentEffect::StopReplacing, true)),
        ] {
            assert_eq!(
                document.replace_prompt_intent(intent),
                Some(answer),
                "{intent:?}"
            );
        }
        let mut typed = indexed_editable();
        assert_eq!(typed.replace_all(query, "#"), DocumentEffect::Replace);
        assert_eq!(
            typed.replace_prompt_intent(Intent::Type('x')),
            Some((DocumentEffect::StopReplacing, false))
        );
    }

    /// 欄で数えをやめたら、すぐに手放す。やめる前に数え終えた結果が後から届いても、古い問いの件数を見せず、置き換えない。
    /// 結果の知らせは、欄への次の意図で消える（GitHub Issue #189）。
    #[test]
    fn a_count_stopped_from_the_field_ignores_a_late_result() {
        let mut document = indexed_editable();
        let query = FindQuery::new("1", FindOptions::standard());
        assert_eq!(document.replace_all(query, "#"), DocumentEffect::Replace);
        let late = counted_replacements(&mut document);
        document.replace_prompt_intent(Intent::Type('2'));
        document.replace_counted(late);
        assert_eq!(
            document.replace_guide().as_deref(),
            Some("置き換えをやめました")
        );
        assert_eq!(document.replace_prompt_intent(Intent::Confirm), None);
        assert_eq!(document.replace_guide(), None);
        assert!(document.edits().is_empty());
    }

    /// 置換の欄が開いている間に件数を見せる（GitHub Issue #189）：件数と確かめを案内の 1 行に出し、数えた問いに印を付け、
    /// Enter で置き換えて、置き換えた数を出す。
    #[test]
    fn replacing_all_is_confirmed_inside_the_open_field() {
        let mut document = indexed_editable();
        replacing_all(&mut document, "1", "#");
        assert_eq!(
            document.replace_guide().as_deref(),
            Some("3 セルを置き換えます · Enter 置き換える · Esc やめる")
        );
        // 件数を見せている間は、欄が開いていなくても数えた問いに印を付ける。
        let marked = document.frame(normal(), palette());
        assert!(
            marked
                .commands()
                .iter()
                .any(|command| matches!(command, DrawCommand::TextSpan { .. }))
        );
        assert_eq!(
            document.replace_prompt_intent(Intent::Confirm),
            Some((DocumentEffect::Stay, true))
        );
        assert_eq!(cell_text(&document, 1, 0), Some("b#"));
        assert_eq!(
            document.replace_guide().as_deref(),
            Some("3 セルを置き換えました · 表で Ctrl+Z で戻す")
        );
        assert_eq!(document.replace_prompt_intent(Intent::Confirm), None);
    }

    /// 置換の欄が開いている間に件数を見せていて、Esc かほかの意図（欄に打つ）なら置き換えない。ほかの意図は欄が受け取る。
    #[test]
    fn replacing_all_inside_the_open_field_can_be_declined() {
        let mut declined = indexed_editable();
        replacing_all(&mut declined, "1", "#");
        assert_eq!(
            declined.replace_prompt_intent(Intent::Type('2')),
            Some((DocumentEffect::Stay, false))
        );
        assert_eq!(cell_text(&declined, 1, 0), None);
        assert_eq!(
            declined.replace_guide().as_deref(),
            Some("置き換えをやめました")
        );
        let mut escaped = indexed_editable();
        replacing_all(&mut escaped, "1", "#");
        assert_eq!(
            escaped.replace_prompt_intent(Intent::Cancel),
            Some((DocumentEffect::Stay, true))
        );
        assert_eq!(cell_text(&escaped, 1, 0), None);
    }

    /// 件数を見せている間のほかの意図はやめ、数えている間の Esc は数えをやめる。数えている間に表が変われば書かない。
    #[test]
    fn replacing_all_can_be_declined_stopped_or_outdated() {
        let mut declined = indexed_editable();
        replacing_all(&mut declined, "1", "#");
        declined.apply(moving(CursorStep::Down), normal());
        assert_eq!(
            declined.selection().cursor(),
            CellPosition::new(1, 0),
            "下へはそのまま動く"
        );
        declined.apply(Intent::Confirm, normal());
        assert_eq!(cell_text(&declined, 0, 0), None);
        let mut escaped = indexed_editable();
        replacing_all(&mut escaped, "1", "#");
        assert_eq!(
            escaped.apply(Intent::Cancel, normal()),
            DocumentEffect::Stay
        );
        text_at(
            &escaped.frame(normal(), palette()),
            "置き換えるのをやめました",
        );

        let mut stopped = indexed_editable();
        let query = FindQuery::new("1", FindOptions::standard());
        assert_eq!(
            stopped.replace_all(query.clone(), "#"),
            DocumentEffect::Replace
        );
        assert_eq!(
            stopped.apply(Intent::Cancel, normal()),
            DocumentEffect::StopReplacing
        );
        stopped.replace_stopped(false);
        text_at(
            &stopped.frame(normal(), palette()),
            "置き換えるのをやめました",
        );

        let mut changed = indexed_editable();
        assert_eq!(
            changed.replace_all(query.clone(), "#"),
            DocumentEffect::Replace
        );
        let outdated = counted_replacements(&mut changed);
        typed(&mut changed, "x");
        changed.apply(Intent::Confirm, normal());
        changed.replace_counted(outdated);
        text_at(
            &changed.frame(normal(), palette()),
            "数えている間に表が変わったので置き換えませんでした（もう一度数えてください）",
        );
        assert_eq!(cell_text(&changed, 1, 0), None);
    }

    #[test]
    fn replacing_all_rejects_a_source_count_over_the_limit() {
        let query = FindQuery::new("1", FindOptions::standard());
        let mut many = indexed_editable();
        assert_eq!(many.replace_all(query, "#"), DocumentEffect::Replace);
        let (scope, replacement, completion) = many.take_replace_pass().unwrap();
        let ControlFlow::Continue(prepared) =
            completion.finish((&scope, &replacement), ((Vec::new(), 2), true), &mut || {
                false
            })
        else {
            panic!("unexpected cancellation");
        };
        many.replace_counted(prepared);
        text_at(
            &many.frame(normal(), palette()),
            "100 万セルを超えるので置き換えませんでした（範囲や条件を狭めてください）",
        );
    }

    /// 足した行の書き換えた値も置き換え、当たらなければ飛ばした行の数を添えて知らせる。
    #[test]
    fn replacing_all_reaches_added_rows_and_reports_nothing_found() {
        let mut document = indexed_editable();
        document.apply(Intent::InsertRows(RowPlace::End), normal());
        let mut shown = editable_rows();
        shown.push(CellRow::empty());
        document.show(0, shown.clone());
        typed(&mut document, "tail1");
        document.apply(Intent::Confirm, normal());
        replacing_all(&mut document, "1", "#");
        text_at(
            &document.frame(normal(), palette()),
            "4 セルを置き換えます（Enter で置き換える・Esc でやめる）",
        );
        document.apply(Intent::Confirm, normal());
        let added = document.rows.row_at(3).unwrap();
        assert_eq!(
            text_of(&document, added, ColumnId::Source(0)),
            Some("tail#")
        );

        let mut nothing = indexed_editable();
        let query = FindQuery::new("zzz", FindOptions::standard());
        assert_eq!(nothing.replace_all(query, "#"), DocumentEffect::Replace);
        let (scope, replacement, completion) = nothing.take_replace_pass().unwrap();
        let ControlFlow::Continue(prepared) = completion.finish(
            (&scope, &replacement),
            ((Vec::new(), 2), false),
            &mut || false,
        ) else {
            panic!("unexpected cancellation");
        };
        nothing.replace_counted(prepared);
        text_at(
            &nothing.frame(normal(), palette()),
            "置き換えるセルがありませんでした・1 MiB で切り詰めた 2 行は値の全体が見えないので飛ばしました",
        );
    }

    #[test]
    fn replacing_one_outside_the_selected_column_only_moves_to_a_match() {
        let mut document = indexed_editable();
        document.apply(Intent::SelectColumns, normal());
        assert!(document.scope_find_to_selection().is_some());
        document.selection = Selection::at(CellPosition::new(1, 1));
        let query = FindQuery::new("b", FindOptions::standard());
        let skipped = document.replace_one(query.clone(), "x");
        finish_finding(&mut document, skipped);
        assert_eq!(cell_text(&document, 1, 1), None);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        let inside = document.replace_one(query, "x");
        finish_finding(&mut document, inside);
        assert_eq!(cell_text(&document, 1, 0), Some("x1"));
        document.apply(Intent::Undo, normal());
        assert!(!document.has_unsaved());
    }

    #[test]
    fn replacing_one_outside_the_selected_rows_preserves_the_cursor_value() {
        let mut document = indexed_editable();
        document.apply(moving(CursorStep::Down), normal());
        document.apply(extending(CursorStep::Right), normal());
        assert!(document.scope_find_to_selection().is_some());
        document.selection = Selection::at(CellPosition::new(2, 0));
        let query = FindQuery::new("1", FindOptions::standard());
        let skipped = document.replace_one(query, "x");
        finish_finding(&mut document, skipped);
        assert_eq!(cell_text(&document, 2, 0), None);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        assert!(!document.has_unsaved());
    }

    /// 1 つずつの置換：カーソルのセルが当たれば置き換えて次へ、当たらなければ次を探すだけ（ADR 0030 の決定 6）。
    #[test]
    fn replacing_one_rewrites_the_cursor_cell_then_finds_the_next() {
        let mut document = indexed_editable();
        let query = FindQuery::new("B", FindOptions::standard());
        // カーソルの「0012」は当たらないので、置き換えずに次の「b1」へ。
        let skipped = document.replace_one(query.clone(), "x");
        finish_finding(&mut document, skipped);
        assert_eq!(cell_text(&document, 0, 0), None);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
        let first = document.replace_one(query.clone(), "x");
        finish_finding(&mut document, first);
        assert_eq!(cell_text(&document, 1, 0), Some("x1"));
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        let second = document.replace_one(query, "x");
        finish_finding(&mut document, second);
        assert_eq!(cell_text(&document, 1, 1), Some("x2"));
        text_at(&document.frame(normal(), palette()), "見つかりませんでした");
        document.apply(Intent::Undo, normal());
        assert_eq!(cell_text(&document, 1, 1), None, "1 つずつ戻る");
        assert_eq!(cell_text(&document, 1, 0), Some("x1"));
    }

    /// 読めない正規表現では探さず、置き換えず、そう知らせる（ADR 0031）。読める正規表現は探す。
    #[test]
    fn a_broken_regex_neither_finds_nor_replaces() {
        let mut document = indexed_editable();
        let options = FindOptions::standard().toggled_regex();
        let broken = FindQuery::new("(b", options);
        assert_eq!(document.find(broken.clone(), true), DocumentEffect::Stay);
        text_at(
            &document.frame(normal(), palette()),
            "正規表現の式を読めないので探しませんでした（Alt+R で文字どおりに）",
        );
        assert_eq!(
            document.replace_one(broken.clone(), "x"),
            DocumentEffect::Stay
        );
        assert_eq!(document.replace_all(broken, "x"), DocumentEffect::Stay);
        finding(&mut document, "b", true);
        let effect = document.find(FindQuery::new(r"^c\d$", options), true);
        finish_finding(&mut document, effect);
        assert_eq!(document.selection().cursor(), CellPosition::new(2, 0));
    }

    /// 編集中の貼り付けは字のまま（引用を解かない・レビューで見つけた）。
    #[test]
    fn pasting_into_the_field_keeps_quotes() {
        let mut editing = editable();
        editing.apply(Intent::Edit(EditTarget::Cell), normal());
        assert_eq!(editing.paste("\"abc\"\r\n"), PasteRequest::Done);
        assert!(
            editing
                .editor()
                .is_some_and(|editor| editor.field().text() == "0012\"abc\"")
        );
    }

    /// 索引を作り終えたら、状態の行の改行の内訳はファイル全体で数えたもの（先頭の標本が LF だけでも、後ろに CRLF が
    /// あれば混在と出す・OPEN-08）。
    #[test]
    fn the_whole_file_line_endings_replace_the_sample() {
        let mut document = editable();
        let mixed = LineEndingCounts::new(5, 1_000_000, 0);
        document.report(JobReport::Finished(
            IndexSummary::new(1_000_005, None).with_line_endings(mixed),
        ));
        assert_eq!(document.format_summary().line_endings(), mixed);
        assert!(document.format_summary().line_endings().mixed());
    }

    /// 保存の途中は割合と、Esc でやめられることを出す。Esc は保存をやめる効き目を返し、やめたら書き換えは残る（SAVE-02）。
    #[test]
    fn saving_shows_progress_and_esc_stops_it() {
        let mut document = editable();
        typed(&mut document, "x");
        assert_eq!(document.apply(Intent::Save, normal()), DocumentEffect::Save);
        document.begin_saving();
        text_at(
            &document.frame(normal(), palette()),
            "保存しています…（Esc でやめる）",
        );
        document.save_progress(450, 1_000);
        text_at(
            &document.frame(normal(), palette()),
            "保存しています… 45%（Esc でやめる）",
        );
        document.save_progress(2_000, 1_000);
        text_at(
            &document.frame(normal(), palette()),
            "保存しています… 99%（Esc でやめる）",
        );
        assert_eq!(
            document.apply(Intent::Cancel, normal()),
            DocumentEffect::StopSaving
        );
        document.save_failed(SaveProblem::Cancelled);
        text_at(
            &document.frame(normal(), palette()),
            "保存をやめました。ファイルは元のままです（直した値は残っています）",
        );
        assert!(document.has_unsaved());
        assert!(!document.is_saving());
    }

    /// 末尾に足した行を戻すと、カーソルは表の最後の行に戻る。読み直す前の古い表示の行の数を使わない（GitHub Issue #147）。
    #[test]
    fn undoing_rows_added_at_the_end_leaves_the_cursor_on_a_real_row() {
        let mut document = indexed_editable();
        document.apply(moving(CursorStep::Down), normal());
        document.apply(moving(CursorStep::Down), normal());
        document.apply(Intent::InsertRows(RowPlace::End), normal());
        // 合成ルートは足した行を含めて読み直す（足した行はセルの無い行）。
        let mut shown = editable_rows();
        shown.push(CellRow::empty());
        document.show(0, shown.clone());
        assert_eq!(document.selection().cursor(), CellPosition::new(3, 0));
        document.apply(Intent::Undo, normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(2, 0));
    }

    /// 種を固定した xorshift（テストは乱数の名前に頼らない・ARC-007）。
    struct Xorshift(u64);

    impl Xorshift {
        fn below(&mut self, bound: usize) -> usize {
            self.0 ^= self.0 << 13_u32;
            self.0 ^= self.0 >> 7_u32;
            self.0 ^= self.0 << 17_u32;
            usize::try_from(self.0 % u64::try_from(bound).unwrap()).unwrap()
        }
    }

    /// 無作為の 1 行（`row` 行目・列の数はばらばら・空のセルと改行を含むセルも）。
    fn ragged_row(rng: &mut Xorshift, row: usize) -> Vec<String> {
        const PIECES: [&str; 6] = ["", "a", "東京", "x\ny", "0012", "long-value"];
        (0..rng.below(90))
            .map(|column| format!("{row}-{column}{}", PIECES[rng.below(PIECES.len())]))
            .collect()
    }

    /// 列の数のばらばらな無作為の表。
    fn ragged_table(rng: &mut Xorshift) -> Vec<Vec<String>> {
        (0..=rng.below(30))
            .map(|row| ragged_row(rng, row))
            .collect()
    }

    /// 原本の 1 行 `cells` の、列の範囲 `spans` だけを持つ窓の行（合成ルートの `read_columns` と同じ形）。
    fn held_row(cells: &[String], spans: &[Range<usize>]) -> CellRow {
        let mut row = CellRow::empty();
        let held = spans
            .iter()
            .flat_map(|span| span.start.min(cells.len())..span.end.min(cells.len()));
        for column in held {
            row.push_with(|text| text.push_str(&cells[column]));
        }
        row.holding(cells.len(), spans)
    }

    /// 原本の行 `source` の、列の範囲 `columns` だけを持つ窓の行（`None` なら全部）。
    fn held_rows(source: &[Vec<String>], columns: Option<&[Range<usize>]>) -> Vec<CellRow> {
        source
            .iter()
            .map(|cells| {
                columns.map_or_else(|| CellRow::new(cells), |spans| held_row(cells, spans))
            })
            .collect()
    }

    /// 合成ルートと同じく、窓の行を `columns_to_read` の列だけで読み直す（行の並びは変えていない表）。読んだ後も列が
    /// 足りなければ、今の表示の先頭から読み直す（`columns_reread`）。
    fn reread_held(document: &mut Document, source: &[Vec<String>], first_body: u64) {
        read_held(document, source, first_body);
        if let Some(body) = document.columns_reread() {
            read_held(document, source, body);
        }
    }

    /// 本体の `body` 番目からの窓の行を、`columns_to_read` の列だけで読んで差し替える。
    fn read_held(document: &mut Document, source: &[Vec<String>], body: u64) {
        let first = usize::try_from(document.line_of(body)).unwrap();
        let end = first.saturating_add(50).min(source.len());
        let columns = document.columns_to_read();
        let part = source.get(first.min(end)..end).unwrap_or_default();
        document.show(document.line_of(body), held_rows(part, columns.as_deref()));
    }

    /// 見えている列（画面の配置から数える・実装の `held_columns` に頼らない）：固定した列と、最初の列から本体の幅に入る
    /// 列と、カーソルの列。
    fn shown_columns(document: &Document, window: WindowView) -> Vec<usize> {
        let layout = document.layout(document.first_column, window.content_metrics());
        let width = document.bars(window).body().size().width();
        layout
            .visible_columns()
            .filter(|&column| layout.column_left(column).is_some_and(|left| left < width))
            .chain(core::iter::once(document.selection().cursor().column()))
            .collect()
    }

    /// 窓の行の見えているセルが、原本 `source` と同じ（持っていない列が無い）。確かめたセルの数。
    fn assert_shown_cells_match(
        document: &Document,
        source: &[Vec<String>],
        window: WindowView,
    ) -> usize {
        let shown = shown_columns(document, window);
        let cells = document.view().rows().iter().flat_map(|row| {
            let line = &source[usize::try_from(row.line()).unwrap()];
            shown.iter().map(move |&column| (row, line, column))
        });
        let mut checked = 0_usize;
        for (row, line, column) in cells {
            assert!(row.values().holds(column), "{column}");
            assert_eq!(
                row.values().get(column),
                line.get(column).map(String::as_str)
            );
            checked += 1;
        }
        checked
    }

    /// 無作為の横と縦の動き。
    const WINDOW_STEPS: [Intent; 10] = [
        Intent::Move {
            step: CursorStep::Right,
            mode: SelectionMode::Collapse,
        },
        Intent::Move {
            step: CursorStep::Left,
            mode: SelectionMode::Collapse,
        },
        Intent::Move {
            step: CursorStep::RowEnd,
            mode: SelectionMode::Collapse,
        },
        Intent::Move {
            step: CursorStep::RowStart,
            mode: SelectionMode::Collapse,
        },
        Intent::Move {
            step: CursorStep::Down,
            mode: SelectionMode::Collapse,
        },
        Intent::Move {
            step: CursorStep::Up,
            mode: SelectionMode::Collapse,
        },
        Intent::Scroll(Scroll::Right { columns: 7 }),
        Intent::Scroll(Scroll::Left { columns: 5 }),
        Intent::FreezeColumns,
        Intent::UnfreezeColumns,
    ];

    /// 左から 3 列だけを持つ窓の行で開いた表（見出しは全部の列）と、全部の列を持つ表。
    fn held_and_whole(source: &[Vec<String>], header: Option<HeaderRows>) -> (Document, Document) {
        let first = 0..3_usize;
        let mut opened = held_rows(source, Some(core::slice::from_ref(&first)));
        if let (Some(_), Some(cells)) = (header, source.first()) {
            opened[0] = CellRow::new(cells);
        }
        (
            Document::open(String::from("t"), summary(), header, opened),
            Document::open(String::from("t"), summary(), header, cell_rows(source)),
        )
    }

    /// 2 つの表に同じ意図を渡し、読ませた窓の行を読む（一部の列だけを持つ表 `held` は `columns_to_read` の列だけ）。
    fn step_both(
        (held, whole): (&mut Document, &mut Document),
        source: &[Vec<String>],
        (intent, window): (Intent, WindowView),
    ) {
        if let DocumentEffect::Read { first_body } = held.apply(intent, window) {
            reread_held(held, source, first_body);
        }
        if let DocumentEffect::Read { .. } = whole.apply(intent, window) {
            reread(whole, &cell_rows(source));
        }
        assert_eq!(held.selection().cursor(), whole.selection().cursor());
        assert!(held.holds_shown_columns(window), "{intent:?}");
    }

    /// カーソルの行が両方に見えていれば、詳細ペインとカーソルのセルの置換の答えが同じ。
    fn assert_cursor_cells_match(held: &Document, whole: &Document, query: &FindQuery) {
        let body = held.selection().cursor().body();
        if held.view_row(body).is_none() || whole.view_row(body).is_none() {
            return;
        }
        assert_eq!(
            held.detail_content(&mut None),
            whole.detail_content(&mut None)
        );
        assert_eq!(
            held.replaced_at_cursor(query, "#"),
            whole.replaced_at_cursor(query, "#")
        );
    }

    /// 窓の行が見えている列の範囲だけを持っても、無作為の横と縦の動きの後に、見えているセル・詳細ペイン・カーソルの
    /// セルの置換の答えが、全部の列を持つ表と同じ（ADR 0033 の決定 4・GitHub Issue #22）。
    #[test]
    fn holding_only_the_shown_columns_answers_like_holding_them_all() {
        let mut rng = Xorshift(0x2026_1108_0022);
        let window = normal();
        let query = FindQuery::new("a", FindOptions::standard());
        let mut checked = 0_usize;
        for _ in 0..40_u32 {
            let source = ragged_table(&mut rng);
            let (mut held, mut whole) = held_and_whole(
                &source,
                (rng.below(2) == 0).then_some(HeaderRows::single(0)),
            );
            for _ in 0..60_u32 {
                let intent = WINDOW_STEPS[rng.below(WINDOW_STEPS.len())];
                step_both((&mut held, &mut whole), &source, (intent, window));
                checked += assert_shown_cells_match(&held, &source, window);
                assert_cursor_cells_match(&held, &whole, &query);
            }
        }
        assert!(checked > 10_000, "{checked}");
    }

    /// 表の中身の写し（差分・行の並び・列の並び・履歴の版）。読み取り専用の間に変わらないことを比べる。
    fn table_state(document: &Document) -> (CellEdits, Vec<OrderRun>, usize, u64) {
        (
            document.edits().clone(),
            document.runs_from(0, 10),
            document.widths.columns().len(),
            document.history.revision(),
        )
    }

    /// 読み取り専用の間に止める意図（EDIT-13）。
    const READ_ONLY_REFUSED: [Intent; 17] = [
        Intent::Type('x'),
        Intent::Edit(EditTarget::Cell),
        Intent::Delete,
        Intent::BreakLine,
        Intent::FillSelection,
        Intent::Save,
        Intent::Paste,
        Intent::Cut,
        Intent::ReplaceAll,
        Intent::Undo,
        Intent::Redo,
        Intent::InsertRows(RowPlace::Above),
        Intent::RemoveRows,
        Intent::InsertColumns(ColumnPlace::Left),
        Intent::RemoveColumns,
        Intent::InsertHere,
        Intent::RemoveHere,
    ];

    /// 読み取り専用の間に、意図の一覧と、貼り付け・字の確定・置換・ダブルクリックのどれでも表が変わらず、直し始めず、
    /// 知らせが出る。
    fn assert_refuses_every_change(document: &mut Document, window: WindowView) {
        let before = table_state(document);
        for intent in READ_ONLY_REFUSED {
            document.apply(intent, window);
            assert_eq!(table_state(document), before, "{intent:?}");
            assert!(document.editor.is_none(), "{intent:?}");
            assert_eq!(
                document.notice,
                Some(Notice::ReadOnly(ReadOnlyNotice::Refused)),
                "{intent:?}"
            );
        }
        assert_eq!(document.paste("p\tq"), PasteRequest::Done);
        document.commit_text("あ");
        let query = FindQuery::new("b", FindOptions::standard());
        assert_eq!(
            document.replace_one(query.clone(), "#"),
            DocumentEffect::Stay
        );
        assert_eq!(document.replace_all(query, "#"), DocumentEffect::Stay);
        let layout = document.layout(0, window.content_metrics());
        let body = document.bars(window).body();
        let rect = layout.cell_rect(1, 1).unwrap();
        let at = PixelPoint::new(
            body.origin().x() + rect.origin().x() + 3,
            body.origin().y() + rect.origin().y() + 3,
        );
        document.apply(pressing(at, SelectionMode::Collapse), window);
        document.apply(Intent::Release, window);
        document.apply(
            Intent::DoubleClick {
                at,
                count: ClickCount::Second,
            },
            window,
        );
        document.apply(Intent::Release, window);
        assert!(document.editor.is_none());
        assert_eq!(table_state(document), before);
    }

    /// 読み取り専用の間は、表の値・行・列を変える操作のどれでも表が変わらず、知らせが出る。見る・動くはできる。外せば
    /// また直せる（EDIT-13・GitHub Issue #238）。
    #[test]
    fn a_read_only_table_refuses_every_change_until_released() {
        let window = normal();
        let mut document = editable();
        // 戻せる書き換えを 1 つ作っておく（Undo も止まることを見る）。
        typed(&mut document, "z");
        document.apply(Intent::Confirm, window);
        document.apply(moving(CursorStep::Up), window);
        document.apply(Intent::ToggleReadOnly, window);
        assert!(document.is_read_only());
        assert_eq!(document.notice, Some(Notice::ReadOnly(ReadOnlyNotice::On)));
        assert_eq!(
            document.window_name(),
            "● e.csv（読み取り専用） — NeNe Ledger"
        );
        assert_refuses_every_change(&mut document, window);
        // 見る・動く・コピーはできる。
        document.apply(moving(CursorStep::Down), window);
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 1));
        assert!(matches!(
            document.apply(Intent::Copy, window),
            DocumentEffect::Copy { .. }
        ));
        // 外せば直せる。
        document.apply(Intent::ToggleReadOnly, window);
        assert_eq!(document.notice, Some(Notice::ReadOnly(ReadOnlyNotice::Off)));
        assert_eq!(document.window_name(), "● e.csv — NeNe Ledger");
        typed(&mut document, "y");
        document.apply(Intent::Confirm, window);
        assert_eq!(
            edited(&document, 1, 1),
            Some(&CellValue::Text(String::from("y")))
        );
    }

    /// 書けないファイルは読み取り専用で始まり、理由を知らせ、直せない。理由が無ければそのまま（FILE-04・GitHub Issue #240）。
    #[test]
    fn a_blocked_file_starts_read_only_and_says_why() {
        let window = normal();
        let mut plain = editable();
        plain.start_read_only_if_blocked(None);
        assert!(!plain.is_read_only() && plain.notice.is_none());
        for (blocked, notice) in [
            (ReplaceFailure::Locked, ReadOnlyNotice::OpenedLocked),
            (ReplaceFailure::Denied, ReadOnlyNotice::OpenedDenied),
        ] {
            let mut document = editable();
            document.start_read_only_if_blocked(Some(blocked));
            assert!(document.is_read_only());
            assert_eq!(document.notice, Some(Notice::ReadOnly(notice)));
            assert_eq!(
                document.window_name(),
                "e.csv（読み取り専用） — NeNe Ledger"
            );
            let before = table_state(&document);
            typed(&mut document, "x");
            assert_eq!(table_state(&document), before);
            assert!(document.editor.is_none());
            document.apply(Intent::ToggleReadOnly, window);
            assert!(!document.is_read_only());
        }
    }

    /// JSON のオブジェクトか配列のセルは、詳細ペインで整形して見せ、補助の行に印を添える。値（文字数とバイト数）は元の
    /// まま。JSON でないセルは今までどおり（VIEW-07・GitHub Issue #247）。
    #[test]
    fn the_pane_lays_out_a_json_cell() {
        let rows = table(&[
            &["id", "data"],
            &["1", r#"{"a":1,"b":[true,"x"]}"#],
            &["2", "{a:1}"],
        ]);
        let mut document = opened_with(&rows);
        let window = view(1250, 400, WindowPlacement::Normal);
        document.apply(moving(CursorStep::Right), window);
        let frame = document.frame(window, palette());
        let texts = all_texts(&frame);
        for wanted in [
            "2 行目　2 列目　22 文字　UTF-8 で 22 バイト　JSON（整形して表示）　全角2換算 22 桁",
            "{",
            "  \"a\": 1,",
            "  \"b\": [",
            "    true,",
            // 詳細ペインの本文は 5 行（DETAIL_LINES）。残りは今までの長い値と同じく行の数で知らせる。
            "〈あと 3 行〉",
        ] {
            assert!(texts.contains(&wanted), "{wanted} が無い: {texts:?}");
        }
        document.apply(moving(CursorStep::Down), window);
        let next = document.frame(window, palette());
        let plain = all_texts(&next);
        assert!(
            plain.contains(&"3 行目　2 列目　5 文字　UTF-8 で 5 バイト　全角2換算 5 桁"),
            "{plain:?}"
        );
        assert!(plain.contains(&"{a:1}"), "{plain:?}");
    }

    /// 数式に見えるセルは評価せず、表とコピーで字のまま（FR-031・SEC-01・GitHub Issue #249）。
    #[test]
    fn formula_like_cells_stay_as_text() {
        const FORMULAS: [&str; 6] = [
            "=1+1",
            "=HYPERLINK(\"http://example.com\",\"x\")",
            "+cmd|' /C calc'!A0",
            "@SUM(A1:A2)",
            "-2+3",
            "=WEBSERVICE(\"http://example.com\")",
        ];
        let rows: Vec<CellRow> = FORMULAS.iter().map(|&cell| CellRow::new(&[cell])).collect();
        let mut document = closed(Document::open(
            String::from("t"),
            summary(),
            None,
            rows.clone(),
        ));
        let shown: Vec<Option<&str>> = document
            .view()
            .rows()
            .iter()
            .map(|row| row.values().get(0))
            .collect();
        assert_eq!(shown, FORMULAS.map(Some));
        for _ in 1..FORMULAS.len() {
            document.apply(
                Intent::Move {
                    step: CursorStep::Down,
                    mode: SelectionMode::Extend,
                },
                normal(),
            );
        }
        let copied = copy_from(&mut document, &rows).unwrap();
        // 引用符の無い値は丸ごと、引用符を含む値はタブ区切りの引用の規則で囲まれるので、引用符の前までが字のまま。
        for formula in FORMULAS {
            let head = formula.split('"').next().unwrap_or(formula);
            assert!(copied.as_str().contains(head), "{formula} → {copied:?}");
        }
        assert!(copied.as_str().contains("+cmd|' /C calc'!A0"));
    }

    #[test]
    fn detail_distinguishes_hidden_rows_from_an_empty_table() {
        let mut document = opened_with(&table(&[&["id", "n"], &["1", "10"]]));
        document.report(JobReport::Finished(IndexSummary::new(2, None)));
        document.change_row_visibility(":hide 2").unwrap();
        let window = view(600, 400, WindowPlacement::Normal);
        let hidden = document.frame(window, palette());
        assert!(all_texts(&hidden).contains(&"〈表示対象の行がありません〉"));
        document.change_row_visibility(":show all").unwrap();
        document.project(Some(crate::query_results::QueryResults::new(
            String::from(":filter 1 num >= 2"),
            Vec::new(),
            0,
            None,
        )));
        let filtered = document.frame(window, palette());
        assert!(all_texts(&filtered).contains(&"〈表示対象の行がありません〉"));
    }

    /// 見出しの行しかない表では、詳細ペインは「見えている範囲の外」でなく「表に行が無い」と出し、行の番号を言わない。
    /// 索引を作り終える前は今までどおり（GitHub Issue #256）。
    #[test]
    fn a_header_only_table_says_it_has_no_rows() {
        let mut document = opened_with(&table(&[&["only", "header"]]));
        let window = view(400, 400, WindowPlacement::Normal);
        let frame = document.frame(window, palette());
        assert!(all_texts(&frame).contains(&"〈カーソルの行は見えている範囲の外〉"));
        document.report(JobReport::Finished(IndexSummary::new(1, None)));
        let finished = document.frame(window, palette());
        let texts = all_texts(&finished);
        assert!(
            texts.contains(&"〈表に行が無い（見出しの行だけ）〉"),
            "{texts:?}"
        );
        assert!(
            !texts
                .iter()
                .any(|text| text.contains("見えている範囲の外") || text.contains("2 行目　")),
            "{texts:?}"
        );
    }

    /// 左の列を固定して狭い窓で右端の列へ動いた後に窓を広げると、表の右の端が収まる所まで、左へ隠れた列を戻す。収まらない
    /// 幅では戻しすぎない（GitHub Issue #265）。
    #[test]
    fn widening_the_window_brings_back_hidden_columns() {
        let cells = [
            "value-0000",
            "value-1111",
            "value-2222",
            "value-3333",
            "value-4444",
            "value-5555",
        ];
        let mut document = opened_with(&table(&[&cells, &cells]));
        let narrow = view(300, 400, WindowPlacement::Normal);
        document.apply(moving(CursorStep::Right), narrow);
        document.apply(Intent::FreezeColumns, narrow);
        let frozen = document.frozen;
        assert!(frozen >= 1, "{frozen}");
        document.apply(moving(CursorStep::RowEnd), narrow);
        let far = document.first_column;
        assert!(far > 3, "{far}");
        // 狭いままなら、最後の列を見せる所から動かさない。
        document.fit_columns(narrow);
        assert_eq!(document.first_column, far);
        // 広げると、全部が収まるので固定した列の次まで戻る。
        document.fit_columns(view(1600, 400, WindowPlacement::Normal));
        assert_eq!(document.first_column, frozen);
        // 少しだけ広げたときは、最後の列が収まるいちばん左まで。
        document.apply(moving(CursorStep::RowEnd), narrow);
        let middle = view(600, 400, WindowPlacement::Normal);
        document.fit_columns(middle);
        let layout = document.layout(document.first_column, middle.content_metrics());
        let width = document.bars(middle).body().size().width();
        assert!(layout.column_right(5).is_some_and(|right| right <= width));
        assert!(document.first_column > frozen && document.first_column < far);
    }

    /// 前書きの行（見出しの行より上）は字と行番号を薄く描き、データの行はふつう。開いたときのカーソルはデータの 1 行目
    /// （OPEN-11・GitHub Issue #273）。
    #[test]
    fn preamble_rows_are_faded_and_the_cursor_starts_on_data() {
        let rows = table(&[&["売上集計"], &["作成日"], &["地域"], &["東京"]]);
        let document = closed(Document::open(
            String::from("t"),
            summary(),
            Some(HeaderRows::single(2)),
            rows,
        ));
        assert_eq!(document.selection().cursor(), CellPosition::new(2, 0));
        let frame = document.frame(normal(), palette());
        let ink_of = |wanted: &str| {
            frame.commands().iter().find_map(|command| match command {
                DrawCommand::Text { text, color, .. } if text == wanted => Some(*color),
                DrawCommand::Fill { .. }
                | DrawCommand::Text { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
        };
        // 前書きの字は、字の色をそのセルの背景（カーソルの列なら帯の色）へ寄せた色で、ふつうの字の色ではない。
        let text = Some(palette().text());
        assert!(ink_of("売上集計").is_some() && ink_of("売上集計") != text);
        assert!(ink_of("作成日").is_some() && ink_of("作成日") != text);
        assert_eq!(ink_of("東京"), Some(palette().text()));
        assert_eq!(ink_of("地域"), Some(palette().text()));
    }

    #[test]
    fn structure_checks_start_without_headers_and_distinguish_failure_editing_and_save() {
        let mut document = indexed_editable();
        assert_eq!(document.structure_check(), StructureCheck::Unasked);
        assert_eq!(document.structure_scope(), Some((3, None, None)));
        assert_eq!(document.structure_check(), StructureCheck::Counting);
        document.structure_failed();
        assert_eq!(document.structure_check(), StructureCheck::Failed);
        let mut counts = StructureCounts::empty();
        counts.add(StructureProblem::InvalidEncoding);
        document.structure_report(counts);
        assert_eq!(document.structure_check(), StructureCheck::Counted(counts));
        assert!(document.status().contains("構造の問題 1 件"));
    }

    #[test]
    fn structure_checks_wait_for_saved_index_after_editing() {
        let mut document = indexed_editable();
        typed(&mut document, "changed");
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.structure_check(), StructureCheck::Edited);
        assert_eq!(
            document.select_problem(StructureProblem::InvalidEncoding),
            DocumentEffect::Stay
        );
        assert_eq!(
            document.notice,
            Some(Notice::Find(FindNotice::EditedStructure))
        );
        document.saved(document.edits().clone());
        assert_eq!(document.structure_check(), StructureCheck::Unasked);
        assert_eq!(document.structure_scope(), None);
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        assert!(document.structure_scope().is_some());
    }

    #[test]
    fn structure_navigation_keeps_header_positions_and_ignores_value_search_scope() {
        let mut document = tall();
        document.find_area = FindArea::new(
            Some(1..2),
            Some((8, 9)),
            (
                document.rows.runs().to_vec(),
                document.columns.runs().to_vec(),
                document.order.clone(),
            ),
        );
        assert_eq!(document.find_rows(), Some((8, 9)));
        assert_eq!(
            document.select_problem(StructureProblem::InvalidEncoding),
            DocumentEffect::Find
        );
        let (scope, pass, _completion) = document.take_find_pass().unwrap();
        assert_eq!(
            scope.problem_kind(),
            Some(StructureProblem::InvalidEncoding)
        );
        assert_eq!((pass.first(), pass.bound()), (0, FindBound::After(None)));
        deliver_found(&mut document, Some((0, 0)), normal());
        assert_eq!(
            document.notice,
            Some(Notice::Find(FindNotice::HeaderProblem(0)))
        );
        assert_eq!(document.find_ragged(true), DocumentEffect::Find);
        let (next_scope, next_pass, _next_completion) = document.take_find_pass().unwrap();
        assert_eq!(
            next_scope.problem_kind(),
            Some(StructureProblem::InvalidEncoding)
        );
        assert_eq!(next_pass.bound(), FindBound::After(Some((0, 0))));
        deliver_found(&mut document, Some((2, 0)), normal());
        assert_eq!(document.selection().cursor(), CellPosition::new(1, 0));
    }

    #[test]
    fn structure_navigation_goes_back_from_the_found_body_row() {
        let mut document = tall();
        document.select_problem(StructureProblem::InvalidEncoding);
        deliver_found(&mut document, Some((2, 0)), normal());
        assert_eq!(document.find_ragged(false), DocumentEffect::Find);
        assert_eq!(
            document.take_find_pass().unwrap().1.bound(),
            FindBound::Before(Some((2, 0)))
        );
    }

    #[test]
    fn structure_results_become_stale_when_the_source_changes() {
        let mut document = indexed_editable();
        document.structure_report(StructureCounts::empty());
        document.set_outside(Some(OutsideChange::Changed));
        assert_eq!(document.structure_check(), StructureCheck::Stale);
        assert_eq!(
            document.select_problem(StructureProblem::InvalidEncoding),
            DocumentEffect::Stay
        );
        assert!(document.take_find_pass().is_none());
    }

    #[test]
    fn structure_scan_waits_until_column_edits_are_undone() {
        let mut document = tall();
        document.apply(Intent::InsertColumns(ColumnPlace::Right), normal());
        assert_eq!(document.structure_check(), StructureCheck::Edited);
        assert_eq!(document.structure_scope(), None);
        document.apply(Intent::Undo, normal());
        assert_eq!(document.structure_check(), StructureCheck::Unasked);
        assert_eq!(document.structure_scope().unwrap().2, Some(2));
    }

    fn raw_document() -> Document {
        let rows = table(&[&["name"], &["ab"], &["keep"]]);
        let mut document = opened_with(&rows);
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document
    }

    fn replace_record_field(document: &mut Document, text: &str) {
        let editor = document.editor.as_mut().unwrap();
        editor.select_all();
        editor.insert(text);
    }

    struct Original<'a>(&'a [u8], nene_ledger_core::dialect::Dialect);
    impl crate::record_lookup::RecordLookup for Original<'_> {
        type Failure = ();
        fn record(
            &mut self,
            number: u64,
        ) -> Result<Option<crate::located_record::LocatedRecord>, ()> {
            let Some(record) = nene_ledger_core::records::Records::new(self.0, self.1)
                .nth(usize::try_from(number).map_err(|_overflow| ())?)
            else {
                return Ok(None);
            };
            let start = record.raw().start();
            let bytes = self.0[start..].to_vec();
            let again = nene_ledger_core::records::Records::new(&bytes, self.1)
                .next()
                .ok_or(())?;
            Ok(Some(crate::located_record::LocatedRecord::new(
                u64::try_from(start).map_err(|_overflow| ())?,
                bytes,
                again,
                true,
            )))
        }
    }

    /// 保存計画を原本のバイト列に適用し、コピー区間も含めて検証する。
    fn raw_saved(document: &Document, input: &[u8]) -> Vec<u8> {
        raw_saved_in(
            document,
            input,
            nene_ledger_core::dialect::Dialect::rfc4180(),
        )
    }

    /// 方言 `dialect` で読んだ原本へ保存計画を適用する。
    fn raw_saved_in(
        document: &Document,
        input: &[u8],
        dialect: nene_ledger_core::dialect::Dialect,
    ) -> Vec<u8> {
        use nene_ledger_core::save_step::SaveStep;
        let plan = crate::save_planning::save_plan(
            document.changes(),
            &mut Original(input, dialect),
            u64::try_from(input.len()).unwrap(),
            dialect,
        )
        .unwrap();
        let mut bytes = Vec::new();
        for step in plan.steps() {
            match step {
                SaveStep::Copy { offset, length } => {
                    let start = usize::try_from(*offset).unwrap();
                    bytes.extend_from_slice(
                        &input[start..start + usize::try_from(*length).unwrap()],
                    );
                }
                SaveStep::Text(text) => bytes.extend_from_slice(text.as_bytes()),
            }
        }
        bytes
    }

    #[test]
    fn raw_record_emptying_the_last_record_keeps_one_empty_cell() {
        let original = b"name,other\r\na,b";
        let mut document = opened_with(&table(&[&["name", "other"], &["a", "b"]]));
        document.report(JobReport::Finished(IndexSummary::new(2, None)));
        document.edit_record(1, "a,b");
        replace_record_field(&mut document, "");
        document.apply(Intent::Confirm, normal());
        assert_eq!(raw_saved(&document, original), b"name,other\r\n\"\"");
    }

    #[test]
    fn raw_record_widening_undo_restores_the_saved_shape_of_existing_added_rows() {
        let original = b"name,other\na,b\n";
        let mut document = opened_with(&table(&[&["name", "other"], &["a", "b"]]));
        document.report(JobReport::Finished(IndexSummary::new(2, None)));
        document.apply(Intent::InsertRows(RowPlace::Below), normal());
        let before = raw_saved(&document, original);
        document.selection = Selection::at(CellPosition::new(0, 0));
        document.edit_record(1, "a,b");
        replace_record_field(&mut document, "a,b,c,d");
        document.apply(Intent::Confirm, normal());
        document.apply(Intent::Undo, normal());
        assert_eq!(raw_saved(&document, original), before);
        document.apply(Intent::Redo, normal());
        assert_eq!(document.logical_source_width(), 4);
    }

    /// 元の 1 行の直しで列が増えたら、Ctrl+Z で表の列の数も戻り、Ctrl+Y でまた増える（#1499）。戻した後に、ファイルに
    /// 無い列へ打てない。
    #[test]
    fn raw_record_widening_undo_restores_the_column_count() {
        let original = b"name,other\na,b\nc,d\n";
        let mut document = opened_with(&table(&[&["name", "other"], &["a", "b"], &["c", "d"]]));
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.edit_record(1, "a,b");
        replace_record_field(&mut document, "a,b,x,y");
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.widths.columns().len(), 4);
        document.apply(Intent::Undo, normal());
        assert_eq!(document.widths.columns().len(), 2);
        assert_eq!(raw_saved(&document, original), original);
        document.apply(Intent::Redo, normal());
        assert_eq!(document.widths.columns().len(), 4);
        assert_eq!(
            raw_saved(&document, original),
            b"name,other\na,b,x,y\nc,d\n"
        );
    }

    #[test]
    fn outside_rescue_of_a_raw_record_defers_rereading_until_the_source_is_fresh() {
        let mut document = raw_document();
        document.edit_record(1, "ab");
        replace_record_field(&mut document, "a\nb");
        document.set_outside_rescue(Some(OutsideChange::Changed), true);
        assert_eq!(
            document.apply(Intent::Confirm, normal()),
            DocumentEffect::SaveAs
        );
        assert_eq!(document.record_reread(), None);
        document.save_as_cancelled();
        assert_eq!(document.record_reread(), None);
        document.set_outside(None);
        assert_eq!(document.record_reread(), Some(1));
    }

    #[test]
    fn raw_record_root_commands_and_save_as_keep_the_reread_request() {
        let mut document = raw_document();
        document.edit_record(1, "ab");
        replace_record_field(&mut document, "a\nb");
        assert_eq!(document.find_ragged(true), DocumentEffect::Stay);
        assert_eq!(document.record_reread(), Some(1));
        document.show(0, table(&[&["name"], &["ab"], &[], &["keep"]]));
        assert_eq!(document.record_reread(), None);
        assert_eq!(document.view_row(1).unwrap().row(), RowId::Added(0));
        document.apply(Intent::Undo, normal());
        document.show(0, table(&[&["name"], &["ab"], &["keep"]]));
        document.edit_record(1, "ab");
        replace_record_field(&mut document, "a\nb");
        assert_eq!(
            document.apply(Intent::SaveAs, normal()),
            DocumentEffect::SaveAs
        );
        document.save_as_cancelled();
        assert_eq!(document.record_reread(), Some(1));
    }

    #[test]
    fn raw_record_save_repairs_quotes_and_keeps_every_other_byte() {
        let original = b"name\r\n\"a\"b\n\"keep\"";
        let mut document = raw_document();
        document.edit_record(1, "\"a\"b");
        document.apply(Intent::Confirm, normal());
        assert_eq!(raw_saved(&document, original), original);
        document.edit_record(1, "\"a\"b");
        replace_record_field(&mut document, "ab");
        document.apply(Intent::Confirm, normal());
        assert_eq!(raw_saved(&document, original), b"name\r\n\"ab\"\n\"keep\"");
        document.apply(Intent::Undo, normal());
        assert_eq!(raw_saved(&document, original), original);
        document.apply(Intent::Redo, normal());
        assert_eq!(raw_saved(&document, original), b"name\r\n\"ab\"\n\"keep\"");
    }

    #[test]
    fn raw_record_preview_unclosed_edit_closes_at_its_end_and_keeps_the_next_row() {
        let original = b"name\r\nab\n\"x\ny\"\nkeep";
        let mut document = opened_with(&table(&[&["name"], &["ab"], &["x\ny"], &["keep"]]));
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        document.edit_record(1, "ab");
        replace_record_field(&mut document, "\"a,b\nc");
        document.apply(Intent::Confirm, normal());
        // 直した行の引用符だけが字の終わりで閉じ、セル内改行のある次の行と残りのバイトは原本のまま。
        assert_eq!(
            raw_saved(&document, original),
            b"name\r\n\"a,b\nc\"\n\"x\ny\"\nkeep"
        );
        assert_eq!(document.history.undo_count(), 1);
        document.apply(Intent::Undo, normal());
        assert_eq!(raw_saved(&document, original), original);
        assert!(!document.has_unsaved());
        document.edit_record(1, "ab");
        replace_record_field(&mut document, "\"ab");
        document.apply(Intent::Cancel, normal());
        assert_eq!(document.history.undo_count(), 0);
        assert_eq!(raw_saved(&document, original), original);
    }

    #[test]
    fn raw_record_preview_unclosed_source_to_the_end_stays_one_row() {
        let original = b"name\r\nok\n\"ab\nkeep\n";
        let mut document = opened_with(&table(&[&["name"], &["ok"], &["ab\nkeep\n"]]));
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.selection = Selection::at(CellPosition::new(1, 0));
        document.edit_record(2, "\"ab\nkeep\n");
        replace_record_field(&mut document, "\"abc\nkeep\n");
        document.apply(Intent::Confirm, normal());
        assert_eq!(
            raw_saved(&document, original),
            b"name\r\nok\n\"abc\nkeep\n\""
        );
    }

    #[test]
    fn raw_record_preview_literal_unclosed_quote_is_saved_as_a_character() {
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::text_encoding::TextEncoding;
        use nene_ledger_core::text_format::TextFormat;
        use nene_ledger_core::unclosed_quote::UnclosedQuote;
        let dialect = Dialect::rfc4180().with_unclosed_quote(UnclosedQuote::Literal);
        let original = b"name\r\nab\n\"x\ny\"\nkeep";
        let mut document = opened_with(&table(&[&["name"], &["ab"], &["x\ny"], &["keep"]]));
        document.format = FormatSummary::new(
            TextFormat::new(TextEncoding::Utf8, dialect),
            summary().line_endings(),
        );
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        document.edit_record(1, "ab");
        replace_record_field(&mut document, "\"a,b");
        document.apply(Intent::Confirm, normal());
        assert_eq!(
            raw_saved_in(&document, original, dialect),
            b"name\r\n\"\"\"a\",b\n\"x\ny\"\nkeep"
        );
    }

    /// セル内改行のある次の行と見出しの行を前後に持つ、2 行目を元の行のまま直している表と、開いたときに読んだ前後の行。
    fn raw_context_document(lines: u32) -> Document {
        use crate::record_context::RecordContext;
        let mut document = opened_with(&table(&[&["name"], &["ab"], &["x\ny"], &["keep"]]));
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        document.set_detail_lines(lines);
        document.edit_record(1, "ab");
        replace_record_field(&mut document, "\"ab");
        document.set_record_context(RecordContext::new(
            1,
            (
                Some(Ok(String::from("name"))),
                Some(Ok(String::from("\"x\ny\""))),
            ),
            Some((2, 2)),
        ));
        document
    }

    #[test]
    fn raw_record_context_shows_neighbours_and_effect_by_priority() {
        let window = view(800, 900, WindowPlacement::Normal);
        let shown = |lines| {
            let document = raw_context_document(lines);
            let frame = document.frame(window, palette());
            [
                "前の行（1 行目）　name",
                "次の行（3 行目）　\"x¶y\"",
                "保存時に末尾で閉じる（次の行は変わらない）",
            ]
            .map(|wanted| all_texts(&frame).contains(&wanted))
        };
        assert_eq!(shown(10), [true, true, true]);
        assert_eq!(shown(5), [false, true, true]);
        assert_eq!(shown(4), [false, false, true]);
        assert_eq!(shown(2), [false, false, false]);
        // 本文の行の数は、下の端に見せた行の分だけ減る（スクロールと押した所の探しも同じ矩形を使う）。
        let document = raw_context_document(10);
        let metrics = window.content_metrics();
        let text_pane = document.text_pane(window).unwrap();
        assert_eq!(
            ClientBands::body_lines(text_pane.size().height(), metrics),
            7
        );
        let header = all_texts(&document.frame(window, palette()))
            .into_iter()
            .any(|text| text.starts_with("2 行目　引用符が閉じていない"));
        assert!(header);
    }

    #[test]
    fn raw_record_context_click_in_the_block_changes_nothing() {
        let window = view(800, 900, WindowPlacement::Normal);
        let mut document = raw_context_document(10);
        let pane = document.pane_rect(window).unwrap();
        let (layout, _) = document
            .record_layout(pane, window.content_metrics())
            .unwrap();
        let top = layout.block_top().unwrap();
        let before = (
            document.editor().unwrap().field().display(),
            document.selection,
            document.detail_offset(),
        );
        let at = PixelPoint::new(pane.origin().x() + 40, top + 4);
        assert_eq!(
            document.apply(pointing(at.x(), at.y(), SelectionMode::Collapse), window),
            DocumentEffect::Stay
        );
        document.apply(Intent::Release, window);
        document.apply(
            Intent::DoubleClick {
                at,
                count: ClickCount::Second,
            },
            window,
        );
        let after = (
            document.editor().unwrap().field().display(),
            document.selection,
            document.detail_offset(),
        );
        assert_eq!(after, before);
        // 本文の字を押せば、カーソルの棒は動く（下の端だけが読むだけ）。
        press_pane(&mut document, window, 0, SelectionMode::Collapse);
        assert_eq!(document.editor().unwrap().field().display().1.cursor(), 0);
    }

    #[test]
    fn raw_record_context_normal_detail_view_is_unchanged() {
        use crate::record_context::RecordContext;
        let window = view(800, 900, WindowPlacement::Normal);
        let mut document = raw_document();
        document.set_detail(DetailPane::Open);
        let before = document.frame(window, palette());
        document.set_record_context(RecordContext::new(
            1,
            (
                Some(Ok(String::from("name"))),
                Some(Ok(String::from("keep"))),
            ),
            Some((5, 9)),
        ));
        assert!(document.current_record_context().is_none());
        assert_eq!(document.text_pane(window), document.pane_rect(window));
        assert_eq!(document.frame(window, palette()), before);
    }

    #[test]
    fn raw_record_split_saves_short_and_empty_rows_without_padding() {
        let original = b"one,two,three\r\na,b,c\r\n\"keep\",001,\r";
        let mut document = opened_with(&table(&[
            &["one", "two", "three"],
            &["a", "b", "c"],
            &["keep", "001", ""],
        ]));
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.edit_record(1, "a,b,c");
        replace_record_field(&mut document, "a,b\nx\n\"\"");
        document.apply(Intent::Confirm, normal());
        assert_eq!(
            raw_saved(&document, original),
            b"one,two,three\r\na,b\r\nx\n\"\"\n\"keep\",001,\r"
        );
        document.show(
            0,
            table(&[
                &["one", "two", "three"],
                &["a", "b", "c"],
                &[],
                &[],
                &["keep", "001", ""],
            ]),
        );
        assert_eq!(document.view_row(1).unwrap().cells().len(), 1);
        assert_eq!(document.view_row(2).unwrap().cells().len(), 1);
        document.selection = Selection::at(CellPosition::new(0, 0));
        document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
        let inserted = b",one,two,three\r\n,a,b\r\n,x\n,\n,\"keep\",001,\r";
        assert_eq!(raw_saved(&document, original), inserted);
        document.apply(Intent::Undo, normal());
        assert_eq!(
            raw_saved(&document, original),
            b"one,two,three\r\na,b\r\nx\n\"\"\n\"keep\",001,\r"
        );
        document.apply(Intent::Redo, normal());
        assert_eq!(raw_saved(&document, original), inserted);
        document.apply(Intent::Undo, normal());
        document.apply(Intent::Undo, normal());
        assert_eq!(raw_saved(&document, original), original);
    }

    fn split_short_row_with_right_column() -> Document {
        let mut document = opened_with(&table(&[
            &["one", "two", "three"],
            &["a", "b", "c"],
            &["keep", "001", ""],
        ]));
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.edit_record(1, "a,b,c");
        replace_record_field(&mut document, "a,b\nx");
        document.apply(Intent::Confirm, normal());
        document.selection = Selection::at(CellPosition::new(1, 2));
        document.apply(Intent::InsertColumns(ColumnPlace::Right), normal());
        reread_short_split(&mut document);
        document
    }

    fn reread_short_split(document: &mut Document) {
        document.show(
            0,
            table(&[
                &["one", "two", "three"],
                &["a", "b", "c"],
                &[],
                &["keep", "001", ""],
            ]),
        );
    }

    #[test]
    fn raw_record_split_extensions_keep_the_rest_missing() {
        check_split_extension(false);
        check_split_extension(true);
    }

    fn check_split_extension(paste: bool) {
        let source = b"a,b,c,d,e\n1,2,3,4,5\n";
        let mut document = opened_with(&table(&[
            &["a", "b", "c", "d", "e"],
            &["1", "2", "3", "4", "5"],
        ]));
        document.report(JobReport::Finished(IndexSummary::new(2, None)));
        document.edit_record(1, "1,2,3,4,5");
        replace_record_field(&mut document, "1,2\nx");
        document.apply(Intent::Confirm, normal());
        document.show(
            0,
            table(&[&["a", "b", "c", "d", "e"], &["1", "2", "3", "4", "5"], &[]]),
        );
        document.selection = Selection::at(CellPosition::new(1, 2));
        if paste {
            let PasteRequest::Read { first_line, .. } = document.paste("z") else {
                panic!("read")
            };
            document.paste_rows(first_line, (&[CellRow::empty()], &[]), normal());
        } else {
            typed(&mut document, "z");
            document.apply(Intent::Confirm, normal());
        }
        let expected = b"a,b,c,d,e\n1,2\nx,,z\n";
        assert_eq!(raw_saved(&document, source), expected, "{paste}");
        document.apply(Intent::Undo, normal());
        assert_eq!(raw_saved(&document, source), b"a,b,c,d,e\n1,2\nx\n");
        document.apply(Intent::Redo, normal());
        assert_eq!(raw_saved(&document, source), expected);
    }

    #[test]
    fn raw_record_split_preserves_implicit_missing_before_an_inserted_column() {
        let mut document = split_short_row_with_right_column();
        for column in [1, 2] {
            assert_eq!(
                document.seen_cell(document.view_row(1).unwrap(), column),
                None
            );
            document.selection = Selection::at(CellPosition::new(1, column));
            assert_eq!(
                document.detail_content(&mut None),
                DetailContent::Missing,
                "{column}"
            );
        }
        document.selection = Selection::at(CellPosition::new(1, 3));
        assert_eq!(document.detail_content(&mut None), DetailContent::Value(""));
    }

    #[test]
    fn raw_record_split_added_empty_column_is_present_after_rereading() {
        let mut document = split_short_row_with_right_column();
        document.selection = Selection::at(CellPosition::new(1, 3));
        assert_eq!(document.detail_content(&mut None), DetailContent::Value(""));
        typed(&mut document, "new");
        document.apply(Intent::Confirm, normal());
        document.selection = Selection::at(CellPosition::new(1, 3));
        assert_eq!(
            document.detail_content(&mut None),
            DetailContent::Value("new")
        );
        document.apply(Intent::Undo, normal());
        assert_eq!(document.detail_content(&mut None), DetailContent::Value(""));
        document.apply(Intent::Undo, normal());
        reread_short_split(&mut document);
        assert_eq!(document.view_row(1).unwrap().cells().len(), 1);
        document.apply(Intent::Redo, normal());
        reread_short_split(&mut document);
        document.selection = Selection::at(CellPosition::new(1, 3));
        assert_eq!(document.detail_content(&mut None), DetailContent::Value(""));
    }

    #[test]
    fn raw_record_split_added_width_follows_moved_column_ids() {
        let mut document = split_short_row_with_right_column();
        let moved = document.columns.remove(3, 1);
        document.columns.restore(0, moved);
        reread_short_split(&mut document);
        assert_eq!(document.view_row(1).unwrap().cells().len(), 2);
        document.selection = Selection::at(CellPosition::new(1, 0));
        assert_eq!(document.detail_content(&mut None), DetailContent::Value(""));
        document.selection = Selection::at(CellPosition::new(1, 1));
        assert_eq!(
            document.detail_content(&mut None),
            DetailContent::Value("x")
        );
        document.selection = Selection::at(CellPosition::new(1, 2));
        assert_eq!(document.detail_content(&mut None), DetailContent::Missing);
        // 表示用の原本へ編集値を焼き込まない。
        assert_eq!(document.view_row(1).unwrap().values().get(1), Some(""));
    }

    #[test]
    fn raw_record_unchanged_or_cancelled_does_not_add_edits_or_history() {
        let mut document = raw_document();
        document.edit_record(1, "\"a\"b");
        assert!(document.editing_cell().is_none());
        document.apply(Intent::Confirm, normal());
        assert!(!document.has_unsaved());
        assert_eq!(document.history.undo_count(), 0);
        document.edit_record(1, "\"a\"b");
        replace_record_field(&mut document, "changed");
        document.apply(Intent::Cancel, normal());
        assert!(!document.has_unsaved());
        assert_eq!(document.history.undo_count(), 0);
    }

    #[test]
    fn raw_record_quote_only_repair_survives_a_later_cell_edit_and_undo() {
        let mut document = raw_document();
        document.edit_record(1, "\"a\"b");
        replace_record_field(&mut document, "ab");
        assert!(matches!(
            document.apply(Intent::Confirm, normal()),
            DocumentEffect::Read { .. }
        ));
        let repaired = document.edits.clone();
        assert_eq!(
            text_of(&document, RowId::Source(1), ColumnId::Source(0)),
            Some("ab")
        );
        document.apply(Intent::Edit(EditTarget::Cell), normal());
        replace_record_field(&mut document, "different");
        document.apply(Intent::Confirm, normal());
        document.apply(Intent::Undo, normal());
        assert_eq!(document.edits, repaired);
        document.apply(Intent::Undo, normal());
        assert!(document.edits.is_empty());
        document.apply(Intent::Redo, normal());
        assert_eq!(document.edits, repaired);
    }

    #[test]
    fn raw_record_splitting_and_trimming_are_one_undo_step() {
        let mut document = opened_with(&table(&[
            &["one", "two", "three"],
            &["a", "b", "c"],
            &["keep"],
        ]));
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        document.edit_record(1, "a,b,c");
        replace_record_field(&mut document, "a,b\nc,d,e");
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.history.undo_count(), 1);
        assert_eq!(document.rows.row_at(2), Some(RowId::Added(0)));
        assert_eq!(document.rows.row_at(3), Some(RowId::Source(2)));
        assert_eq!(
            document.edits.get(RowId::Source(1), ColumnId::Source(2)),
            Some(&CellValue::Absent)
        );
        assert_eq!(
            text_of(&document, RowId::Added(0), ColumnId::Source(2)),
            Some("e")
        );
        let after = (document.rows.clone(), document.edits.clone());
        document.selection = Selection::at(CellPosition::new(1, 0));
        document.apply(Intent::Undo, normal());
        assert_eq!(document.selection.cursor(), CellPosition::new(0, 0));
        assert!(document.rows.is_whole());
        assert!(document.edits.is_empty());
        document.apply(Intent::Redo, normal());
        assert_eq!((document.rows.clone(), document.edits.clone()), after);
    }

    #[test]
    fn raw_record_start_preserves_unsaved_edits_and_rejects_changed_columns() {
        let mut document = raw_document();
        typed(&mut document, "changed");
        document.apply(Intent::Confirm, normal());
        document.apply(moving(CursorStep::Up), normal());
        assert_eq!(document.record_edit_target(), None);
        assert_eq!(
            document.notice,
            Some(Notice::Record(RecordNotice::NeedsSave))
        );
        document.apply(Intent::Undo, normal());
        document.apply(Intent::InsertColumns(ColumnPlace::Right), normal());
        assert_eq!(document.record_edit_target(), None);
        assert_eq!(
            document.notice,
            Some(Notice::Record(RecordNotice::NeedsSave))
        );
    }
    #[test]
    fn roundtrip_confirmation_keeps_editing_blocked_until_cancelled() {
        let mut document = indexed_editable();
        document.begin_exporting();
        typed(&mut document, "blocked");
        assert!(!document.has_unsaved());
        document.cancel_export();
        typed(&mut document, "accepted");
        document.apply(Intent::Confirm, normal());
        assert!(document.has_unsaved());
    }
    #[test]
    fn roundtrip_cancel_releases_a_close_request_made_during_inspection() {
        let mut document = indexed_editable();
        document.begin_exporting();
        assert!(!document.ask_close());
        document.apply(Intent::Confirm, normal());
        assert_eq!(document.close_state(), CloseState::AfterSave);
        document.cancel_export();
        assert_eq!(document.close_state(), CloseState::Open);
        typed(&mut document, "editable");
        document.apply(Intent::Confirm, normal());
        assert!(document.has_unsaved());
    }

    #[test]
    fn roundtrip_warning_releases_close_wait_but_never_reopens_a_finished_window() {
        let mut document = indexed_editable();
        document.begin_exporting();
        document.ask_close();
        document.apply(Intent::Confirm, normal());
        assert!(document.await_export_confirmation());
        assert_eq!(document.close_state(), CloseState::Open);
        assert!(document.is_saving());
        document.ask_close();
        document.apply(Intent::Type('d'), normal());
        assert!(!document.await_export_confirmation());
        assert_eq!(document.close_state(), CloseState::Finished);
    }

    // 制御文字を含む固有値で、TSV往復と表示位置→原本同一性の取り違えも検出する。
    fn cut_matrix_grid() -> Vec<Vec<String>> {
        (0_usize..4)
            .map(|row| {
                (0_usize..4)
                    .map(|column| format!("{row},{column}\t\"\n"))
                    .collect()
            })
            .collect()
    }

    fn cut_matrix_source_record(document: &Document, line: usize) -> usize {
        match document.rows.row_at(u64::try_from(line).unwrap()).unwrap() {
            RowId::Source(record) => usize::try_from(record).unwrap(),
            RowId::Added(_) => panic!("unexpected added row"),
        }
    }

    fn cut_matrix_snapshot(document: &Document, original: &[Vec<String>]) -> Vec<Vec<String>> {
        (0_usize..4)
            .map(|line| {
                let record = cut_matrix_source_record(document, line);
                (0_usize..4)
                    .map(|display| {
                        let column = document.source_column(display);
                        String::from(
                            text_of(
                                document,
                                RowId::Source(u64::try_from(record).unwrap()),
                                ColumnId::Source(column),
                            )
                            .unwrap_or(&original[record][column]),
                        )
                    })
                    .collect()
            })
            .collect()
    }

    fn cut_matrix_read_lines(
        document: &Document,
        original: &[Vec<String>],
        first: u64,
        count: u64,
    ) -> Vec<CellRow> {
        (first..first + count)
            .map(|line| {
                CellRow::new(
                    &original[cut_matrix_source_record(document, usize::try_from(line).unwrap())],
                )
            })
            .collect()
    }

    fn cut_matrix_document(original: &[Vec<String>], mode: usize) -> Document {
        let cells = cell_rows(original);
        let mut document = closed(Document::open(
            String::from("matrix.csv"),
            summary(),
            None,
            cells,
        ));
        document.report(JobReport::Finished(IndexSummary::new(4, None)));
        if mode % 2 == 1 {
            document.apply(Intent::Type('修'), normal());
            document.apply(Intent::Confirm, normal());
        }
        if mode >= 2 {
            document.order = vec![3, 1, 0, 2];
            let moved = document.rows.remove(0, 1);
            document.rows.restore(3, moved);
        }
        document
    }

    // 実装のcovered集合や履歴を使わず、移動前の独立した表から元を消して先へ写す。
    fn cut_matrix_expected(
        before: &[Vec<String>],
        (height, width): (usize, usize),
        (source, target): (usize, usize),
    ) -> Vec<Vec<String>> {
        let (sy, sx, ty, tx) = (source / 4, source % 4, target / 4, target % 4);
        let mut expected = before.to_vec();
        for row in 0..height {
            for column in 0..width {
                expected[sy + row][sx + column].clear();
            }
        }
        for row in 0..height {
            for column in 0..width {
                expected[ty + row][tx + column] = before[sy + row][sx + column].clone();
            }
        }
        expected
    }

    fn cut_matrix_run_case(
        (height, width): (usize, usize),
        (source, target): (usize, usize),
        mode: usize,
    ) {
        let original = cut_matrix_grid();
        let mut document = cut_matrix_document(&original, mode);
        let before = cut_matrix_snapshot(&document, &original);
        let (sy, sx, ty, tx) = (source / 4, source % 4, target / 4, target % 4);
        let expected = cut_matrix_expected(&before, (height, width), (source, target));
        let pos = |row, column| CellPosition::new(u64::try_from(row).unwrap(), column);
        document.selection = Selection::at(pos(sy, sx))
            .moved(pos(sy + height - 1, sx + width - 1), SelectionMode::Extend);
        let DocumentEffect::Copy { first_line, count } = document.apply(Intent::Cut, normal())
        else {
            panic!("cut did not read");
        };
        let read = cut_matrix_read_lines(&document, &original, first_line, count);
        let text = String::from(document.copy_text(first_line, &read, &[]).unwrap().as_str());
        assert_eq!(cut_matrix_snapshot(&document, &original), before);
        document.selection = Selection::at(pos(ty, tx));
        let PasteRequest::Read {
            first_line: paste_first,
            count: paste_count,
        } = document.paste(&text)
        else {
            panic!("paste did not read");
        };
        let read_target = cut_matrix_read_lines(&document, &original, paste_first, paste_count);
        let revision = document.history.revision();
        document.paste_rows(paste_first, (&read_target, &[]), normal());
        assert_eq!(
            cut_matrix_snapshot(&document, &original),
            expected,
            "size={height}x{width} from={source} to={target} mode={mode}"
        );
        if before == expected {
            assert_eq!(document.history.revision(), revision);
            return;
        }
        document.apply(Intent::Undo, normal());
        assert_eq!(
            cut_matrix_snapshot(&document, &original),
            before,
            "undo size={height}x{width} from={source} to={target} mode={mode}"
        );
        document.apply(Intent::Redo, normal());
        assert_eq!(
            cut_matrix_snapshot(&document, &original),
            expected,
            "redo size={height}x{width} from={source} to={target} mode={mode}"
        );
    }

    // 4×4内の1〜3行/列、全始点の組×編集有無×行列順変更有無 = 3,364条件。
    #[test]
    fn every_small_cut_overlap_matches_snapshot_move_and_one_undo_redo() {
        let mut cases = 0_usize;
        for dimensions in 0_usize..9 {
            let (height, width) = (dimensions / 3 + 1, dimensions % 3 + 1);
            let starts: Vec<usize> = (0_usize..16)
                .filter(|&at| at / 4 + height <= 4 && at % 4 + width <= 4)
                .collect();
            for combination in 0..starts.len() * starts.len() * 4 {
                let pair = combination / 4;
                cut_matrix_run_case(
                    (height, width),
                    (starts[pair / starts.len()], starts[pair % starts.len()]),
                    combination % 4,
                );
                cases += 1;
            }
        }
        assert_eq!(cases, 3364);
    }
    fn history_matrix_source() -> Vec<Vec<String>> {
        (0_u8..3)
            .map(|row| vec![format!("r{row}"), format!("日本{row}")])
            .collect()
    }

    fn history_matrix_read(document: &mut Document, source: &[Vec<String>]) {
        let rows = (0..document.rows.len(3))
            .map(|line| match document.rows.row_at(line).unwrap() {
                RowId::Source(row) => CellRow::new(&source[usize::try_from(row).unwrap()]),
                RowId::Added(_) => CellRow::empty(),
            })
            .collect();
        document.show(0, rows);
    }

    fn history_matrix_cell(
        document: &Document,
        source: &[Vec<String>],
        row: RowId,
        column: usize,
    ) -> String {
        let original = match row {
            RowId::Source(index) => source[usize::try_from(index).unwrap()][column].as_str(),
            RowId::Added(_) => "",
        };
        String::from(text_of(document, row, ColumnId::Source(column)).unwrap_or(original))
    }

    fn history_matrix_snapshot(document: &Document, source: &[Vec<String>]) -> Vec<Vec<String>> {
        (0..document.rows.len(3))
            .map(|line| {
                let row = document.rows.row_at(line).unwrap();
                (0_usize..2)
                    .map(|column| history_matrix_cell(document, source, row, column))
                    .collect()
            })
            .collect()
    }

    fn history_matrix_step(
        document: &mut Document,
        model: &mut Vec<Vec<String>>,
        rng: &mut Xorshift,
        step: u32,
    ) {
        let row = rng.below(model.len());
        let column = rng.below(2);
        document.select(
            CellPosition::new(u64::try_from(row).unwrap(), column),
            SelectionMode::Collapse,
        );
        match rng.below(3) {
            0 if model.len() < 9 => {
                document.apply(Intent::InsertRows(RowPlace::Above), normal());
                model.insert(row, vec![String::new(), String::new()]);
            }
            1 if model.len() > 1 => {
                document.apply(Intent::RemoveRows, normal());
                model.remove(row);
            }
            _ => {
                let value = format!("edit-{step}");
                typed(document, &value);
                document.apply(Intent::Confirm, normal());
                model[row][column] = value;
            }
        }
    }

    fn history_matrix_branch(
        document: &mut Document,
        source: &[Vec<String>],
        expected: &[Vec<String>],
    ) {
        for _back in 0_u8..12 {
            document.apply(Intent::Undo, normal());
        }
        history_matrix_read(document, source);
        document.select(CellPosition::new(0, 0), SelectionMode::Collapse);
        typed(document, "new-branch");
        document.apply(Intent::Confirm, normal());
        let mut branched = expected.to_vec();
        branched[0][0] = String::from("new-branch");
        assert_eq!(history_matrix_snapshot(document, source), branched);
        document.apply(Intent::Redo, normal());
        assert_eq!(document.notice, Some(Notice::NothingToRedo));
        assert_eq!(history_matrix_snapshot(document, source), branched);
    }

    fn history_matrix_run(seed: u64, source: &[Vec<String>]) {
        let mut rng = Xorshift(seed * 0x1_0001);
        let mut document = closed(Document::open(
            String::from("history.csv"),
            summary(),
            None,
            cell_rows(source),
        ));
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        let mut model = source.to_vec();
        let mut states = vec![model.clone()];
        for step in 0_u32..24 {
            history_matrix_read(&mut document, source);
            history_matrix_step(&mut document, &mut model, &mut rng, step);
            assert_eq!(
                history_matrix_snapshot(&document, source),
                model,
                "seed {seed}, step {step}"
            );
            states.push(model.clone());
        }
        for expected in states.iter().rev().skip(1) {
            document.apply(Intent::Undo, normal());
            assert_eq!(
                &history_matrix_snapshot(&document, source),
                expected,
                "undo seed {seed}"
            );
        }
        for expected in states.iter().skip(1) {
            document.apply(Intent::Redo, normal());
            assert_eq!(
                &history_matrix_snapshot(&document, source),
                expected,
                "redo seed {seed}"
            );
        }
        history_matrix_branch(&mut document, source, &states[12]);
    }

    /// 挿入/削除/セル編集を混ぜても、各手と全Undo/Redoが独立した表に一致する。
    #[test]
    fn mixed_row_edits_match_a_reference_through_undo_and_redo() {
        let source = history_matrix_source();
        for seed in 1_u64..=64 {
            history_matrix_run(seed, &source);
        }
    }
    fn column_history_snapshot(document: &Document, source: &[Vec<String>]) -> Vec<Vec<String>> {
        source
            .iter()
            .enumerate()
            .map(|(row, cells)| {
                (0..document.widths.columns().len())
                    .map(|at| {
                        let column = document.columns.column_at(at).unwrap();
                        let original = match column {
                            ColumnId::Source(index) => cells[index].as_str(),
                            ColumnId::Added(_) => "",
                        };
                        String::from(
                            text_of(document, RowId::Source(u64::try_from(row).unwrap()), column)
                                .unwrap_or(original),
                        )
                    })
                    .collect()
            })
            .collect()
    }

    fn column_history_move(document: &mut Document, model: &mut [Vec<String>], column: usize) {
        let width = model[0].len();
        let before = if column == 0 { width } else { 0 };
        document.move_columns_in_file(column..=column, before, normal());
        let at = if column == 0 { width - 1 } else { 0 };
        for cells in model {
            let value = cells.remove(column);
            cells.insert(at, value);
        }
    }

    fn column_history_step(
        document: &mut Document,
        model: &mut [Vec<String>],
        rng: &mut Xorshift,
        step: u32,
    ) {
        let row = rng.below(model.len());
        let column = rng.below(model[0].len());
        document.select(
            CellPosition::new(u64::try_from(row).unwrap(), column),
            SelectionMode::Collapse,
        );
        match rng.below(4) {
            0 if model[0].len() < 9 => {
                document.apply(Intent::InsertColumns(ColumnPlace::Left), normal());
                for cells in model {
                    cells.insert(column, String::new());
                }
            }
            1 if model[0].len() > 1 => {
                document.apply(Intent::RemoveColumns, normal());
                for cells in model {
                    cells.remove(column);
                }
            }
            2 if model[0].len() > 1 => column_history_move(document, model, column),
            _ => {
                let value = format!("column-edit-{step}");
                typed(document, &value);
                document.apply(Intent::Confirm, normal());
                model[row][column] = value;
            }
        }
    }

    fn column_history_branch(
        document: &mut Document,
        source: &[Vec<String>],
        expected: &[Vec<String>],
    ) {
        for _back in 0_u8..16 {
            document.apply(Intent::Undo, normal());
        }
        history_matrix_read(document, source);
        document.select(CellPosition::new(0, 0), SelectionMode::Collapse);
        typed(document, "new-column-branch");
        document.apply(Intent::Confirm, normal());
        let mut branched = expected.to_vec();
        branched[0][0] = String::from("new-column-branch");
        assert_eq!(column_history_snapshot(document, source), branched);
        document.apply(Intent::Redo, normal());
        assert_eq!(document.notice, Some(Notice::NothingToRedo));
        assert_eq!(column_history_snapshot(document, source), branched);
    }

    fn column_history_run(seed: u64, source: &[Vec<String>]) {
        let mut rng = Xorshift(seed * 0x1_0001);
        let mut document = closed(Document::open(
            String::from("column-history.csv"),
            summary(),
            None,
            cell_rows(source),
        ));
        document.report(JobReport::Finished(IndexSummary::new(3, None)));
        let mut model = source.to_vec();
        let mut states = vec![model.clone()];
        for step in 0_u32..32 {
            history_matrix_read(&mut document, source);
            column_history_step(&mut document, &mut model, &mut rng, step);
            assert_eq!(
                column_history_snapshot(&document, source),
                model,
                "seed {seed}, step {step}"
            );
            states.push(model.clone());
        }
        for expected in states.iter().rev().skip(1) {
            document.apply(Intent::Undo, normal());
            assert_eq!(
                &column_history_snapshot(&document, source),
                expected,
                "undo seed {seed}"
            );
        }
        for expected in states.iter().skip(1) {
            document.apply(Intent::Redo, normal());
            assert_eq!(
                &column_history_snapshot(&document, source),
                expected,
                "redo seed {seed}"
            );
        }
        column_history_branch(&mut document, source, &states[16]);
    }

    /// 列挿入/削除/移動/編集と各手の履歴を、独立した値の表で照合する。
    #[test]
    fn mixed_column_edits_match_a_reference_through_undo_and_redo() {
        let source = history_matrix_source();
        for seed in 1_u64..=64 {
            column_history_run(seed, &source);
        }
    }

    #[test]
    fn column_menu_hover_uses_the_click_area() {
        let mut document = three();
        let window = normal();
        let bars = document.bars(window);
        let y = bars.body().origin().y() + bars.fixed().header() / 2;
        let at = (0..400)
            .map(|x| PixelPoint::new(x, y))
            .find(|&p| document.query_column_at(p, window) == Some(1))
            .unwrap();
        assert!(document.hover(Some(at), window));
        let shown = fills(&document.frame(window, palette()), palette().button_hover());
        assert!(shown.iter().any(|area| contains_point(*area, at)));
        assert!(document.hover(None, window));
        assert!(fills(&document.frame(window, palette()), palette().button_hover()).is_empty());
    }

    #[test]
    fn column_menu_counts_raw_values_across_filters_and_restores_checks() {
        use crate::{command_palette::CommandPalette, row_query::RowQuery};
        let mut scan = RowQuery::distinct(1);
        for value in [Some("001"), Some("001"), Some("1"), Some(""), None] {
            assert!(scan.push(0, &[value.map(String::from)]));
        }
        let mut doc = three();
        doc.project(Some(
            RowQuery::parse(":filter 1 text in +303031; filter 2 text = Tokyo", 2)
                .unwrap()
                .finish(),
        ));
        let mut menu = CommandPalette::column_menu(1, Language::Japanese);
        menu.click(0, 0);
        menu.show_values(scan.finish(), &doc);
        assert_eq!(menu.column_aside(2).as_deref(), Some("全行の件数"));
        for (index, expected, checked) in [(3, "1", false), (4, "2", true), (5, "1", false)] {
            assert_eq!(menu.column_aside(index).as_deref(), Some(expected));
            assert_eq!(menu.column_checked(index), Some(checked));
        }
        menu.insert_text("00");
        assert_eq!(menu.column_aside(3).as_deref(), Some("2"));
        menu.click(2, 0);
        menu.click(0, 0);
        assert_eq!(
            doc.column_query(menu.query()),
            ":filter 1 text in; filter 2 text = Tokyo"
        );
    }

    #[test]
    fn column_menu_scrolling_keeps_actions_clickable() {
        use crate::{
            command_palette::CommandPalette, palette_layout::PaletteLayout, row_query::RowQuery,
        };
        let mut scan = RowQuery::distinct(1);
        for index in 0_usize..35 {
            assert!(scan.push(0, &[Some(format!("{index:02}"))]));
        }
        let mut menu = CommandPalette::column_menu(1, Language::Japanese);
        menu.click(0, 0);
        menu.show_values(scan.finish(), &three());
        menu.click(31, 0);
        let layout = PaletteLayout::new(normal(), &menu);
        assert!(layout.first() > 0);
        assert_eq!(layout.item_at(layout.row(0).origin()), Some(0));
        assert_eq!(layout.item_at(layout.row(2).origin()), Some(2));
        assert_eq!(
            layout.item_at(layout.row(layout.visible() - 1).origin()),
            Some(31)
        );
        menu.click(0, 0);
        let applied = RowQuery::parse(menu.query(), 1).unwrap();
        assert!(!applied.accepts("28"));
        assert!(applied.accepts("27"));
    }
}
