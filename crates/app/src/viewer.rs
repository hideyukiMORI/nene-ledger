//! 窓が描く相手。画面の状態と、裏の索引の仕事と、範囲の読み取りを結ぶ。

use core::ops::Range;

use nene_ledger_application::cell_row::CellRow;
use nene_ledger_application::clipboard_text::ClipboardText;
use nene_ledger_application::close_state::CloseState;
use nene_ledger_application::column_task::ColumnTask;
use nene_ledger_application::columns_notice::ColumnsNotice;
use nene_ledger_application::command_id::CommandId;
use nene_ledger_application::command_palette::CommandPalette;
use nene_ledger_application::cut_record::CutRecord;
use nene_ledger_application::detail_key::DetailKey;
use nene_ledger_application::document::{Document, MAX_PASTE_CELLS};
use nene_ledger_application::document_effect::DocumentEffect;
use nene_ledger_application::export_format::ExportFormat;
use nene_ledger_application::export_notice::ExportNotice;
use nene_ledger_application::format_summary::FormatSummary;
use nene_ledger_application::formula_place::FormulaPlace;
use nene_ledger_application::formula_recall::remember;
use nene_ledger_application::guide_note::GuideNote;
use nene_ledger_application::index_summary::IndexSummary;
use nene_ledger_application::intent::Intent;
use nene_ledger_application::job_progress::JobProgress;
use nene_ledger_application::job_report::JobReport;
use nene_ledger_application::note_tone::NoteTone;
use nene_ledger_application::notice::Notice;
use nene_ledger_application::outside_change::OutsideChange;
use nene_ledger_application::outside_notice::OutsideNotice;
use nene_ledger_application::palette_layout::PaletteLayout;
use nene_ledger_application::palette_mode::PaletteMode;
use nene_ledger_application::palette_outcome::PaletteOutcome;
use nene_ledger_application::paste_request::PasteRequest;
use nene_ledger_application::pointer_shape::PointerShape;
use nene_ledger_application::reading_aspect::ReadingAspect;
use nene_ledger_application::reading_choice::ReadingChoice;
use nene_ledger_application::reading_memory_notice::ReadingMemoryNotice;
use nene_ledger_application::root_command::RootCommand;
use nene_ledger_application::rows_notice::RowsNotice;
use nene_ledger_application::save_problem::SaveProblem;
use nene_ledger_application::save_target::SaveTarget;
use nene_ledger_application::selection_mode::SelectionMode;
use nene_ledger_application::selection_totals::SelectionTotals;
use nene_ledger_application::session::Session;
use nene_ledger_application::settings_failure::SettingsFailure;
use nene_ledger_application::sheet_notice::SheetNotice;
use nene_ledger_application::theme_state::ThemeState;
use nene_ledger_application::ticker::Ticker;
use nene_ledger_application::totals_request::TotalsRequest;
use nene_ledger_application::window_view::WindowView;
use nene_ledger_application::zoom_level::ZoomLevel;
use nene_ledger_application::{export_scope::ExportScope, export_view::ExportView};
use nene_ledger_core::char_advances::CharAdvances;
use nene_ledger_core::column_split::Splitter;
use nene_ledger_core::failure_check_word::FailureCheckWord;
use nene_ledger_core::failure_start_word::FailureStartWord;
use nene_ledger_core::find_query::FindQuery;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::language_choice::LanguageChoice;
use nene_ledger_core::text_format::TextFormat;
use std::path::{Path, PathBuf};

use crate::finishing_job::FinishingJob;
use nene_ledger_application::found_cell::FoundCell;
use nene_ledger_application::prepared_replacement::PreparedReplacement;
use nene_ledger_core::frame::Frame;
use nene_ledger_core::order_run::OrderRun;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::preedit::Preedit;
use nene_ledger_scan::index_job::IndexJob;
use nene_ledger_scan::index_outcome::IndexOutcome;
use nene_ledger_scan::range_job::RangeJob;
use nene_ledger_scan::range_outcome::RangeOutcome;
use nene_ledger_scan::scan_failure::ScanFailure;
use nene_ledger_store::save_failure::SaveFailure;
use nene_ledger_store::save_job::SaveJob;

use crate::encoding_inspection::EncodingInspection;
use crate::encoding_snapshot::EncodingSnapshot;
use crate::exporting::start_exporting;
use crate::failure_text;
use crate::find_fold::FindFold;
use crate::open_palette::OpenPalette;
use crate::other_pane::OtherPane;
use crate::preferences::Preferences;
use crate::reader::Reader;
use crate::replace_fold::ReplaceFold;
use crate::rows::WINDOW_RECORDS;
use crate::save_request::SaveRequest;
#[cfg(not(windows))]
use crate::saving::suggested_entry;
#[cfg(not(windows))]
use crate::saving::suggested_export_entry;
#[cfg(windows)]
use crate::saving::suggested_export_target;
#[cfg(windows)]
use crate::saving::suggested_target;
use crate::saving::{
    SavingFailure, describe, export_notice_of, problem_of, start_saving, start_saving_as,
};
use crate::structure_fold::StructureFold;
use crate::totals_fold::TotalsFold;
use crate::warn;
use crate::workers::Workers;
use crate::write_destination::WriteDestination;
use nene_ledger_application::encoding_issue::EncodingIssue;
use nene_ledger_application::encoding_listing::EncodingListing;
use nene_ledger_application::encoding_page_request::EncodingPageRequest;
use nene_ledger_application::encoding_target::EncodingTarget;
use nene_ledger_application::query_results::QueryResults;
use nene_ledger_application::row_query::RowQuery;
use nene_ledger_application::write_kind::WriteKind;
use nene_ledger_store::encoding_check_failure::EncodingCheckFailure;
use nene_ledger_store::encoding_check_job::EncodingCheckJob;

/// 列の分割の段で先に見せる、見本の行の数（ADR 0037 の決定 2）。
const PREVIEW_ROWS: usize = 6;

/// 窓が描く相手（`Session` の実装）。状態は application、索引の仕事と読み取りは scan が持ち、ここは結ぶだけ（ARC-006）。
#[derive(Debug)]
pub(crate) struct Viewer {
    document: Document,
    job: IndexJob,
    ticker: Option<Box<dyn Ticker>>,
    /// カーソルの枠の動きを進める道具（無ければ動かさない・ADR 0045）。
    focus: Option<crate::focus_follow::FocusFollow>,
    reader: Reader,
    preferences: Preferences,
    reading_memory: crate::reading_memory::ReadingMemory,
    palette: Option<OpenPalette>,
    startup: Option<nene_ledger_application::startup_prompt::StartupPrompt>,
    totals: Option<RangeJob<TotalsFold>>,
    /// 原本の構造上の問題を一度の背景走査で数える（ADR 0038）。
    structure: Option<RangeJob<StructureFold>>,
    /// 裏で回っている検索の 1 回分（ADR 0030 の決定 4）。
    finding: Option<FinishingJob<FindFold, FoundCell>>,
    /// 裏で回っている全部の置換の数え（ADR 0030 の決定 6）。
    replacing: Option<FinishingJob<ReplaceFold, PreparedReplacement>>,
    /// 前に置き換えた文字（次に置換の欄を開くときに入れておく）。
    replacement: String,
    /// パレットで最近使った操作（新しい順・この窓の間だけ・GitHub Issue #309）。
    recent_commands: Vec<CommandId>,
    fullscreen_requested: bool,
    pair: Option<Box<crate::pane_pair::PanePair>>,
    pane_window: Option<WindowView>,
    pane_requested: Option<nene_ledger_core::pane_command::PaneCommand>,
    /// 書いた式の履歴（新しい順・窓を閉じるまで・式で列を作る段の ↑ ↓ で呼び戻す・ADR 0046 の補足）。
    formula_history: Vec<String>,
    /// 検索と置換の欄が開いている間の、表の印の問い（欄の文字と条件が変わったときだけ作り直す・描くたびに正規表現を
    /// 組み立てない・GitHub Issue #189）。
    found: Option<FindQuery>,
    /// 読み方を試している間の、元の画面（Esc で戻す・Issue #52）。
    trial: Option<Document>,
    /// 裏で回っている保存（ADR 0026 の決定 6）。
    saving: Option<SaveJob>,
    /// 背景検査から完了まで保持する一回の要求。別名先の印も確認前のまま持つ。
    active_save: Option<SaveRequest>,
    /// 裏で回っている保存が書き出しなら、その形式（終わっても窓は元のファイルのまま・ADR 0036 の決定 3）。
    exporting: Option<(ExportFormat, WriteDestination)>,
    pending_export: Option<(ExportFormat, WriteDestination)>,
    pending_save: Option<SaveRequest>,
    vim_search: Option<(bool, u64)>,
    pending_rule: Option<crate::match_rule_file::MatchRuleFile>,
    table_match: Option<crate::table_match::TableMatch>,
    /// 検査の結果を 2 つのファイルに書き出す段（ADR 0053）。
    check_split: Option<crate::check_split_task::CheckSplitTask>,
    /// 前の実行の記録と比べる段（ADR 0054 の決定 7）。
    check_compare: Option<crate::check_compare_task::CheckCompareTask>,
    /// 確かめた手順（二度目の Enter で当てるか書く・ADR 0052 の決定 5）。
    pending_procedure: Option<crate::procedure_file::ProcedureFile>,
    /// 当てている途中の手順（止めたら当てる前の表に戻す）。
    procedure_run: Option<crate::procedure_run::ProcedureRun>,
    /// この表で最後に始めた書き出し（手順の `output` の後の字と、選んだ範囲ならそのときの列の選び方・手順の保存に使う）。
    last_output: Option<(String, Option<Vec<String>>)>,
    /// この窓で最後に結果を出した照合の命令と、照合した隣の表のファイル（手順の保存に使う。隣が別の表に替われば使わない・#1489）。
    last_match: Option<(String, Option<std::path::PathBuf>)>,
    /// 複数の列でまとめて集計する段（ADR 0055 の決定 2）。
    group: Option<crate::group_task::GroupTask>,
    summary_job: Option<EncodingCheckJob<Vec<String>>>,
    summary_key: Option<(u64, String)>,
    row_job: Option<EncodingCheckJob<QueryResults>>,
    // 中止済みの結果は表示しない。次の走査・書込み・読み直しまでに必ず回収する。
    stopping_query: Option<EncodingCheckJob<QueryResults>>,
    cp932: nene_ledger_application::cp932::Cp932,
    query_revision: u64,
    inspection: Option<EncodingInspection>,
    inspection_number: u64,
    inspection_target: Option<EncodingTarget>,
    inspection_selection: Option<(u64, ExportView)>,
    /// 直前の意図をパレットが受けたか（パレットの項目を押して閉じた直後の 2 度目の押しを、表のダブルクリックにしない）。
    palette_took_last: bool,
    /// OS の文字の倍率（百分率・起動時に読む・設定の段に掛ける・A11Y-03・GitHub Issue #263）。
    text_scale: u32,
}

impl Viewer {
    pub(crate) fn new(
        document: Document,
        workers: Workers,
        reader: Reader,
        preferences: Preferences,
    ) -> Self {
        let (job, ticker) = workers.into_parts();
        Self::from_parts(document, (job, Some(ticker)), reader, preferences)
    }

    fn from_parts(
        mut document: Document,
        (job, ticker): (IndexJob, Option<Box<dyn Ticker>>),
        reader: Reader,
        preferences: Preferences,
    ) -> Self {
        document.set_detail(preferences.settings().detail());
        document.set_language(preferences.language());
        document.set_detail_lines(preferences.settings().detail_lines());

        Self {
            document,
            job,
            ticker,
            focus: None,
            reader,
            preferences,
            reading_memory: crate::reading_memory::ReadingMemory::without_store(),
            palette: None,
            startup: None,
            totals: None,
            structure: None,
            finding: None,
            replacing: None,
            replacement: String::new(),
            recent_commands: Vec::new(),
            fullscreen_requested: false,
            pair: None,
            pane_window: None,
            pane_requested: None,
            formula_history: Vec::new(),
            found: None,
            trial: None,
            saving: None,
            active_save: None,
            exporting: None,
            pending_export: None,
            pending_save: None,
            vim_search: None,
            row_job: None,
            table_match: None,
            check_split: None,
            check_compare: None,
            pending_procedure: None,
            procedure_run: None,
            last_output: None,
            last_match: None,
            group: None,
            pending_rule: None,
            summary_job: None,
            summary_key: None,
            stopping_query: None,
            cp932: nene_ledger_application::cp932::Cp932::new(
                nene_ledger_store::encoding::cp932_encodable,
            ),
            query_revision: 0,
            inspection: None,
            inspection_number: 0,
            inspection_target: None,
            inspection_selection: None,
            palette_took_last: false,
            text_scale: 100,
        }
    }

    pub(crate) fn with_reading_memory(
        self,
        reading_memory: crate::reading_memory::ReadingMemory,
    ) -> Self {
        Self {
            reading_memory,
            ..self
        }
    }

    /// 引数なし起動だけ、編集より前に入口を置く。
    pub(crate) fn with_startup(mut self, enabled: bool) -> Self {
        if enabled {
            self.read_window(0);
            self.startup = Some(
                nene_ledger_application::startup_prompt::StartupPrompt::new(cfg!(windows))
                    .in_language(self.preferences.language()),
            );
        }
        self
    }

    fn startup_intent(&mut self, intent: Intent, view: WindowView) {
        use nene_ledger_application::startup_choice::StartupChoice;
        if intent == Intent::Root(RootCommand::NewTable) {
            self.open_new_window();
            return;
        }
        let choice = self
            .startup
            .as_mut()
            .and_then(|prompt| prompt.apply(intent, view));
        match choice {
            Some(StartupChoice::NewTable) => {
                self.startup = None;
            }
            Some(StartupChoice::OpenFile) => self.open_startup_file(),
            None => {}
        }
        if self.startup.is_none() {
            self.refresh(view);
        }
    }

    fn open_startup_file(&mut self) {
        #[cfg(not(windows))]
        self.document.notify(Notice::NoFileChooser);
        #[cfg(windows)]
        if let Some(path) = nene_ledger_ui_win32::desktop::choose_file(self.preferences.language())
            && let Err(message) = self.replace_startup_file(&path)
        {
            crate::report(&message);
        }
    }

    /// 入口の空表だけを取り替える。全準備が成功するまで現在の表を変えない。
    #[cfg(windows)]
    fn replace_startup_file(&mut self, path: &Path) -> Result<(), String> {
        if let Some(mut next) = self.prepare_pane(path)? {
            self.swap_table(&mut next);
        }
        Ok(())
    }

    /// 別の原本を開く。取消・失敗では現在の表にも隣の表にも触れない。
    fn prepare_pane(&self, path: &Path) -> Result<Option<Box<Self>>, String> {
        let language = self.preferences.language();
        let Some((start, source)) =
            crate::prepare_file(path).map_err(|failure| crate::describe(&failure, language))?
        else {
            return Ok(None);
        };
        let wakeup = self.reader.wakeup();
        let copy = source
            .try_clone()
            .map_err(|failure| crate::describe(&crate::OpenFailure::Scan(failure), language))?;
        let job = IndexJob::spawn(
            copy,
            start.format,
            nene_ledger_scan::block_size::BlockSize::MEBIBYTE,
            wakeup.clone(),
        )
        .map_err(|failure| {
            failure_text::start(
                language,
                FailureStartWord::IndexFailed,
                &[&format!("{failure:?}")],
            )
        })?;
        let reader = Reader::new((source, start.path, start.stamp), start.format, wakeup);
        let mut document = start.document;
        document.set_detail(self.preferences.settings().detail());
        document.set_language(self.preferences.language());
        document.set_detail_lines(self.preferences.settings().detail_lines());
        if let Some(advances) = self.document.advances() {
            document.set_advances(advances);
        }
        let next = Self::from_parts(document, (job, None), reader, self.preferences.for_pane())
            .with_reading_memory(start.memory);
        Ok(Some(Box::new(next)))
    }

    /// 原本に結び付いた仕事ごと入れ替える。時計、表示設定、操作と式の履歴は窓に残す。
    fn swap_table(&mut self, next: &mut Self) {
        use core::mem::swap;
        swap(self, next);
        swap(&mut self.pane_window, &mut next.pane_window);
        swap(&mut self.ticker, &mut next.ticker);
        swap(&mut self.focus, &mut next.focus);
        swap(&mut self.preferences, &mut next.preferences);
        swap(&mut self.formula_history, &mut next.formula_history);
        swap(&mut self.recent_commands, &mut next.recent_commands);
        swap(&mut self.text_scale, &mut next.text_scale);
        self.document.set_language(self.preferences.language());
        self.sync_focus_time();
        self.sync_ticker();
    }

    fn remember_reading(&mut self, explicit: bool) {
        if let Some(notice) = self
            .reading_memory
            .remember(&self.reader, &self.document, explicit)
        {
            self.document.notify(notice);
        }
    }

    /// カーソルの枠の動きを `follow` の時計で進める窓（ADR 0045）。設定で見せるとしていれば、ここから動かす。
    pub(crate) fn with_focus_follow(mut self, follow: crate::focus_follow::FocusFollow) -> Self {
        self.focus = Some(follow);
        self.sync_focus_time();
        self
    }

    /// カーソルの枠の動きの時間を、設定から画面の状態へ渡す。進める道具が無ければ動かさない（枠が途中で止まらないように）。
    fn sync_focus_time(&mut self) {
        let time = self
            .focus
            .as_ref()
            .and_then(|_| self.preferences.settings().focus_duration());
        self.document.set_focus_time(time);
    }

    /// カーソルの枠の動きを見せるかを切り替えて、設定に残す（パレット・ADR 0045）。
    fn toggle_focus_motion(&mut self) {
        let on = !self.preferences.settings().focus_motion();
        let saved = self.preferences.set_focus_motion(on);
        self.sync_focus_time();
        self.notify_saved(Notice::FocusMotion(on), saved);
    }

    /// OS の文字の倍率 `percent`（百分率）を掛ける窓（起動時に OS から読んだ値・A11Y-03・GitHub Issue #263）。
    pub(crate) fn with_text_scale(self, percent: u32) -> Self {
        Self {
            text_scale: percent,
            ..self
        }
    }

    /// 書き換えの保存を裏で始める。始められなければ理由を知らせる。
    fn start_saving(&mut self) {
        self.start_save_request(SaveRequest::Original { confirmed: false });
    }

    /// 隣で開いている原本と、隣で書込み中の出力先を保護する。
    fn reserved_by_other(&self, path: &Path) -> bool {
        self.other_table().is_some_and(|other| {
            crate::file_locations::same_file(other.reader.path(), path) || other.writing_to(path)
        })
    }

    fn writing_to(&self, path: &Path) -> bool {
        let same =
            |target: &Path| target == path || crate::file_locations::same_file(Some(target), path);
        self.active_save
            .iter()
            .chain(&self.pending_save)
            .any(|request| matches!(request, SaveRequest::As(target) if same(target.path())))
            || self
                .exporting
                .iter()
                .chain(&self.pending_export)
                .any(|(_, target)| same(target.path()))
    }

    /// 一回の保存要求を実行し、確認が必要なら保存先の印ごと保持する。
    fn start_save_request(&mut self, request: SaveRequest) {
        if let SaveRequest::As(destination) = &request
            && self.reserved_by_other(destination.path())
        {
            self.document.save_failed(SaveProblem::Locked);
            return;
        }
        self.stopping_query = None;
        self.inspection = None;
        self.inspection_selection = None;
        self.inspection_target = Some(EncodingTarget::new(
            WriteKind::Save,
            self.reader.format().encoding(),
        ));
        let result = match &request {
            SaveRequest::Original { confirmed } => {
                start_saving(self.document.changes(), &self.reader, *confirmed)
            }
            SaveRequest::As(destination) => {
                start_saving_as(self.document.changes(), &self.reader, destination)
            }
        };
        match result {
            Ok(job) => {
                self.active_save = Some(request);
                self.saving = Some(job);
                self.document.begin_saving();
            }
            Err(failure) => self.saving_failed(&failure),
        }
    }

    /// 背景検査の警告へ移り、閉じる要求と編集禁止を確認が終わるまで保つ。
    fn await_save_confirmation(&mut self, count: u64, request: SaveRequest) {
        if !self.document.await_save_confirmation() {
            return;
        }
        self.pending_save = Some(request);
        self.palette = Some(self.opened(
            CommandPalette::open_roundtrip_warning(
                self.preferences.language(),
                count,
                nene_ledger_application::write_kind::WriteKind::Save,
                self.reader.format().encoding(),
            ),
            self.preferences.theme().palette(),
        ));
    }

    fn saving_failed(&mut self, failure: &SavingFailure) {
        warn(&describe(failure, self.preferences.language()));
        self.document
            .save_failed(problem_of(failure, self.reader.format().encoding()));
        self.check_outside();
    }

    /// Ctrl+O：開くファイルを選ばせ、新しい窓で開く（落としたファイルと同じ作り・GitHub Issue #344）。Windows は OS の
    /// 「ファイルを開く」画面、X11 は選ぶ画面が無いので知らせる。
    fn open_chosen_file(&mut self) {
        #[cfg(windows)]
        if let Some(path) = nene_ledger_ui_win32::desktop::choose_file(self.preferences.language())
        {
            Session::open_files(self, &[path.to_string_lossy().into_owned()]);
        }
        #[cfg(not(windows))]
        self.document.notify(Notice::NoFileChooser);
    }

    /// 新しい表を新しい窓で開く（自分の exe を `--new` で起こす・ADR 0028 の決定 1）。今の窓は残る。
    fn open_new_window(&mut self) {
        #[cfg(windows)]
        let opened = nene_ledger_adapters_windows::new_window::open_new_window();
        #[cfg(not(windows))]
        let opened = nene_ledger_adapters_x11::new_window::open_new_window();
        if let Err(failure) = opened {
            warn(&failure_text::start(
                self.preferences.language(),
                FailureStartWord::NewWindowFailed,
                &[&format!("{failure:?}")],
            ));
            self.document.notify(Notice::NewWindowFailed);
        }
    }

    /// 名前を付けて保存の保存先を選ばせる（ADR 0028 の決定 4）。Windows は OS の画面（既にあるファイルなら OS の画面が
    /// 上書きを尋ねる）、X11 はパレットの欄（初めは今のファイルのフォルダ）。
    fn choose_save_target(&mut self) {
        #[cfg(windows)]
        {
            let language = self.preferences.language();
            let (folder, name) = suggested_target(self.reader.path(), language);
            match nene_ledger_ui_win32::desktop::choose_save_file(folder, &name, language) {
                Some(path) => self.start_saving_as(&path),
                None => self.document.save_as_cancelled(),
            }
        }
        #[cfg(not(windows))]
        {
            let colors = self.preferences.theme().palette();
            let initial = suggested_entry(self.reader.path(), self.preferences.language());
            self.palette = Some(self.opened(CommandPalette::open_save_as(initial), colors));
        }
    }

    /// 保存先と書き出しの段の結果：打った道筋で保存か書き出しをする・書き出す先を選ばせる・書き出しの段へ入る。
    fn target_outcome(&mut self, outcome: PaletteOutcome, view: WindowView) {
        if let PaletteOutcome::SaveAs { overwrite, export } = outcome {
            self.save_as_entered((overwrite, export), view);
        } else if outcome == PaletteOutcome::ContinueWriting {
            self.palette = None;
            if let Some((format, destination)) = self.pending_export.take() {
                self.start_export_request(destination.confirmed(), format, view);
            } else if let Some(request) = self.pending_save.take() {
                self.start_save_request(request.confirmed());
            }
        } else if let PaletteOutcome::Export(format) = outcome {
            self.choose_export_target(format, view);
        } else {
            self.open_export();
        }
    }

    /// 書き出しの形式を選ぶ段へ入る（初めは今のファイルの形式・ADR 0036 の決定 1）。
    fn open_export(&mut self) {
        let summary = self.document.format_summary();
        let format = ExportFormat::starting(summary.format(), summary.line_endings().dominant())
            .with_counts(self.document.export_counts())
            .with_selection(self.document.export_selection().as_ref());
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().enter_export(format);
        }
    }

    /// 形式 `format` で書き出す先を選ばせる（ADR 0036 の決定 2）。Windows は OS の画面、X11 はパレットの欄。初めの名前は
    /// `元の名前-書き出し.csv`（タブ区切りなら `.tsv`）。
    #[cfg(windows)]
    fn choose_export_target(&mut self, format: ExportFormat, view: WindowView) {
        self.palette = None;
        let language = self.preferences.language();
        let (folder, name) =
            suggested_export_target(self.reader.path(), format.extension(), language);
        if let Some(path) =
            nene_ledger_ui_win32::desktop::choose_export_file(folder, &name, language)
        {
            self.start_exporting(&path, format, view);
        }
    }

    /// 形式 `format` で書き出す先を、パレットの欄で打たせる（X11・初めは今のファイルのフォルダと書き出しの名前）。
    #[cfg(not(windows))]
    fn choose_export_target(&mut self, format: ExportFormat, _view: WindowView) {
        let colors = self.preferences.theme().palette();
        let initial = suggested_export_entry(
            self.reader.path(),
            format.extension(),
            self.preferences.language(),
        );
        self.palette = Some(self.opened(CommandPalette::open_export_to(initial, format), colors));
    }

    /// `path` へ、形式 `format` で書き出しを裏で始める。始められなければ理由を知らせる。
    fn start_exporting(&mut self, path: &Path, format: ExportFormat, view: WindowView) {
        let destination = match WriteDestination::new(path) {
            Ok(destination) => destination,
            Err(failure) => {
                self.export_failed(&SavingFailure::Save(failure), format, view);
                return;
            }
        };
        self.start_export_request(destination, format, view);
    }

    /// 確認した保存先の印を保ったまま、書き出しを始める。
    fn start_export_request(
        &mut self,
        destination: WriteDestination,
        format: ExportFormat,
        view: WindowView,
    ) {
        if self.reserved_by_other(destination.path()) {
            self.document.save_failed(SaveProblem::Locked);
            return;
        }
        self.stopping_query = None;
        self.inspection = None;
        let projection = match format.scope() {
            ExportScope::All => None,
            ExportScope::Visible => self.document.export_view(),
            ExportScope::Selection => self.document.export_selection(),
        };
        if format.scope() != ExportScope::All && projection.is_none() {
            self.export_failed(&SavingFailure::Save(SaveFailure::Cancelled), format, view);
            return;
        }
        self.inspection_target = Some(EncodingTarget::for_export(format));
        self.inspection_selection = projection
            .as_ref()
            .filter(|_| format.scope() == ExportScope::Selection)
            .map(|range| (self.document.content_revision(), range.clone()));
        let started = if format.preserves_source() {
            crate::exporting::start_visible_copy(&self.document, &self.reader, &destination)
        } else {
            start_exporting(
                self.document
                    .changes()
                    .with_export_view(projection.as_ref()),
                &self.reader,
                &destination,
                (format.encoding(), format.shape()),
            )
        };
        match started {
            Ok(job) => {
                self.saving = Some(job);
                self.last_output = self.output_words(format);
                self.exporting = Some((format, destination));
                self.document.begin_exporting();
            }
            Err(failure) => self.export_failed(&failure, format, view),
        }
    }

    /// 書き出せなかった理由を知らせる。表せない字のあるセルがあったなら、最初のセルへ移る（ADR 0036 の決定 5）。
    fn export_failed(&mut self, failure: &SavingFailure, format: ExportFormat, view: WindowView) {
        warn(&describe(failure, self.preferences.language()));
        let (notice, first) = export_notice_of(failure, format.encoding());
        let moved = self.document.export_failed(notice, first, view);
        let _clipboard = self.effect(moved);
        // 保存と同じく、外部変更で書けなかった後は古い索引で表を動かさない。
        self.check_outside();
    }

    /// 読み方の面 `aspect` を選ぶ段へ入る（今の読み方を選んだ状態・Issue #52）。
    fn open_reading(&mut self, aspect: ReadingAspect) {
        let base = self.trial.as_ref().unwrap_or(&self.document);
        let current =
            ReadingChoice::current(aspect, base.format_summary().format(), base.header_record());
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().enter_reading(aspect, current);
        }
    }

    /// 保存先を手放して、直前の書込み対象（なければ現在の保存対象）だけを検査する。
    fn inspect_encoding(&mut self) {
        if self.saving.is_some() || self.document.editor().is_some() {
            return;
        }
        let target = match self.inspection_target {
            Some(target) if target.kind() == WriteKind::Export => target,
            Some(_) | None => EncodingTarget::new(WriteKind::Save, self.reader.format().encoding()),
        };
        self.close_palette();
        let Some(number) = self.inspection_number.checked_add(1) else {
            return;
        };
        self.inspection_number = number;
        let mut state = CommandPalette::open();
        // 検査の範囲の名札は入るときに作るので、先に表示言語を渡す（ADR 0011）。
        state.set_language(self.preferences.language());
        state.enter_encoding(EncodingListing::new(target, (number, 0)));
        self.palette = Some(self.opened(state, self.preferences.theme().palette()));
        let projection = match target.scope() {
            ExportScope::All => None,
            ExportScope::Visible => self.document.export_view(),
            ExportScope::Selection => self
                .inspection_selection
                .as_ref()
                .filter(|(revision, _)| *revision == self.document.content_revision())
                .map(|(_, view)| view.clone()),
        };
        if target.scope() != ExportScope::All && projection.is_none() {
            self.inspection_changed();
            return;
        }
        let inspection = EncodingInspection::new(
            (number, self.document.content_revision()),
            &self.reader,
            (
                self.document
                    .changes()
                    .with_export_view(projection.as_ref()),
                target,
            ),
            self.preferences.language(),
        );
        match inspection {
            Ok(inspection) => {
                self.inspection = Some(inspection);
                self.encoding_page(EncodingPageRequest::First);
            }
            Err(failure) => self.encoding_failed(failure),
        }
    }

    /// 新しいページを要求する前に、同じ表を検査しているかを確かめる。
    fn encoding_page(&mut self, request: EncodingPageRequest) {
        if !self.encoding_current() {
            return;
        }
        let wakeup = self.reader.wakeup();
        let Some(inspection) = self.inspection.as_mut() else {
            return;
        };
        let result = inspection.start(request, wakeup);
        let key = inspection.key();
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().begin_encoding_page(key);
        }
        if let Err(failure) = result {
            self.encoding_failed(failure);
        }
    }

    /// 変更された原本・編集履歴の結果を選ばせない。
    fn encoding_current(&mut self) -> bool {
        let Some(inspection) = self.inspection.as_ref() else {
            return false;
        };
        let key = (self.inspection_number, self.document.content_revision());
        let current = inspection.is_current(key, &self.reader);
        let source = inspection.check_source();
        if !current {
            self.inspection_changed();
            return false;
        }
        if let Err(failure) = source {
            self.encoding_failed(failure);
            return false;
        }
        true
    }

    fn inspection_changed(&mut self) {
        self.encoding_failed(EncodingCheckFailure::Read(failure_text::check(
            self.preferences.language(),
            FailureCheckWord::TableChanged,
            &[],
        )));
    }

    fn encoding_failed(&mut self, failure: EncodingCheckFailure) {
        self.inspection = None;
        let message =
            crate::encoding_inspection::failure_message(failure, self.preferences.language());
        if let Some(listing) = self
            .palette
            .as_mut()
            .and_then(|open| open.state_mut().encoding_mut())
        {
            listing.invalidate(message);
        }
    }

    /// 検査一覧を閉じたら仕事を捨てる。受取時に表と原本を照合する。
    fn refresh_encoding(&mut self) {
        let visible = self
            .palette
            .as_ref()
            .is_some_and(|open| open.state().mode() == PaletteMode::EncodingIssues);
        if !visible {
            self.inspection = None;
            return;
        }
        if !self.encoding_current() {
            return;
        }
        let Some(inspection) = self.inspection.as_mut() else {
            return;
        };
        let key = inspection.key();
        let checked = inspection.checked();
        let language = self.preferences.language();
        let result = inspection.take_result().map(|(received, page)| {
            let page = page
                .map_err(|failure| crate::encoding_inspection::failure_message(failure, language));
            (received, page)
        });
        if let Some(open) = self.palette.as_mut() {
            if let Some(checked) = checked
                && let Some(listing) = open.state_mut().encoding_mut()
            {
                listing.progress(key, checked);
            }
            if let Some((received, page)) = result {
                open.state_mut().complete_encoding_page(received, page);
            }
        }
    }

    /// 未表示の列幅も読んでから移る。見出しは本体の選択や詳細ペインを変えない。
    fn reveal_encoding(&mut self, issue: EncodingIssue, view: WindowView) {
        if !self.encoding_current() || self.document.editor().is_some() {
            return;
        }
        let Some(first) = self.document.encoding_issue_line(issue) else {
            if let Some(open) = self.palette.as_mut() {
                open.state_mut().hidden_encoding_location(issue);
            }
            return;
        };
        if !self.document.encoding_issue_is_header(issue) {
            match self.read_lines(first, WINDOW_RECORDS, None) {
                Ok((rows, cuts)) => {
                    self.document.show(first, rows);
                    self.document.mark_cut(cuts);
                }
                Err(failure) => {
                    self.encoding_failed(EncodingCheckFailure::Read(failure_text::check(
                        self.preferences.language(),
                        FailureCheckWord::RowUnreadable,
                        &[&format!("{failure:?}")],
                    )));
                    return;
                }
            }
        }
        let header = self.document.encoding_issue_is_header(issue);
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().encoding_location(issue, header);
        }
        self.document.set_cover(self.find_cover(view));
        let effect = self.document.reveal_encoding_issue(issue, view);
        let _clipboard = self.effect(effect);
        if !header {
            self.dodge_cover(view);
        }
    }

    /// 確認待ちの書き出しをやめ、表の編集を再び受ける。
    fn cancel_writing_warning(&mut self) {
        if self.pending_export.take().is_some() {
            self.document.cancel_export();
        }
        if self.pending_save.take().is_some() {
            self.document
                .save_failed(nene_ledger_application::save_problem::SaveProblem::Cancelled);
        }
    }

    /// パレットを閉じる。名前を付けて保存の欄なら、保存をやめたことにする（保存して閉じるを選んでいれば閉じない）。
    fn close_palette(&mut self) {
        self.vim_search = None;
        self.cancel_row_query();
        self.inspection = None;
        self.document.set_cover(None);
        self.cancel_writing_warning();
        // 書き出す先の欄を閉じても、保存をやめたことにはしない（書き出しは閉じる流れに関わらない）。
        let saving_as = self.palette.as_ref().is_some_and(|open| {
            matches!(
                open.state().mode(),
                PaletteMode::SaveAs { export: None, .. }
            )
        });
        self.palette = None;
        if saving_as {
            self.document.save_as_cancelled();
        }
    }

    /// パレットの欄で打った道筋に名前を付けて保存する。既にあるファイルで、まだ上書きを確かめていなければ尋ねる
    /// （ADR 0028 の決定 5・強制の 3 つ目）。フォルダや読めない道筋なら、欄を開いたまま知らせる。
    fn save_as_entered(
        &mut self,
        (overwrite, export): (bool, Option<ExportFormat>),
        view: WindowView,
    ) {
        let Some(open) = self.palette.as_mut() else {
            return;
        };
        let path = PathBuf::from(open.state().query().trim());
        // 書き出す先が今のファイルなら、上書きを尋ねる前に断る（欄は開いたまま・ADR 0036 の決定 2）。
        if export.is_some() && crate::file_locations::same_file(self.reader.path(), &path) {
            self.document.notify(Notice::Export(ExportNotice::SameFile));
            return;
        }
        self.document.export_retargeted();
        match nene_ledger_store::stamping::target_state(&path) {
            Ok(SaveTarget::Existing(_)) if !overwrite => open.state_mut().ask_overwrite(),
            Ok(SaveTarget::Existing(_) | SaveTarget::Absent) => {
                self.palette = None;
                match export {
                    Some(format) => self.start_exporting(&path, format, view),
                    None => self.start_saving_as(&path),
                }
            }
            Err(_kind) => self.document.notify(Notice::SaveFailed(SaveProblem::Other)),
        }
    }

    /// `path` へ名前を付けて保存を裏で始める。始められなければ理由を知らせる。
    fn start_saving_as(&mut self, path: &std::path::Path) {
        match WriteDestination::new(path) {
            Ok(destination) => self.start_save_request(SaveRequest::As(destination)),
            Err(failure) => self.saving_failed(&SavingFailure::Save(failure)),
        }
    }

    /// 書き出しの検査結果を示し、保存先の印を確認まで保つ。
    fn await_export_confirmation(
        &mut self,
        count: u64,
        format: ExportFormat,
        destination: WriteDestination,
    ) {
        if !self.document.await_export_confirmation() {
            return;
        }
        self.pending_export = Some((format, destination));
        self.palette = Some(self.opened(
            CommandPalette::open_roundtrip_warning(
                self.preferences.language(),
                count,
                nene_ledger_application::write_kind::WriteKind::Export,
                format.encoding(),
            ),
            self.preferences.theme().palette(),
        ));
    }

    /// 裏の保存が終わっていれば、結果を画面に取り込む。成功したら置き換えた後のファイルを開き直す。
    fn finish_saving(&mut self, view: WindowView) {
        let Some(outcome) = self.saving.as_mut().and_then(SaveJob::take_result) else {
            return;
        };
        self.saving = None;
        self.apply_save_result(outcome, view);
    }

    fn apply_save_result(
        &mut self,
        outcome: Result<nene_ledger_store::save_output::SaveOutput, SaveFailure>,
        view: WindowView,
    ) {
        // 書き出しなら、窓は元のファイルのまま（開き直さない・題名も書き換えも変えない・ADR 0036 の決定 3）。
        if let Some((format, destination)) = self.exporting.take() {
            if let Err(SaveFailure::RoundtripCells { count, .. }) = outcome {
                self.await_export_confirmation(count, format, destination);
                return;
            }
            match outcome {
                Ok(_stamp) => {
                    let next = self.document.exported(format);
                    let _clipboard = self.effect(next);
                }
                Err(failure) => self.export_failed(&SavingFailure::Save(failure), format, view),
            }
            return;
        }
        let request = self.active_save.take();
        if let Err(SaveFailure::RoundtripCells { count, .. }) = outcome {
            if let Some(request) = request {
                self.await_save_confirmation(count, request);
            }
            return;
        }
        let saved_as = request.and_then(SaveRequest::into_path);
        let written = match outcome {
            Ok(written) => written,
            Err(failure) => {
                let failure = SavingFailure::Save(failure);
                warn(&describe(&failure, self.preferences.language()));
                self.document
                    .save_failed(problem_of(&failure, self.reader.format().encoding()));
                // 外からの変更で保存できなかったのなら、読み直すまで動かさない（ADR 0039）。
                self.check_outside();
                return;
            }
        };
        self.reopen_after_save(saved_as, written);
    }

    fn reopen_after_save(
        &mut self,
        saved_as: Option<PathBuf>,
        written: nene_ledger_store::save_output::SaveOutput,
    ) {
        // 前の索引の仕事と集計は、置き換える前のファイルのもの。捨ててから開き直す。名前を付けて保存したなら、
        // 開けたときだけ窓は保存先を指す（題名も替える・ADR 0028 の決定 5）。
        self.totals = None;
        self.structure = None;
        let (written, prepared) = written.into_parts();
        let title = saved_as.as_deref().map(crate::opening::title_of);
        match self.reader.reopen_saved(saved_as) {
            Ok(job) => {
                self.job = job;
                self.document.set_outside(None);
                let reread = match (title, self.reader.line_endings()) {
                    (Some(title), Some(endings)) => {
                        self.document.saved_as(title, endings, prepared)
                    }
                    (Some(title), None) => {
                        let endings = self.document.format_summary().line_endings();
                        self.document.saved_as(title, endings, prepared)
                    }
                    (None, _) => self.document.saved(prepared),
                };
                self.effect(reread);
                if self.reader.opened() == Some(written) {
                    self.remember_reading(false);
                } else {
                    self.reading_memory.forget_qualification();
                    self.document
                        .notify(Notice::ReadingMemory(ReadingMemoryNotice::Unsaved));
                }
            }
            Err(failure) if title.is_some() => {
                // 保存先には書けたが開けない。窓は前の原本と差分のまま（保存先を指したことにしない）。
                warn(&failure_text::start(
                    self.preferences.language(),
                    FailureStartWord::ReopenAfterSaveAsFailed,
                    &[&format!("{failure:?}")],
                ));
                self.document.reopen_failed_after_save_as();
            }
            Err(failure) => {
                warn(&failure_text::start(
                    self.preferences.language(),
                    FailureStartWord::ReopenAfterSaveFailed,
                    &[&format!("{failure:?}")],
                ));
                let _reread = self.document.saved(prepared);
                self.document.notify(Notice::ReopenFailed);
            }
        }
    }

    /// 画面の状態が時計の刻みを必要なときだけ刻ませる（溝を押し続けている間）。
    fn sync_ticker(&self) {
        let Some(ticker) = &self.ticker else { return };
        if self
            .table_match
            .as_ref()
            .is_some_and(crate::table_match::TableMatch::running)
            || self.summary_job.is_some()
            || self
                .check_split
                .as_ref()
                .is_some_and(crate::check_split_task::CheckSplitTask::running)
            || self
                .check_compare
                .as_ref()
                .is_some_and(crate::check_compare_task::CheckCompareTask::running)
            || self
                .group
                .as_ref()
                .is_some_and(crate::group_task::GroupTask::running)
            || self.row_job.is_some()
            || self.stopping_query.is_some()
            || self
                .procedure_run
                .as_ref()
                .is_some_and(crate::procedure_run::ProcedureRun::running)
            || self
                .pending_procedure
                .as_ref()
                .is_some_and(crate::procedure_file::ProcedureFile::counting)
            || self.document.wants_ticks()
        {
            ticker.start();
        } else {
            ticker.stop();
        }
    }

    /// 変えたことを知らせる。設定を書けなかったら、そちらを知らせる。
    fn notify_saved(&mut self, notice: Notice, saved: Result<(), SettingsFailure>) {
        let shown = match saved {
            Ok(()) => notice,
            Err(SettingsFailure::Unwritable) => Notice::SettingsUnsaved,
        };
        self.document.notify(shown);
    }

    /// 仕事の今の知らせ。終わっていれば結果（作り終えた索引は読み取りに使う）、まだなら進み具合。
    fn report(&mut self) -> JobReport {
        match self.job.take_result() {
            Some(Ok(IndexOutcome::Finished(index))) => {
                let summary =
                    IndexSummary::new(index.records(), index.unclosed_quotes().first().copied())
                        .with_unclosed_record(index.unclosed_records().first().copied())
                        .with_line_endings(index.line_endings());
                self.reader.use_index(index);
                JobReport::Finished(summary)
            }
            Some(Ok(IndexOutcome::Cancelled)) => JobReport::Cancelled,
            Some(Err(_failure)) => JobReport::Failed,
            None => {
                let progress = self.job.progress();
                JobReport::Progress(
                    JobProgress::new(
                        progress.done(),
                        progress.total(),
                        progress.long_quoted_cell(),
                    )
                    .with_records(progress.records()),
                )
            }
        }
    }

    /// 画面の状態が求めたことをする。縦の表示が動くなら、その先の本体の行のレコードから範囲を目印から読んで差し替える
    /// （読めない・行が無ければ縦には動かない）。コピーなら選択の行を読んで文字列にする。
    fn effect(&mut self, effect: DocumentEffect) -> Option<ClipboardText> {
        match effect {
            DocumentEffect::Reload(view) => self.reload(view),
            // 行を読んで書くには窓が要るので `intent` が受ける（ここへは来ない）。
            DocumentEffect::Stay | DocumentEffect::ReadPasted { .. } => None,
            DocumentEffect::Read { first_body } => {
                let first = self.document.line_of(first_body);
                self.read_window(first);
                // 読んだ行が無く（行の数が分かる前に表の終わりより下）前の窓の行が残り、見えている列を持っていなければ、
                // 今の表示の先頭から読み直す（ADR 0033 の決定 1）。
                if let Some(body) = self.document.columns_reread() {
                    self.read_window(self.document.line_of(body));
                }
                None
            }
            DocumentEffect::Copy { first_line, count } => {
                let count = usize::try_from(count).ok()?;
                let (rows, cuts) = self.read_lines(first_line, count, None).ok()?;
                self.document.copy_text(first_line, &rows, &cuts)
            }
            DocumentEffect::CopyField => self.document.field_text(),
            DocumentEffect::StopTotals => {
                if let Some(job) = &self.totals {
                    job.cancel();
                }
                None
            }
            DocumentEffect::Save => {
                self.start_saving();
                None
            }
            DocumentEffect::SaveAs => {
                self.choose_save_target();
                None
            }
            DocumentEffect::Find => {
                self.start_find_pass();
                None
            }
            DocumentEffect::Replace => {
                self.start_replace_count();
                None
            }
            DocumentEffect::StopReplacing => {
                if let Some(job) = &mut self.replacing {
                    job.cancel();
                }
                None
            }
            DocumentEffect::StopFinding => {
                if let Some(job) = &mut self.finding {
                    job.cancel();
                }
                None
            }
            DocumentEffect::StopSaving => {
                if let Some(job) = &self.saving {
                    job.cancel();
                }
                None
            }
        }
    }

    /// 開いているパレットの欄に、貼った・IME で確定した文字列を一度に足す（改行とタブは打たない・候補を探し直すのは 1 回・
    /// GitHub Issue #207）。字を足してもクリップボードに置くものは出ない。
    fn type_into_palette(&mut self, text: &str, view: WindowView) {
        self.cancel_row_query();
        let outcome = self.palette.as_mut().map_or(PaletteOutcome::Stay, |open| {
            open.state_mut().insert_text(text)
        });
        self.palette_took_last = true;
        let _clipboard = self.after_palette(outcome, view);
        self.sync_preview();
        // 欄の文字が変わったので、表の印の問いもそろえる（`apply_intent` を通らないため）。
        self.sync_found();
    }

    /// 表に貼る。貼る行を読んでから書く（書く前の値と原本の値を履歴に残す・ADR 0029）。読めなければ貼らない。
    fn paste_into_table(&mut self, text: &str, view: WindowView) {
        let request = self.document.paste(text);
        self.finish_paste(request, view);
    }

    /// 貼り付け（と Ctrl+Enter の一括の入力・EDIT-02）が求めた行を読んで書く。読めなければ書かない。
    fn finish_paste(&mut self, request: PasteRequest, view: WindowView) {
        let PasteRequest::Read { first_line, count } = request else {
            return;
        };
        let lines = usize::try_from(count)
            .ok()
            .and_then(|count| self.read_lines(first_line, count, None).ok());
        let Some((rows, cuts)) = lines else {
            self.document.paste_unread();
            return;
        };
        let effect = self.document.paste_rows(first_line, (&rows, &cuts), view);
        let _clipboard = self.effect(effect);
    }

    /// 位置 `first_line` からの窓の行を、見えている列の範囲（＋余白）だけ読んで差し替える（読めなければそのまま・ADR 0033 の
    /// 決定 1）。
    fn read_window(&mut self, first_line: u64) {
        self.invalidate_neighbor();
        let columns = self.document.columns_to_read();
        if let Ok((cells, cuts)) = self.read_lines(first_line, WINDOW_RECORDS, columns.as_deref()) {
            self.document.show(first_line, cells);
            self.document.mark_cut(cuts);
        }
    }

    /// 行の並びの位置 `first_line` から `count` 行を、区間ごとに原本から読んで位置の順に並べる（ADR 0027）。足した行は
    /// セルの無い行にする（`Document` が表の幅まで空のセルで埋める）。切り詰めたレコードの番号は位置に直す。
    fn read_lines(
        &self,
        first_line: u64,
        count: usize,
        columns: Option<&[Range<usize>]>,
    ) -> Result<(Vec<CellRow>, Vec<CutRecord>), ScanFailure> {
        let mut cells: Vec<CellRow> = Vec::with_capacity(count);
        let mut cuts = Vec::new();
        let wanted = u64::try_from(count).unwrap_or(u64::MAX);
        for run in self.document.runs_from(first_line, wanted) {
            let line = first_line.saturating_add(u64::try_from(cells.len()).unwrap_or(u64::MAX));
            match run {
                OrderRun::Source { first, count: rows } => {
                    let length = rows.map_or(count_left(wanted, &cells), widen_count);
                    let (part, part_cuts) =
                        self.reader.read_count(first, length, columns)?.into_parts();
                    cuts.extend(moved_cuts(part_cuts, first, line));
                    cells.extend(part);
                }
                OrderRun::Added(rows) => cells.extend(rows.iter().map(|_| CellRow::empty())),
            }
        }
        Ok((cells, cuts))
    }

    /// 選んだ範囲が変わっていれば集計を作り直す（前の裏の計算は捨てる）。見えている行の外なら選んだ行を読み
    /// （読めなければ出さない）、大きければ裏で数え始める（始められなければ読めなかったと知らせる）。
    fn refresh_totals(&mut self) {
        let request = self.document.refresh_totals();
        self.run_totals(request, false);
    }

    fn run_totals(&mut self, request: TotalsRequest, detailed: bool) {
        let (first_line, count, background) = match request {
            TotalsRequest::Unchanged => return,
            TotalsRequest::Settled => {
                self.totals = None;
                return;
            }
            TotalsRequest::Read { first_line, count } => (first_line, count, None),
            TotalsRequest::Background {
                first_line,
                count,
                projected,
            } => (first_line, count, Some(projected)),
        };
        // 前の仕事を手放す（中止して合流する）。
        self.totals = None;
        let Ok(count) = usize::try_from(count) else {
            self.document.totals_report(SelectionTotals::Failed);
            return;
        };
        if let Some(projected) = background {
            let (bands, header) = self.document.totals_scope();
            let fold = TotalsFold::new(bands, header, self.reader.format())
                .detailed(detailed)
                .with_projection(projected)
                .with_edits(self.document.edits().clone())
                .with_expected(self.document.totals_expected_columns());
            // 裏の集計は行を足し消ししていないときだけ来る（位置は原本のレコードの番号と同じ）。
            match self.reader.spawn_fold(first_line, count, fold) {
                Ok(job) => self.totals = Some(job),
                Err(_failure) => self.document.totals_report(SelectionTotals::Failed),
            }
        } else if let Ok((rows, cuts)) = self.read_lines(first_line, count, None) {
            self.document
                .count_selection(first_line, (&rows, &cuts), detailed);
        }
    }

    /// 検索の欄を開く。前に探した文字と条件を入れておく（ADR 0030 の決定 1・3）。
    fn open_find(&mut self) {
        let text = self
            .document
            .find_query()
            .map_or_else(String::new, |query| String::from(query.text()));
        // 条件はいつも設定のもの（切り替えたら書くので、この窓でも次の起動でも同じ・ADR 0030 の決定 3）。
        let options = self.preferences.settings().find();
        let colors = self.preferences.theme().palette();
        let mut palette = CommandPalette::open_find(&text, options);
        // 列全体を選んで開いたら、その列だけを探す（GitHub Issue #411）。
        palette.set_scope(self.document.scope_find_to_selection());
        // 検索の欄から Ctrl+H で置換の欄へ切り替えたときのために、前に置き換えた文字を入れておく（GitHub Issue #187）。
        palette.set_replacement(&self.replacement);
        self.palette = Some(self.opened(palette, colors));
    }

    /// パレットを開く意図（検索・置換・飛ぶ先・操作の一覧）なら開いて `true`。開いたときの配色でパレットを描く
    /// （配色を試しても、パレットの色は動かない）。
    fn opened_palette(&mut self, intent: Intent) -> bool {
        let colors = self.preferences.theme().palette();
        if matches!(
            intent,
            Intent::OpenFind { .. } | Intent::OpenGoTo | Intent::OpenPalette
        ) {
            // 前の検索と全部の置換の結果は、開き直した欄に出さない（GitHub Issue #189・#291）。
            self.document.end_replace_note();
        }
        if let Intent::OpenFind { replace } = intent {
            if replace {
                self.open_replace();
            } else {
                self.open_find();
            }
        } else if intent == Intent::OpenGoTo {
            self.palette = Some(self.opened(CommandPalette::open_go_to(), colors));
        } else if intent == Intent::OpenPalette {
            self.palette = Some(self.opened(
                CommandPalette::open_with_recent(&self.recent_commands),
                colors,
            ));
        } else {
            return false;
        }
        true
    }

    /// 置換の欄を開く（Ctrl+H）。前に探した文字と条件、前に置き換えた文字を入れておく。
    fn open_replace(&mut self) {
        let text = self
            .document
            .find_query()
            .map_or_else(String::new, |query| String::from(query.text()));
        // 条件はいつも設定のもの（切り替えたら書くので、この窓でも次の起動でも同じ・ADR 0030 の決定 3）。
        let options = self.preferences.settings().find();
        let colors = self.preferences.theme().palette();
        let mut palette = CommandPalette::open_replace(&text, &self.replacement, options);
        // 列全体を選んで開いたら、その列だけを置き換える（説明文を巻き込まない・GitHub Issue #411）。
        palette.set_scope(self.document.scope_find_to_selection());
        self.palette = Some(self.opened(palette, colors));
    }

    /// 置換の欄で Enter（カーソルのセルを置き換えて次へ・欄は開いたまま）か Alt+A（`all`・欄を閉じて全部を数える）。
    fn replace_entered(&mut self, all: bool) -> Option<ClipboardText> {
        let (query, replacement) = self.palette.as_ref().map(|open| {
            let state = open.state();
            (
                FindQuery::new(state.query(), state.find_options()),
                String::from(state.replacement()),
            )
        })?;
        self.replacement.clone_from(&replacement);
        // 全部の置換は欄を開いたまま数え、件数と確かめを欄の案内に出す（GitHub Issue #189）。
        let effect = if all {
            self.document.replace_all(query, &replacement)
        } else {
            self.document.replace_one(query, &replacement)
        };
        self.effect(effect)
    }

    /// 検索の欄で Enter（`forward`）か Shift+Enter：打った文字を今の条件で探し始める（欄は開いたまま）。
    fn find_entered(&mut self, forward: bool) -> Option<ClipboardText> {
        let query = self.palette.as_ref().map(|open| {
            let state = open.state();
            FindQuery::new(state.query(), state.find_options())
        })?;
        let effect = if let Some((direction, n)) = self.vim_search.take() {
            self.close_palette();
            self.document.vim_direction(direction);
            self.document.vim_find(Some(query), direction == forward, n)
        } else {
            self.document.find(query, forward)
        };
        self.effect(effect)
    }

    /// 検索の次の 1 回分を裏で探し始める（前の 1 回分は手放す）。始められなければ止まったと知らせる。
    fn start_find_pass(&mut self) {
        self.finding = None;
        let Some((scope, pass, completion)) = self.document.take_find_pass() else {
            return;
        };
        let fold = FindFold::new(
            scope,
            (self.reader.format(), self.document.header_record()),
            self.document.changes().order().clone(),
            pass.bound(),
        );
        let count = usize::try_from(pass.count()).unwrap_or(usize::MAX);
        match self.reader.spawn_split(pass.first(), count, fold) {
            Ok(job) => {
                self.finding = Some(FinishingJob::new(
                    job,
                    move |merged, control| {
                        merged.complete(completion, &mut || control.check().is_break())
                    },
                    self.reader.wakeup(),
                ));
            }
            Err(_failure) => self.document.find_stopped(true),
        }
    }

    /// 全部の置換の当たりを、原本の全体から裏で数え始める（前の数えは手放す）。始められなければ止まったと知らせる。
    fn start_replace_count(&mut self) {
        self.replacing = None;
        let Some((scope, replacement, completion)) = self.document.take_replace_pass() else {
            return;
        };
        let limit = usize::try_from(MAX_PASTE_CELLS).unwrap_or(usize::MAX);
        let fold = ReplaceFold::new(
            (scope, replacement),
            (self.reader.format(), self.document.header_record()),
            self.document.changes().order().clone(),
            limit,
        );
        // 範囲に限っていれば、その範囲のレコードだけを読む（GitHub Issue #534）。
        let (first, count) = self
            .document
            .find_span()
            .map_or((0, usize::MAX), |(first, count)| {
                (first, usize::try_from(count).unwrap_or(usize::MAX))
            });
        match self.reader.spawn_split(first, count, fold) {
            Ok(job) => {
                self.replacing = Some(FinishingJob::new(
                    job,
                    move |merged, control| {
                        merged.complete(completion, &mut || control.check().is_break())
                    },
                    self.reader.wakeup(),
                ));
            }
            Err(_failure) => self.document.replace_stopped(true),
        }
    }

    /// 裏の数えが終わっていれば書き換えを渡し、まだなら進み具合を渡す。
    fn replacing_report(&mut self) {
        let Some(job) = self.replacing.as_mut() else {
            return;
        };
        match job.take_result() {
            Some(Ok(RangeOutcome::Finished(fold))) => {
                self.document.replace_counted(fold);
            }
            Some(Ok(RangeOutcome::Cancelled)) => self.document.replace_stopped(false),
            Some(Err(_failure)) => self.document.replace_stopped(true),
            None => {
                let progress = job.progress();
                self.document
                    .replace_progress(progress.done(), progress.total());
                return;
            }
        }
        self.replacing = None;
    }

    /// 裏の検索の 1 回分が終わっていれば答えを渡し（続きがあれば次を始める）、まだなら進み具合を渡す。
    fn finding_report(&mut self, view: WindowView) {
        let Some(job) = self.finding.as_mut() else {
            return;
        };
        let effect = match job.take_result() {
            Some(Ok(RangeOutcome::Finished(fold))) => self.reveal_found(fold, view),
            Some(Ok(RangeOutcome::Cancelled)) => {
                self.document.find_stopped(false);
                DocumentEffect::Stay
            }
            Some(Err(_failure)) => {
                self.document.find_stopped(true);
                DocumentEffect::Stay
            }
            None => {
                let progress = job.progress();
                self.document
                    .find_progress(progress.done(), progress.total());
                return;
            }
        };
        self.finding = None;
        let _clipboard = self.effect(effect);
    }

    /// 裏の検索の答えを渡す。見つけたセルを、開いている検索と置換の箱の下に隠さない：表を送り、表の端で送れなければ
    /// 箱を反対の端（上なら窓の下、下なら上）へ寄せる（GitHub Issue #286）。
    fn reveal_found(&mut self, found: FoundCell, view: WindowView) -> DocumentEffect {
        self.document.set_cover(self.find_cover(view));
        let effect = self.document.found(found, view);
        self.dodge_cover(view);
        effect
    }

    /// 検索と置換の箱を開いたとき、カーソルのセルを箱の下に隠さない（GitHub Issue #300）。ほかの段は何もしない。
    fn reveal_cursor(&mut self, view: WindowView) -> DocumentEffect {
        let cover = self.find_cover(view);
        self.document.set_cover(cover);
        if cover.is_none() {
            return DocumentEffect::Stay;
        }
        let effect = self.document.reveal_cursor(view);
        self.dodge_cover(view);
        effect
    }

    /// 表を送ってもカーソルのセルが箱の下に残る（表の端）なら、箱を反対の端へ寄せる（GitHub Issue #286）。
    fn dodge_cover(&mut self, view: WindowView) {
        let hidden = self.document.cover_hides_cursor(view);
        if let Some(open) = self.palette.as_mut().filter(|_| hidden) {
            let low = open.state().is_low();
            open.state_mut().set_low(!low);
        }
    }

    /// 開いている検索と置換の箱の面（窓の座標）。ほかの段と、閉じていれば `None`。
    fn find_cover(&self, view: WindowView) -> Option<PixelRect> {
        let open = self.palette.as_ref()?;
        matches!(
            open.state().mode(),
            PaletteMode::Find | PaletteMode::Replace { .. } | PaletteMode::EncodingIssues
        )
        .then(|| PaletteLayout::new(view, open.state()).panel())
    }

    /// 索引の完了後に原本を検査する。読み方を試す間は、元の文書の結果を保留する。
    fn refresh_structure(&mut self) {
        if self.trial.is_some() {
            return;
        }
        if self.document.outside().is_some() {
            self.structure = None;
            self.document.structure_failed();
            return;
        }
        if let Some((records, header, expected)) = self.document.structure_scope()
            && let Ok(count) = usize::try_from(records)
        {
            self.structure = self
                .reader
                .spawn_fold(
                    0,
                    count,
                    StructureFold::new(self.document.format_summary().format(), header, expected),
                )
                .ok();
        }
        if self.structure.is_none()
            && self.document.structure_check()
                == nene_ledger_application::structure_check::StructureCheck::Counting
        {
            self.document.structure_failed();
        }
        let Some(job) = self.structure.as_mut() else {
            return;
        };
        match job.take_result() {
            Some(Ok(RangeOutcome::Finished(fold))) => {
                let rows = fold.counts();
                self.document.structure_report(rows);
            }
            // 中止・失敗は問題なしの結果と区別する。
            Some(Ok(RangeOutcome::Cancelled) | Err(_)) => self.document.structure_failed(),
            None => return,
        }
        self.structure = None;
    }

    /// 裏の集計の今の知らせ。終わっていれば結果、まだなら進み具合。仕事が無ければ `None`。
    fn totals_report(&mut self) -> Option<SelectionTotals> {
        let job = self.totals.as_mut()?;
        let report = match job.take_result() {
            Some(Ok(RangeOutcome::Finished(fold))) => fold
                .stats()
                .map_or(SelectionTotals::Truncated, SelectionTotals::Counted),
            Some(Ok(RangeOutcome::Cancelled)) => SelectionTotals::Stopped,
            Some(Err(_failure)) => SelectionTotals::Failed,
            None => {
                let progress = job.progress();
                return Some(SelectionTotals::Counting(JobProgress::new(
                    progress.done(),
                    progress.total(),
                    None,
                )));
            }
        };
        self.totals = None;
        Some(report)
    }

    fn change_row_view(&mut self, input: &str) {
        if input.split_whitespace().next() == Some(":delete-filtered") {
            let Some(open) = self.palette.as_mut() else {
                return;
            };
            let state = open.state_mut();
            if self.saving.is_some() || self.row_job.is_some() {
                state.deletion_unavailable();
            } else if let Some(effect) = state.confirm_filtered_deletion(&mut self.document) {
                self.close_palette();
                self.effect(effect);
                self.refresh_totals();
            }
            return;
        }
        if input == ":apply-sort" {
            self.accept_sort();
            return;
        }
        let effect = if input == ":clear" {
            Some(self.document.project(None))
        } else if self.document.outside().is_none() && self.saving.is_none() {
            self.document.change_row_visibility(input)
        } else {
            None
        };
        if let Some(effect) = effect {
            self.close_palette();
            self.effect(effect);
            self.refresh_totals();
        } else if let Some(open) = self.palette.as_mut() {
            open.state_mut()
                .query_note(String::from("⚠  :hide 2-4   :show 8   :show all"));
        }
    }

    fn accept_sort(&mut self) {
        if self.saving.is_none()
            && self.row_job.is_none()
            && let Some(effect) = self.document.apply_sorted_rows()
        {
            self.close_palette();
            self.effect(effect);
            self.refresh_totals();
        } else if let Some(open) = self.palette.as_mut() {
            open.state_mut().sort_unavailable();
        }
    }

    fn start_row_query(&mut self, from_menu: bool) {
        self.stopping_query = None;
        let Some(open) = self.palette.as_mut() else {
            return;
        };
        let state = open.state_mut();
        let Some(input) = state.row_input(&self.document, from_menu) else {
            return;
        };
        if matches!(
            input.split_whitespace().next(),
            Some(":hide" | ":show" | ":clear" | ":apply-sort" | ":delete-filtered")
        ) {
            self.change_row_view(&input);
            return;
        }
        let Some(query) = state.prepare_query(&input, &self.document, &self.cp932) else {
            return;
        };
        let language = self.preferences.language();
        if self.document.outside().is_some()
            || self.saving.is_some()
            || self.document.editor().is_some()
        {
            state.query_note(String::from("⚠  Esc"));
            return;
        }
        let target = EncodingTarget::new(WriteKind::Export, self.reader.format().encoding());
        let header = self.document.file_header();
        let scope = state
            .summary_visible()
            .filter(|visible| *visible)
            .and_then(|_| self.document.export_view());
        let changes = self.document.changes().with_export_view(scope.as_ref());
        let job = EncodingSnapshot::capture(&self.reader, changes, (target, language)).and_then(
            |snapshot| {
                EncodingCheckJob::spawn(
                    move |control| snapshot.query(query, header, control),
                    self.reader.wakeup(),
                )
            },
        );
        match job {
            Ok(job) => {
                self.query_revision = self.document.content_revision();
                self.row_job = Some(job);
                state.query_note(String::from("… 0   Esc"));
                self.sync_ticker();
            }
            Err(error) => {
                state.query_note(crate::encoding_inspection::failure_message(error, language));
            }
        }
    }

    fn cancel_row_query(&mut self) {
        self.pending_rule = None;
        if self.table_match.take().is_some() {
            self.sync_ticker();
        }
        self.summary_key = None;
        if self.summary_job.take().is_some() {
            self.sync_ticker();
        }
        if let Some(job) = self.row_job.take() {
            job.cancel();
            self.stopping_query = Some(job);
            self.sync_ticker();
        }
    }

    fn refresh_row_query(&mut self) {
        if self
            .stopping_query
            .as_mut()
            .and_then(EncodingCheckJob::take_result)
            .is_some()
        {
            self.stopping_query = None;
            self.sync_ticker();
        }
        let Some(open) = self
            .palette
            .as_mut()
            .filter(|o| o.state().querying() || o.state().loading_column().is_some())
        else {
            self.cancel_row_query();
            return;
        };
        let state = open.state_mut();
        if self.document.outside().is_some()
            || self.query_revision != self.document.content_revision()
        {
            if self.row_job.is_some() {
                state.query_note(String::from("⚠  ↵"));
                self.cancel_row_query();
            }
            return;
        }
        let Some(job) = self.row_job.as_mut() else {
            return;
        };
        let Some(result) = job.take_result() else {
            state.query_note(format!("… {}   Esc", job.checked()));
            return;
        };
        self.row_job = None;
        match result {
            Ok(results) if results.transform_preview().is_some() => {
                if let Some(preview) = results.transform_preview() {
                    state.show_transform(preview, &self.document);
                }
            }
            Ok(results) if state.loading_column().is_some() => {
                state.show_values(results, &self.document);
            }
            Ok(results) => {
                self.close_palette();
                let effect = self.document.project(Some(results));
                self.effect(effect);
                self.refresh_totals();
            }
            Err(error) => state.query_note(crate::encoding_inspection::failure_message(
                error,
                self.preferences.language(),
            )),
        }
        self.sync_ticker();
    }

    fn vim_command(&mut self, view: WindowView) -> bool {
        let Some(input) = self.palette.as_ref().map(|open| open.state().query()) else {
            return false;
        };
        if matches!(input, ":help" | ":h" | ":help vim") {
            if let Some(open) = self.palette.as_mut() {
                open.state_mut().open_vim_help();
            }
            return true;
        }
        if input == ":vim" {
            self.close_palette();
            self.document.toggle_vim();
            return true;
        }
        if !self.document.vim_normal() {
            return false;
        }
        if let Some(intent) = self.document.vim_address(input) {
            self.close_palette();
            let effect = self.document.apply(intent, view);
            self.effect(effect);
            return true;
        }
        if input == ":s" || input == ":replace" {
            self.close_palette();
            self.open_replace();
            return true;
        }
        if !input.starts_with(":%s") && (!input.starts_with(":s") || input.starts_with(":sort")) {
            return false;
        }
        let Some(command) = nene_ledger_application::vim_substitute::VimSubstitute::parse(
            input,
            self.document.find_query(),
        ) else {
            if let Some(open) = self.palette.as_mut() {
                open.state_mut()
                    .query_note(String::from("⚠  :s/abc/def/g    :%s/abc/def/gi"));
            }
            return true;
        };
        let (query, replacement, table) = command.into_parts();
        self.close_palette();
        self.replacement.clone_from(&replacement);
        if table {
            let palette = CommandPalette::open_replace(query.text(), &replacement, query.options());
            self.palette = Some(self.opened(palette, self.preferences.theme().palette()));
            let reveal = self.reveal_cursor(view);
            self.effect(reveal);
        }
        let effect = self.document.substitute(query, &replacement, table);
        self.effect(effect);
        true
    }

    fn counted_insert(&mut self, view: WindowView) -> bool {
        let Some(open) = self.palette.as_mut() else {
            return false;
        };
        let Some(parsed) = nene_ledger_application::insert_count::parse(open.state().query())
        else {
            return false;
        };
        match parsed {
            Ok(intent) => {
                self.close_palette();
                let effect = self.document.apply(intent, view);
                self.effect(effect);
            }
            Err(example) => open.state_mut().query_note(format!("⚠  {example}")),
        }
        true
    }

    fn choose_column_view(&mut self) -> bool {
        let Some(open) = self.palette.as_mut() else {
            return false;
        };
        let state = open.state_mut();
        let input = state.query();
        if input.split_whitespace().next() != Some(":as") {
            return false;
        }
        if self.document.set_column_view(input) {
            self.close_palette();
        } else if let Some(column) = input
            .strip_prefix(":as ")
            .and_then(|n| n.parse::<usize>().ok())
            && (1..=self.document.widths().columns().len()).contains(&column)
        {
            let method = nene_ledger_application::row_query::method_name(
                self.document.column_view(column.saturating_sub(1)),
            );
            state.query_note(format!(":as {column} {method}"));
        } else {
            state.query_note(format!(
                "⚠  1…{}   :as 2 num   ·   date   ·   text",
                self.document.widths().columns().len()
            ));
        }
        true
    }

    fn calculating(&self) -> bool {
        self.palette
            .as_ref()
            .is_some_and(|open| open.state().calculating())
    }

    fn calculation_command(&mut self) -> bool {
        if !self.calculating() {
            return false;
        }
        if self
            .palette
            .as_ref()
            .is_some_and(|open| open.state().query().trim_end() == ":calc more")
        {
            let request = self.document.detailed_totals();
            self.run_totals(request, true);
            self.sync_preview();
        }
        true
    }

    fn calculation_copy(&self) -> Option<ClipboardText> {
        let state = self.palette.as_ref()?.state();
        self.document
            .calculation_value(state.query(), state.selected(), state.preview())
            .map(ClipboardText::new)
    }

    fn fault_command(&mut self, view: WindowView) -> bool {
        let Some(state) = self.palette.as_ref().map(OpenPalette::state) else {
            return false;
        };
        if state.query() != ":faults" {
            return false;
        }
        if let Some(effect) = self
            .document
            .focus_fault(state.selected(), state.preview(), view)
        {
            self.close_palette();
            self.effect(effect);
            self.refresh_totals();
        } else {
            self.sync_preview();
        }
        true
    }

    fn check_file_command(&mut self) -> bool {
        let Some(open) = self.palette.as_mut() else {
            return false;
        };
        crate::check_files::handle(
            open.state_mut(),
            (&self.document, &self.cp932),
            self.reader.path(),
            self.preferences.language(),
        )
    }

    fn match_tables(&self) -> Option<[(&Document, &Reader); 2]> {
        let next = self.other_table()?;
        for table in [self, next] {
            if table.saving.is_some()
                || table.document.editor().is_some()
                || table.document.outside().is_some()
                || !matches!(
                    table.document.index(),
                    nene_ledger_application::job_state::JobState::Finished(_)
                )
            {
                return None;
            }
        }
        let active = (&self.document, &self.reader);
        let other = (&next.document, &next.reader);
        Some(if self.pair.as_ref()?.second {
            [other, active]
        } else {
            [active, other]
        })
    }

    fn match_command(&mut self) -> bool {
        let Some(state) = self.palette.as_ref().map(OpenPalette::state) else {
            return false;
        };
        let command = state.query().to_owned();
        let mode = command.split_ascii_whitespace().next();
        if matches!(mode, Some(":match-save" | ":match-load")) {
            return self.rule_command(&command);
        }
        if mode != Some(":match") {
            return false;
        }
        self.start_match(&command)
    }

    fn rule_command(&mut self, input: &str) -> bool {
        let mut pending = self.pending_rule.take();
        let Some(mut open) = self.palette.take() else {
            return false;
        };
        let docs = self.match_tables().map(|tables| tables.map(|(doc, _)| doc));
        let command = crate::match_rule_file::MatchRuleFile::handle(
            input,
            docs,
            self.preferences.language(),
            (open.state_mut(), &mut pending),
        );
        self.palette = Some(open);
        self.pending_rule = pending;
        if let Some(command) = command {
            return self.start_match(&command);
        }
        true
    }

    fn start_match(&mut self, command: &str) -> bool {
        if self
            .table_match
            .as_ref()
            .is_some_and(crate::table_match::TableMatch::running)
        {
            return true;
        }
        let language = self.preferences.language();
        let result = self
            .match_tables()
            .ok_or_else(|| {
                crate::table_match::failure(
                    language,
                    nene_ledger_application::match_failure::MatchFailure::Invalid,
                )
            })
            .and_then(|tables| crate::table_match::TableMatch::start(tables, command, language));
        let Some(open) = self.palette.as_mut() else {
            return true;
        };
        self.table_match = None;
        match result {
            Ok(job) => {
                self.table_match = Some(job);
                open.state_mut().query_note(String::from("…   Esc"));
                self.sync_ticker();
            }
            Err(error) => open
                .state_mut()
                .query_note(crate::encoding_inspection::failure_message(error, language)),
        }
        true
    }

    fn match_output_intent(&mut self, intent: Intent) -> bool {
        let Some(active) = self.table_match.as_ref() else {
            return false;
        };
        if active.exporting() {
            return intent != Intent::Cancel;
        }
        if active.running()
            || intent == Intent::Cancel
            || (!active.confirming() && intent != Intent::SaveAs)
        {
            return false;
        }
        if !self
            .match_tables()
            .is_some_and(|tables| active.current(tables))
            || !active.unchanged()
        {
            self.expire_match();
            return true;
        }
        let left = match self.pair.as_ref().map(|p| (&p.other, p.second)) {
            Some((OtherPane::Separate(next), true)) => &next.reader,
            Some((OtherPane::Separate(_), false)) => &self.reader,
            Some((OtherPane::Shared(_), _)) | None => return true,
        };
        let (Some(task), Some(open)) = (&mut self.table_match, &mut self.palette) else {
            return true;
        };
        if intent == Intent::SaveAs {
            open.state_mut().set_preview(task.ask_export(left));
        } else if intent == Intent::Confirm {
            let message = match task.export(left) {
                Ok(()) => String::from("…   Esc"),
                Err(error) => {
                    crate::encoding_inspection::failure_message(error, self.preferences.language())
                }
            };
            open.state_mut().query_note(message);
            self.sync_ticker();
        }
        true
    }

    fn review_intent(&mut self, intent: Intent, window: WindowView) -> bool {
        use nene_ledger_application::cursor_step::CursorStep;
        let Some(active) = self.table_match.as_ref() else {
            return false;
        };
        if active.running() {
            return false;
        }
        let (Intent::Move { step, .. } | Intent::Advance(step)) = intent else {
            return false;
        };
        if !self
            .match_tables()
            .is_some_and(|tables| active.current(tables))
            || !active.unchanged()
        {
            self.expire_match();
            return true;
        }
        if matches!(
            intent,
            Intent::Move {
                step: CursorStep::Left | CursorStep::Right,
                ..
            }
        ) {
            let right = step == CursorStep::Right;
            let Some((row, column)) = active.destination(right) else {
                return true;
            };
            self.close_palette();
            if self.pair.as_ref().is_some_and(|p| p.second != right) {
                self.switch_pane(window);
            }
            if self.document.outside().is_none() {
                let effect = self
                    .document
                    .reveal_match(row, column, self.active_view(window));
                drop(self.effect(effect));
            }
            return true;
        }
        if let (Some(task), Some(open)) = (&mut self.table_match, &mut self.palette)
            && let Some(lines) = task.review(step, self.preferences.language())
        {
            open.state_mut().set_preview(lines);
            return true;
        }
        false
    }

    fn expire_match(&mut self) {
        self.table_match = None;
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().query_note(String::from("⚠  ↵"));
        }
        self.sync_ticker();
    }

    fn refresh_match(&mut self) {
        let Some(active) = self.table_match.as_ref() else {
            return;
        };
        if self.palette.is_none()
            || !self
                .match_tables()
                .is_some_and(|tables| active.current(tables))
        {
            self.table_match = None;
            if let Some(open) = self.palette.as_mut() {
                open.state_mut().query_note(String::from("⚠  ↵"));
            }
            self.sync_ticker();
            return;
        }
        let Some(result) = self
            .table_match
            .as_mut()
            .and_then(crate::table_match::TableMatch::poll)
        else {
            return;
        };
        let other = self.other_path();
        if let Some(open) = self.palette.as_mut() {
            match result {
                Ok(lines) => {
                    self.last_match = self
                        .table_match
                        .as_ref()
                        .map(|task| (String::from(task.command()), other));
                    open.state_mut().set_preview(lines);
                }
                Err(error) => {
                    self.table_match = None;
                    open.state_mut()
                        .query_note(crate::encoding_inspection::failure_message(
                            error,
                            self.preferences.language(),
                        ));
                }
            }
        }
        self.sync_ticker();
    }

    /// 欄が手順の命令（`:recipe-load 道筋`・`:recipe-save 道筋`）なら、確かめるか、同じ手順と同じ表の版で二度目なら
    /// 当てるか書く（ADR 0052 の決定 5・9）。道筋が無ければ OS の画面で選ばせる。
    fn procedure_command(&mut self, view: WindowView) -> bool {
        let Some(input) = self
            .palette
            .as_ref()
            .map(|open| String::from(open.state().query()))
        else {
            return false;
        };
        let Some((save, target)) = crate::procedure_file::ProcedureFile::command(&input) else {
            return false;
        };
        if self.procedure_run.is_some() {
            return true;
        }
        if target.is_empty() {
            self.choose_recipe(save, view);
            return true;
        }
        let path = Path::new(target);
        let prepared = if save {
            self.prepare_recipe_save(path)
        } else {
            self.prepare_recipe_load(path)
        };
        let current = match prepared {
            Ok(current) => current,
            Err(lines) => {
                self.pending_procedure = None;
                self.procedure_lines(lines);
                return true;
            }
        };
        if self
            .pending_procedure
            .take()
            .is_some_and(|pending| pending.same(&current))
        {
            self.confirm_procedure(current, view);
            return true;
        }
        self.procedure_lines(current.lines().to_vec());
        self.pending_procedure = Some(current);
        self.start_procedure_count();
        true
    }

    /// 二度目の Enter。保存の段なら新しいファイルに書き、読み込みの段なら表に当て始める。
    fn confirm_procedure(
        &mut self,
        current: crate::procedure_file::ProcedureFile,
        view: WindowView,
    ) {
        if current.saving() {
            let lines = current.write(self.preferences.language());
            self.procedure_lines(lines);
        } else {
            let recipe = current.recipe();
            if let Some(plan) = current.into_plan() {
                self.start_procedure((plan, recipe), view);
            }
        }
        self.sync_ticker();
    }

    /// 手順のファイルを選ばせ（保存なら新しい名前）、欄をその命令にして確かめ始める。やめればパレットを閉じる。
    fn choose_recipe(&mut self, save: bool, view: WindowView) {
        use nene_ledger_application::procedure::{LOAD, SAVE};
        // 保存できるものが無い・手順に書けない画面なら、ファイルの名前を聞く前に知らせる。
        if save && let Err(lines) = self.prepare_recipe_save(Path::new("_.nlrecipe")) {
            self.procedure_lines(lines);
            return;
        }
        let language = self.preferences.language();
        // 試験では OS の画面を開かない（答える人がおらず、終わらなくなる）。
        #[cfg(all(windows, not(test)))]
        let chosen = crate::procedure_file::choose(self.reader.path(), save, language);
        #[cfg(any(not(windows), test))]
        let chosen = Some(crate::procedure_file::beside(self.reader.path(), language));
        let Some(path) = chosen else {
            self.close_palette();
            return;
        };
        let command = if save { SAVE } else { LOAD };
        if let Some(open) = self.palette.as_mut() {
            open.state_mut()
                .edit_checks(format!("{command} {}", path.display()));
        }
        self.procedure_command(view);
    }

    /// パレットの下に出す行。
    fn procedure_lines(&mut self, lines: Vec<String>) {
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().set_preview(lines);
        }
    }

    /// 手順を読み替える表（操作中の表と、あれば隣の表・操作中の表が左のペインか）。
    fn procedure_tables(&self) -> nene_ledger_application::procedure_plan::Tables<'_> {
        let left = !self.pair.as_ref().is_some_and(|pair| pair.second);
        (
            &self.document,
            self.other_table().map(|other| (&other.document, left)),
        )
    }

    /// 表が準備中・保存中・編集中・外で変わったなら、手順を確かめない。
    fn procedure_busy(&self) -> Result<(), Vec<String>> {
        let busy = self.saving.is_some()
            || self.document.outside().is_some()
            || self.document.editor().is_some()
            || !matches!(
                self.document.index(),
                nene_ledger_application::job_state::JobState::Finished(_)
            );
        if busy {
            let language = self.preferences.language();
            return Err(nene_ledger_application::run_comparison::wrapped(
                &nene_ledger_application::procedure_refusal::fault(
                    language,
                    nene_ledger_core::palette_procedure_fault_word::PaletteProcedureFaultWord::Busy,
                    &[],
                ),
            ));
        }
        Ok(())
    }

    /// 道筋 `path` の手順を読み、今の表に読み替えて確かめる。
    fn prepare_recipe_load(
        &self,
        path: &Path,
    ) -> Result<crate::procedure_file::ProcedureFile, Vec<String>> {
        self.procedure_busy()?;
        crate::procedure_file::ProcedureFile::load(
            path,
            self.procedure_tables(),
            (&self.cp932, self.preferences.language()),
        )
    }

    /// 今の画面の状態（式の列・行の条件・列の並べ方・最後の照合と書き出し）を手順にして確かめる。
    fn prepare_recipe_save(
        &self,
        path: &Path,
    ) -> Result<crate::procedure_file::ProcedureFile, Vec<String>> {
        self.procedure_busy()?;
        let language = self.preferences.language();
        let tables = self.procedure_tables();
        let matched = self
            .last_match
            .as_ref()
            .filter(|(_, matched)| self.still_beside(matched.as_deref()))
            .map(|(command, _)| command.as_str())
            .zip(tables.1)
            .map(|(command, (other, left))| (command, other, left));
        let output = self
            .last_output
            .as_ref()
            .map(|(words, chosen)| (words.as_str(), chosen.as_deref()));
        let procedure =
            nene_ledger_application::procedure_capture::capture(&self.document, matched, output)
                .map_err(|refusal| {
                    let name = path.display().to_string();
                    nene_ledger_application::run_comparison::wrapped(
                        &refusal.sentence(language, &name),
                    )
                })?;
        crate::procedure_file::ProcedureFile::save(path, &procedure, tables, language)
    }

    /// 確かめた手順の行の条件を、今の表で数え始める。
    fn start_procedure_count(&mut self) {
        let language = self.preferences.language();
        let Some(pending) = self.pending_procedure.as_mut() else {
            return;
        };
        pending.start_count((&self.document, &self.reader), (&self.cp932, language));
        if pending.counting() {
            let lines = pending.lines().to_vec();
            self.procedure_lines(lines);
        }
        self.sync_ticker();
    }

    /// 書き出しの形式 `format` を、手順の `output` の後の字と、選んだ範囲ならそのときの列の選び方にする。元の形を保つ
    /// 写しと、列全体を左端から選んでいない範囲の書き出しは、手順で同じに作れないので書かない。
    fn output_words(&self, format: ExportFormat) -> Option<(String, Option<Vec<String>>)> {
        if format.preserves_source() {
            return None;
        }
        if format.scope() != ExportScope::Selection {
            return Some((format.words(), None));
        }
        let chosen = self.document.template_selection()?;
        Some((format.words(), Some(chosen)))
    }

    /// 欄が `:export 語` なら、語の形式で書き出す先を選ばせる（手順の出力の段が入れる命令・ADR 0052 の決定 8）。
    fn export_command(&mut self, view: WindowView) -> bool {
        let Some(words) = self
            .palette
            .as_ref()
            .and_then(|open| open.state().query().strip_prefix(":export "))
            .map(String::from)
        else {
            return false;
        };
        match self.export_format_of(&words) {
            Some(format) if self.saving.is_none() && self.document.outside().is_none() => {
                self.choose_export_target(format, view);
            }
            Some(_) | None => self.procedure_lines(vec![String::from(
                "⚠  :export csv utf-8 crlf as-needed all-rows   ·   visible   ·   selection",
            )]),
        }
        true
    }

    /// 今の表の書き出しの形式（書き出しの段の初めの形）に、語 `words` で面を選んだ形式。
    fn export_format_of(&self, words: &str) -> Option<ExportFormat> {
        let summary = self.document.format_summary();
        ExportFormat::starting(summary.format(), summary.line_endings().dominant())
            .with_counts(self.document.export_counts())
            .with_selection(self.document.export_selection().as_ref())
            .with_words(words)
    }

    /// 当て始める。式の列を足し、行の条件があれば裏で当て、無ければ続きを当てる。
    fn start_procedure(
        &mut self,
        planned: (
            nene_ledger_application::procedure_plan::ProcedurePlan,
            nene_ledger_application::applied_recipe::AppliedRecipe,
        ),
        view: WindowView,
    ) {
        let before = Box::new(self.document.clone());
        self.procedure_run = Some(crate::procedure_run::ProcedureRun::new(before, planned));
        self.document.remember_window(view);
        let effect = self.document.reset_display();
        let _clipboard = self.effect(effect);
        if let Err(step) = self.apply_procedure_formulas() {
            self.stop_at(step, None);
            return;
        }
        let rows = self.procedure_run.as_ref().and_then(|run| {
            run.plan()
                .rows()
                .map(|(step, query)| (step, String::from(query)))
        });
        if let Some((step, query)) = rows {
            self.start_procedure_rows(step, &query);
            return;
        }
        self.continue_procedure(view);
    }

    /// 式の段階をまとめて 1 つの束で足す（式のファイルを読み込むのと同じ道・Ctrl+Z 1 回で戻る）。足せなければ段階の番号。
    fn apply_procedure_formulas(&mut self) -> Result<(), usize> {
        let Some((step, sheet)) = self
            .procedure_run
            .as_ref()
            .and_then(|run| run.plan().formula_sheet())
        else {
            return Ok(());
        };
        let width = self.document.widths().columns().len();
        let (first_line, count) = self.document.formula_sheet_request().ok_or(step)?;
        let sources = self.document.sheet_sources(&sheet);
        let lines = usize::try_from(count)
            .ok()
            .and_then(|count| self.read_lines(first_line, count, sources.as_deref()).ok());
        let (rows, cuts) = lines.ok_or(step)?;
        let effect = self
            .document
            .formula_sheet_columns(first_line, (&rows, &cuts), &sheet);
        if self.document.widths().columns().len() <= width {
            return Err(step);
        }
        let _clipboard = self.effect(effect);
        Ok(())
    }

    /// 行の条件を、打った命令と同じ裏の仕事で当て始める。
    fn start_procedure_rows(&mut self, step: usize, query: &str) {
        let language = self.preferences.language();
        let width = self.document.widths().columns().len();
        let started = RowQuery::parse_with_cp932(query, width, Some(&self.cp932))
            .ok_or(None)
            .and_then(|parsed| {
                crate::procedure_file::query_job((&self.document, &self.reader), parsed, language)
                    .map_err(|error| {
                        Some(crate::encoding_inspection::failure_message(error, language))
                    })
            });
        match started {
            Ok(job) => {
                if let Some(run) = self.procedure_run.as_mut() {
                    run.wait_rows(job);
                }
                self.procedure_lines(vec![String::from("…   Esc")]);
                self.sync_ticker();
            }
            Err(reason) => self.stop_at(step, reason),
        }
    }

    /// 行の条件の後：列の並べ方と選び方を当て、照合があれば裏で始め、無ければ当て終える。
    fn continue_procedure(&mut self, view: WindowView) {
        let Some(plan) = self.procedure_run.as_ref().map(|run| run.plan().clone()) else {
            return;
        };
        if let Some((step, input)) = plan.template()
            && self.document.select_template(input, view).is_err()
        {
            // 行の条件で表示する行が 0 行なら、列の並べ方を当てられない理由を言う（手の `:template` も同じく断る・#1480）。
            let empty = self
                .document
                .export_counts()
                .is_some_and(|(_, shown)| shown == 0);
            let reason = empty.then(|| {
                nene_ledger_application::procedure_refusal::fault(
                    self.preferences.language(),
                    nene_ledger_core::palette_procedure_fault_word::PaletteProcedureFaultWord::NoRowsLeft,
                    &[],
                )
            });
            self.stop_at(step, reason);
            return;
        }
        if let Some((step, command)) = plan.matching() {
            self.start_procedure_match(step, command);
            return;
        }
        self.finish_procedure(None);
    }

    /// 照合を、打った `:match` と同じ裏の仕事で始める。隣の表が無ければ段階と理由を示して止める。
    fn start_procedure_match(&mut self, step: usize, command: &str) {
        use nene_ledger_core::palette_procedure_fault_word::PaletteProcedureFaultWord as Fault;
        let language = self.preferences.language();
        let started = self
            .match_tables()
            .ok_or_else(|| {
                nene_ledger_application::procedure_refusal::fault(language, Fault::NoOther, &[])
            })
            .and_then(|tables| {
                crate::table_match::TableMatch::start(tables, command, language)
                    .map_err(|error| crate::encoding_inspection::failure_message(error, language))
            });
        match started {
            Ok(job) => {
                if let Some(run) = self.procedure_run.as_mut() {
                    run.wait_match(job);
                }
                self.procedure_lines(vec![String::from("…   Esc")]);
                self.sync_ticker();
            }
            Err(reason) => self.stop_at(step, Some(reason)),
        }
    }

    /// 当て終える。照合の結果があれば照合の段に渡し、出力の命令があれば欄に入れる（ファイルは書かない・決定 8）。
    fn finish_procedure(&mut self, matched: Option<(crate::table_match::TableMatch, Vec<String>)>) {
        use nene_ledger_core::palette_procedure_word::PaletteProcedureWord as Said;
        let Some(run) = self.procedure_run.take() else {
            return;
        };
        let language = self.preferences.language();
        let output = run.plan().output().map(String::from);
        let (recipe, before) = run.into_recipe();
        self.document.mark_recipe(recipe, before);
        let mut lines = vec![nene_ledger_application::procedure_refusal::fill(
            language,
            Said::Applied,
            &[],
        )];
        if let Some((task, review)) = matched {
            self.last_match = Some((String::from(task.command()), self.other_path()));
            self.table_match = Some(task);
            lines.extend(review);
        }
        if let Some(open) = self.palette.as_mut() {
            if let Some(command) = &output {
                open.state_mut().edit_checks(command.clone());
                lines.extend(nene_ledger_application::run_comparison::wrapped(
                    &nene_ledger_application::procedure_refusal::fill(
                        language,
                        Said::OutputReady,
                        &[],
                    ),
                ));
            }
            open.state_mut().set_preview(lines);
        }
        self.refresh_totals();
        self.sync_ticker();
    }

    /// 段階 `step` で止め、当てる前の表に戻す（理由が無ければ「表に当てられませんでした」）。
    fn stop_at(&mut self, step: usize, reason: Option<String>) {
        use nene_ledger_application::procedure_refusal::fill;
        use nene_ledger_core::palette_procedure_word::PaletteProcedureWord as Said;
        let language = self.preferences.language();
        let reason = reason.unwrap_or_else(|| fill(language, Said::Unapplied, &[]));
        let line = fill(language, Said::Stopped, &[&step.to_string(), &reason]);
        self.stop_procedure(nene_ledger_application::run_comparison::wrapped(&line));
    }

    /// 当てている途中の手順をやめ、当てる前の表に戻して、行 `lines` を出す。
    fn stop_procedure(&mut self, lines: Vec<String>) {
        if let Some(run) = self.procedure_run.take() {
            run.cancel();
            let outside = self.document.outside().is_some();
            self.document = run.into_before();
            // 戻す先は当て始めたときの表で、その後に検知した外での変更を覚えていない（#1501）。
            if outside {
                self.check_outside();
            }
        }
        self.procedure_lines(lines);
        self.refresh_totals();
        self.sync_ticker();
    }

    /// 当てている途中は、Esc でやめるほかの入力を受けない。
    fn procedure_intent(&mut self, intent: Intent) -> bool {
        use nene_ledger_core::palette_procedure_word::PaletteProcedureWord as Said;
        if self.procedure_run.is_none() {
            return false;
        }
        if intent == Intent::Cancel {
            let text = nene_ledger_application::procedure_refusal::fill(
                self.preferences.language(),
                Said::Cancelled,
                &[],
            );
            self.stop_procedure(vec![text]);
        }
        true
    }

    /// 確かめた手順の件数と、当てている途中の裏の仕事の結果を受け取る。
    fn refresh_procedure(&mut self, view: WindowView) {
        self.refresh_procedure_count();
        let Some(run) = self.procedure_run.as_mut() else {
            return;
        };
        if self.document.outside().is_some() {
            use nene_ledger_core::palette_procedure_word::PaletteProcedureWord as Said;
            let text = nene_ledger_application::procedure_refusal::fill(
                self.preferences.language(),
                Said::Changed,
                &[],
            );
            let step = run.plan().rows().map_or(0, |(step, _)| step);
            self.stop_at(step, Some(text));
            return;
        }
        if let Some(result) = run.take_rows() {
            self.procedure_rows_done(result, view);
            return;
        }
        if let Some((result, task)) = run.take_match() {
            match result {
                Ok(review) => self.finish_procedure(Some((task, review))),
                Err(error) => {
                    let language = self.preferences.language();
                    let step = self
                        .procedure_run
                        .as_ref()
                        .and_then(|current| current.plan().matching())
                        .map_or(0, |(step, _)| step);
                    let text = crate::encoding_inspection::failure_message(error, language);
                    self.stop_at(step, Some(text));
                }
            }
        }
    }

    /// 行の条件を当てた結果を表に映して続きを当てる。失敗なら段階と理由を示して戻す。
    fn procedure_rows_done(
        &mut self,
        result: Result<QueryResults, EncodingCheckFailure>,
        view: WindowView,
    ) {
        match result {
            Ok(results) => {
                let effect = self.document.project(Some(results));
                let _clipboard = self.effect(effect);
                self.continue_procedure(view);
            }
            Err(error) => {
                let language = self.preferences.language();
                let step = self
                    .procedure_run
                    .as_ref()
                    .and_then(|run| run.plan().rows())
                    .map_or(0, |(step, _)| step);
                let text = crate::encoding_inspection::failure_message(error, language);
                self.stop_at(step, Some(text));
            }
        }
    }

    /// 確かめた手順の件数を受け取る。欄が手順の命令でなくなったら（閉じた・打ち替えた）確かめた手順を捨てる。
    fn refresh_procedure_count(&mut self) {
        let on_command = self.palette.as_ref().is_some_and(|open| {
            crate::procedure_file::ProcedureFile::command(open.state().query()).is_some()
        });
        let language = self.preferences.language();
        let Some(pending) = self.pending_procedure.as_mut() else {
            return;
        };
        if !on_command {
            self.pending_procedure = None;
            self.sync_ticker();
            return;
        }
        if pending.poll_count(language) {
            let lines = pending.lines().to_vec();
            self.procedure_lines(lines);
            self.sync_ticker();
        }
    }

    /// 欄が「検査の結果を 2 つのファイルに書き出す」の命令なら、数え始めるか、確認した件数で書き始める（ADR 0053）。
    fn check_split_command(&mut self) -> bool {
        if !self.on_check_split() {
            return false;
        }
        if self
            .check_split
            .as_ref()
            .is_some_and(crate::check_split_task::CheckSplitTask::running)
        {
            return true;
        }
        let started = match self.check_split_blocked() {
            Some(note) => Err(note),
            None => self.advance_check_split(),
        };
        if let Err(note) = &started {
            self.check_split = None;
            if let Some(open) = self.palette.as_mut() {
                open.state_mut().query_note(note.clone());
            }
        } else if let Some(open) = self.palette.as_mut() {
            open.state_mut().query_note(String::from("…   Esc"));
        }
        self.sync_ticker();
        true
    }

    /// パレットの欄が書き出しの命令（`:check-split` と、続く集計の指定）か。
    fn on_check_split(&self) -> bool {
        self.palette.as_ref().is_some_and(|open| {
            nene_ledger_application::check_split_command::CheckSplitCommand::is_command(
                open.state().query(),
            )
        })
    }

    /// 書き出しを始められない理由（検査の結果が無い・保存中・外で変わった・編集中・索引の途中）。
    fn check_split_blocked(&self) -> Option<String> {
        if self.document.check_query().is_none() {
            return Some(crate::check_split_output::sentence(
                self.preferences.language(),
                nene_ledger_core::palette_split_word::PaletteSplitWord::NoCheck,
                &[],
            ));
        }
        let busy = self.saving.is_some()
            || self.document.outside().is_some()
            || self.document.editor().is_some()
            || !matches!(
                self.document.index(),
                nene_ledger_application::job_state::JobState::Finished(_)
            );
        busy.then(|| String::from("⚠  …   Esc"))
    }

    /// 同じ命令で確認を出していれば書き始め、そうでなければ（命令を打ち替えたときも）数え始める。
    fn advance_check_split(&mut self) -> Result<(), String> {
        let input = self
            .palette
            .as_ref()
            .map(|open| String::from(open.state().query()))
            .unwrap_or_default();
        let table = (&self.document, &self.reader);
        if let Some(task) = self
            .check_split
            .as_mut()
            .filter(|task| task.confirming() && task.input() == input)
        {
            let written = task.write(table, &self.cp932);
            if written.is_ok() {
                self.last_output = nene_ledger_application::procedure_capture::split_output(
                    &input,
                    &self.document,
                )
                .map(|words| (words, None));
            }
            return written;
        }
        let language = self.preferences.language();
        self.check_split = Some(crate::check_split_task::CheckSplitTask::start(
            table,
            &self.cp932,
            (&input, language),
        )?);
        Ok(())
    }

    /// 書き出しの裏の仕事が走っている間は、Esc でやめさせるほかの入力を受けない。
    fn check_split_intent(&mut self, intent: Intent) -> bool {
        let Some(task) = self.check_split.as_ref().filter(|task| task.running()) else {
            return false;
        };
        if intent == Intent::Cancel {
            task.cancel();
        }
        true
    }

    /// 欄が `:group` の命令なら、箱の項目を選んで決めるか、数え始める（ADR 0055 の決定 2）。
    fn group_command(&mut self) -> bool {
        let Some(open) = self.palette.as_ref() else {
            return false;
        };
        let input = String::from(open.state().query());
        if !nene_ledger_application::group_command::GroupCommand::is_command(&input) {
            return false;
        }
        let entry = open.state().entry();
        let revision = self.document.content_revision();
        let table = (&self.document, &self.reader);
        let result = match (self.group.as_mut(), entry) {
            (Some(task), _) if task.running() => return true,
            (Some(task), Some(entry)) if task.input() == input && task.current(revision) => {
                task.choose(entry, table)
            }
            (Some(_) | None, _) => {
                let language = self.preferences.language();
                crate::group_task::GroupTask::start(table, (&input, language))
                    .map(|task| self.group = Some(task))
            }
        };
        let page = match result {
            Ok(()) => self
                .group
                .as_ref()
                .map(|task| task.progress().unwrap_or_else(|| task.page(revision))),
            Err(note) => Some(crate::group_task::sentence(&note)),
        };
        if let Some(shown) = page {
            self.group_page(shown);
        }
        self.sync_ticker();
        true
    }

    /// 裏の仕事の間は Esc でやめさせ、ほかの入力を受けない。明細を出している間の Esc は元の表示と箱へ戻る。
    fn group_intent(&mut self, intent: Intent, window: WindowView) -> bool {
        let Some(task) = self.group.as_mut() else {
            return false;
        };
        if task.running() {
            if intent == Intent::Cancel {
                task.cancel();
            }
            return true;
        }
        if intent != Intent::Cancel || self.palette.is_some() {
            return false;
        }
        let Some((view, position)) = task.leave() else {
            return false;
        };
        let effect = self.document.project(view);
        self.effect(effect);
        let body = self
            .document
            .restore_pane(position, self.active_view(window));
        self.read_window(self.document.line_of(body));
        self.refresh_totals();
        let revision = self.document.content_revision();
        let colors = self.preferences.theme().palette();
        let mut palette = CommandPalette::open_with_recent(&self.recent_commands);
        if let Some(left) = self.group.as_ref() {
            let (lines, starts, selected) = left.page(revision);
            palette.edit_checks(String::from(left.input()));
            palette.set_entries(lines, (starts, selected));
        }
        self.palette = Some(self.opened(palette, colors));
        true
    }

    /// 数え終えた `:group` だけを手順の出力として覚える（Esc でやめたものは覚えない・#1482）。
    fn remember_group_output(&mut self) {
        let Some(input) = self
            .group
            .as_ref()
            .and_then(crate::group_task::GroupTask::counted_input)
        else {
            return;
        };
        self.last_output =
            nene_ledger_application::procedure_capture::group_output(input, &self.document)
                .map(|words| (words, None));
    }

    /// 裏の仕事の結果を出す。明細が届けば箱を閉じてその組の行だけを表に出す。
    fn refresh_group(&mut self) {
        let revision = self.document.content_revision();
        let Some(task) = self.group.as_mut() else {
            return;
        };
        let detail = task.poll_detail();
        let page = if detail.is_none() {
            task.poll(revision).or_else(|| task.progress())
        } else {
            None
        };
        match detail {
            Some(Ok(results)) => {
                self.close_palette();
                let effect = self.document.project(Some(results));
                self.effect(effect);
                self.refresh_totals();
            }
            Some(Err(note)) => self.group_page(crate::group_task::sentence(&note)),
            None => {
                if let Some(page) = page {
                    self.group_page(page);
                    self.remember_group_output();
                }
            }
        }
        self.sync_ticker();
    }

    /// 開いている箱に、グループ集計の行を出す。
    fn group_page(&mut self, (lines, starts, selected): crate::group_task::GroupView) {
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().set_entries(lines, (starts, selected));
        }
    }

    /// 欄が「前の実行の記録と比べる」の命令なら、記録のファイルを選ばせて、記録の条件で今の表を数え直し始める
    /// （ADR 0054 の決定 7）。比べられなければ、その理由を出す。何も書かない。
    fn check_compare_command(&mut self) -> bool {
        if !self.on_check_compare() {
            return false;
        }
        if self
            .check_compare
            .as_ref()
            .is_some_and(crate::check_compare_task::CheckCompareTask::running)
        {
            return true;
        }
        self.check_compare = None;
        let lines = match self.start_check_compare() {
            Ok(Some(task)) => {
                self.check_compare = Some(task);
                vec![String::from("…   Esc")]
            }
            Ok(None) => Vec::new(),
            Err(lines) => lines,
        };
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().set_preview(lines);
        }
        self.sync_ticker();
        true
    }

    /// 操作の一覧から選んだ、検査の結果を書き出すか前の記録と比べる段を始める（欄はどちらかの命令になっている）。
    fn check_output_command(&mut self) {
        if !self.check_split_command() {
            self.check_compare_command();
        }
    }

    /// パレットの欄が比べる命令（`:check-compare`）か。
    fn on_check_compare(&self) -> bool {
        self.palette.as_ref().is_some_and(|open| {
            open.state().query().trim() == nene_ledger_application::run_comparison::COMMAND
        })
    }

    /// ファイルの無い表・保存中・外で変わった・編集中・索引の途中なら断り、記録のファイルを選ばせて比べ始める。
    /// ファイルを選ぶのをやめたら `None`。
    fn start_check_compare(
        &self,
    ) -> Result<Option<crate::check_compare_task::CheckCompareTask>, Vec<String>> {
        let language = self.preferences.language();
        let original = self
            .reader
            .path()
            .ok_or_else(|| crate::check_compare_task::no_file(language))?;
        let busy = self.saving.is_some()
            || self.document.outside().is_some()
            || self.document.editor().is_some()
            || !matches!(
                self.document.index(),
                nene_ledger_application::job_state::JobState::Finished(_)
            );
        if busy {
            return Err(vec![String::from("⚠  …   Esc")]);
        }
        let Some(path) = crate::check_compare_task::choose(original, language) else {
            return Ok(None);
        };
        crate::check_compare_task::CheckCompareTask::start(
            (&self.document, &self.reader),
            &self.cp932,
            (&path, language),
        )
        .map(Some)
    }

    /// 比べる裏の仕事が走っている間は、Esc でやめさせるほかの入力を受けない。
    fn check_compare_intent(&mut self, intent: Intent) -> bool {
        let Some(task) = self.check_compare.as_ref().filter(|task| task.running()) else {
            return false;
        };
        if intent == Intent::Cancel {
            task.cancel();
        }
        true
    }

    /// 比べる裏の仕事の結果を出す。欄が命令でなくなった（閉じた・打ち替えた）ら段を捨てる。
    fn refresh_check_compare(&mut self) {
        let on_command = self.on_check_compare();
        let Some(task) = self.check_compare.as_mut() else {
            return;
        };
        if !task.running() {
            if !on_command {
                self.check_compare = None;
            }
            return;
        }
        let Some(lines) = task.poll() else {
            return;
        };
        if let Some(open) = self.palette.as_mut().filter(|_| on_command) {
            open.state_mut().set_preview(lines);
        }
        self.sync_ticker();
    }

    /// 書き出しの裏の仕事の結果を出す。欄が命令でなくなった（閉じた・打ち替えた）ら段を捨てる。
    fn refresh_check_split(&mut self) {
        let on_command = self.on_check_split();
        let Some(task) = self.check_split.as_mut() else {
            return;
        };
        if !task.running() {
            if !on_command {
                self.check_split = None;
            }
            return;
        }
        let Some(lines) = task.poll() else {
            return;
        };
        if let Some(open) = self.palette.as_mut().filter(|_| on_command) {
            open.state_mut().set_preview(lines);
        }
        self.sync_ticker();
    }

    fn save_summary_command(&mut self) -> bool {
        let Some(open) = self.palette.as_mut() else {
            return false;
        };
        let state = open.state_mut();
        let shown = match state.query() {
            ":save-summary" => false,
            ":save-summary visible" => true,
            _ => return false,
        };
        if self.summary_job.is_some() {
            return true;
        }
        let scope = self.document.export_view();
        if self.saving.is_some()
            || self.document.outside().is_some()
            || self.document.editor().is_some()
            || !matches!(
                self.document.index(),
                nene_ledger_application::job_state::JobState::Finished(_)
            )
        {
            state.query_note(String::from("⚠  …   Esc"));
            return true;
        }
        if shown
            && self
                .document
                .export_counts()
                .and_then(|counts| ExportFormat::visible_copy(self.reader.format(), counts))
                .is_none()
        {
            state.visible_copy_unavailable();
            return true;
        }
        let language = self.preferences.language();
        let target = EncodingTarget::new(WriteKind::Save, self.reader.format().encoding());
        let (output, visible) = if shown { (scope, None) } else { (None, scope) };
        let changes = self.document.changes().with_export_view(output.as_ref());
        let job = EncodingSnapshot::capture(&self.reader, changes, (target, language)).and_then(
            |snapshot| {
                EncodingCheckJob::spawn(
                    move |control| snapshot.save_summary(visible.as_ref(), control),
                    self.reader.wakeup(),
                )
            },
        );
        match job {
            Ok(job) => {
                self.summary_job = Some(job);
                self.summary_key =
                    Some((self.document.content_revision(), state.query().to_owned()));
                state.query_note(String::from("…   Esc"));
                self.sync_ticker();
            }
            Err(error) => {
                state.query_note(crate::encoding_inspection::failure_message(error, language));
            }
        }
        true
    }

    fn refresh_save_summary(&mut self) {
        let Some((revision, command)) = &self.summary_key else {
            return;
        };
        let state = self
            .palette
            .as_mut()
            .map(OpenPalette::state_mut)
            .filter(|s| s.querying() && s.query() == command);
        if state.is_none()
            || self.document.outside().is_some()
            || *revision != self.document.content_revision()
        {
            if let Some(state) = state {
                state.query_note(String::from("⚠  ↵"));
            }
            self.summary_key = None;
            self.summary_job = None;
            self.sync_ticker();
            return;
        }
        let Some(result) = self
            .summary_job
            .as_mut()
            .and_then(EncodingCheckJob::take_result)
        else {
            return;
        };
        self.summary_job = None;
        if let Some(state) = state {
            match result {
                Ok(lines) => state.set_preview(lines),
                Err(error) => state.query_note(crate::encoding_inspection::failure_message(
                    error,
                    self.preferences.language(),
                )),
            }
        }
        self.sync_ticker();
    }

    fn save_visible(&mut self, view: WindowView) -> bool {
        let Some(open) = self.palette.as_mut() else {
            return false;
        };
        if open.state().query() != ":save-visible" {
            return false;
        }
        let format = self
            .document
            .export_counts()
            .and_then(|counts| ExportFormat::visible_copy(self.reader.format(), counts));
        if self.saving.is_none()
            && self.document.outside().is_none()
            && let Some(format) = format
        {
            self.choose_export_target(format, view);
        } else {
            open.state_mut().visible_copy_unavailable();
        }
        true
    }

    fn template_command(&mut self, view: WindowView) -> bool {
        let Some(open) = self.palette.as_mut() else {
            return false;
        };
        if open.state().query().split_ascii_whitespace().next() != Some(":template") {
            return false;
        }
        if open.state_mut().enter_template(&mut self.document, view) {
            self.read_window(self.document.line_of(0));
            self.refresh_totals();
        }
        true
    }

    fn transform_command(&mut self) -> bool {
        if self
            .palette
            .as_mut()
            .is_some_and(|open| open.state_mut().confirm_transform(&mut self.document))
        {
            self.close_palette();
            self.effect(DocumentEffect::Stay);
            return true;
        }
        false
    }

    fn query_intent(&mut self, intent: Intent, view: WindowView) -> bool {
        if self
            .palette
            .as_ref()
            .is_some_and(|open| open.state().loading_column().is_some())
            && !matches!(intent, Intent::Cancel | Intent::Point { .. })
        {
            return true;
        }
        if matches!(intent, Intent::Confirm | Intent::FillSelection)
            && self.palette.as_ref().is_some_and(|o| o.state().querying())
        {
            if self.row_job.is_none()
                && !self.procedure_command(view)
                && !self.export_command(view)
                && !self.group_command()
                && !self.check_split_command()
                && !self.check_compare_command()
                && !self.template_command(view)
                && !self.transform_command()
                && !self.choose_column_view()
                && !self.calculation_command()
                && !self.fault_command(view)
                && !self.check_file_command()
                && !self.match_command()
                && !self.save_summary_command()
                && !self.save_visible(view)
                && !self.counted_insert(view)
                && !self.vim_command(view)
            {
                self.start_row_query(false);
            }
            return true;
        }
        if matches!(intent, Intent::Type(_) | Intent::Erase | Intent::Cancel) {
            self.cancel_row_query();
        }
        false
    }

    fn copy_checks(&self) -> Option<ClipboardText> {
        let state = self.palette.as_ref()?.state();
        state.querying().then_some(())?;
        Some(ClipboardText::new(state.check_command()?))
    }

    fn palette_copy(&mut self) -> core::ops::ControlFlow<Option<ClipboardText>> {
        use core::ops::ControlFlow;
        if self.calculating() {
            return ControlFlow::Break(self.calculation_copy());
        }
        if let Some(text) = self.copy_checks() {
            return ControlFlow::Break(Some(text));
        }
        if self
            .palette
            .as_ref()
            .is_some_and(|open| open.state().mode() == PaletteMode::EncodingIssues)
        {
            let text = if self.encoding_current() {
                self.palette
                    .as_ref()
                    .and_then(|open| open.state().copy_encoding_candidate())
            } else {
                None
            };
            return ControlFlow::Break(text);
        }
        ControlFlow::Continue(())
    }

    /// パレットが開いている間の意図。どのキーもパレットへ渡し、表には届けない（Issue #41）。
    fn palette_intent(&mut self, intent: Intent, view: WindowView) -> Option<ClipboardText> {
        if self.query_intent(intent, view) {
            return None;
        }
        if intent == Intent::Copy
            && let core::ops::ControlFlow::Break(text) = self.palette_copy()
        {
            return text;
        }
        // 確かめの間に条件を替えたら、確かめをやめるだけでなく、その場で数え直す（GitHub Issue #299）。
        let recount =
            matches!(intent, Intent::FindToggle(_)) && !self.document.replace_detail().is_empty();
        // 全部の置換を数えている間と件数を見せている間は、Enter と Esc を確かめに使う（欄は開いたまま・GitHub Issue #189）。
        if let Some((effect, consumed)) = self.document.replace_prompt_intent(intent) {
            let copied = self.effect(effect);
            if consumed {
                return copied;
            }
        }
        let current = self.preferences.theme().position();
        let language = self.preferences.language();
        let open = self.palette.as_mut()?;
        // パレットの文言と当たり判定は、表と同じ表示言語で（ADR 0011）。
        open.state_mut().set_language(language);
        let before = open.state().find_options();
        let menu = open.state().choosing_column_query();
        let outcome = palette_outcome(open, intent, (view, current), &self.document);
        if menu
            && (open.state().querying()
                || (open.state().loading_column().is_some()
                    && self.row_job.is_none()
                    && outcome == PaletteOutcome::Stay))
        {
            self.start_row_query(true);
            return None;
        }
        // 決めた操作を覚えておく（次に開く一覧の上・GitHub Issue #309）。
        // 最近使った操作は一覧から開いたパレットだけが持つ（Ctrl+F などで開いたものは空なので写さない）。
        if !open.state().recent().is_empty() {
            self.recent_commands = open.state().recent().to_vec();
        }
        // 検索の条件が変わったら、次の起動でも同じ条件にする（ADR 0030 の決定 3・GitHub Issue #213）。条件を変えられるのは
        // 検索と置換の段だけなので、ほかの段の Alt+C などで既定に戻ることはない。
        let after = open.state().find_options();
        if after != before && self.preferences.set_find(after).is_err() {
            self.document.notify(Notice::SettingsUnsaved);
        }
        if recount {
            return self.replace_entered(true);
        }
        let copied = self.after_palette(outcome, view);
        self.sync_preview();
        copied
    }

    /// パレットの結果に応じて、閉じる・実行する・配色を試す・決める・戻す。
    fn after_palette(
        &mut self,
        outcome: PaletteOutcome,
        view: WindowView,
    ) -> Option<ClipboardText> {
        if self.reading_blocked(outcome) {
            return None;
        }
        match outcome {
            PaletteOutcome::Find { forward } => self.find_entered(forward),
            PaletteOutcome::Replace { all } => self.replace_entered(all),
            PaletteOutcome::Run(intent) => {
                self.palette = None;
                self.intent(intent, view)
            }
            PaletteOutcome::Stay
            | PaletteOutcome::Close
            | PaletteOutcome::SaveAs { .. }
            | PaletteOutcome::ContinueWriting
            | PaletteOutcome::OpenExport
            | PaletteOutcome::OpenCheckSplit
            | PaletteOutcome::OpenCheckCompare
            | PaletteOutcome::OpenRecipe(_)
            | PaletteOutcome::Export(_)
            | PaletteOutcome::InspectEncoding
            | PaletteOutcome::EncodingIssue(_)
            | PaletteOutcome::EncodingPage(_)
            | PaletteOutcome::OpenProblems
            | PaletteOutcome::Problem(_)
            | PaletteOutcome::OpenColumns(_)
            | PaletteOutcome::Columns(_)
            | PaletteOutcome::Preview(_)
            | PaletteOutcome::Commit(_)
            | PaletteOutcome::Revert(_)
            | PaletteOutcome::OpenLanguages
            | PaletteOutcome::PreviewLanguage(_)
            | PaletteOutcome::CommitLanguage(_)
            | PaletteOutcome::RevertLanguage(_)
            | PaletteOutcome::OpenReading(_)
            | PaletteOutcome::PreviewReading(_)
            | PaletteOutcome::CommitReading(_)
            | PaletteOutcome::RevertReading
            | PaletteOutcome::OpenCandidates => {
                self.settle(outcome, view);
                None
            }
        }
    }

    /// パレットの結果のうち、クリップボードに置くものが出ないもの（段を開く・試す・決める・戻す・閉じる）。
    fn settle(&mut self, outcome: PaletteOutcome, view: WindowView) {
        match outcome {
            PaletteOutcome::Close => self.close_palette(),
            PaletteOutcome::SaveAs { .. }
            | PaletteOutcome::ContinueWriting
            | PaletteOutcome::OpenExport
            | PaletteOutcome::Export(_) => self.target_outcome(outcome, view),
            PaletteOutcome::InspectEncoding => self.inspect_encoding(),
            PaletteOutcome::OpenCheckSplit | PaletteOutcome::OpenCheckCompare => {
                self.check_output_command();
            }
            PaletteOutcome::OpenRecipe(save) => self.choose_recipe(save, view),
            PaletteOutcome::EncodingPage(request) => self.encoding_page(request),
            PaletteOutcome::EncodingIssue(issue) => self.reveal_encoding(issue, view),
            PaletteOutcome::OpenProblems => self.open_problems(),
            PaletteOutcome::Problem(kind) => {
                self.close_palette();
                let effect = self.document.select_problem(kind);
                let _copied = self.effect(effect);
            }
            PaletteOutcome::OpenColumns(task) => self.open_columns(task),
            PaletteOutcome::Columns(task) => self.columns_entered(task, view),
            PaletteOutcome::Preview(position) => {
                self.preferences.preview_theme(ThemeState::at(position));
            }
            PaletteOutcome::Commit(position) => {
                self.palette = None;
                self.commit_theme(position);
            }
            PaletteOutcome::Revert(position) => {
                self.palette = None;
                self.preferences.preview_theme(ThemeState::at(position));
            }
            PaletteOutcome::OpenLanguages => self.open_languages(),
            PaletteOutcome::PreviewLanguage(position) => self.try_language(position),
            PaletteOutcome::CommitLanguage(position) => self.commit_language(position),
            PaletteOutcome::RevertLanguage(position) => {
                self.palette = None;
                self.try_language(position);
            }
            PaletteOutcome::OpenReading(aspect) => self.open_reading(aspect),
            PaletteOutcome::PreviewReading(choice) => {
                self.try_reading(choice);
            }
            PaletteOutcome::CommitReading(choice) => {
                self.palette = None;
                self.commit_reading(choice);
            }
            PaletteOutcome::RevertReading => {
                self.palette = None;
                if let Some(original) = self.trial.take() {
                    self.document = original;
                }
            }
            PaletteOutcome::OpenCandidates => self.open_candidates(),
            // 開いたまま。探す・置き換える・実行するは `after_palette` が受ける（ここへは来ない）。
            PaletteOutcome::Stay
            | PaletteOutcome::Find { .. }
            | PaletteOutcome::Replace { .. }
            | PaletteOutcome::Run(_) => {}
        }
    }

    /// 構造の問題の一覧の段へ入る。
    fn open_problems(&mut self) {
        let check = self.document.structure_check();
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().enter_problems(check);
        }
    }

    /// 合成ルートだけが受ける意図（新しい表・ファイルを開く・壊れた行へ・GitHub Issue #377）。
    fn root_command(&mut self, command: RootCommand, view: WindowView) -> Option<ClipboardText> {
        // 合成ルートで受ける操作は Document::apply を通らない（#902）。
        self.document.remember_window(view);
        match command {
            RootCommand::NewTable => self.open_new_window(),
            RootCommand::OpenFile => self.open_chosen_file(),
            RootCommand::FindRagged { forward } => return self.find_ragged(forward),
            RootCommand::GoToUnclosedQuote => {
                self.palette = None;
                let effect = self.document.go_to_unclosed_quote(view);
                let copied = self.effect(effect);
                // 飛んで選択が変わったので、範囲の集計を読み直す（GitHub Issue #526）。
                self.refresh_totals();
                self.sync_ticker();
                return copied;
            }
            RootCommand::Reload => return self.reload(view),
            RootCommand::DuplicateRows => self.duplicate(false),
            RootCommand::DuplicateColumns => self.duplicate(true),
            RootCommand::ExportFormulas => self.export_formulas(),
            RootCommand::ImportFormulas => self.import_formulas(),
            RootCommand::EditRecord => self.edit_record(),
            RootCommand::ToggleFullscreen => self.fullscreen_requested = true,
            RootCommand::Pane(action) => self.pane_requested = Some(action),
            RootCommand::ToggleFocusMotion => self.toggle_focus_motion(),
        }
        None
    }

    /// 元の行を確定した表示を、操作経路によらず読み直す。
    fn refresh_record(&mut self) {
        if let Some(first) = self.document.record_reread() {
            self.read_window(first);
        }
    }

    /// 原本の1レコードを読み、既存の詳細ペインの欄へ渡す。
    fn edit_record(&mut self) {
        self.close_palette();
        let Some(record) = self.document.record_edit_target() else {
            return;
        };
        let (text, context) = self.reader.record_with_context(record);
        match text {
            Ok(text) => {
                self.document.edit_record(record, &text);
                self.document.set_record_context(context);
            }
            Err(notice) => self.document.notify(Notice::Record(notice)),
        }
        self.sync_ticker();
    }

    /// パレットを閉じて、列の数が見出しと違う次の（`forward` でなければ前の）行へ探す（GitHub Issue #338・#340）。
    fn find_ragged(&mut self, forward: bool) -> Option<ClipboardText> {
        self.palette = None;
        let effect = self.document.find_ragged(forward);
        self.effect(effect)
    }

    /// 列の分割か結合の段へ入る（ADR 0037）。できない（索引の前・行が多い・列の選び方が違う）なら、パレットを閉じて
    /// 理由を知らせる。
    fn open_columns(&mut self, task: ColumnTask) {
        if self.columns_request(task).is_none() {
            self.palette = None;
            return;
        }
        let Some(open) = self.palette.as_mut() else {
            return;
        };
        if matches!(task, ColumnTask::Formula(_)) {
            // 式で作った列にいれば、その式を入れて、その列を書き直す段として開く（書く先は表が決める）。
            let (place, text) = self.document.formula_stage();
            let past = self.formula_history.clone();
            open.state_mut()
                .enter_formula(place, past, text.as_deref().unwrap_or(""));
        } else {
            open.state_mut().enter_columns(task);
        }
    }

    /// 列の分割か結合の前に、表が読ませる行（断るときは表が理由を知らせる）。
    fn columns_request(&mut self, task: ColumnTask) -> Option<(u64, u64)> {
        match task {
            ColumnTask::Split(_) => self.document.split_column_request(),
            ColumnTask::Join => self.document.join_columns_request(),
            ColumnTask::Formula(_) => self.document.formula_column_request(),
        }
    }

    /// 列の分割か、式で列を作る段が開いていれば、欄に打った文字列で、見えている行の見本を作り直す（ADR 0037 の決定 2・
    /// ADR 0046 の決定 1）。読めない分け方なら見本は空。読めない式なら、位置と理由の 1 行。
    fn sync_preview(&mut self) {
        let Some(open) = self.palette.as_mut() else {
            return;
        };
        if open.state().calculating() {
            let lines = self.document.calculation_lines(open.state().query());
            open.state_mut().set_preview(lines);
            return;
        }
        if open.state().querying() && open.state().query() == ":faults" {
            open.state_mut().set_preview(self.document.fault_lines());
            return;
        }
        let PaletteMode::Columns { task } = open.state().mode() else {
            return;
        };
        let typed = open.state().query();
        let lines = match task {
            ColumnTask::Split(kind) => Splitter::parse(kind, typed)
                .map(|splitter| self.document.split_preview(&splitter, PREVIEW_ROWS))
                .unwrap_or_default(),
            ColumnTask::Formula(place) => {
                open.state_mut()
                    .sync_formula(&self.document, place, PREVIEW_ROWS);
                return;
            }
            ColumnTask::Join => return,
        };
        open.state_mut().set_preview(lines);
    }

    /// 段の欄に打った `typed` を、仕事 `task` として読めるか確かめる。分割なら分け方を返す。読めなければ、段を開いたまま
    /// 知らせて `Err`。
    fn read_columns_input(
        &mut self,
        task: ColumnTask,
        typed: &str,
    ) -> Result<Option<Splitter>, ()> {
        match task {
            ColumnTask::Split(kind) => {
                let splitter = Splitter::parse(kind, typed);
                if splitter.is_none() {
                    self.document
                        .notify(Notice::Columns(ColumnsNotice::UnreadableSplit));
                }
                splitter.map(Some).ok_or(())
            }
            ColumnTask::Join => Ok(None),
            ColumnTask::Formula(place) if self.document.reads_formula(typed, place) => Ok(None),
            ColumnTask::Formula(_) => Err(()),
        }
    }

    /// 段の欄に打った文字列で、列を分ける・つなぐ・式の結果の列を作る（ADR 0037・ADR 0046）。表の全部の行を読み、すぐ
    /// 右に列を足して値を書く。読めない分け方や式なら、段を開いたまま知らせる。
    fn columns_entered(&mut self, task: ColumnTask, view: WindowView) {
        self.document.remember_window(view);
        let Some(typed) = self
            .palette
            .as_ref()
            .map(|open| open.state().query().to_owned())
        else {
            return;
        };
        let Ok(splitter) = self.read_columns_input(task, &typed) else {
            return;
        };
        self.palette = None;
        let Some((first_line, count)) = self.columns_request(task) else {
            return;
        };
        let sources = match task {
            ColumnTask::Formula(place) => self.document.formula_sources(&typed, place),
            ColumnTask::Join | ColumnTask::Split(_) => None,
        };
        let lines = usize::try_from(count)
            .ok()
            .and_then(|count| self.read_lines(first_line, count, sources.as_deref()).ok());
        let Some((rows, cuts)) = lines else {
            self.document.notify(Notice::Rows(RowsNotice::Unread));
            return;
        };
        let read = (&rows[..], &cuts[..]);
        let effect = match (task, &splitter) {
            (ColumnTask::Formula(FormulaPlace::Rewrite), _) => {
                self.document.formula_rewrite(first_line, read, &typed)
            }
            (ColumnTask::Formula(FormulaPlace::Right | FormulaPlace::Beside), _) => {
                self.document.formula_column(first_line, read, &typed)
            }
            (ColumnTask::Split(_) | ColumnTask::Join, Some(splitter)) => {
                self.document.split_column(first_line, read, splitter)
            }
            (ColumnTask::Split(_) | ColumnTask::Join, None) => {
                self.document.join_columns(first_line, read, &typed)
            }
        };
        // 書けた式は、次に段を開いたときに ↑ で呼び戻せるよう覚える（窓を閉じるまで・ADR 0046 の補足）。
        if matches!(task, ColumnTask::Formula(_)) && effect != DocumentEffect::Stay {
            remember(&mut self.formula_history, &typed);
        }
        let _clipboard = self.effect(effect);
        self.refresh_totals();
    }

    /// パレットを閉じて、選択がかかる行を読み、すぐ下に同じ値で足す（GitHub Issue #486）。`columns` なら表の全部の行を
    /// 読み、選んだ列のすぐ右に同じ値の列を足す（GitHub Issue #488）。読めなければ足さない。
    fn duplicate(&mut self, columns: bool) {
        self.palette = None;
        let request = if columns {
            self.document.duplicate_columns_request()
        } else {
            self.document.duplicate_rows_request()
        };
        let Some((first_line, count)) = request else {
            return;
        };
        let lines = usize::try_from(count)
            .ok()
            .and_then(|count| self.read_lines(first_line, count, None).ok());
        let Some((rows, cuts)) = lines else {
            self.document.notify(Notice::Rows(RowsNotice::Unread));
            return;
        };
        let effect = if columns {
            self.document.duplicate_columns(first_line, (&rows, &cuts))
        } else {
            self.document.duplicate_rows(first_line, (&rows, &cuts))
        };
        let _clipboard = self.effect(effect);
        self.refresh_totals();
    }

    /// 式で作った列の名前と式を、選んだテキストのファイルに書き出す（ADR 0046 の補足 3）。表と原本と設定には触らない。
    /// 式で作った列が無ければ知らせて、ファイルを選ばせない。
    fn export_formulas(&mut self) {
        self.palette = None;
        let Some((count, text)) = self.document.formula_sheet() else {
            return;
        };
        let (current, language) = (self.reader.path(), self.preferences.language());
        #[cfg(windows)]
        let Some(path) = crate::formula_files::target(current, language) else {
            return;
        };
        #[cfg(not(windows))]
        let path = crate::formula_files::beside(current, language);
        let notice = crate::formula_files::write(current, &path, (count, &text));
        self.document
            .notify(Notice::Columns(ColumnsNotice::Sheet(notice)));
    }

    /// 式のファイルを選んで読み、表の全部の行を読んで、右の端に式の列を足す（ADR 0046 の補足 3）。読めないファイルと
    /// 読めない行は知らせて、何も足さない。
    fn import_formulas(&mut self) {
        self.palette = None;
        if !self.document.can_import_formulas() {
            return;
        }
        let language = self.preferences.language();
        #[cfg(windows)]
        let Some(path) = crate::formula_files::source(language) else {
            return;
        };
        #[cfg(not(windows))]
        let path = crate::formula_files::beside(self.reader.path(), language);
        let Some(sheet) = crate::formula_files::read(&path) else {
            let unreadable = ColumnsNotice::Sheet(SheetNotice::Unreadable);
            self.document.notify(Notice::Columns(unreadable));
            return;
        };
        let Some((first_line, count)) = self.document.formula_sheet_request() else {
            return;
        };
        let sources = self.document.sheet_sources(&sheet);
        let lines = usize::try_from(count)
            .ok()
            .and_then(|count| self.read_lines(first_line, count, sources.as_deref()).ok());
        let Some((rows, cuts)) = lines else {
            self.document.notify(Notice::Rows(RowsNotice::Unread));
            return;
        };
        let effect = self
            .document
            .formula_sheet_columns(first_line, (&rows, &cuts), &sheet);
        let _clipboard = self.effect(effect);
        self.refresh_totals();
    }

    /// 書き換えがある間（保存の途中も）に読み方を変えようとしたら、パレットを閉じて知らせ、`true`。
    /// 読み方を変えると原本のレコードの番号の意味が変わり、書き換えが別のセルに付く（ADR 0024）。
    fn reading_blocked(&mut self, outcome: PaletteOutcome) -> bool {
        let reading = matches!(
            outcome,
            PaletteOutcome::OpenReading(_) | PaletteOutcome::OpenCandidates
        );
        if !reading {
            return false;
        }
        // 新しい表の原本は BOM だけなので、読み方を変えると表が化け、新しい表でなくなる（ADR 0028 の決定 3）。
        if self.document.is_untitled() {
            self.palette = None;
            self.document.notify(Notice::ReadingNeedsFile);
            return true;
        }
        if !self.document.has_unsaved() && !self.document.is_saving() {
            return false;
        }
        self.palette = None;
        self.document.notify(Notice::ReadingNeedsSave);
        true
    }

    /// 位置 `position` の配色に決めて設定に残し、名前を知らせる（書けなければそちらを知らせる）。
    fn commit_theme(&mut self, position: usize) {
        let saved = self.preferences.commit_theme(ThemeState::at(position));
        let theme = self.preferences.theme();
        let notice = Notice::Theme {
            name: theme.name(),
            position: theme.position(),
        };
        self.notify_saved(notice, saved);
    }

    /// 開くパレット。文言と当たり判定が表と同じ表示言語になるよう、開くときに言語を渡す（ADR 0011）。
    fn opened(
        &self,
        mut state: CommandPalette,
        colors: nene_ledger_core::palette::Palette,
    ) -> OpenPalette {
        state.set_language(self.preferences.language());
        OpenPalette::new(state, colors)
    }

    /// 表示言語の段へ入る。今の希望（設定）を選んだ状態にする（ADR 0011 の決定 3）。
    fn open_languages(&mut self) {
        let current = self.preferences.settings().language().position();
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().enter_languages(current);
        }
    }

    /// 選択肢の `position` 番目の希望の言語を、その場で画面に出す（設定は変えない）。
    fn try_language(&mut self, position: usize) {
        let Some(&choice) = LanguageChoice::ALL.get(position) else {
            return;
        };
        self.preferences.preview_language(choice);
        self.show_language();
    }

    /// 今の表示言語を、表と開いているパレットに渡す。
    fn show_language(&mut self) {
        let language = self.preferences.language();
        self.document.set_language(language);
        if let Some(trial) = self.trial.as_mut() {
            trial.set_language(language);
        }
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().set_language(language);
        }
    }

    /// 選択肢の `position` 番目の希望に決めて残し、決めた言語で知らせる。
    fn commit_language(&mut self, position: usize) {
        self.palette = None;
        let Some(&choice) = LanguageChoice::ALL.get(position) else {
            return;
        };
        let saved = self.preferences.commit_language(choice);
        self.show_language();
        let notice = Notice::Language {
            shown: self.preferences.language(),
            choice,
        };
        self.notify_saved(notice, saved);
    }

    /// 判別の候補を選ぶ段へ入る。今の文字コードで標本を読み直して候補を作り、今の方言を選んだ状態にする（Issue #3）。
    /// 標本を読めなければ候補は無い。
    fn open_candidates(&mut self) {
        let base = self.trial.as_ref().unwrap_or(&self.document);
        let format = base.format_summary().format();
        let candidates = self
            .reader
            .candidates(format.encoding())
            .unwrap_or_default();
        if let Some(open) = self.palette.as_mut() {
            open.state_mut()
                .enter_candidates(candidates, ReadingChoice::dialect(format.dialect()));
        }
    }

    /// 読み方の候補 `choice` で先頭の行を読み直し、その画面に替えて試す（元の画面は戻せるように残す・Issue #52）。
    /// 切れない組か読めなければ、画面は替えずに `false`。
    fn try_reading(&mut self, choice: ReadingChoice) -> bool {
        let base = self.trial.as_ref().unwrap_or(&self.document);
        let Some((format, header)) =
            choice.apply(base.format_summary().format(), base.header_record())
        else {
            return false;
        };
        let Ok(rows) = self.reader.read_trial(format, header) else {
            return false;
        };
        let trial = rebuilt(base, (format, header), rows);
        let original = core::mem::replace(&mut self.document, trial);
        if self.trial.is_none() {
            self.trial = Some(original);
        }
        true
    }

    /// 窓が前面に来たとき（と保存できなかったとき）に、原本の今の印を開いたときの印と比べる（ADR 0039 の決定 1）。
    /// 自分の保存の間は比べない（置き換えの途中の印を見ない）。新しい表には比べる原本が無い。
    fn check_outside(&mut self) {
        if self.saving.is_some() {
            return;
        }
        let Some(path) = self.reader.path() else {
            return;
        };
        let now = nene_ledger_store::stamping::stamp_of(path).ok();
        let change = match (now, self.reader.opened()) {
            (None, _) => Some(OutsideChange::Missing),
            (Some(now), Some(opened)) if now != opened => Some(OutsideChange::Changed),
            (Some(_), Some(_) | None) => None,
        };
        let rescuable = change.is_some() && crate::saving::can_rescue(&self.reader);
        self.document.set_outside_rescue(change, rescuable);
        if self.document.outside_question() {
            self.cancel_writing_warning();
            self.palette = None;
        }
    }

    /// F5：原本を、同じ読み方のまま読み直す（索引を作り直す・カーソルの行と列は保つ・ADR 0039 の決定 2）。書き換えが
    /// あれば、捨てることになるので一度尋ねる（続けてもう一度 F5 で読み直す）。
    fn reload(&mut self, view: WindowView) -> Option<ClipboardText> {
        self.stopping_query = None;
        self.inspection = None;
        self.inspection_target = None;
        self.inspection_selection = None;
        self.palette = None;
        if self.reader.path().is_none() {
            self.document
                .notify(Notice::Outside(OutsideNotice::NothingToReload));
            return None;
        }
        if self.saving.is_some() || !self.document.reload_requested() {
            return None;
        }
        let previous_stamp = self.reader.opened();
        let target = self.document.cursor_target();
        let reading = (
            self.document.format_summary().format(),
            self.document.header_record(),
        );
        let fresh = self.reader.reopen_saved(None).and_then(|job| {
            let rows = self.reader.read_trial(reading.0, reading.1)?;
            Ok((job, rebuilt(&self.document, reading, rows)))
        });
        let Ok((job, fresh)) = fresh else {
            // 開けない・読めない。表は前のままで、読み直すまで動かさない。
            self.check_outside();
            self.document
                .notify(Notice::Outside(OutsideNotice::ReloadFailed));
            return None;
        };
        // 前の索引の仕事・集計・検索は、読み直す前のファイルのもの。
        self.job = job;
        (self.totals, self.structure, self.trial) = (None, None, None);
        (self.finding, self.replacing) = (None, None);
        self.inspection = None;
        self.inspection_target = None;
        self.inspection_selection = None;
        self.document = fresh;
        self.invalidate_neighbor();
        if self.reader.opened() != previous_stamp {
            self.reading_memory.forget_qualification();
        }
        let moved = self.document.apply(Intent::GoTo(target), view);
        let copied = self.effect(moved);
        self.document
            .notify(Notice::Outside(OutsideNotice::Reloaded));
        copied
    }

    /// 読み方の候補 `choice` で開き直す。試した画面を残し、索引を作り直して、裏の集計は捨てる。開き直せなければ元に戻す。
    fn commit_reading(&mut self, choice: ReadingChoice) {
        if !self.try_reading(choice) {
            if let Some(original) = self.trial.take() {
                self.document = original;
            }
            return;
        }
        match self.reader.reopen(self.document.format_summary().format()) {
            Ok(job) => {
                self.job = job;
                self.invalidate_neighbor();
                self.trial = None;
                self.totals = None;
                self.structure = None;
                self.remember_reading(true);
            }
            Err(_failure) => {
                if let Some(original) = self.trial.take() {
                    self.document = original;
                }
            }
        }
    }

    /// 詳細ペインの開閉と高さを設定に覚える。高さは境の線を離した・戻した・やめたときだけ書く（動かしている間は書かない・
    /// GitHub Issue #452）。書けなければ知らせる。
    fn remember_pane(&mut self, intent: Intent) {
        let saved = if matches!(
            intent,
            Intent::Detail(DetailKey::Toggle | DetailKey::SwitchTyping)
        ) {
            self.preferences.set_detail(self.document.detail())
        } else if matches!(
            intent,
            Intent::Release | Intent::DoubleClick { .. } | Intent::Cancel
        ) {
            self.preferences
                .set_detail_lines(self.document.detail_lines())
        } else {
            Ok(())
        };
        if saved.is_err() {
            self.document.notify(Notice::SettingsUnsaved);
        }
    }

    fn vim_key(&mut self, intent: Intent, view: WindowView) -> Option<Intent> {
        use nene_ledger_application::vim_key::VimKey;
        if let Intent::Point { at, .. } | Intent::DoubleClick { at, .. } = intent
            && self.document.choose_mode(at, view)
        {
            return None;
        }
        let intent = self.document.table_key(intent, view)?;
        let Intent::Vim(key) = intent else {
            return Some(intent);
        };
        match key {
            VimKey::Insert(key) => {
                let effect = self.document.apply(
                    Intent::Edit(nene_ledger_application::edit_target::EditTarget::Cell),
                    view,
                );
                self.document.vim_insert(key);
                self.effect(effect);
            }
            VimKey::Command => {
                self.opened_palette(Intent::OpenPalette);
                self.type_into_palette(":", view);
            }
            VimKey::Search(forward, n) => {
                self.vim_search = Some((forward, n));
                return Some(Intent::OpenFind { replace: false });
            }
            VimKey::Word(forward, whole, n) => self.vim_word_search(forward, whole, n),
            VimKey::Paragraph(forward, n) => {
                let effect = self.document.vim_paragraph(forward, n);
                self.effect(effect);
            }
            VimKey::Repeat(forward, n) => {
                let effect = self.document.vim_find(None, forward, n);
                self.effect(effect);
            }
            VimKey::Target(_) | VimKey::Scroll(_, _) => return Some(intent),
            VimKey::Control(_) | VimKey::Motion(_, _, _) | VimKey::Toggle => {}
        }
        None
    }

    fn vim_word_search(&mut self, forward: bool, whole: bool, n: u64) {
        if let Some(word) = self.document.vim_word().filter(|s| !s.is_empty()) {
            self.document.vim_direction(forward);
            let _scope = self.document.scope_find_to_selection();
            let options = nene_ledger_core::find_options::FindOptions::standard();
            let options = if whole {
                options.toggled_whole_cell()
            } else {
                options
            };
            let effect = self
                .document
                .vim_find(Some(FindQuery::new(&word, options)), forward, n);
            self.effect(effect);
        }
    }

    fn table_menu(&mut self, intent: Intent, view: WindowView) -> Option<Intent> {
        if let Intent::Point { at, .. } = intent
            && let Some(column) = self.document.query_column_at(at, view)
        {
            let mut state = CommandPalette::column_menu_for(
                column,
                self.preferences.language(),
                &self.document,
            );
            if let Some(anchor) = self.document.column_anchor(at, view) {
                state.anchor_column(anchor);
            }
            self.palette = Some(self.opened(state, self.preferences.theme().palette()));
            return None;
        }
        // 状態の行の右端の案内（「F1 · Ctrl+Shift+P で操作の一覧」）を押したら、操作の一覧を開く（マウスで探す人の入口・
        // GitHub Issue #422）。
        // タイトルバーの左端の「≡ 操作」を押しても開く（GitHub Issue #446）。
        let on_hint = matches!(intent, Intent::Point { at, .. } | Intent::DoubleClick { at, .. }
            if self.document.palette_hint_hit(at, view) || menu_hit(view, at));
        Some(if on_hint { Intent::OpenPalette } else { intent })
    }

    /// 利用者の意図を取り込む（`Session::intent` の中身。取り込んだ後に表の印の問いをそろえる）。
    fn apply_intent(&mut self, intent: Intent, view: WindowView) -> Option<ClipboardText> {
        if self.document.outside_question() {
            let effect = self.document.apply(intent, view);
            return self.effect(effect);
        }
        let palette_took_last = core::mem::replace(&mut self.palette_took_last, false);
        // パレットを押して閉じた直後の 2 度目・3 度目の押しは、表では 1 度の押し（直し始めない）。
        let intent = if let Intent::DoubleClick { at, .. } = intent
            && (palette_took_last || self.palette.is_some())
        {
            Intent::Point {
                at,
                mode: SelectionMode::Collapse,
            }
        } else {
            intent
        };
        if self.palette.is_some() {
            self.palette_took_last = true;
            return self.palette_intent(intent, view);
        }
        let intent = self.vim_key(intent, view)?;
        let intent = self.table_menu(intent, view)?;
        if self.opened_palette(intent) {
            // 検索と置換の箱を開いたら、カーソルのセルを箱の下に隠さない（GitHub Issue #300）。
            let effect = self.reveal_cursor(view);
            return self.effect(effect);
        }
        // 合成ルートだけが受ける意図（新しい表・ファイルを開く・壊れた行へ・GitHub Issue #377）。
        if let Intent::Root(command) = intent {
            return self.root_command(command, view);
        }
        if let Intent::Zoom(step) = intent {
            // 文字の大きさも配色と同じく、ファイルの画面の状態ではないので設定として持つ（ADR 0020）。
            // 段を変えるのは利用者の段（設定に残す）。知らせは OS の倍率を掛けた、描いている大きさ。
            let zoom = self.preferences.settings().zoom().stepped(step);
            let saved = self.preferences.set_zoom(zoom);
            self.notify_saved(Notice::Zoom(zoom.scaled(self.text_scale)), saved);
            return None;
        }
        if let Intent::Theme(step) = intent {
            // 配色はファイルの画面の状態ではないので設定として持つ。替えたら名前を知らせる。
            let saved = self.preferences.step_theme(step);
            let theme = self.preferences.theme();
            let notice = Notice::Theme {
                name: theme.name(),
                position: theme.position(),
            };
            self.notify_saved(notice, saved);
            return None;
        }
        let effect = self.document.apply(intent, view);
        self.remember_pane(intent);
        // Ctrl+Enter の一括の入力は、貼り付けと同じく行を読んでから書く（EDIT-02）。
        let copied = if let DocumentEffect::ReadPasted { first_line, count } = effect {
            self.finish_paste(PasteRequest::Read { first_line, count }, view);
            None
        } else {
            self.effect(effect)
        };
        // 範囲の枠のドラッグ（EDIT-17）：読んだ値を、OS のクリップボードを通さずに落とした先へ貼る。
        if let Some(request) = self.document.take_drop() {
            self.finish_paste(request, view);
            self.document.end_drop();
        }
        self.refresh_totals();
        self.sync_ticker();
        copied
    }

    /// 開いている検索と置換の欄の問いを、表の印の問いにそろえる。欄の文字と条件が同じなら作り直さない。
    fn sync_found(&mut self) {
        let wanted = self.palette.as_ref().and_then(|open| {
            let state = open.state();
            matches!(
                state.mode(),
                PaletteMode::Find | PaletteMode::Replace { .. } | PaletteMode::EncodingIssues
            )
            .then(|| (state.query(), state.find_options()))
        });
        let same = match (&self.found, wanted) {
            (Some(found), Some((text, options))) => {
                found.text() == text && found.options() == options
            }
            (None, None) => true,
            (Some(_), None) | (None, Some(_)) => false,
        };
        if !same {
            self.found = self.palette.as_ref().and_then(|open| open.state().found());
        }
    }

    fn refresh_neighbor(&mut self, view: WindowView) {
        if let Some(pair) = &mut self.pair {
            let other = pair.views(view).2;
            if let OtherPane::Separate(next) = &mut pair.other {
                next.refresh(other);
            }
        }
    }

    fn active_view(&self, window: WindowView) -> WindowView {
        self.pair
            .as_ref()
            .map_or(window, |pair| pair.views(window).0)
    }

    fn pane_command(
        &mut self,
        action: nene_ledger_core::pane_command::PaneCommand,
        window: WindowView,
    ) {
        use nene_ledger_core::pane_command::PaneCommand;
        use nene_ledger_core::pane_split::PaneSplit;
        match action {
            PaneCommand::SideBySide | PaneCommand::Stacked => {
                let split = if action == PaneCommand::SideBySide {
                    PaneSplit::SideBySide
                } else {
                    PaneSplit::Stacked
                };
                if let Some(pair) = &mut self.pair {
                    pair.split = split;
                } else {
                    self.pair = Some(Box::new(crate::pane_pair::PanePair {
                        split,
                        other: OtherPane::Shared(Box::new(self.document.fork_pane())),
                        close_window: false,
                        second: false,
                        sync: false,
                        rendered: None,
                        ratio: nene_ledger_core::pane_ratio::PaneRatio::HALF,
                        divider: crate::divider_pointer::DividerPointer::Away,
                    }));
                }
            }
            PaneCommand::ToggleSync => {
                if let Some(pair) = &mut self.pair {
                    pair.sync = !pair.sync;
                }
            }
            PaneCommand::Switch => self.switch_pane(window),
            PaneCommand::Close => self.close_pane(window),
            PaneCommand::Enlarge | PaneCommand::Shrink | PaneCommand::Equalize => {
                self.resize_panes(action, window);
            }
            PaneCommand::OpenOther => self.choose_other(window),
        }
        self.resized(window);
    }

    fn open_files_in_windows(&mut self, paths: &[String]) {
        // 落としたファイルは、どれも新しい窓で開く（今の窓は残る・新しい表と同じ作り・GitHub Issue #243）。
        for path in paths {
            #[cfg(windows)]
            let opened = nene_ledger_adapters_windows::new_window::open_file_window(path.as_ref());
            #[cfg(not(windows))]
            let opened = nene_ledger_adapters_x11::new_window::open_file_window(path.as_ref());
            if let Err(failure) = opened {
                warn(&failure_text::start(
                    self.preferences.language(),
                    FailureStartWord::DroppedWindowFailed,
                    &[path, &format!("{failure:?}")],
                ));
                self.document.notify(Notice::NewWindowFailed);
            }
        }
    }

    fn choose_other(&mut self, window: WindowView) {
        #[cfg(windows)]
        if let Some(path) = nene_ledger_ui_win32::desktop::choose_file(self.preferences.language())
        {
            self.open_other(&path, window);
        }
        #[cfg(not(windows))]
        {
            if self.pair.is_none() {
                self.pane_command(
                    nene_ledger_core::pane_command::PaneCommand::SideBySide,
                    window,
                );
            }
            let notice = if self.other_table().is_some() {
                Notice::NoFileChooser
            } else {
                Notice::DropInPane
            };
            self.document.notify(notice);
        }
    }

    /// 隣の表がファイル `matched` のままか（照合した相手が閉じられ、別の表に替わっていないか・#1489）。
    fn still_beside(&self, matched: Option<&Path>) -> bool {
        let beside = self.other_table().and_then(|other| other.reader.path());
        matched.is_some_and(|matched| crate::file_locations::same_file(beside, matched))
    }

    /// 隣の表のファイル（照合した相手を覚える・#1489）。
    fn other_path(&self) -> Option<std::path::PathBuf> {
        self.other_table()?.reader.path().map(Path::to_path_buf)
    }

    fn other_table(&self) -> Option<&Self> {
        match &self.pair.as_ref()?.other {
            OtherPane::Separate(other) => Some(other),
            OtherPane::Shared(_) => None,
        }
    }

    fn open_other(&mut self, path: &Path, window: WindowView) {
        use nene_ledger_core::pane_command::PaneCommand;
        if self.writing_to(path)
            || self
                .other_table()
                .is_some_and(|other| other.writing_to(path))
        {
            self.document.notify(Notice::NewWindowFailed);
            return;
        }
        if let Some(other) = self.other_table() {
            if crate::file_locations::same_file(self.reader.path(), path) {
                return;
            }
            if crate::file_locations::same_file(other.reader.path(), path) {
                self.switch_pane(window);
            } else {
                self.open_files_in_windows(&[path.to_string_lossy().into_owned()]);
            }
            return;
        }
        let next = if crate::file_locations::same_file(self.reader.path(), path) {
            OtherPane::Shared(Box::new(self.document.fork_pane()))
        } else {
            match self.prepare_pane(path) {
                Ok(Some(next)) => OtherPane::Separate(next),
                Ok(None) => return,
                Err(message) => {
                    crate::report(&message);
                    return;
                }
            }
        };
        if self.pair.is_none() {
            self.pane_command(PaneCommand::SideBySide, window);
        }
        if let Some(pair) = &mut self.pair {
            pair.other = next;
        }
        self.switch_pane(window);
        self.resized(window);
    }

    fn close_pane(&mut self, window: WindowView) {
        if self.other_table().is_some() {
            if let Some(pair) = &mut self.pair {
                pair.close_window = false;
            }
            let _ready = self.document.ask_close();
            self.finish_pane_close();
        } else {
            self.switch_pane(window);
            self.pair = None;
        }
    }

    /// 保存完了・破棄後に次の表へ進む。窓全体の終了なら残る表にも確認する。
    fn finish_pane_close(&mut self) {
        if self.document.close_state() != CloseState::Finished || self.other_table().is_none() {
            return;
        }
        let Some(window) = self.pane_window else {
            return;
        };
        let close_window = self.pair.as_ref().is_some_and(|pair| pair.close_window);
        self.switch_pane(window);
        self.pair = None;
        self.resized(window);
        if close_window {
            self.close();
        }
    }

    fn switch_pane(&mut self, window: WindowView) {
        let Some(mut pair) = self.pair.take() else {
            return;
        };
        let position = self.document.pane_position();
        match &mut pair.other {
            OtherPane::Shared(buffer) => self.document.exchange_pane(buffer),
            OtherPane::Separate(next) => {
                self.swap_table(next);
                // 窓の再アクティブ化を挟まずに外部で置換された場合も、古い索引で読む前に確認する。
                self.check_outside();
            }
        }
        pair.second = !pair.second;
        self.pane_window = Some(window);
        if self.document.outside().is_some() {
            self.pair = Some(pair);
            return;
        }
        let mut target = self.document.pane_position();
        if pair.sync {
            target.follow(&position);
        }
        let body = self.document.restore_pane(target, pair.views(window).0);
        self.pair = Some(pair);
        self.read_window(self.document.line_of(body));
        self.refresh_totals();
    }

    fn invalidate_neighbor(&mut self) {
        if let Some(pair) = &mut self.pair {
            pair.rendered = None;
        }
    }

    fn fit_other(
        &mut self,
        other: WindowView,
        sync: Option<nene_ledger_application::document::pane_position::PanePosition>,
    ) {
        if self.document.outside().is_some() {
            return;
        }
        let mut target = self.document.pane_position();
        if let Some(position) = sync {
            target.follow(&position);
        }
        let body = self.document.restore_pane(target, other);
        self.read_window(self.document.line_of(body));
    }

    fn pane_frame(&mut self, window: WindowView) -> Frame {
        let palette = self.preferences.theme().palette();
        let check = nene_ledger_store::encoding::first_unrepresentable;
        let Some(mut pair) = self.pair.take() else {
            return self
                .document
                .frame_found(window, palette, (self.found.as_ref(), check));
        };
        let (active, gap, other) = pair.views(window);
        let key = if pair.sync {
            (
                self.document.content_revision(),
                self.document.view().first_body(),
                self.document.first_column(),
            )
        } else {
            (self.document.content_revision(), 0, 0)
        };
        let dirty = self.trial.is_none() && pair.rendered != Some(key);
        let sync = (dirty && pair.sync).then(|| self.document.pane_position());
        let neighbor = match &mut pair.other {
            OtherPane::Shared(buffer) => {
                // 読み方を試す間も隣の行は元の読み方で描く。
                if dirty {
                    self.document.exchange_pane(buffer);
                    self.fit_other(other, sync);
                    self.document.exchange_pane(buffer);
                }
                let original = self.trial.as_mut().unwrap_or(&mut self.document);
                original.exchange_pane(buffer);
                let result = original.pane_commands(other, palette, (None, check));
                original.exchange_pane(buffer);
                result
            }
            OtherPane::Separate(next) => {
                next.document.set_language(self.preferences.language());
                if dirty && sync.is_some() {
                    next.fit_other(other, sync);
                }
                next.document.pane_commands(other, palette, (None, check))
            }
        };
        if self.trial.is_none() {
            pair.rendered = Some(key);
        }
        let divider = pair.divider_state();
        let active_second = pair.second;
        self.pair = Some(pair);
        let current = self
            .document
            .pane_commands(active, palette, (self.found.as_ref(), check));
        let (first, second, back) = if active_second {
            (neighbor, current, active.client())
        } else {
            (current, neighbor, other.client())
        };
        let commands = stack_panes([first, second], back, palette, (gap, divider));
        self.document.finish_frame(window, palette, commands)
    }

    fn confirm_before_switch(&mut self, window: WindowView) -> bool {
        if self.document.editor().is_some() {
            self.apply_intent(Intent::Confirm, self.active_view(window));
        }
        self.document.editor().is_none()
    }

    /// 操作中のペインを 5% 大きく・小さくするか、同じ大きさにする（区切りのドラッグの代わり・GitHub #1425）。
    fn resize_panes(
        &mut self,
        action: nene_ledger_core::pane_command::PaneCommand,
        window: WindowView,
    ) {
        use nene_ledger_core::pane_command::PaneCommand;
        let Some(pair) = &mut self.pair else {
            return;
        };
        pair.ratio = if action == PaneCommand::Equalize {
            nene_ledger_core::pane_ratio::PaneRatio::HALF
        } else {
            // 操作中が後の表なら、先の表を狭めて広げる。
            let grow = (action == PaneCommand::Enlarge) != pair.second;
            window.split_step(pair.split, pair.ratio, grow)
        };
    }

    /// 区切りのドラッグ・ダブルクリック・Esc（GitHub #1425）。扱ったなら `true`。
    fn divider_intent(&mut self, intent: Intent, window: WindowView) -> bool {
        let Some(pair) = &mut self.pair else {
            return false;
        };
        if matches!(
            pair.divider,
            crate::divider_pointer::DividerPointer::Dragging(_)
        ) {
            if pair.drag(intent, window) {
                self.resized(window);
            }
            return true;
        }
        if self.palette.is_some()
            || self.document.close_state() != CloseState::Open
            || self.document.outside_question()
        {
            return false;
        }
        let (Intent::Point { at, .. } | Intent::DoubleClick { at, .. }) = intent else {
            return false;
        };
        if window
            .split_grip(pair.split, pair.ratio)
            .local_point(at)
            .is_none()
        {
            return false;
        }
        if matches!(intent, Intent::DoubleClick { .. }) {
            pair.ratio = nene_ledger_core::pane_ratio::PaneRatio::HALF;
            self.resized(window);
        } else {
            pair.divider = crate::divider_pointer::DividerPointer::Dragging(pair.ratio);
        }
        true
    }

    fn target_pane(&mut self, intent: Intent, window: WindowView) -> bool {
        if self.divider_intent(intent, window) {
            return false;
        }
        let Some(pair) = &mut self.pair else {
            return true;
        };
        if self.palette.is_some()
            || self.document.close_state() != CloseState::Open
            || self.document.outside_question()
        {
            return true;
        }
        let (Intent::Point { at, .. } | Intent::DoubleClick { at, .. }) = intent else {
            return true;
        };
        let (_, gap, other) = pair.views(window);
        if gap.local_point(at).is_some() {
            return false;
        }
        if other.client().local_point(at).is_some() {
            if !self.confirm_before_switch(window) {
                return false;
            }
            self.switch_pane(window);
            // 移動のためのクリックで、切り替え後に初めて見える確認を選ばない。
            return !self.document.outside_question();
        }
        true
    }
}

impl Session for Viewer {
    fn palette_open(&self) -> bool {
        self.palette.is_some()
    }

    fn take_fullscreen_toggle(&mut self) -> bool {
        core::mem::take(&mut self.fullscreen_requested)
    }

    fn vim_normal(&self) -> bool {
        self.startup.is_none() && self.palette.is_none() && self.document.vim_normal()
    }

    fn activated(&mut self, _view: WindowView) {
        self.check_outside();
        if let Some(pair) = &mut self.pair
            && let OtherPane::Separate(next) = &mut pair.other
        {
            next.check_outside();
        }
    }

    fn close(&mut self) -> bool {
        self.cancel_writing_warning();
        // 尋ねる画面はパレットより前に出す。
        self.palette = None;
        if let Some(pair) = &mut self.pair {
            pair.close_window = true;
        }
        if self.document.ask_close() {
            self.finish_pane_close();
        }
        self.finished()
    }

    fn finished(&self) -> bool {
        self.other_table().is_none() && self.document.close_state() == CloseState::Finished
    }

    fn window_name(&self) -> String {
        self.document.window_name()
    }

    fn frame_measured(&mut self, view: WindowView, measure: &dyn Fn(&str) -> Option<u32>) -> Frame {
        // 検索と置換の欄が開いている間は、打っている問いに当たる見えているセルと字に印を付ける（GitHub Issue #189）。
        let frame = self.pane_frame(view);
        if let Some(prompt) = &self.startup {
            return prompt.frame(frame, view, self.preferences.theme().palette());
        }
        let Some(open) = &self.palette else {
            return frame;
        };
        let mut commands = frame.into_commands();
        // 行へ飛ぶ段は表の範囲と書き方を、ほかは検索と置換の知らせを（GitHub Issue #307）。
        let (note, tone) = if open.state().mode() == PaletteMode::GoTo {
            self.document
                .go_to_note(open.state().query())
                .map_or((None, NoteTone::Prompt), |(text, tone)| (Some(text), tone))
        } else {
            (
                self.document.replace_guide(),
                self.document.replace_guide_tone(),
            )
        };
        let lines = self.document.replace_detail();
        commands.extend(open.state().paint_measured(
            (view, measure),
            (open.colors(), self.document.detail()),
            GuideNote {
                text: note.as_deref(),
                tone,
                lines,
            },
        ));
        Frame::new(view.size(), commands)
    }

    fn measured(&mut self, advances: &CharAdvances) {
        self.document.set_advances(advances);
    }

    fn display_language(&self) -> nene_ledger_core::language::Language {
        self.preferences.language()
    }

    fn zoom(&self) -> ZoomLevel {
        // 利用者の段に OS の文字の倍率を掛けた段で描く（A11Y-03）。
        self.preferences.settings().zoom().scaled(self.text_scale)
    }

    fn refresh(&mut self, view: WindowView) {
        self.refresh_neighbor(view);
        let view = self.active_view(view);
        self.refresh_record();
        // 裏の保存の進み具合（見込みは原本の大きさ・列を足せば少し越えるので、割合は 99% で止める・SAVE-02）。
        if let Some(job) = &self.saving {
            self.document
                .save_progress(job.written(), self.reader.source_length());
        }
        self.finish_saving(view);
        let report = self.report();
        // 読み方を試している間の索引の知らせは、元の読み方の画面のもの。
        // 索引を作り終えたら今の表示の行を読み直す（試している読み方の画面は、元の読み方の索引では読めないので読み直さない）。
        let reread = match self.trial.as_mut() {
            Some(original) => {
                original.report(report);
                DocumentEffect::Stay
            }
            None => self.document.report(report),
        };
        self.effect(reread);
        // 入口の背面でも索引の知らせを受け取り、準備中の表示を残さない。
        if self.startup.is_some() {
            return;
        }
        // 索引を作り終えたら、ファイルの終わりまでの選択を数え直す（変わっていなければ何もしない）。
        self.refresh_totals();
        self.refresh_structure();
        self.refresh_encoding();
        self.refresh_match();
        self.refresh_save_summary();
        self.refresh_check_split();
        self.refresh_check_compare();
        self.refresh_group();
        self.refresh_row_query();
        self.refresh_procedure(view);
        if let Some(open) = self.palette.as_mut() {
            open.state_mut()
                .refresh_problems(self.document.structure_check());
        }
        if let Some(totals) = self.totals_report() {
            self.document.totals_report(totals);
            if self.calculating() {
                self.sync_preview();
            }
        }
        self.finding_report(view);
        self.replacing_report();
        if let Some(follow) = &self.focus {
            follow.woke(&mut self.document);
        }
        let ticks = self.ticker.as_deref().map_or(0, Ticker::take);
        if ticks > 0 {
            let effect = self.document.tick(ticks, view);
            self.effect(effect);
            self.sync_ticker();
        }
        self.finish_pane_close();
    }

    /// 意図を画面の状態に取り込み、求められたことをして、選んだ範囲の集計を作り直す。
    fn intent(&mut self, intent: Intent, view: WindowView) -> Option<ClipboardText> {
        if self.startup.is_some() {
            self.startup_intent(intent, view);
            return None;
        }
        if self.procedure_intent(intent)
            || self.check_split_intent(intent)
            || self.check_compare_intent(intent)
            || self.group_intent(intent, view)
            || self.match_output_intent(intent)
            || self.review_intent(intent, view)
            || !self.target_pane(intent, view)
        {
            return None;
        }
        let copied = self.apply_intent(intent, self.active_view(view));
        if let Some(action) = self.pane_requested.take() {
            self.pane_command(action, view);
        }
        self.finish_pane_close();
        self.refresh_record();
        self.sync_found();
        if let Some(follow) = &self.focus {
            follow.started(&mut self.document);
        }
        copied
    }

    fn clipboard_written(&mut self, succeeded: bool) {
        self.document.clipboard_written(succeeded);
    }

    fn compose(&mut self, preedit: Option<Preedit>, _view: WindowView) {
        if self.vim_normal() || self.startup.is_some() {
            return;
        }
        if let Some(open) = self.palette.as_mut() {
            open.state_mut().compose(preedit);
        } else {
            self.document.compose(preedit);
        }
    }

    fn commit_text(&mut self, text: &str, view: WindowView) {
        let view = self.active_view(view);
        if self.vim_normal() || self.startup.is_some() {
            return;
        }
        if self.palette.is_none() {
            self.document.commit_text(text);
            return;
        }
        self.type_into_palette(text, view);
    }

    fn paste(&mut self, text: &str, view: WindowView) {
        let view = self.active_view(view);
        if self.startup.is_some() {
            return;
        }
        if self.palette.is_none() {
            self.paste_into_table(text, view);
            self.refresh_totals();
            return;
        }
        self.type_into_palette(text, view);
    }

    fn resized(&mut self, view: WindowView) {
        self.pane_window = self.pair.as_ref().map(|_| view);
        if let Some(pair) = &mut self.pair {
            pair.rendered = None;
            let other = pair.views(view).2;
            if let OtherPane::Separate(next) = &mut pair.other {
                next.resized(other);
            }
        }
        let view = self.active_view(view);
        // 広げて表の右に空きができれば、左へ隠れた列を戻し、窓の行が持たない列なら読み直す（GitHub Issue #265）。
        self.document.fit_columns(view);
        if let Some(body) = self.document.columns_reread() {
            self.read_window(self.document.line_of(body));
        }
    }

    fn open_files(&mut self, paths: &[String]) {
        if let [path] = paths
            && let Some(view) = self.pane_window
            && self.palette.is_none()
            && self.document.close_state() == CloseState::Open
            && !self.document.outside_question()
            && self.confirm_before_switch(view)
        {
            self.open_other(Path::new(path), view);
            return;
        }
        self.open_files_in_windows(paths);
    }

    fn composition_area(
        &self,
        view: WindowView,
        measure: &dyn Fn(&str) -> Option<u32>,
    ) -> Option<PixelRect> {
        if self.startup.is_some() {
            return None;
        }
        if let Some(open) = &self.palette {
            return open.state().input_area(view, open.colors(), measure);
        }
        self.document.composition_area(self.active_view(view))
    }

    fn typing_area(
        &self,
        view: WindowView,
        measure: &dyn Fn(&str) -> Option<u32>,
    ) -> Option<PixelRect> {
        if self.startup.is_some() || self.palette.is_some() {
            return self.composition_area(view, measure);
        }
        self.document.typing_area(self.active_view(view))
    }

    fn hover(&mut self, at: Option<PixelPoint>, view: WindowView) -> bool {
        // パレットが開いている間は、下の表の見た目を変えない。
        use crate::divider_pointer::DividerPointer;
        if self.startup.is_some() || self.palette.is_some() {
            return false;
        }
        let mut changed = false;
        let mut at = at;
        if let Some(pair) = &mut self.pair {
            let on_grip = at.is_some_and(|point| {
                view.split_grip(pair.split, pair.ratio)
                    .local_point(point)
                    .is_some()
            });
            let next = match (pair.divider, on_grip) {
                (DividerPointer::Dragging(before), _) => DividerPointer::Dragging(before),
                (DividerPointer::Away | DividerPointer::Over, true) => DividerPointer::Over,
                (DividerPointer::Away | DividerPointer::Over, false) => DividerPointer::Away,
            };
            changed = pair.divider != next;
            pair.divider = next;
            if on_grip {
                // 区切りの上では表の境目や枠の形を出さない。
                at = None;
            }
        }
        self.document.hover(at, self.active_view(view)) || changed
    }

    fn pointer_shape(&self) -> PointerShape {
        if self.startup.is_some() {
            return PointerShape::Arrow;
        }
        // パレットが開いている間は、下の表の境目に載っても矢印のまま。
        if let Some(pair) = &self.pair
            && self.palette.is_none()
            && pair.divider != crate::divider_pointer::DividerPointer::Away
        {
            return pair.resize_shape();
        }
        match self.palette {
            Some(_) => PointerShape::Arrow,
            None => self.document.pointer_shape(),
        }
    }
}

/// 先の表から描き、後の表の地 `back` を塗ってから重ね、最後に区切りを描く。
/// 先の表の列の塗りが区切りの向こうへはみ出しても隠れる（GitHub #1425）。
fn stack_panes(
    [mut first, mut second]: [Vec<nene_ledger_core::draw_command::DrawCommand>; 2],
    back: PixelRect,
    palette: nene_ledger_core::palette::Palette,
    (gap, divider): (
        PixelRect,
        nene_ledger_application::pane_divider::DividerState,
    ),
) -> Vec<nene_ledger_core::draw_command::DrawCommand> {
    first.push(nene_ledger_core::draw_command::DrawCommand::Fill {
        rect: back,
        color: palette.background(),
    });
    first.append(&mut second);
    first.extend(nene_ledger_application::pane_divider::commands(
        gap, divider, palette,
    ));
    first
}

/// `wanted` 行のうち、まだ読んでいない行の数。
fn count_left(wanted: u64, read: &[CellRow]) -> usize {
    let left = wanted.saturating_sub(u64::try_from(read.len()).unwrap_or(u64::MAX));
    usize::try_from(left).unwrap_or(usize::MAX)
}

/// 行の数を `usize` にする（収まらなければ最大）。
fn widen_count(rows: u64) -> usize {
    usize::try_from(rows).unwrap_or(usize::MAX)
}

/// 原本のレコード `first` から読んだ区間の、切り詰めたレコードの番号を、位置 `line` からの位置に直す。
fn moved_cuts(cuts: Vec<CutRecord>, first: u64, line: u64) -> impl Iterator<Item = CutRecord> {
    cuts.into_iter().map(move |cut| {
        let moved = line.saturating_add(cut.record().saturating_sub(first));
        CutRecord::new(moved, cut.total_bytes())
    })
}

/// 表 `base` と同じ題名・詳細ペイン・測った字の幅で、読み方 `(format, header)` と先頭の行 `rows` から作り直した表
/// （読み方を試すとき・読み直すとき）。
fn rebuilt(
    base: &Document,
    (format, header): (TextFormat, Option<HeaderRows>),
    rows: crate::rows::Rows,
) -> Document {
    let summary = FormatSummary::new(format, base.format_summary().line_endings());
    let (cells, cuts) = rows.into_parts();
    let mut fresh = Document::open(base.title().to_owned(), summary, header, cells);
    fresh.mark_cut(cuts);
    fresh.set_detail(base.detail());
    fresh.set_language(base.language());
    fresh.set_detail_lines(base.detail_lines());
    // 測った字の送り幅を引き継ぐ（作り直した表は持っていない。欄の字の位置と列の幅が見積もりに戻る・GitHub Issue #528）。
    if let Some(advances) = base.advances() {
        fresh.set_advances(advances);
    }
    fresh
}

/// 開いているパレット `open` が意図を受けた結果（押した位置は候補の行か、パレットの外か）。
fn palette_outcome(
    open: &mut OpenPalette,
    intent: Intent,
    (view, current): (WindowView, usize),
    document: &Document,
) -> PaletteOutcome {
    let state = open.state_mut();
    if let Intent::Point { at, .. } = intent {
        let layout = PaletteLayout::new(view, state);
        if let Some(with) = layout.field_at(at) {
            return state.click_field(with);
        }
        // 条件の札を押すと、その条件を切り替える（キーと同じ・GitHub Issue #288）。
        if let Some(toggle) = layout.toggle_at(at) {
            return state.handle(Intent::FindToggle(toggle), current);
        }
        match layout.item_at(at) {
            Some(index) => state.click(index, current),
            None if layout.contains(at) => PaletteOutcome::Stay,
            // 式の列を入れる見出しを除き、外のクリックは Esc と同じ。
            None => state
                .click_formula_header(document, at, view)
                .unwrap_or_else(|| state.handle(Intent::Cancel, current)),
        }
    } else {
        state.handle(intent, current)
    }
}

/// 窓 `view` の点 `at` が、タイトルバーの左端の「≡ 操作」の上か（GitHub Issue #446）。
fn menu_hit(view: WindowView, at: PixelPoint) -> bool {
    let menu = view.chrome().menu();
    let (left, top) = (menu.origin().x(), menu.origin().y());
    (left..left.saturating_add(menu.size().width())).contains(&at.x())
        && (top..top.saturating_add(menu.size().height())).contains(&at.y())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    use nene_ledger_adapters_windows::file_replacing::FileReplacing;
    use nene_ledger_application::replacing::Replacing;
    use nene_ledger_application::wakeup::Wakeup;
    use nene_ledger_core::dialect::Dialect;
    use nene_ledger_core::glyph_metrics::GlyphMetrics;
    use nene_ledger_core::line_ending_counts::LineEndingCounts;
    use nene_ledger_core::pixel_size::PixelSize;
    use nene_ledger_core::text_encoding::TextEncoding;
    use nene_ledger_core::window_placement::WindowPlacement;
    use nene_ledger_scan::block_size::BlockSize;
    use nene_ledger_scan::index_outcome::IndexOutcome;
    use nene_ledger_scan::source::Source;
    #[cfg(not(windows))]
    use nene_ledger_store::rename_replacing::RenameReplacing as FileReplacing;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    /// 複数の列でまとめて集計する段の試験（ADR 0055 の決定 2）。
    mod group_tests;

    #[derive(Debug)]
    struct Quiet;
    impl Wakeup for Quiet {
        fn wake(&self) {}
    }

    impl nene_ledger_application::ticker::Ticker for Quiet {
        fn start(&self) {}
        fn stop(&self) {}
        fn take(&self) -> u64 {
            0
        }
    }

    fn startup_viewer() -> Viewer {
        let format = crate::opening::blank_summary();
        let source = crate::opening::blank_source();
        let job = IndexJob::spawn(
            source.try_clone().unwrap(),
            format.format(),
            BlockSize::MEBIBYTE,
            Arc::new(Quiet),
        )
        .unwrap();
        let reader = Reader::new((source, None, None), format.format(), Arc::new(Quiet));
        Viewer::new(
            Document::blank(nene_ledger_core::language::Language::English, format),
            Workers::new(job, Box::new(Quiet)),
            reader,
            Preferences::load(None).0,
        )
        .with_startup(true)
    }

    #[test]
    fn startup_blocks_edits_paste_and_save_until_dismissed() {
        let mut viewer = startup_viewer();
        viewer.intent(Intent::Type('x'), window());
        viewer.commit_text("日本語", window());
        viewer.paste("1,2", window());
        viewer.intent(Intent::Save, window());
        assert!(!viewer.document.has_unsaved());
        assert!(viewer.document.edits().is_empty());
        assert!(viewer.saving.is_none() && viewer.active_save.is_none());
        assert!(viewer.composition_area(window(), &|_| None).is_none());
        viewer.refresh(window());
        assert!(viewer.startup.is_some());
        assert!(!matches!(
            viewer.document.index(),
            nene_ledger_application::job_state::JobState::Waiting
        ));
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.startup.is_none());
        viewer.intent(Intent::Type('x'), window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.document.has_unsaved());
    }

    #[test]
    fn startup_close_does_not_ask_to_save_an_untouched_table() {
        let mut viewer = startup_viewer();
        assert!(viewer.close());
        assert!(!viewer.document.has_unsaved());
    }

    #[cfg(windows)]
    #[test]
    fn startup_file_failure_preserves_the_entry_and_success_replaces_it() {
        let path = fixture("startup-open", b"id,name\r\n001,Tokyo\r\n");
        let mut viewer = startup_viewer();
        let advances = CharAdvances::uniform(13);
        viewer.measured(&advances);
        assert!(
            viewer
                .replace_startup_file(&path.with_extension("missing-747"))
                .is_err()
        );
        assert!(viewer.startup.is_some());
        assert!(viewer.reader.path().is_none());
        viewer.replace_startup_file(&path).unwrap();
        assert!(viewer.startup.is_none());
        assert_eq!(viewer.document.advances(), Some(&advances));
        assert_eq!(viewer.reader.path(), Some(path.as_path()));
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), b"id,name\r\n001,Tokyo\r\n");
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn edited_viewer(path: &Path) -> Viewer {
        let mut reader = reader_at(path);
        let job = reader.reopen_saved(None).unwrap();
        let mut document = document_from(&reader, Some(HeaderRows::single(0)));
        document.apply(Intent::Type('x'), window());
        document.apply(Intent::Confirm, window());
        Viewer::new(
            document,
            Workers::new(job, Box::new(Quiet)),
            reader,
            Preferences::load(None).0,
        )
    }

    fn memory_viewer(name: &str) -> (Viewer, PathBuf, PathBuf) {
        let path = fixture(name, b"id;name\n1;one\n2;two\n");
        let settings = path.with_extension("readings");
        drop(std::fs::remove_file(&settings));
        let mut viewer = edited_viewer(&path)
            .with_reading_memory(crate::reading_memory::ReadingMemory::at(settings.clone()));
        viewer.document = document_from(&viewer.reader, None);
        (viewer, path, settings)
    }

    fn memory_reopen(path: &Path, settings: &Path) -> (crate::opening::Opened, Option<Notice>) {
        let mut memory = crate::reading_memory::ReadingMemory::at(settings.to_path_buf());
        let source = Source::open(path).unwrap();
        let profile = memory.restore(
            path,
            &source,
            nene_ledger_store::stamping::stamp_of(path).ok(),
        );
        (
            crate::opening::open_source(path, &source, profile).unwrap(),
            memory.notice(),
        )
    }

    fn finish_memory_save(viewer: &mut Viewer) {
        assert!(viewer.saving.is_some());
        for _attempt in 0_u32..1000 {
            viewer.finish_saving(window());
            if viewer.saving.is_none() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        panic!("save did not finish");
    }

    fn clean_memory_files(path: &Path, settings: &Path) {
        std::fs::remove_file(path).unwrap();
        drop(std::fs::remove_file(settings));
        drop(std::fs::remove_file(settings.with_extension("lock")));
    }

    #[test]
    fn reading_memory_only_committed_choices_survive_reopening() {
        let (mut viewer, path, settings) = memory_viewer("memory-commit");
        let original = std::fs::read(&path).unwrap();
        assert!(viewer.try_reading(ReadingChoice::Delimiter(b';')));
        assert!(!settings.exists());
        viewer.document = viewer.trial.take().unwrap();
        viewer.commit_reading(ReadingChoice::Delimiter(b'\n'));
        assert!(!settings.exists());
        viewer.commit_reading(ReadingChoice::Delimiter(b';'));
        viewer.commit_reading(ReadingChoice::Header(HeaderRows::new(0, 2)));
        viewer.commit_reading(ReadingChoice::UnclosedQuote(
            nene_ledger_core::unclosed_quote::UnclosedQuote::Literal,
        ));
        let (opened, notice) = memory_reopen(&path, &settings);
        assert_eq!(notice, None);
        assert_eq!(opened.summary().format(), viewer.reader.format());
        assert_eq!(opened.header(), HeaderRows::new(0, 2));
        assert_eq!(opened.rows()[2].to_strings(), ["2", "two"]);
        assert_eq!(std::fs::read(&path).unwrap(), original);
        drop(viewer);
        clean_memory_files(&path, &settings);
    }

    #[test]
    fn reading_memory_external_change_and_corruption_fall_back_without_writing() {
        let (mut viewer, path, settings) = memory_viewer("memory-fallback");
        viewer.commit_reading(ReadingChoice::Delimiter(b'|'));
        let remembered = std::fs::read(&settings).unwrap();
        replace(&path, b"a,b\n3,4\n");
        let (opened, notice) = memory_reopen(&path, &settings);
        assert_eq!(
            notice,
            Some(Notice::ReadingMemory(ReadingMemoryNotice::Changed))
        );
        assert_eq!(opened.summary().format().dialect().delimiter().byte(), b',');
        assert_eq!(std::fs::read(&settings).unwrap(), remembered);
        std::fs::write(&settings, b"version = 99\n").unwrap();
        let (fallback, warning) = memory_reopen(&path, &settings);
        assert_eq!(
            warning,
            Some(Notice::ReadingMemory(ReadingMemoryNotice::Unavailable))
        );
        assert_eq!(fallback.rows()[1].to_strings(), ["3", "4"]);
        assert_eq!(std::fs::read(&settings).unwrap(), b"version = 99\n");
        drop(viewer);
        clean_memory_files(&path, &settings);
    }

    #[test]
    fn reading_memory_successful_save_and_save_as_follow_the_saved_source() {
        let (mut viewer, path, settings) = memory_viewer("memory-save");
        viewer.commit_reading(ReadingChoice::Delimiter(b';'));
        viewer.document.apply(Intent::Type('x'), window());
        viewer.document.apply(Intent::Confirm, window());
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        let (opened, notice) = memory_reopen(&path, &settings);
        assert_eq!(notice, None);
        assert_eq!(opened.summary().format(), viewer.reader.format());
        let target = path.with_extension("saved-as");
        drop(std::fs::remove_file(&target));
        viewer.start_saving_as(&target);
        finish_memory_save(&mut viewer);
        let (saved_as, saved_notice) = memory_reopen(&target, &settings);
        assert_eq!(saved_notice, None);
        assert_eq!(saved_as.summary().format(), viewer.reader.format());
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        clean_memory_files(&path, &settings);
    }

    #[test]
    fn reading_memory_plain_save_and_export_do_not_create_associations() {
        let (mut viewer, path, settings) = memory_viewer("memory-no-association");
        viewer.document.apply(Intent::Type('x'), window());
        viewer.document.apply(Intent::Confirm, window());
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        assert!(!settings.exists());
        viewer.commit_reading(ReadingChoice::Delimiter(b';'));
        let before = std::fs::read(&settings).unwrap();
        let target = path.with_extension("exported");
        drop(std::fs::remove_file(&target));
        viewer.start_exporting(
            &target,
            ExportFormat::starting(viewer.reader.format(), None),
            window(),
        );
        finish_memory_save(&mut viewer);
        assert_eq!(std::fs::read(&settings).unwrap(), before);
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        clean_memory_files(&path, &settings);
    }

    #[test]
    fn reading_memory_external_replacement_after_save_does_not_inherit() {
        let (mut viewer, path, settings) = memory_viewer("memory-save-race");
        viewer.commit_reading(ReadingChoice::Delimiter(b';'));
        let before = std::fs::read(&settings).unwrap();
        viewer.document.apply(Intent::Type('x'), window());
        viewer.document.apply(Intent::Confirm, window());
        viewer.start_saving();
        let outcome = viewer.saving.take().unwrap().wait();
        assert!(outcome.is_ok());
        replace(&path, b"external,different,contents\n9,8,7\n");
        viewer.apply_save_result(outcome, window());
        assert_eq!(std::fs::read(&settings).unwrap(), before);
        let (_, notice) = memory_reopen(&path, &settings);
        assert_eq!(
            notice,
            Some(Notice::ReadingMemory(ReadingMemoryNotice::Changed))
        );
        drop(viewer);
        clean_memory_files(&path, &settings);
    }

    #[test]
    fn reading_memory_unchanged_reload_keeps_the_save_inheritance() {
        let (mut viewer, path, settings) = memory_viewer("memory-reload");
        viewer.commit_reading(ReadingChoice::Delimiter(b';'));
        viewer.reload(window());
        viewer.document.apply(Intent::Type('x'), window());
        viewer.document.apply(Intent::Confirm, window());
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        let (opened, notice) = memory_reopen(&path, &settings);
        assert_eq!(notice, None);
        assert_eq!(opened.summary().format(), viewer.reader.format());
        drop(viewer);
        clean_memory_files(&path, &settings);
    }

    /// 編集後に削除共有だけを拒まれても、元の表と編集を保ち、解放後に同じ編集を保存できる。
    #[cfg(windows)]
    #[test]
    fn saving_after_a_delete_share_lock_keeps_the_edit_for_retry() {
        use nene_ledger_application::replace_failure::ReplaceFailure;
        use nene_ledger_store::write_access::write_blocker;
        use std::os::windows::fs::OpenOptionsExt;

        const SHARE_READ_WRITE: u32 = 0x0001 | 0x0002;
        let original = b"id,name\r\n001,Tokyo\r\n";
        let path = fixture("save-delete-share", original);
        let mut viewer = edited_viewer(&path);
        assert!(viewer.document.has_unsaved());
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(SHARE_READ_WRITE)
            .open(&path)
            .unwrap();
        assert_eq!(write_blocker(&path), Some(ReplaceFailure::Locked));
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        assert!(viewer.document.has_unsaved());
        assert!(!viewer.document.outside_question());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        drop(held);
        assert_eq!(write_blocker(&path), None);
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), b"id,name\r\nx,Tokyo\r\n");
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn another_process_changes_the_open_table_before_save() {
        const OLD: &[u8] = b"id,n\n1,old\n";
        const NEW: &[u8] = b"id,n\n9,external\n";
        const ACTION: &str = "NENE_LEDGER_OPEN_TEST_ACTION";
        fn verify_open_table(action: &str) {
            let path = fixture("open-process", OLD);
            let mut viewer = edited_viewer(&path);
            finish_index(&mut viewer);
            let before = viewer.document.edits().clone();
            assert!(!before.is_empty());
            let status = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "viewer::tests::another_process_changes_the_open_table_before_save",
                ])
                .current_dir(path.parent().unwrap())
                .env(ACTION, action)
                .status()
                .unwrap();
            assert!(status.success());
            viewer.start_saving();
            assert!(viewer.saving.is_none());
            assert!(viewer.document.outside_question());
            assert!(viewer.document.has_unsaved());
            assert_eq!(viewer.document.edits(), &before);
            drop(viewer);
            if action == "remove" {
                assert!(!path.exists());
            } else {
                assert_eq!(std::fs::read(&path).unwrap(), NEW);
                std::fs::remove_file(path).unwrap();
            }
        }

        if let Ok(action) = std::env::var(ACTION) {
            let path = Path::new("reload-open-process.csv");
            assert_eq!(std::fs::read(path).unwrap(), OLD);
            match action.as_str() {
                "write" => std::fs::write(path, NEW).unwrap(),
                "replace" => replace(path, NEW),
                "remove" => std::fs::remove_file(path).unwrap(),
                _ => panic!("unknown action"),
            }
            return;
        }
        for action in ["write", "replace", "remove"] {
            verify_open_table(action);
        }
    }

    #[test]
    fn save_start_failure_opens_outside_question_without_activation() {
        let path = fixture("save-start", b"id,n\n1,old\n");
        let mut viewer = edited_viewer(&path);
        let external = b"id,n\n9,external\n";
        replace(&path, external);
        viewer.start_saving();
        assert!(viewer.saving.is_none());
        assert!(viewer.document.outside_question());
        assert!(viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), external);
        assert_eq!(
            viewer.document.apply(Intent::Confirm, window()),
            DocumentEffect::SaveAs
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_as_start_failure_opens_outside_question_without_activation() {
        let path = fixture("save-as-start", b"id,n\n1,old\n");
        let mut viewer = edited_viewer(&path);
        let external = b"id,n\n9,external\n";
        replace(&path, external);
        // 外部置換された元の名前を救出先に選んでも上書きせず、確認へ戻る。
        viewer.start_saving_as(&path);
        assert!(viewer.saving.is_none());
        assert!(viewer.document.outside_question());
        assert!(viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), external);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    /// 開始前の外部置換で書き出しを断ったら、再アクティブ化を待たず編集を保護する。
    #[test]
    fn export_failure_at_start_observes_outside_change() {
        let path = fixture("export-start", b"id,n\n1,old\n");
        let target = fixture("export-start-target", b"keep target");
        let mut viewer = edited_viewer(&path);
        let format = ExportFormat::starting(viewer.reader.format(), None);
        let external = b"id,n\n9,external\n";
        replace(&path, external);
        viewer.start_exporting(&target, format, window());
        assert!(viewer.saving.is_none());
        assert!(viewer.document.outside_question());
        assert!(viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), external);
        assert_eq!(std::fs::read(&target).unwrap(), b"keep target");
        assert_eq!(
            viewer.document.apply(Intent::Confirm, window()),
            DocumentEffect::SaveAs
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(target).unwrap();
    }

    /// 裏の書き出しと開始失敗が共有する失敗通知。保持原本まで変わった場合、救出を勧めない。
    #[test]
    fn export_failure_after_in_place_change_keeps_edits_and_defaults_to_cancel() {
        let path = fixture("export-failed", b"id,n\n1,old\n");
        let mut viewer = edited_viewer(&path);
        let format = ExportFormat::starting(viewer.reader.format(), None);
        viewer.document.begin_exporting();
        let external = b"id,n\n9,changed in place\n";
        std::fs::write(&path, external).unwrap();
        viewer.export_failed(
            &SavingFailure::Save(SaveFailure::ChangedOutside),
            format,
            window(),
        );
        assert!(viewer.document.outside_question());
        assert!(viewer.document.has_unsaved());
        assert_eq!(
            viewer.document.apply(Intent::Confirm, window()),
            DocumentEffect::Stay
        );
        assert!(viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), external);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn roundtrip_viewer(path: &Path) -> Viewer {
        let stamp = nene_ledger_store::stamping::stamp_of(path).unwrap();
        let mut reader = Reader::new(
            (
                Source::open(path).unwrap(),
                Some(path.to_path_buf()),
                Some(stamp),
            ),
            TextFormat::new(TextEncoding::ShiftJis, Dialect::rfc4180()),
            Arc::new(Quiet),
        );
        let job = reader.reopen_saved(None).unwrap();
        let mut document = document_from(&reader, Some(HeaderRows::single(0)));
        document.apply(Intent::Type('¥'), window());
        document.apply(Intent::Confirm, window());
        Viewer::new(
            document,
            Workers::new(job, Box::new(Quiet)),
            reader,
            Preferences::load(None).0,
        )
    }

    fn normalization_viewer(path: &Path, format: TextFormat) -> Viewer {
        let mut reader = Reader::new(
            (
                Source::open(path).unwrap(),
                Some(path.to_path_buf()),
                nene_ledger_store::stamping::stamp_of(path).ok(),
            ),
            format,
            Arc::new(Quiet),
        );
        let job = reader.reopen_saved(None).unwrap();
        let document = document_from(&reader, Some(HeaderRows::single(0)));
        Viewer::new(
            document,
            Workers::new(job, Box::new(Quiet)),
            reader,
            Preferences::load(None).0,
        )
    }

    fn rename_first_header(viewer: &mut Viewer, text: &str) {
        viewer.document.apply(
            Intent::Edit(nene_ledger_application::edit_target::EditTarget::Header),
            window(),
        );
        for character in text.chars() {
            viewer.document.apply(Intent::Type(character), window());
        }
        viewer.document.apply(Intent::Confirm, window());
    }

    #[test]
    fn pane_uses_saving_encoder_for_the_first_unrepresentable_character() {
        for (encoding, input, code) in [
            (TextEncoding::JisShift, "¥①😀", "U+2460"),
            (TextEncoding::Windows1252, "€山", "U+5C71"),
            (TextEncoding::ShiftJis, "①♥😀", "U+2665"),
            (TextEncoding::EucJp, "¥♥😀", "U+2665"),
        ] {
            let path = fixture(&format!("pane-{encoding:?}"), b"id\n1\n");
            let mut viewer =
                normalization_viewer(&path, TextFormat::new(encoding, Dialect::rfc4180()));
            finish_index(&mut viewer);
            viewer.paste(input, window());
            let frame = viewer.frame(window());
            assert!(
                frame.commands().iter().any(|command| {
                    matches!(command, nene_ledger_core::draw_command::DrawCommand::Text { text, .. }
                    if text.contains(code))
                }),
                "{encoding:?}: {frame:?}"
            );
            drop(viewer);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn saved_roundtrip_aliases_are_escaped_before_their_bytes_become_syntax() {
        use nene_ledger_core::delimiter::Delimiter;
        use nene_ledger_core::quoting::Quoting;
        for (index, quoting, delimiter) in [
            (0_u32, Quoting::Doubled, b','),
            (1, Quoting::QuotedBackslash, b','),
            (2, Quoting::Backslash, b','),
            (3, Quoting::Plain, b','),
            (4, Quoting::Doubled, b'\\'),
        ] {
            let delimiter_char = char::from(delimiter);
            let quoted = if quoting == Quoting::QuotedBackslash {
                "\"old\""
            } else {
                "old"
            };
            let contents = format!("{quoted}{delimiter_char}name\r\nbody{delimiter_char}keep\r\n");
            let path = fixture(&format!("saved-alias-{index}"), contents.as_bytes());
            let dialect = Dialect::new(Delimiter::new(delimiter).unwrap(), quoting, b'"').unwrap();
            let format = TextFormat::new(TextEncoding::ShiftJis, dialect);
            let mut viewer = normalization_viewer(&path, format);
            rename_first_header(&mut viewer, "¥n");
            continue_roundtrip_save(&mut viewer);
            let rows = viewer
                .reader
                .read_trial(format, Some(HeaderRows::single(0)))
                .unwrap();
            assert_eq!(rows.cells()[0].to_strings(), ["\\n", "name"], "{quoting:?}");
            assert_eq!(viewer.document.header()[0].cells().get(0), Some("\\n"));
            drop(viewer);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn saved_roundtrip_header_and_history_share_canonical_line_breaks() {
        use nene_ledger_core::quoting::Quoting;
        for (index, quoting, ending, expected) in [
            (0_u32, Quoting::Doubled, "\r\n", "a\r\nb"),
            (1, Quoting::QuotedBackslash, "\r", "a\rb"),
            (2, Quoting::Backslash, "\r\n", "a\nb"),
        ] {
            let contents = format!("old,name{ending}body,keep{ending}");
            let path = fixture(&format!("saved-breaks-{index}"), contents.as_bytes());
            let format = TextFormat::new(
                TextEncoding::Utf8,
                Dialect::new(nene_ledger_core::delimiter::Delimiter::COMMA, quoting, b'"').unwrap(),
            );
            let mut viewer = normalization_viewer(&path, format);
            rename_first_header(&mut viewer, "a\nb");
            viewer.start_saving();
            finish_memory_save(&mut viewer);
            let rows = viewer
                .reader
                .read_trial(format, Some(HeaderRows::single(0)))
                .unwrap();
            assert_eq!(rows.cells()[0].to_strings(), [expected, "name"]);
            viewer.document.apply(
                Intent::Edit(nene_ledger_application::edit_target::EditTarget::Header),
                window(),
            );
            assert_eq!(
                viewer.document.editor().map(|editor| editor.field().text()),
                Some(expected)
            );
            viewer.document.apply(Intent::Cancel, window());
            rename_first_header(&mut viewer, "next");
            viewer.intent(Intent::Undo, window());
            assert!(viewer.document.edits().is_empty());
            drop(viewer);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn saved_roundtrip_plain_alias_to_delimiter_is_refused_without_changing_edits() {
        let original = b"old\\name\r\nbody\\keep\r\n";
        let path = fixture("saved-plain-delimiter", original);
        let dialect = Dialect::new(
            nene_ledger_core::delimiter::Delimiter::new(b'\\').unwrap(),
            nene_ledger_core::quoting::Quoting::Plain,
            b'"',
        )
        .unwrap();
        let mut viewer =
            normalization_viewer(&path, TextFormat::new(TextEncoding::ShiftJis, dialect));
        rename_first_header(&mut viewer, "¥n");
        continue_roundtrip_save(&mut viewer);
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert!(viewer.document.has_unsaved());
        assert_eq!(viewer.document.column_name(0).as_deref(), Some("¥n"));
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn continue_roundtrip_save(viewer: &mut Viewer) {
        viewer.start_saving();
        finish_memory_save(viewer);
        assert!(viewer.pending_save.is_some());
        let state = viewer.palette.as_mut().unwrap().state_mut();
        state.click(1, 0);
        let outcome = state.handle(Intent::Confirm, 0);
        viewer.settle(outcome, window());
        finish_memory_save(viewer);
    }

    fn request_test_save(viewer: &mut Viewer, target: Option<&Path>) {
        match target {
            Some(path) => viewer.start_saving_as(path),
            None => viewer.start_saving(),
        }
        finish_memory_save(viewer);
    }

    fn settle_euc_test_warning(viewer: &mut Viewer, proceed: bool) {
        if proceed {
            viewer.settle(PaletteOutcome::ContinueWriting, window());
            finish_memory_save(viewer);
            return;
        }
        let outcome = viewer
            .palette
            .as_mut()
            .unwrap()
            .state_mut()
            .handle(Intent::Confirm, 0);
        assert_eq!(outcome, PaletteOutcome::Close);
        viewer.settle(outcome, window());
        assert!(viewer.document.has_unsaved());
        assert_eq!(viewer.document.column_name(0).as_deref(), Some("¥‾−"));
    }

    #[test]
    fn euc_jp_save_and_save_as_require_one_confirmation_and_keep_edits_on_cancel() {
        for save_as in [false, true] {
            let original = b"id,name\r\n1,keep\r\n";
            let path = fixture(&format!("euc-save-confirm-{save_as}"), original);
            let target = path.with_extension("saved");
            let mut viewer = normalization_viewer(
                &path,
                TextFormat::new(TextEncoding::EucJp, Dialect::rfc4180()),
            );
            rename_first_header(&mut viewer, "¥‾−");
            let destination = save_as.then_some(target.as_path());
            for proceed in [false, true] {
                request_test_save(&mut viewer, destination);
                assert!(viewer.pending_save.is_some());
                assert_eq!(std::fs::read(&path).unwrap(), original);
                assert!(!target.exists());
                settle_euc_test_warning(&mut viewer, proceed);
            }
            let written = std::fs::read(destination.unwrap_or(&path)).unwrap();
            assert_eq!(
                nene_ledger_scan::decoding::decode(TextEncoding::EucJp, &written).text(),
                "\\~－,name\r\n1,keep\r\n"
            );
            assert_eq!(viewer.document.column_name(0).as_deref(), Some("\\~－"));
            assert!(!viewer.document.has_unsaved());
            drop(viewer);
            if save_as {
                std::fs::remove_file(target).unwrap();
            }
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn unrepresentable_notice_names_the_bad_character_after_a_valid_prefix() {
        for save_as in [false, true] {
            let original = b"id,name\r\n1,keep\r\n";
            let path = fixture(&format!("bad-character-{save_as}"), original);
            let target = path.with_extension("saved");
            let mut viewer = normalization_viewer(
                &path,
                TextFormat::new(TextEncoding::ShiftJis, Dialect::rfc4180()),
            );
            // 知らせは表示言語で出る（GitHub Issue #793）。この試験は日本語の文で確かめる。
            viewer
                .document
                .set_language(nene_ledger_core::language::Language::Japanese);
            for character in "prefix-safe".chars() {
                viewer.document.apply(Intent::Type(character), window());
            }
            viewer.document.apply(Intent::Confirm, window());
            rename_first_header(&mut viewer, "prefix😀");
            if save_as {
                viewer.start_saving_as(&target);
            } else {
                viewer.start_saving();
            }
            finish_memory_save(&mut viewer);
            let frame = viewer
                .document
                .frame(window(), viewer.preferences.theme().palette());
            assert!(frame.commands().iter().any(|command| {
                matches!(command, nene_ledger_core::draw_command::DrawCommand::Text { text, .. }
                    if text == "1 行目 · 1 列目 の「😀」U+1F600 は Shift_JIS（CP932） で表せないので保存できませんでした（字を替えてから Ctrl+S · 直した値は残っています）")
            }), "{frame:?}");
            assert!(viewer.document.has_unsaved());
            assert!(viewer.saving.is_none());
            assert!(!target.exists());
            assert_eq!(std::fs::read(&path).unwrap(), original);
            drop(viewer);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn saved_roundtrip_header_uses_the_value_decoded_from_saved_bytes() {
        let path = fixture("saved-roundtrip-header", b"id,name\r\n1,keep\r\n");
        let mut viewer = roundtrip_viewer(&path);
        viewer.document.apply(
            Intent::Edit(nene_ledger_application::edit_target::EditTarget::Header),
            window(),
        );
        viewer.document.apply(Intent::Type('¥'), window());
        viewer.document.apply(Intent::Confirm, window());
        continue_roundtrip_save(&mut viewer);
        assert_eq!(std::fs::read(&path).unwrap(), b"\\,name\r\n\\,keep\r\n");
        assert_eq!(viewer.document.column_name(0).as_deref(), Some("\\"));
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn saved_roundtrip_save_as_updates_header_and_keeps_original_bytes() {
        let original = b"id,name\r\n1,keep\r\n";
        let path = fixture("normalized-save-as", original);
        let target = path.with_extension("saved");
        let mut viewer = roundtrip_viewer(&path);
        rename_first_header(&mut viewer, "¥n");
        viewer.start_saving_as(&target);
        finish_memory_save(&mut viewer);
        assert!(viewer.pending_save.is_some());
        viewer.target_outcome(PaletteOutcome::ContinueWriting, window());
        finish_memory_save(&mut viewer);
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert_eq!(std::fs::read(&target).unwrap(), b"\\n,name\r\n\\,keep\r\n");
        assert_eq!(viewer.document.column_name(0).as_deref(), Some("\\n"));
        assert!(!viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn saved_roundtrip_baseline_clears_undo_of_a_later_edit() {
        let path = fixture("saved-roundtrip-undo", b"id,name\r\n1,keep\r\n");
        let mut viewer = roundtrip_viewer(&path);
        continue_roundtrip_save(&mut viewer);
        assert!(viewer.document.edits().is_empty());
        viewer.intent(
            Intent::Move {
                step: nene_ledger_application::cursor_step::CursorStep::Top,
                mode: SelectionMode::Collapse,
            },
            window(),
        );
        viewer.intent(Intent::Type('x'), window());
        assert_eq!(
            viewer.document.editor().map(|editor| editor.field().text()),
            Some("x")
        );
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.document.editor().is_none());
        assert!(!viewer.document.edits().is_empty());
        viewer.intent(Intent::Undo, window());
        assert!(
            viewer.document.edits().is_empty(),
            "Undo to the saved backslash must remove the overlay: {:?}",
            viewer.document.edits()
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn finish_encoding_inspection(viewer: &mut Viewer) {
        for _attempt in 0_u32..1000 {
            viewer.refresh_encoding();
            let state = viewer
                .palette
                .as_ref()
                .unwrap()
                .state()
                .encoding()
                .unwrap()
                .state();
            if !matches!(
                state,
                nene_ledger_application::encoding_list_state::EncodingListState::Counting(_)
            ) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        panic!("encoding inspection did not finish");
    }

    #[test]
    fn encoding_candidate_copy_preserves_edits_and_rejects_a_changed_source() {
        let original = b"id,name\r\n1,keep\r\n";
        let path = fixture("encoding-candidate-copy", original);
        let mut viewer = roundtrip_viewer(&path);
        viewer.inspect_encoding();
        finish_encoding_inspection(&mut viewer);
        let before = viewer.document.edits().clone();
        assert_eq!(
            viewer
                .palette_intent(Intent::Copy, window())
                .unwrap()
                .as_str(),
            "\\"
        );
        assert_eq!(*viewer.document.edits(), before);
        assert!(viewer.pending_save.is_none());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        std::fs::write(&path, b"outside,changed\r\n").unwrap();
        assert!(viewer.palette_intent(Intent::Copy, window()).is_none());
        assert!(
            viewer
                .palette
                .as_ref()
                .unwrap()
                .state()
                .copy_encoding_candidate()
                .is_none()
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn encoding_inspection_cancels_save_permission_and_after_save_close() {
        let original = b"id,name\r\n1,keep\r\n";
        let path = fixture("inspection-cancel-save", original);
        let mut viewer = roundtrip_viewer(&path);
        viewer.document.ask_close();
        assert_eq!(
            viewer.document.apply(Intent::Confirm, window()),
            DocumentEffect::Save
        );
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        assert!(viewer.pending_save.is_some());
        viewer.settle(PaletteOutcome::InspectEncoding, window());
        assert_eq!(
            (
                viewer.pending_save.is_none(),
                viewer.pending_export.is_none(),
                viewer.document.is_saving(),
                viewer.document.close_state()
            ),
            (true, true, false, CloseState::Open)
        );
        finish_encoding_inspection(&mut viewer);
        let listing = viewer.palette.as_ref().unwrap().state().encoding().unwrap();
        let nene_ledger_application::encoding_list_state::EncodingListState::Ready(page) =
            listing.state()
        else {
            panic!("{listing:?}");
        };
        assert_eq!(page.total(), 1);
        assert_eq!(listing.target().kind(), WriteKind::Save);
        viewer.close_palette();
        assert!(viewer.inspection.is_none());
        assert!(viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        assert!(viewer.pending_save.is_some());
        viewer.close_palette();
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn encoding_inspection_releases_save_as_and_export_destinations() {
        for export in [false, true] {
            let original = b"id,name\n1,keep\n";
            let path = fixture(&format!("inspection-destination-{export}"), original);
            let target = path.with_extension("inspected");
            let mut viewer = roundtrip_viewer(&path);
            let kind = if export {
                viewer.start_exporting(
                    &target,
                    ExportFormat::starting(viewer.reader.format(), None),
                    window(),
                );
                finish_memory_save(&mut viewer);
                WriteKind::Export
            } else {
                viewer.start_saving_as(&target);
                finish_memory_save(&mut viewer);
                WriteKind::Save
            };
            viewer.inspect_encoding();
            finish_encoding_inspection(&mut viewer);
            assert_eq!(
                (
                    viewer.pending_save.is_none(),
                    viewer.pending_export.is_none(),
                    viewer.saving.is_none()
                ),
                (true, true, true)
            );
            assert_eq!(
                viewer
                    .palette
                    .as_ref()
                    .unwrap()
                    .state()
                    .encoding()
                    .unwrap()
                    .target()
                    .kind(),
                kind
            );
            viewer.close_palette();
            assert!(!target.exists());
            assert_eq!(std::fs::read(&path).unwrap(), original);
            drop(viewer);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn encoding_inspection_uses_current_save_encoding_after_reading_changes() {
        let path = fixture("inspection-current-format", b"id,name\n1,keep\n");
        let mut viewer = roundtrip_viewer(&path);
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        viewer.close_palette();
        viewer.document.apply(Intent::Undo, window());
        assert!(!viewer.document.has_unsaved());
        viewer.commit_reading(ReadingChoice::Encoding(TextEncoding::Utf8));
        assert_eq!(viewer.reader.format().encoding(), TextEncoding::Utf8);
        rename_first_header(&mut viewer, "prefix😀");
        viewer.inspect_encoding();
        finish_encoding_inspection(&mut viewer);
        let listing = viewer.palette.as_ref().unwrap().state().encoding().unwrap();
        assert_eq!(
            listing.target(),
            EncodingTarget::new(WriteKind::Save, TextEncoding::Utf8)
        );
        let nene_ledger_application::encoding_list_state::EncodingListState::Ready(page) =
            listing.state()
        else {
            panic!("{listing:?}");
        };
        assert_eq!(page.total(), 0);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn encoding_inspection_uses_visible_positions_and_keeps_hidden_rows_filtered() {
        use nene_ledger_application::encoding_issue_kind::EncodingIssueKind;
        let bytes = "id,name\n1,😀\n2,😀\n3,other\n4,top\n".as_bytes();
        let path = fixture("inspection-sorted", bytes);
        let mut viewer = normalization_viewer(
            &path,
            TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180()),
        );
        finish_index(&mut viewer);
        query_table(&mut viewer, ":sort 1 num desc; filter 1 num >= 2");
        viewer.inspection_target = Some(EncodingTarget::new(
            WriteKind::Export,
            TextEncoding::ShiftJis,
        ));
        viewer.inspect_encoding();
        finish_encoding_inspection(&mut viewer);
        viewer
            .palette
            .as_mut()
            .unwrap()
            .state_mut()
            .set_language(nene_ledger_core::language::Language::Japanese);
        let issue = |row| EncodingIssue::new((row, 1), EncodingIssueKind::Unrepresentable('😀'));
        viewer.reveal_encoding(issue(2), window());
        assert_eq!(viewer.document.cursor_target().record(), 2);
        let selected = viewer.document.selection();
        viewer.reveal_encoding(issue(1), window());
        assert_eq!(viewer.document.selection(), selected);
        assert!(viewer.document.projected());
        let label = viewer.palette.as_ref().unwrap().state().scope().unwrap();
        assert!(
            label.contains("2 行・2 列") && label.contains("非表示"),
            "{label}"
        );
        viewer.reveal_encoding(issue(2), window());
        let next = viewer.palette.as_ref().unwrap().state().scope().unwrap();
        assert!(
            next.contains("3 行・2 列") && !next.contains("非表示"),
            "{next}"
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn encoding_inspection_reveals_an_unseen_wide_row_without_clamping_the_column() {
        let mut bytes = b"id,name\n".to_vec();
        bytes.extend_from_slice("1,narrow\n".repeat(300).as_bytes());
        bytes.extend_from_slice(format!("{}😀\n", "x,".repeat(99)).as_bytes());
        let path = fixture("inspection-unseen-wide", &bytes);
        let mut viewer = normalization_viewer(
            &path,
            TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180()),
        );
        assert_eq!(viewer.document.changes().shape().columns(), 2);
        viewer.inspection_target = Some(EncodingTarget::new(
            WriteKind::Export,
            TextEncoding::ShiftJis,
        ));
        viewer.inspect_encoding();
        finish_encoding_inspection(&mut viewer);
        let issue = EncodingIssue::new(
            (301, 99),
            nene_ledger_application::encoding_issue_kind::EncodingIssueKind::Unrepresentable('😀'),
        );
        viewer.reveal_encoding(issue, window());
        assert_eq!(
            viewer.document.selection().cursor(),
            nene_ledger_application::cell_position::CellPosition::new(300, 99)
        );
        assert!(viewer.document.first_column() > 0);
        assert!(!viewer.document.has_unsaved());
        assert!(viewer.document.editor().is_none());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn encoding_inspection_invalidates_a_completed_page_after_source_change() {
        let path = fixture("inspection-stale-page", b"id,name\n1,keep\n");
        let mut viewer = roundtrip_viewer(&path);
        viewer.inspect_encoding();
        finish_encoding_inspection(&mut viewer);
        std::fs::write(&path, b"outside,change,more,bytes\n").unwrap();
        let selected = viewer.document.selection();
        let issue = EncodingIssue::new(
            (1, 1),
            nene_ledger_application::encoding_issue_kind::EncodingIssueKind::Roundtrip('¥'),
        );
        viewer.reveal_encoding(issue, window());
        assert_eq!(viewer.document.selection(), selected);
        assert!(viewer.inspection.is_none());
        let listing = viewer.palette.as_ref().unwrap().state().encoding().unwrap();
        assert!(matches!(
            listing.state(),
            nene_ledger_application::encoding_list_state::EncodingListState::Failed(_)
        ));
        assert!(listing.pages().is_empty());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_roundtrip_cancel_preserves_bytes_edits_and_releases_close() {
        let original = b"id,name\r\n1,keep\r\n";
        let path = fixture("roundtrip-cancel", original);
        let mut viewer = roundtrip_viewer(&path);
        viewer.document.ask_close();
        assert_eq!(
            viewer.document.apply(Intent::Confirm, window()),
            DocumentEffect::Save
        );
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        assert!(viewer.saving.is_none());
        assert!(viewer.document.is_saving());
        assert_eq!(viewer.document.close_state(), CloseState::AfterSave);
        let before = viewer.document.changes().edits().clone();
        viewer.document.apply(Intent::Type('z'), window());
        assert_eq!(viewer.document.changes().edits(), &before);
        let outcome = viewer
            .palette
            .as_mut()
            .unwrap()
            .state_mut()
            .handle(Intent::Confirm, 0);
        assert_eq!(outcome, PaletteOutcome::Close);
        viewer.settle(outcome, window());
        assert_eq!(
            (
                viewer.pending_save.is_none(),
                viewer.document.is_saving(),
                viewer.document.close_state(),
                viewer.document.has_unsaved()
            ),
            (true, false, CloseState::Open, true)
        );
        assert_eq!(std::fs::read(&path).unwrap(), original);
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        assert!(viewer.pending_save.is_some());
        viewer.close_palette();
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_roundtrip_close_confirm_intent_opens_the_warning_once() {
        let path = fixture("roundtrip-close-intent", b"id,name\r\n1,keep\r\n");
        let mut viewer = roundtrip_viewer(&path);
        assert!(!viewer.close());
        viewer.intent(Intent::Confirm, window());
        finish_memory_save(&mut viewer);
        assert!(viewer.pending_save.is_some());
        assert!(matches!(
            viewer.palette.as_ref().unwrap().state().mode(),
            PaletteMode::RoundtripWarning {
                kind: nene_ledger_application::write_kind::WriteKind::Save,
                ..
            }
        ));
        assert_eq!(viewer.document.close_state(), CloseState::AfterSave);
        viewer.intent(Intent::Cancel, window());
        assert_eq!(viewer.document.close_state(), CloseState::Open);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_roundtrip_explicit_continue_writes_only_the_edited_cell() {
        let path = fixture(
            "roundtrip-continue",
            b"id,name\r\n1,\"keep\"\r\n2,untouched\r\n",
        );
        let mut viewer = roundtrip_viewer(&path);
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        let state = viewer.palette.as_mut().unwrap().state_mut();
        state.click(1, 0);
        let outcome = state.handle(Intent::Confirm, 0);
        assert_eq!(outcome, PaletteOutcome::ContinueWriting);
        viewer.settle(outcome, window());
        assert!(viewer.pending_save.is_none());
        viewer.saving.take().unwrap().wait().unwrap();
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"id,name\r\n\\,\"keep\"\r\n2,untouched\r\n"
        );
        drop(viewer);
        let mut again = roundtrip_viewer(&path);
        again.start_saving();
        finish_memory_save(&mut again);
        assert!(again.pending_save.is_some());
        assert!(again.saving.is_none());
        again.close_palette();
        drop(again);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_roundtrip_as_cancel_does_not_create_target_and_continue_keeps_source() {
        let original = b"id,name\r\n1,keep\r\n";
        let path = fixture("roundtrip-as", original);
        let target = path.with_extension("saved");
        let mut viewer = roundtrip_viewer(&path);
        viewer.start_saving_as(&target);
        finish_memory_save(&mut viewer);
        assert!(viewer.pending_save.is_some());
        assert!(!target.exists());
        viewer.close_palette();
        assert!(!target.exists());
        viewer.start_saving_as(&target);
        finish_memory_save(&mut viewer);
        viewer.target_outcome(PaletteOutcome::ContinueWriting, window());
        viewer.saving.take().unwrap().wait().unwrap();
        assert!(
            matches!(&viewer.active_save, Some(SaveRequest::As(destination)) if destination.path() == target)
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"id,name\r\n\\,keep\r\n");
        assert_eq!(std::fs::read(&path).unwrap(), original);
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_roundtrip_as_never_refreshes_target_stamp_after_confirmation() {
        for existing in [false, true] {
            let path = fixture(
                &format!("roundtrip-target-{existing}"),
                b"id,name\r\n1,keep\r\n",
            );
            let target = path.with_extension("saved");
            if existing {
                std::fs::write(&target, b"before").unwrap();
            }
            let mut viewer = roundtrip_viewer(&path);
            viewer.start_saving_as(&target);
            finish_memory_save(&mut viewer);
            assert!(viewer.pending_save.is_some());
            std::fs::write(&target, b"externally changed target").unwrap();
            viewer.target_outcome(PaletteOutcome::ContinueWriting, window());
            assert!(matches!(
                viewer.saving.take().unwrap().wait(),
                Err(SaveFailure::ChangedOutside)
            ));
            assert_eq!(
                std::fs::read(&target).unwrap(),
                b"externally changed target"
            );
            drop(viewer);
            std::fs::remove_file(target).unwrap();
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn save_roundtrip_source_change_after_confirmation_is_refused() {
        let path = fixture("roundtrip-source", b"id,name\r\n1,keep\r\n");
        let mut viewer = roundtrip_viewer(&path);
        viewer.start_saving();
        finish_memory_save(&mut viewer);
        assert!(viewer.pending_save.is_some());
        replace(&path, b"external replacement");
        viewer.target_outcome(PaletteOutcome::ContinueWriting, window());
        assert!(viewer.saving.is_none());
        assert!(viewer.document.has_unsaved());
        assert!(viewer.document.outside_question());
        assert_eq!(std::fs::read(&path).unwrap(), b"external replacement");
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn background_save_warning_preserves_after_save_and_explicit_continue_finishes() {
        let path = fixture("background-after-save", b"id,name\r\n1,keep\r\n");
        let mut viewer = roundtrip_viewer(&path);
        assert!(!viewer.close());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.active_save.is_some());
        assert_eq!(viewer.document.close_state(), CloseState::AfterSave);
        finish_memory_save(&mut viewer);
        assert_eq!(
            (
                viewer.active_save.is_none(),
                viewer.pending_save.is_some(),
                viewer.document.close_state()
            ),
            (true, true, CloseState::AfterSave)
        );
        viewer.target_outcome(PaletteOutcome::ContinueWriting, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            (
                viewer.document.close_state(),
                viewer.document.has_unsaved(),
                viewer.pending_save.is_none(),
                viewer.active_save.is_none()
            ),
            (CloseState::Finished, false, true, true)
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"id,name\r\n\\,keep\r\n");
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn background_save_warning_does_not_reopen_a_finished_window() {
        let original = b"id,name\r\n1,keep\r\n";
        let path = fixture("background-finished", original);
        let mut viewer = roundtrip_viewer(&path);
        viewer.start_saving();
        viewer.document.ask_close();
        viewer.document.apply(Intent::Type('d'), window());
        assert_eq!(viewer.document.close_state(), CloseState::Finished);
        finish_memory_save(&mut viewer);
        assert!(viewer.palette.is_none());
        assert!(viewer.active_save.is_none());
        assert!(viewer.pending_save.is_none());
        assert!(!viewer.document.is_saving());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn fixture(name: &str, bytes: &[u8]) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("nene-ledger-reload-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join(format!("reload-{name}.csv"));
        std::fs::write(&path, bytes).unwrap();
        std::fs::canonicalize(path).unwrap()
    }

    fn reader_at(path: &Path) -> Reader {
        let stamp = nene_ledger_store::stamping::stamp_of(path).unwrap();
        Reader::new(
            (
                Source::open(path).unwrap(),
                Some(path.to_path_buf()),
                Some(stamp),
            ),
            TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180()),
            Arc::new(Quiet),
        )
    }

    fn document_from(reader: &Reader, header: Option<HeaderRows>) -> Document {
        let (cells, cuts) = reader
            .read_trial(reader.format(), header)
            .unwrap()
            .into_parts();
        let summary = FormatSummary::new(
            reader.format(),
            LineEndingCounts::tally(core::iter::empty()),
        );
        let mut document = Document::open(String::from("reload"), summary, header, cells);
        document.mark_cut(cuts);
        document
    }

    fn window() -> WindowView {
        WindowView::new(
            PixelSize::new(800, 600),
            GlyphMetrics::new(8, 16, 12),
            WindowPlacement::Normal,
            None,
        )
    }

    fn replace(path: &Path, bytes: &[u8]) {
        let replacement = path.with_extension("replacement");
        std::fs::write(&replacement, bytes).unwrap();
        FileReplacing.replace(&replacement, path).unwrap();
    }

    fn reload_and_compare(reader: &mut Reader, base: &Document) -> Document {
        let header = base.header_record();
        let job = reader.reopen_saved(None).unwrap();
        assert_eq!(reader.index_copy().records(), 0);
        let rows = reader.read_trial(reader.format(), header).unwrap();
        let reloaded = rebuilt(base, (reader.format(), header), rows);
        let fresh = document_from(&reader_at(reader.path().unwrap()), header);
        assert_eq!(reloaded.view(), fresh.view());
        assert_eq!(reloaded.header(), fresh.header());
        assert_eq!(reloaded.format_summary(), fresh.format_summary());
        assert_eq!(
            reloaded.totals_expected_columns(),
            fresh.totals_expected_columns()
        );
        assert!(!reloaded.has_unsaved());
        assert!(reloaded.edits().is_empty());
        let IndexOutcome::Finished(index) = job.wait().unwrap() else {
            panic!("reload index was cancelled");
        };
        assert_eq!(index.bytes(), reader.source_length());
        reader.use_index(index);
        reloaded
    }

    #[test]
    fn reload_replaces_old_content_edits_and_index() {
        let path = fixture("shorter", b"id,n\n1,old\n2,old\n3,old\n");
        let mut reader = reader_at(&path);
        let mut base = document_from(&reader, Some(HeaderRows::single(0)));
        base.apply(Intent::Type('x'), window());
        base.apply(Intent::Confirm, window());
        assert!(base.has_unsaved());
        let IndexOutcome::Finished(index) = reader.reopen_saved(None).unwrap().wait().unwrap()
        else {
            panic!("initial index was cancelled");
        };
        assert_eq!(index.records(), 4);
        reader.use_index(index);
        let bytes = b"id,n\n9,new\n";
        replace(&path, bytes);
        let reloaded = reload_and_compare(&mut reader, &base);
        assert_eq!(reader.index_copy().records(), 2);
        assert_eq!(reloaded.view().rows()[0].cells().get(1), Some("new"));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(reader);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn reload_preserves_multiple_header_definition() {
        let path = fixture("headers", b"note\nid,n\nunit,value\n1,old\n");
        let mut reader = reader_at(&path);
        let base = document_from(&reader, HeaderRows::new(1, 2));
        replace(&path, b"new note\ncode,amount\nunit,total\n2,new\n");
        let reloaded = reload_and_compare(&mut reader, &base);
        assert_eq!(reloaded.header_record(), HeaderRows::new(1, 2));
        assert_eq!(reloaded.header()[0].cells().get(0), Some("code"));
        assert_eq!(reloaded.header()[1].cells().get(1), Some("total"));
        drop(reader);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn reload_clears_old_truncated_header_state() {
        let mut bytes = b"id,".to_vec();
        bytes.extend(vec![b'x'; 1_048_577]);
        bytes.extend_from_slice(b",tail\n1,2,3\n");
        let path = fixture("cut-header", &bytes);
        let mut reader = reader_at(&path);
        let base = document_from(&reader, Some(HeaderRows::single(0)));
        assert_eq!(base.totals_expected_columns(), None);
        replace(&path, b"id,n,tail\n1,new,3\n");
        let mut reloaded = reload_and_compare(&mut reader, &base);
        assert_eq!(reloaded.totals_expected_columns(), Some(3));
        reloaded.apply(
            Intent::Edit(nene_ledger_application::edit_target::EditTarget::Header),
            window(),
        );
        assert!(reloaded.editor().is_some());
        drop(reader);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn reload_failure_keeps_the_original_reader_and_stamp() {
        let bytes = b"id,n\n1,old\n";
        let path = fixture("missing", bytes);
        let mut reader = reader_at(&path);
        let opened = reader.opened();
        let parked = path.with_extension("parked");
        std::fs::rename(&path, &parked).unwrap();
        assert!(reader.reopen_saved(None).is_err());
        assert_eq!(reader.path(), Some(path.as_path()));
        assert_eq!(reader.opened(), opened);
        let source = reader.source_copy().unwrap();
        assert_eq!(source.read_block(0, BlockSize::MEBIBYTE).unwrap(), bytes);
        drop(source);
        drop(reader);
        std::fs::remove_file(parked).unwrap();
    }
    #[test]
    fn duplicating_columns_before_moving_changes_only_the_open_table() {
        let bytes = b"id,name\n1,Tokyo\n";
        let path = fixture("first-duplicate", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        assert!(!viewer.document.has_unsaved());
        viewer.intent(Intent::Root(RootCommand::DuplicateColumns), window());
        assert!(viewer.document.has_unsaved());
        viewer.intent(Intent::Undo, window());
        assert!(!viewer.document.has_unsaved());
        drop(viewer);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        std::fs::remove_file(path).unwrap();
    }

    /// F1 で開いた操作の一覧で、分類の行を押すと分類の段へ、「戻る」を押すと最初の画面へ。キーで分類に入って操作を決めれば、
    /// その操作が走る（GitHub Issue #1448）。
    #[test]
    fn f1_leads_through_a_section_to_a_command() {
        use nene_ledger_application::palette_heading::PaletteHeading;
        use nene_ledger_application::palette_item::PaletteItem;
        let path = fixture("palette-section", b"id,name\n1,Tokyo\n");
        let mut viewer = edited_viewer(&path);
        let press = |target: &mut Viewer, wanted: PaletteItem| {
            let state = target.palette.as_ref().unwrap().state();
            let index = state
                .items()
                .iter()
                .position(|item| *item == wanted)
                .unwrap();
            let layout = PaletteLayout::new(window(), state);
            let row = layout.row(index - layout.first());
            let at = PixelPoint::new(row.origin().x() + 4, row.origin().y() + 4);
            target.intent(
                Intent::Point {
                    at,
                    mode: SelectionMode::Collapse,
                },
                window(),
            );
            target.intent(Intent::Release, window());
        };
        let state = |target: &Viewer| target.palette.as_ref().unwrap().state().clone();
        viewer.intent(Intent::OpenPalette, window());
        press(&mut viewer, PaletteItem::Section(PaletteHeading::Find));
        assert_eq!(state(&viewer).section(), Some(PaletteHeading::Find));
        press(&mut viewer, PaletteItem::Back);
        let back = state(&viewer);
        assert_eq!(back.section(), None);
        assert_eq!(
            back.items()[back.selected()],
            PaletteItem::Section(PaletteHeading::Find)
        );
        viewer.intent(Intent::Confirm, window());
        viewer.intent(Intent::Confirm, window());
        assert_eq!(state(&viewer).mode(), PaletteMode::Find);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn formula_header_click_keeps_the_palette_open_but_a_body_click_closes_it() {
        let path = fixture("formula-header", b"id,name\n1,Tokyo\n");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        viewer.intent(Intent::OpenPalette, window());
        viewer.open_columns(ColumnTask::Formula(FormulaPlace::Right));
        let point = |y| Intent::Point {
            at: PixelPoint::new(47, y),
            mode: SelectionMode::Collapse,
        };
        viewer.intent(point(35), window());
        viewer.intent(Intent::Release, window());
        assert_eq!(viewer.palette.as_ref().unwrap().state().query(), "[id]");
        viewer.intent(point(100), window());
        assert!(viewer.palette.is_none());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn formula_preflight_refuses_before_input_and_before_reading_the_sheet() {
        let bytes = format!("id,price\n{}", "2,3\n".repeat(100_000));
        let path = fixture("formula-limit", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        viewer.intent(Intent::OpenPalette, window());
        viewer.open_columns(ColumnTask::Formula(FormulaPlace::Right));
        assert!(viewer.palette.is_none());
        check_frame_text(&viewer, "計算列は 100,000 行まで");
        viewer.intent(Intent::Root(RootCommand::ImportFormulas), window());
        check_frame_text(&viewer, "現在 100,001 行");
        assert!(viewer.formula_history.is_empty());
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn formula_sources_apply_sparse_edits_and_save_untouched_fields() {
        let bytes = b"a,b,c,d,e,f,g,h,i,j\n2,x,y,z,001,p,q,r,s,4\n3,t\n";
        let path = fixture("formula-sparse", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        viewer.intent(Intent::Type('5'), window());
        viewer.intent(Intent::Confirm, window());
        let text = "Amount = [#1]*[#10]";
        assert_eq!(
            viewer.document.formula_sources(text, FormulaPlace::Right),
            Some(vec![0..1, 9..10])
        );
        viewer.intent(Intent::OpenPalette, window());
        viewer.open_columns(ColumnTask::Formula(FormulaPlace::Right));
        viewer.commit_text(text, window());
        viewer.intent(Intent::Confirm, window());
        viewer.intent(Intent::Undo, window());
        assert_eq!(viewer.document.widths().columns().len(), 10);
        viewer.intent(Intent::Redo, window());
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"a,Amount,b,c,d,e,f,g,h,i,j\n5,20,x,y,z,001,p,q,r,s,4\n3,,t\n"
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn formula_history_keeps_only_committed_input_in_its_window() {
        let bytes = b"id,name\n1,one\n";
        let path = fixture("formula-history", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        let enter = |target: &mut Viewer, text: &str| {
            target.intent(Intent::OpenPalette, window());
            target.open_columns(ColumnTask::Formula(FormulaPlace::Right));
            target.commit_text(text, window());
        };
        enter(&mut viewer, "[name]&\"draft\"");
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.formula_history.is_empty());
        enter(&mut viewer, "[missing]+1");
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.formula_history.is_empty());
        assert!(viewer.palette.is_some());
        viewer.intent(Intent::Cancel, window());
        let formula = "label = [#2]&\"suffix\"";
        enter(&mut viewer, formula);
        viewer.intent(Intent::Confirm, window());
        assert_eq!(viewer.formula_history, [formula]);
        assert!(viewer.document.has_unsaved());
        let other = edited_viewer(&path);
        assert!(other.formula_history.is_empty());
        drop(other);
        drop(viewer);
        let reopened = edited_viewer(&path);
        assert!(reopened.formula_history.is_empty());
        drop(reopened);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn formula_candidates_beyond_the_preview_can_be_inserted() {
        use nene_ledger_application::cursor_step::CursorStep;

        let bytes = b"a,b,c,d,e,f,g,h\n1,2,3,4,5,6,7,8\n";
        let path = fixture("formula-candidates", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        viewer.intent(Intent::OpenPalette, window());
        viewer.open_columns(ColumnTask::Formula(FormulaPlace::Right));
        viewer.commit_text("2*[", window());
        for _ in 0_usize..7 {
            viewer.intent(
                Intent::Move {
                    step: CursorStep::Down,
                    mode: SelectionMode::Collapse,
                },
                window(),
            );
        }
        let palette = viewer.palette.as_ref().unwrap().state();
        assert_eq!(palette.query(), "2*[");
        assert_eq!(palette.preview()[palette.selected()], "[h]");
        assert_eq!(palette.preview().last().unwrap(), "[h]");
        viewer.intent(Intent::Advance(CursorStep::Right), window());
        assert_eq!(viewer.palette.as_ref().unwrap().state().query(), "2*[h]");
        viewer.intent(Intent::Confirm, window());
        assert_eq!(viewer.formula_history, ["2*[h]"]);
        assert!(viewer.document.has_unsaved());
        drop(viewer);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn ime_palette_tracks_preedit_and_commits_once() {
        let path = fixture("ime-palette", b"name\nTokyo\n");
        let mut viewer = edited_viewer(&path);
        let view = window();
        let measure = |text: &str| Some(u32::try_from(text.chars().count()).unwrap() * 16);
        viewer.intent(Intent::OpenPalette, view);
        let start = viewer.composition_area(view, &measure).unwrap();
        viewer.compose(Some(Preedit::new("とう", 2)), view);
        let active = viewer.typing_area(view, &measure).unwrap();
        assert_eq!(active.origin().x(), start.origin().x() + 32);
        assert_eq!(viewer.composition_area(view, &measure), Some(active));
        assert_eq!(viewer.palette.as_ref().unwrap().state().query(), "");
        viewer.commit_text("東", view);
        viewer.compose(None, view);
        assert_eq!(viewer.palette.as_ref().unwrap().state().query(), "東");
        assert_eq!(
            viewer
                .composition_area(view, &measure)
                .unwrap()
                .origin()
                .x(),
            start.origin().x() + 16
        );
        viewer.intent(Intent::Cancel, view);
        assert!(viewer.composition_area(view, &measure).is_none());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn vim_keys(viewer: &mut Viewer, keys: &str) {
        for c in keys.chars() {
            let intent = match c {
                '\n' => Intent::Confirm,
                '\u{1b}' => Intent::Cancel,
                _ => Intent::Type(c),
            };
            viewer.intent(intent, window());
        }
    }

    fn vim_fixture(name: &str) -> (Viewer, PathBuf) {
        let path = fixture(name, b"id,name\n1,TokyoTokyo\n2,Osaka\n3,Tokyo\n4,Osaka\n");
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        viewer.intent(
            Intent::Vim(nene_ledger_application::vim_key::VimKey::Toggle),
            window(),
        );
        assert!(viewer.vim_normal());
        (viewer, path)
    }

    #[test]
    fn vim_addresses_use_display_rows_and_first_nonblank() {
        let (mut viewer, path) = vim_fixture("vim-address");
        for (keys, value) in [
            (":2, 3\n", "3"),
            (":+1\n", "4"),
            (":-2\n", "2"),
            (":$\n", "4"),
            ("gg2|", "TokyoTokyo"),
            ("M", "2"),
            ("2g_", "Tokyo"),
            ("2_", "4"),
        ] {
            vim_keys(&mut viewer, keys);
            assert_eq!(viewer.document.vim_word().as_deref(), Some(value), "{keys}");
        }
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    /// 試しの時計。`now` の時間を答え、`allowed` でなければ動きを見せない（OS が動きを止める設定）。
    #[derive(Debug)]
    struct FakeClock {
        now: Arc<std::sync::atomic::AtomicU64>,
        allowed: bool,
    }

    impl nene_ledger_application::motion_clock::MotionClock for FakeClock {
        fn begin(&self) -> bool {
            self.allowed
        }
        fn elapsed(&self) -> u64 {
            self.now.load(std::sync::atomic::Ordering::Acquire)
        }
    }

    /// カーソルの枠の動き（ADR 0045）は、時計が測った時間で進み、動きの時間が経つと終わる。OS が動きを止める設定なら動かない。
    #[test]
    fn the_cursor_frame_follows_the_motion_clock() {
        use std::sync::atomic::{AtomicU64, Ordering};
        let (viewer, path) = vim_fixture("focus-motion");
        let now = Arc::new(AtomicU64::new(0));
        let follow = |allowed| {
            crate::focus_follow::FocusFollow::new(
                Box::new(Quiet),
                Box::new(FakeClock {
                    now: Arc::clone(&now),
                    allowed,
                }),
            )
        };
        let mut viewer = viewer.with_focus_follow(follow(true));
        viewer.document.set_focus_time(Some(120));
        vim_keys(&mut viewer, "j");
        assert!(viewer.document.focus_moving());
        now.store(60, Ordering::Release);
        viewer.refresh(window());
        assert!(viewer.document.focus_moving());
        now.store(120, Ordering::Release);
        viewer.refresh(window());
        assert!(!viewer.document.focus_moving());
        // OS が動きを止める設定なら、動き始めない。
        let mut still = viewer.with_focus_follow(follow(false));
        still.document.set_focus_time(Some(120));
        vim_keys(&mut still, "j");
        assert!(!still.document.focus_moving());
        drop(still);
        std::fs::remove_file(path).unwrap();
    }

    /// 通常の操作でも、パレットの「印を出して飛ぶ」で同じ印が出て、印の鍵で跳ぶ（ADR 0044）。
    #[test]
    fn labels_jump_from_the_palette_in_basic_mode() {
        use nene_ledger_application::command_id::CommandId;
        let (mut viewer, path) = vim_fixture("basic-easy");
        viewer.intent(
            Intent::Vim(nene_ledger_application::vim_key::VimKey::Toggle),
            window(),
        );
        assert!(!viewer.vim_normal());
        let jump = CommandId::JumpByLabels.intent().unwrap();
        // 行の印 d（近い順に今の行 a・1 つ下 s・2 つ下 d）、続けて列の印 s（今の列 a・隣の列 s）。
        viewer.intent(jump, window());
        vim_keys(&mut viewer, "ds");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("Tokyo"));
        // Esc は印を消すだけ。印に無い鍵は動かず、セルにも入らない。
        viewer.intent(jump, window());
        vim_keys(&mut viewer, "\u{1b}");
        viewer.intent(jump, window());
        vim_keys(&mut viewer, "!");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("Tokyo"));
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    /// `\\` の後の動作で行番号と列見出しに印が出て、印の鍵で跳ぶ（ADR 0044）。印は近い順に a s d g…。
    #[test]
    fn vim_easy_motion_jumps_by_row_and_column_labels() {
        let (mut viewer, path) = vim_fixture("vim-easy");
        for (keys, value) in [
            // 下の 3 行（2・3・4）に a s d。s は 2 つ下。
            ("\\\\js", "3"),
            // 上の 2 行は近い順（2 が a・1 が s）。
            ("\\\\ks", "1"),
            // 右の列は 1 つだけなので、印を出さずに跳ぶ。
            ("\\\\w", "TokyoTokyo"),
            // 全部：行（近い順に 1 2 3 4 = a s d g）を選んでから、列（近い順に name id = a s）。
            ("\\\\lgs", "4"),
            // 当たらない鍵と Esc はやめる（動かない）。次の j はふつうの移動に戻る。
            ("\\\\k!", "4"),
            ("\\\\k\u{1b}", "4"),
            ("k", "3"),
            // 行だけ選んで Esc で止められる。
            ("\\\\ls\u{1b}", "2"),
        ] {
            vim_keys(&mut viewer, keys);
            assert_eq!(viewer.document.vim_word().as_deref(), Some(value), "{keys}");
        }
        // 跳ぶ前の所へ戻れる（ジャンプとして覚える）。
        vim_keys(&mut viewer, "gg\\\\jd``");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("1"));
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn vim_marks_and_jump_list_restore_exact_cells() {
        use nene_ledger_application::vim_key::VimKey;
        let (mut viewer, path) = vim_fixture("vim-marks");
        vim_keys(&mut viewer, "lmaG");
        for (key, value) in [('o', "TokyoTokyo"), ('i', "4")] {
            viewer.intent(Intent::Vim(VimKey::Control(key)), window());
            assert_eq!(viewer.document.vim_word().as_deref(), Some(value));
        }
        vim_keys(&mut viewer, "`a");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("TokyoTokyo"));
        vim_keys(&mut viewer, "G'a");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("1"));
        vim_keys(&mut viewer, "iX\u{1b}Gg;");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("X1"));
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn vim_search_count_wraps_without_displaying_intermediate_hits() {
        let (mut viewer, path) = vim_fixture("vim-find-count");
        for (keys, row) in [
            ("2/Osaka\n", 4),
            ("3n", 2),
            ("2N", 2),
            ("99999999n", 4),
            ("3Glg*", 1),
        ] {
            vim_keys(&mut viewer, keys);
            finish_search_jobs(&mut viewer);
            assert_eq!(viewer.document.cursor_target().record(), row, "{keys}");
        }
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn vim_scan_repeat_and_prefixes_do_not_edit() {
        let (mut viewer, path) = vim_fixture("vim-scan");
        vim_keys(&mut viewer, "mazi[ifA");
        assert!(viewer.vim_normal());
        vim_keys(&mut viewer, "fT");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("TokyoTokyo"));
        vim_keys(&mut viewer, "0;");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("TokyoTokyo"));
        vim_keys(&mut viewer, " ");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("2"));
        viewer.intent(Intent::Erase, window());
        assert_eq!(viewer.document.vim_word().as_deref(), Some("TokyoTokyo"));
        assert!(!viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn vim_paragraphs_respect_empty_records_and_keep_search() {
        let path = fixture("vim-blanks", b"id,name\n1,one\n,\n3,three\n,\n5,one\n");
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        viewer.document.toggle_vim();
        for (keys, row) in [("/one\n", 1), ("2}", 4), ("{", 2), ("n", 5), ("}", 5)] {
            vim_keys(&mut viewer, keys);
            finish_search_jobs(&mut viewer);
            assert_eq!(viewer.document.cursor_target().record(), row, "{keys}");
        }
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn vim_coordinates_and_empty_cells_follow_the_display() {
        let path = fixture(
            "vim-coordinates",
            b"a,b,c,d,e\n,,x,,y\n,,z,,v\n,,w,,l\n,,r,,l\n,,q,,h\n",
        );
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        viewer.document.toggle_vim();
        for (keys, value) in [
            ("5G5|", "h"),
            (":5, 5\n", "q"),
            ("11%", "x"),
            ("w", "y"),
            ("ge", "x"),
            ("\n", "z"),
            ("3g_", "l"),
            ("ggtY", "x"),
            ("ty", ""),
            (";", ""),
        ] {
            vim_keys(&mut viewer, keys);
            assert_eq!(viewer.document.vim_word().as_deref(), Some(value), "{keys}");
        }
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn vim_help_does_not_touch_document_search_or_history() {
        let (mut viewer, path) = vim_fixture("vim-help");
        vim_keys(&mut viewer, "liX\u{1b}/Osaka\n");
        finish_search_jobs(&mut viewer);
        let position = viewer.document.cursor_target();
        let search = viewer.document.find_query().cloned();
        vim_keys(
            &mut viewer,
            ":help\n\njk2jgg/Osaka\n:s/Osaka/Nara/\nu/Kyoto\n\u{1b}\u{1b}",
        );
        assert!(viewer.vim_normal());
        assert_eq!(viewer.document.cursor_target(), position);
        assert_eq!(viewer.document.find_query(), search.as_ref());
        assert!(viewer.document.has_unsaved());
        vim_keys(&mut viewer, "u");
        assert!(!viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn vim_navigation_and_search() {
        let (mut viewer, path) = vim_fixture("vim-nav");
        vim_keys(&mut viewer, "2jl");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("Tokyo"));
        vim_keys(&mut viewer, "ggl");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("TokyoTokyo"));
        vim_keys(&mut viewer, "?Osaka\n");
        finish_search_jobs(&mut viewer);
        assert!(viewer.vim_normal());
        assert_eq!(viewer.document.cursor_target().record(), 4);
        vim_keys(&mut viewer, "n");
        finish_search_jobs(&mut viewer);
        assert_eq!(viewer.document.cursor_target().record(), 2);
        vim_keys(&mut viewer, "N");
        finish_search_jobs(&mut viewer);
        assert_eq!(viewer.document.cursor_target().record(), 4);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn vim_control_u_only_moves_in_normal() {
        use nene_ledger_application::vim_key::VimKey;
        let (mut viewer, path) = vim_fixture("vim-ctrl-u");
        vim_keys(&mut viewer, "3j");
        let up = Intent::Vim(VimKey::Control('u'));
        viewer.intent(up, window());
        assert!(viewer.document.cursor_target().record() < 4);
        vim_keys(&mut viewer, "G");
        viewer.intent(Intent::Vim(VimKey::Toggle), window());
        viewer.intent(up, window());
        assert_eq!(viewer.document.cursor_target().record(), 4);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn vim_insert_and_toggle() {
        let (mut viewer, path) = vim_fixture("vim-insert");
        vim_keys(&mut viewer, "jl");
        vim_keys(&mut viewer, "iZ\u{1b}");
        assert!(viewer.vim_normal());
        assert_eq!(viewer.document.vim_word().as_deref(), Some("ZOsaka"));
        vim_keys(&mut viewer, "u");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("Osaka"));
        vim_keys(&mut viewer, ":vim\nh");
        assert!(viewer.document.editor().is_some());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn vim_substitution_needs_confirmation_and_undo_restores_all() {
        let (mut viewer, path) = vim_fixture("vim-sub");
        vim_keys(&mut viewer, "l:s/Tokyo/X/\n");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("XTokyo"));
        vim_keys(&mut viewer, "u:%s/Tokyo/東/g\n");
        finish_search_jobs(&mut viewer);
        assert_eq!(viewer.document.vim_word().as_deref(), Some("TokyoTokyo"));
        vim_keys(&mut viewer, "\n\u{1b}");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("東東"));
        vim_keys(&mut viewer, "2j");
        assert_eq!(viewer.document.vim_word().as_deref(), Some("東"));
        vim_keys(&mut viewer, "u");
        assert!(!viewer.document.has_unsaved());
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"id,name\n1,TokyoTokyo\n2,Osaka\n3,Tokyo\n4,Osaka\n"
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn query_table(viewer: &mut Viewer, query: &str) {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(query, window());
        viewer.intent(Intent::Confirm, window());
        finish_query_table(viewer);
    }

    fn finish_query_table(viewer: &mut Viewer) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while viewer.row_job.is_some() {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        assert!(viewer.palette.is_none());
        assert!(viewer.document.projected());
    }

    fn finish_index(viewer: &mut Viewer) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !matches!(
            viewer.document.index(),
            nene_ledger_application::job_state::JobState::Finished(_)
        ) {
            viewer.refresh(window());
            assert!(
                std::time::Instant::now() < deadline,
                "{:?}",
                viewer.document.index()
            );
            std::thread::yield_now();
        }
    }

    fn check_frame_text(viewer: &Viewer, expected: &str) {
        let frame = viewer
            .document
            .frame(window(), viewer.preferences.theme().palette());
        assert!(
            frame.commands().iter().any(|command| {
                matches!(command, nene_ledger_core::draw_command::DrawCommand::Text { text, .. }
                    if text.contains(expected))
            }),
            "{expected}: {frame:?}"
        );
    }

    fn finish_column_totals(viewer: &mut Viewer) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while viewer.totals.is_some() {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
    }

    fn summary_lines(viewer: &mut Viewer, command: &str) -> Vec<String> {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(command, window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.summary_job.is_some());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while viewer.summary_job.is_some() {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        viewer.palette.as_ref().unwrap().state().preview().to_vec()
    }

    #[test]
    fn save_summary_palette_visible_excludes_hidden_and_rejects_stale_results() {
        let bytes = b"id,name\n1,one\n2,two\n";
        let path = fixture("summary-filter", bytes);
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        query_table(&mut viewer, ":filter 2 text = two");
        let all = summary_lines(&mut viewer, ":save-summary");
        assert!(all.iter().any(|s| s.contains("(2,1)")), "{all:?}");
        viewer.intent(Intent::Cancel, window());
        let visible = summary_lines(&mut viewer, ":save-summary visible");
        assert!(!visible.iter().any(|s| s.contains("(2,1)")), "{visible:?}");
        assert!(visible.iter().any(|s| s.contains("UTF-8")));
        viewer.document.apply(Intent::Type('z'), window());
        viewer.document.apply(Intent::Confirm, window());
        viewer.refresh(window());
        assert!(viewer.summary_key.is_none());
        assert!(
            !viewer
                .palette
                .as_ref()
                .unwrap()
                .state()
                .preview()
                .iter()
                .any(|s| s.contains("UTF-8"))
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn save_summary_palette_keeps_edits_and_cancels_without_writing() {
        let bytes = b"id,name\n1,one\n2,two\n";
        let path = fixture("summary-save", bytes);
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        let lines = summary_lines(&mut viewer, ":save-summary");
        assert!(lines.iter().any(|s| s.contains("(2,1)")), "{lines:?}");
        assert!(lines.iter().any(|s| s.contains("UTF-8")));
        viewer.intent(Intent::Confirm, window());
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.summary_job.is_none());
        assert!(viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    /// 文字コード `encoding` で読む、見出しが 1 行の表の窓。
    fn checked_split_viewer(path: &Path, encoding: TextEncoding) -> Viewer {
        let stamp = nene_ledger_store::stamping::stamp_of(path).unwrap();
        let mut reader = Reader::new(
            (
                Source::open(path).unwrap(),
                Some(path.to_path_buf()),
                Some(stamp),
            ),
            TextFormat::new(encoding, Dialect::rfc4180()),
            Arc::new(Quiet),
        );
        let job = reader.reopen_saved(None).unwrap();
        let document = document_from(&reader, Some(HeaderRows::single(0)));
        let mut viewer = Viewer::new(
            document,
            Workers::new(job, Box::new(Quiet)),
            reader,
            Preferences::load(None).0,
        );
        finish_index(&mut viewer);
        viewer
    }

    /// 書き出しの裏の仕事を待ち、パレットの行を返す。
    fn split_lines(viewer: &mut Viewer) -> Vec<String> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while viewer
            .check_split
            .as_ref()
            .is_some_and(crate::check_split_task::CheckSplitTask::running)
        {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        viewer.palette.as_ref().unwrap().state().preview().to_vec()
    }

    /// パレットの欄に `typed` を打って Enter を押し、書き出しの段の行を返す。
    fn split_command(viewer: &mut Viewer, typed: &str) -> Vec<String> {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(typed, window());
        viewer.intent(Intent::Confirm, window());
        split_lines(viewer)
    }

    /// 正常・要確認の書き出す先。
    fn split_paths(path: &Path) -> [PathBuf; 2] {
        [
            path.with_extension("ok.csv"),
            path.with_extension("review.csv"),
        ]
    }

    fn split_sentence(
        word: nene_ledger_core::palette_split_word::PaletteSplitWord,
        arguments: &[&str],
    ) -> String {
        // 画面の言語は OS に従うので、期待する側も同じ言語で作る。
        crate::check_split_output::sentence(Preferences::load(None).0.language(), word, arguments)
    }

    #[test]
    fn check_split_writes_both_files_from_a_cp932_table_through_the_command() {
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        let text = "id,名前,メモ\n1,東京,a\n2,,b\n3,大阪,\n";
        let bytes = nene_ledger_store::encoding::encoded(text, TextEncoding::ShiftJis).unwrap();
        let path = fixture("split-cp932", &bytes);
        let [ok, review] = split_paths(&path);
        let mut viewer = checked_split_viewer(&path, TextEncoding::ShiftJis);
        query_table(&mut viewer, ":check 2 required");
        // 操作の一覧から名前で選ぶと、欄が命令になり、数えて確認を出す。
        let confirm = split_command(&mut viewer, "write check results");
        let names = [&ok, &review].map(|output| crate::check_split_output::shown(output));
        let counts = split_sentence(PaletteSplitWord::Counts, &["3", "0", "2", "1"]);
        assert_eq!(
            confirm,
            [
                split_sentence(PaletteSplitWord::Confirm, &[]),
                counts.clone(),
                split_sentence(PaletteSplitWord::OkFile, &[&names[0]]),
                split_sentence(PaletteSplitWord::ReviewFile, &[&names[1]]),
            ]
        );
        assert!(!ok.exists() && !review.exists());
        viewer.intent(Intent::Confirm, window());
        let done = split_lines(&mut viewer);
        assert_eq!(done[0], split_sentence(PaletteSplitWord::Done, &[]));
        assert_eq!(done[1..], confirm[1..]);
        let expected_ok = nene_ledger_store::encoding::encoded(
            "id,名前,メモ\n1,東京,a\n3,大阪,\n",
            TextEncoding::ShiftJis,
        )
        .unwrap();
        assert_eq!(std::fs::read(&ok).unwrap(), expected_ok);
        let blank = nene_ledger_core::wording::text(
            Preferences::load(None).0.language(),
            nene_ledger_core::word::Word::Palette(
                nene_ledger_core::palette_word::PaletteWord::Validation(
                    nene_ledger_core::validation_word::ValidationWord::Blank,
                ),
            ),
        );
        assert_eq!(
            std::fs::read_to_string(&review).unwrap(),
            format!(
                "\u{FEFF}source_row,table_row,violations,reasons,id,名前,メモ\r\n3,3,1,名前: {blank},2,,b\r\n"
            )
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        for file in [path, ok, review] {
            std::fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn check_split_asks_again_when_the_counts_change_before_writing() {
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        let bytes = b"id,name\n1,a\n,b\n3,c\n";
        let path = fixture("split-recount", bytes);
        let [ok, review] = split_paths(&path);
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        query_table(&mut viewer, ":check 1 required");
        let confirm = split_command(&mut viewer, ":check-split");
        assert_eq!(
            confirm[1],
            split_sentence(PaletteSplitWord::Counts, &["3", "0", "2", "1"])
        );
        // 確認の後に、要確認の行の空の id を埋める。
        let effect = viewer.document.reveal_match(
            nene_ledger_core::row_id::RowId::Source(2),
            0,
            viewer.active_view(window()),
        );
        drop(viewer.effect(effect));
        viewer.document.apply(Intent::Type('2'), window());
        viewer.document.apply(Intent::Confirm, window());
        viewer.intent(Intent::Confirm, window());
        let recounted = split_lines(&mut viewer);
        assert_eq!(
            recounted[0],
            split_sentence(PaletteSplitWord::Recounted, &[])
        );
        assert_eq!(
            recounted[1],
            split_sentence(PaletteSplitWord::Counts, &["3", "0", "3", "0"])
        );
        assert!(!ok.exists() && !review.exists());
        viewer.intent(Intent::Confirm, window());
        let done = split_lines(&mut viewer);
        assert_eq!(done[0], split_sentence(PaletteSplitWord::Done, &[]));
        assert_eq!(std::fs::read(&ok).unwrap(), b"id,name\n1,a\n2,b\n3,c\n");
        assert_eq!(
            std::fs::read(&review).unwrap(),
            "\u{FEFF}source_row,table_row,violations,reasons,id,name\r\n".as_bytes()
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        for file in [path, ok, review] {
            std::fs::remove_file(file).unwrap();
        }
    }

    /// 集計の文 `word` を、画面と同じ言語で `arguments` で埋める。
    fn sum_word(
        word: nene_ledger_core::palette_sum_word::PaletteSumWord,
        arguments: &[&str],
    ) -> String {
        nene_ledger_core::wording::fill(
            Preferences::load(None).0.language(),
            nene_ledger_core::word::Word::Palette(
                nene_ledger_core::palette_word::PaletteWord::Sum(word),
            ),
            arguments,
        )
    }

    /// 金額の列を単位の列ごとに集計した、確認の画面の集計の行（`flagged` は JPY の要確認の合計）。
    fn split_sum_lines(flagged: &str) -> Vec<String> {
        use nene_ledger_core::palette_sum_word::PaletteSumWord;
        let jpy = sum_word(
            PaletteSumWord::Both,
            &[
                &sum_word(PaletteSumWord::Passed, &["100", "1"]),
                &sum_word(PaletteSumWord::Flagged, &[flagged, "1"]),
            ],
        );
        let no_unit_part = sum_word(PaletteSumWord::PassedExcluded, &["0", "0", "1"]);
        let blank = sum_word(PaletteSumWord::NoUnit, &[]);
        let yen = sum_word(PaletteSumWord::UnitMarked, &[&blank, "¥"]);
        vec![
            sum_word(PaletteSumWord::Line, &["amount", "JPY", &jpy]),
            sum_word(PaletteSumWord::Line, &["amount", &blank, &no_unit_part]),
            sum_word(
                PaletteSumWord::Line,
                &[
                    "amount",
                    &yen,
                    &sum_word(PaletteSumWord::Passed, &["5", "1"]),
                ],
            ),
        ]
    }

    /// 要確認の行（2 行目）の金額を 7 に打ち替える。
    fn retype_flagged_amount(viewer: &mut Viewer) {
        let effect = viewer.document.reveal_match(
            nene_ledger_core::row_id::RowId::Source(2),
            1,
            viewer.active_view(window()),
        );
        drop(viewer.effect(effect));
        viewer.document.apply(Intent::Type('7'), window());
        viewer.document.apply(Intent::Confirm, window());
    }

    /// 2 つのファイルは集計の指定が無いときと同じ形。
    fn assert_summed_files(ok: &Path, review: &Path) {
        assert_eq!(
            std::fs::read(ok).unwrap(),
            "id,amount,unit\n1,100,JPY\n3,,\n4,¥5,\n".as_bytes()
        );
        let blank = nene_ledger_core::wording::text(
            Preferences::load(None).0.language(),
            nene_ledger_core::word::Word::Palette(
                nene_ledger_core::palette_word::PaletteWord::Validation(
                    nene_ledger_core::validation_word::ValidationWord::Blank,
                ),
            ),
        );
        assert_eq!(
            std::fs::read_to_string(review).unwrap(),
            format!(
                "\u{FEFF}source_row,table_row,violations,reasons,id,amount,unit\r\n3,3,1,id: {blank},,7,JPY\r\n"
            )
        );
    }

    const SUMMED: &[u8] = "id,amount,unit\n1,100,JPY\n,200,JPY\n3,,\n4,¥5,\n".as_bytes();

    /// 集計の確認の画面の行（先頭の文 `first`・JPY の要確認の合計 `flagged`）。
    fn summed_page(
        first: nene_ledger_core::palette_split_word::PaletteSplitWord,
        flagged: &str,
        [ok, review]: [&Path; 2],
    ) -> Vec<String> {
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        let names = [ok, review].map(crate::check_split_output::shown);
        [
            split_sentence(first, &[]),
            split_sentence(PaletteSplitWord::Counts, &["4", "0", "3", "1"]),
        ]
        .into_iter()
        .chain(split_sum_lines(flagged))
        .chain([
            split_sentence(PaletteSplitWord::OkFile, &[&names[0]]),
            split_sentence(PaletteSplitWord::ReviewFile, &[&names[1]]),
        ])
        .collect()
    }

    /// 集計の表を開いて検査し、`:check-split` の確認の後に集計の指定を打ち足して Enter を押した窓と、出た行。
    fn summed_confirm(name: &str) -> (Viewer, PathBuf, Vec<String>) {
        let path = fixture(name, SUMMED);
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        query_table(&mut viewer, ":check 1 required");
        let plain = split_command(&mut viewer, ":check-split");
        assert_eq!(plain.len(), 4);
        viewer.commit_text(" sum 2 by 3", window());
        viewer.intent(Intent::Confirm, window());
        let lines = split_lines(&mut viewer);
        (viewer, path, lines)
    }

    #[test]
    fn check_split_counts_again_with_sums_typed_after_the_plain_confirm() {
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        let (viewer, path, confirm) = summed_confirm("split-sums-typed");
        let [ok, review] = split_paths(&path);
        // 打ち替えた命令は書かずに数え直し、件数の下・ファイルの名前の上に集計を出す。
        assert_eq!(
            confirm,
            summed_page(PaletteSplitWord::Confirm, "200", [&ok, &review])
        );
        assert_eq!([&ok, &review].map(|file| file.exists()), [false; 2]);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn check_split_asks_again_when_only_an_amount_changes() {
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        let (mut viewer, path, _) = summed_confirm("split-sums-edited");
        let [ok, review] = split_paths(&path);
        // 要確認の行の金額だけを直す。件数は同じでも、集計が違うので書かずに確かめ直す。
        retype_flagged_amount(&mut viewer);
        viewer.intent(Intent::Confirm, window());
        let recounted = split_lines(&mut viewer);
        assert_eq!(
            recounted,
            summed_page(PaletteSplitWord::Recounted, "7", [&ok, &review])
        );
        assert_eq!([&ok, &review].map(|file| file.exists()), [false; 2]);
        viewer.intent(Intent::Confirm, window());
        let done = split_lines(&mut viewer);
        assert_eq!(done[0], split_sentence(PaletteSplitWord::Done, &[]));
        assert_eq!(done[1..], recounted[1..]);
        assert_summed_files(&ok, &review);
        assert_eq!(std::fs::read(&path).unwrap(), SUMMED);
        drop(viewer);
        let removed = [path, ok, review].map(std::fs::remove_file);
        assert!(removed.iter().all(Result::is_ok));
    }

    #[test]
    fn check_split_refuses_a_bad_sum_column_with_the_right_form() {
        use nene_ledger_core::palette_sum_word::PaletteSumWord;
        let bytes = b"id,amount\n1,100\n,200\n";
        let path = fixture("split-bad-sum", bytes);
        let [ok, review] = split_paths(&path);
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        query_table(&mut viewer, ":check 1 required");
        let missing = split_command(&mut viewer, ":check-split sum 9");
        assert_eq!(missing, [sum_word(PaletteSumWord::NoColumn, &["9", "2"])]);
        assert!(viewer.check_split.is_none());
        viewer.intent(Intent::Cancel, window());
        let malformed = split_command(&mut viewer, ":check-split sum 2 by");
        assert_eq!(malformed, [sum_word(PaletteSumWord::Syntax, &["2"])]);
        assert!(!ok.exists() && !review.exists());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    /// 一つ前の段を Esc で閉じ、命令を打ち直して出た行。
    fn split_again(viewer: &mut Viewer) -> Vec<String> {
        viewer.intent(Intent::Cancel, window());
        split_command(viewer, ":check-split")
    }

    #[test]
    fn check_split_needs_a_check_and_refuses_an_existing_destination() {
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        let bytes = b"id,name\n1,a\n,b\n";
        let path = fixture("split-refused", bytes);
        let [ok, review] = split_paths(&path);
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        let unchecked = split_command(&mut viewer, ":check-split");
        assert_eq!(unchecked, [split_sentence(PaletteSplitWord::NoCheck, &[])]);
        assert!(viewer.check_split.is_none());
        viewer.intent(Intent::Cancel, window());
        query_table(&mut viewer, ":check 1 required");
        std::fs::write(&review, b"keep").unwrap();
        let existing = split_command(&mut viewer, ":check-split");
        let named = crate::check_split_output::shown(&review);
        assert_eq!(
            existing,
            [split_sentence(PaletteSplitWord::Exists, &[&named])]
        );
        assert_eq!(std::fs::read(&review).unwrap(), b"keep");
        // 確認の後の Esc では、何も書かない。
        std::fs::remove_file(&review).unwrap();
        let confirm = split_again(&mut viewer);
        assert_eq!(confirm[0], split_sentence(PaletteSplitWord::Confirm, &[]));
        viewer.intent(Intent::Cancel, window());
        viewer.refresh(window());
        assert!(viewer.check_split.is_none());
        assert!(!ok.exists() && !review.exists());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    /// ファイルの中身の SHA-256（書き先が測った値と別の経路で、1 度に混ぜて求める）。
    fn file_sha256(path: &Path) -> (usize, String) {
        let bytes = std::fs::read(path).unwrap();
        let mut digest = nene_ledger_core::sha256::Sha256::empty();
        digest.feed(&bytes);
        (bytes.len(), digest.finish())
    }

    /// 実行の記録の書き出す先。
    fn record_path(path: &Path) -> PathBuf {
        path.with_extension("run.csv")
    }

    /// 書き出しの段の行を、確認と完了の画面の記録の行（記録の名前・条件の文・未保存の注意）と比べる。
    fn record_page_lines(run: &Path, conditions: &str, unsaved: bool) -> Vec<String> {
        nene_ledger_application::run_record::confirm_lines(
            Preferences::load(None).0.language(),
            &crate::check_split_output::shown(run),
            (conditions, unsaved),
            &nene_ledger_application::made_by::MadeBy::none(),
        )
    }

    const RECORDED: &str =
        "id,名前,金額,通貨\n001,東京,100,JPY\n2,,xyz,JPY\n003,大阪,200,USD\n004,秘密,999,除外\n";

    const RECORDED_QUERY: &str =
        ":check 1 digits=3; check 2 required; check 3 regex=^[0-9]+$; filter 4 text not = 除外";

    /// ファイル `file` の名前・大きさ・SHA-256 の記録の 3 行（項目の頭 `prefix`）。
    fn described(prefix: &str, file: &Path) -> String {
        let (size, sha) = file_sha256(file);
        let name = crate::check_split_output::shown(file);
        format!("{prefix}_name,{name}\r\n{prefix}_bytes,{size}\r\n{prefix}_sha256,{sha}\r\n")
    }

    /// 単位 `unit` の正常と要確認の集計の記録の行（合計・集計した件数・除外した件数）。
    fn recorded_sums(unit: &str, classes: [[&str; 3]; 2]) -> String {
        let mut lines = Vec::new();
        for (class, [sum, rows, excluded]) in ["ok", "review"].into_iter().zip(classes) {
            let id = format!("3:金額:4={unit}:none:{class}");
            lines.extend([
                format!("sum[{id}],{sum}\r\n"),
                format!("sum_rows[{id}],{rows}\r\n"),
                format!("sum_excluded[{id}],{excluded}\r\n"),
            ]);
        }
        lines.concat()
    }

    /// [`RECORDED`] を [`RECORDED_QUERY`] で検査し、`sum 3 by 4; record` で書いたときの記録の全文。
    fn expected_record(path: &Path, conditions: &str) -> String {
        let [ok, review] = split_paths(path);
        [
            format!(
                "\u{FEFF}record_version,1\r\napp_version,{}\r\n",
                nene_ledger_application::about_line::VERSION
            ),
            described("source", path),
            format!("unsaved_edits,no\r\nconditions,{conditions}\r\nscope,filtered\r\ntotals,sum 3 by 4\r\n"),
            String::from("rows_total,4\r\nrows_out_of_scope,1\r\nrows_ok,2\r\nrows_review,1\r\n"),
            String::from(
                "faults[1:id:digits],1\r\nfaults[2:名前:blank],1\r\nfaults[3:金額:pattern],1\r\n",
            ),
            recorded_sums("JPY", [["100", "1", "0"], ["0", "0", "1"]]),
            recorded_sums("USD", [["200", "1", "0"], ["0", "0", "0"]]),
            described("ok", &ok),
            described("review", &review),
        ]
        .concat()
    }

    /// 記録は名前だけを書き、フォルダの道筋と、条件に打っていないセルの値を書かない。
    fn assert_no_folders_or_cells(record: &str, path: &Path) {
        assert!(!record.contains('/') && !record.contains('\\'), "{record}");
        let folders = path.parent().unwrap().components();
        let named: Vec<String> = folders
            .map(|folder| folder.as_os_str().to_string_lossy().into_owned())
            .filter(|name| name.chars().count() >= 4)
            .collect();
        assert!(
            named.iter().all(|name| !record.contains(name.as_str())),
            "{record}"
        );
        let cells = ["東京", "大阪", "秘密", "xyz", "999"];
        assert!(cells.iter().all(|cell| !record.contains(cell)), "{record}");
    }

    #[test]
    fn check_split_record_describes_a_cp932_run_without_folders_or_cell_values() {
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        let bytes = nene_ledger_store::encoding::encoded(RECORDED, TextEncoding::ShiftJis).unwrap();
        let path = fixture("split-record", &bytes);
        let [ok, review] = split_paths(&path);
        let run = record_path(&path);
        let mut viewer = checked_split_viewer(&path, TextEncoding::ShiftJis);
        query_table(&mut viewer, RECORDED_QUERY);
        let conditions = viewer.document.check_query().unwrap();
        let confirm = split_command(&mut viewer, ":check-split sum 3 by 4; record");
        assert_eq!(
            confirm[0],
            split_sentence(PaletteSplitWord::ConfirmRecord, &[])
        );
        // 未保存の編集が無ければ、注意の行は出さない。
        let record_lines = record_page_lines(&run, &conditions, false);
        assert_eq!(confirm[confirm.len() - record_lines.len()..], record_lines);
        assert!([&run, &ok, &review].iter().all(|file| !file.exists()));
        viewer.intent(Intent::Confirm, window());
        let done = split_lines(&mut viewer);
        assert_eq!(done[0], split_sentence(PaletteSplitWord::DoneRecord, &[]));
        assert_eq!(done[1..], confirm[1..]);
        let record = std::fs::read_to_string(&run).unwrap();
        assert_eq!(record, expected_record(&path, &conditions));
        assert_no_folders_or_cells(&record, &path);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        for file in [path, ok, review, run] {
            std::fs::remove_file(file).unwrap();
        }
    }

    /// UTF-8 の表 `path` を開いて検査し、`typed` で書き出しを確認し、Enter で書いて、完了の行を返す。
    fn split_written(path: &Path, typed: &str) -> Vec<String> {
        let mut viewer = checked_split_viewer(path, TextEncoding::Utf8);
        query_table(&mut viewer, ":check 1 required");
        let confirm = split_command(&mut viewer, typed);
        viewer.intent(Intent::Confirm, window());
        let done = split_lines(&mut viewer);
        assert_eq!(done[1..], confirm[1..]);
        done
    }

    #[test]
    fn check_split_without_record_writes_the_same_two_files_and_no_third() {
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        let bytes = b"id,name\n1,a\n,b\n3,\"c,d\"\n";
        let plain = fixture("split-no-record", bytes);
        let recorded = fixture("split-with-record", bytes);
        let plain_done = split_written(&plain, ":check-split");
        assert_eq!(plain_done[0], split_sentence(PaletteSplitWord::Done, &[]));
        let recorded_done = split_written(&recorded, ":check-split record");
        assert_eq!(
            recorded_done[0],
            split_sentence(PaletteSplitWord::DoneRecord, &[])
        );
        for (left, right) in split_paths(&plain)
            .iter()
            .zip(split_paths(&recorded).iter())
        {
            assert_eq!(std::fs::read(left).unwrap(), std::fs::read(right).unwrap());
        }
        assert!(!record_path(&plain).exists());
        assert!(record_path(&recorded).exists());
        let [plain_ok, plain_review] = split_paths(&plain);
        let [ok, review] = split_paths(&recorded);
        let run = record_path(&recorded);
        for file in [plain, plain_ok, plain_review, recorded, ok, review, run] {
            std::fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn check_split_record_hashes_the_original_before_unsaved_edits() {
        let bytes = b"id,name\n1,a\n,b\n";
        let path = fixture("split-record-edited", bytes);
        let [ok, review] = split_paths(&path);
        let run = record_path(&path);
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        query_table(&mut viewer, ":check 1 required");
        // 要確認の行の id を埋める（保存しない）。
        let effect = viewer.document.reveal_match(
            nene_ledger_core::row_id::RowId::Source(2),
            0,
            viewer.active_view(window()),
        );
        drop(viewer.effect(effect));
        viewer.document.apply(Intent::Type('2'), window());
        viewer.document.apply(Intent::Confirm, window());
        assert!(viewer.document.has_unsaved());
        let conditions = viewer.document.check_query().unwrap();
        let confirm = split_command(&mut viewer, ":check-split record");
        assert_eq!(
            confirm[confirm.len() - 3..],
            record_page_lines(&run, &conditions, true)
        );
        viewer.intent(Intent::Confirm, window());
        split_lines(&mut viewer);
        let record = std::fs::read_to_string(&run).unwrap();
        assert_eq!(file_sha256(&path).0, bytes.len());
        // 元のファイルは編集の前の中身で、出力の大きさと SHA-256 はできたファイルそのもの。
        let source = described("source", &path);
        let facts = format!("{source}unsaved_edits,yes\r\n");
        let counts = "\r\nscope,all\r\ntotals,\r\nrows_total,2\r\nrows_out_of_scope,0\r\nrows_ok,2\r\nrows_review,0\r\n";
        let outputs = [described("ok", &ok), described("review", &review)].concat();
        for part in [facts.as_str(), counts, outputs.as_str()] {
            assert!(record.contains(part), "{part}\n{record}");
        }
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        for file in [path, ok, review, run] {
            std::fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn check_split_refuses_an_existing_record_and_malformed_record_clauses() {
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        let bytes = b"id,name\n1,a\n,b\n";
        let path = fixture("split-record-refused", bytes);
        let [ok, review] = split_paths(&path);
        let run = record_path(&path);
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        query_table(&mut viewer, ":check 1 required");
        assert_malformed_records(&mut viewer);
        std::fs::write(&run, b"keep").unwrap();
        let existing = split_command(&mut viewer, ":check-split record");
        assert_eq!(
            existing,
            [split_sentence(
                PaletteSplitWord::Exists,
                &[&crate::check_split_output::shown(&run)]
            )]
        );
        // 確認の後に記録が置かれても、何も書かない。
        std::fs::remove_file(&run).unwrap();
        let confirm = split_again_with(&mut viewer, ":check-split record");
        assert_eq!(
            confirm[0],
            split_sentence(PaletteSplitWord::ConfirmRecord, &[])
        );
        std::fs::write(&run, b"other").unwrap();
        viewer.intent(Intent::Confirm, window());
        assert_eq!(
            split_lines(&mut viewer),
            [split_sentence(
                PaletteSplitWord::Exists,
                &[&crate::check_split_output::shown(&run)]
            )]
        );
        assert_eq!(std::fs::read(&run).unwrap(), b"other");
        assert!(!ok.exists() && !review.exists());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        for file in [path, run] {
            std::fs::remove_file(file).unwrap();
        }
    }

    /// `record` の誤った書き方は、正しい形を添えて断り、数えない。
    fn assert_malformed_records(viewer: &mut Viewer) {
        use nene_ledger_core::palette_sum_word::PaletteSumWord;
        for typed in [
            ":check-split record record",
            ":check-split record 1",
            ":check-split record; record",
        ] {
            let refused = split_command(viewer, typed);
            assert_eq!(
                refused,
                [sum_word(PaletteSumWord::Syntax, &["2"])],
                "{typed}"
            );
            assert!(viewer.check_split.is_none());
            viewer.intent(Intent::Cancel, window());
        }
    }

    /// 一つ前の段を Esc で閉じ、命令 `typed` を打ち直して出た行。
    fn split_again_with(viewer: &mut Viewer, typed: &str) -> Vec<String> {
        viewer.intent(Intent::Cancel, window());
        split_command(viewer, typed)
    }

    #[test]
    fn the_original_hash_reads_the_opened_file_in_chunks_and_stops_when_asked() {
        let bytes = vec![b'x'; 3 * 1024 * 1024 + 5];
        let path = fixture("split-digest", &bytes);
        let viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        let target = nene_ledger_application::encoding_target::EncodingTarget::new(
            nene_ledger_application::write_kind::WriteKind::Export,
            TextEncoding::Utf8,
        );
        let snapshot = crate::encoding_snapshot::EncodingSnapshot::capture(
            &viewer.reader,
            viewer.document.changes(),
            (target, Preferences::load(None).0.language()),
        )
        .unwrap();
        let (size, sha) = file_sha256(&path);
        let digest = snapshot.source_digest(&|| false).unwrap();
        assert_eq!(digest, (u64::try_from(size).unwrap(), sha));
        let asked = std::cell::Cell::new(0_u32);
        let stopped = || {
            asked.set(asked.get() + 1);
            asked.get() > 2
        };
        assert_eq!(
            snapshot.source_digest(&stopped),
            Err(nene_ledger_store::encoding_check_failure::EncodingCheckFailure::Cancelled)
        );
        drop((snapshot, viewer));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn check_split_writes_nothing_when_a_destination_appears_after_confirming() {
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        let bytes = b"id,name\n1,a\n,b\n";
        let path = fixture("split-appeared", bytes);
        let [ok, review] = split_paths(&path);
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        query_table(&mut viewer, ":check 1 required");
        let confirm = split_command(&mut viewer, ":check-split");
        assert_eq!(confirm[0], split_sentence(PaletteSplitWord::Confirm, &[]));
        std::fs::write(&ok, b"other").unwrap();
        viewer.intent(Intent::Confirm, window());
        let named = crate::check_split_output::shown(&ok);
        assert_eq!(
            split_lines(&mut viewer),
            [split_sentence(PaletteSplitWord::Exists, &[&named])]
        );
        assert_eq!(std::fs::read(&ok).unwrap(), b"other");
        assert!(!review.exists());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        for file in [path, ok] {
            std::fs::remove_file(file).unwrap();
        }
    }

    fn rules_viewer(left: &Path, right: &Path) -> Viewer {
        let mut viewer = edited_viewer(left);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        viewer.open_other(right, window());
        finish_index(&mut viewer);
        viewer
    }

    /// 比べる段の文。画面の言語は OS に従うので、期待する側も同じ言語で作る。
    fn compare_sentence(
        word: nene_ledger_core::palette_compare_word::PaletteCompareWord,
        arguments: &[&str],
    ) -> String {
        nene_ledger_application::run_comparison::sentence(
            Preferences::load(None).0.language(),
            word,
            arguments,
        )
    }

    /// 比べる段の行（裏の仕事が終わるまで待つ）。
    fn compare_lines(viewer: &mut Viewer) -> Vec<String> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while viewer
            .check_compare
            .as_ref()
            .is_some_and(crate::check_compare_task::CheckCompareTask::running)
        {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        viewer.palette.as_ref().unwrap().state().preview().to_vec()
    }

    /// パレットの欄に `typed` を打って Enter を押し、比べる段の行を返す。
    fn compare_command(viewer: &mut Viewer, typed: &str) -> Vec<String> {
        // 開いている段を閉じる（閉じた後の Esc は検査を外すので、開いているときだけ）。
        if viewer.palette.is_some() {
            viewer.intent(Intent::Cancel, window());
        }
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(typed, window());
        viewer.intent(Intent::Confirm, window());
        compare_lines(viewer)
    }

    /// フォルダ `path` の中のファイルの名前と中身（比べる段が何も書かないことを確かめる）。
    fn folder_files(path: &Path) -> std::collections::BTreeMap<std::ffi::OsString, Vec<u8>> {
        std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (
                    entry.file_name(),
                    std::fs::read(entry.path()).unwrap_or_default(),
                )
            })
            .collect()
    }

    /// [`RECORDED`] の表を [`RECORDED_QUERY`] で検査して、`sum 3 by 4; record` で 3 つのファイルを書いた窓。
    fn recorded_viewer(name: &str) -> (Viewer, PathBuf) {
        let path = compare_fixture(name, RECORDED.as_bytes());
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        query_table(&mut viewer, RECORDED_QUERY);
        split_command(&mut viewer, ":check-split sum 3 by 4; record");
        viewer.intent(Intent::Confirm, window());
        split_lines(&mut viewer);
        assert!(record_path(&path).exists());
        (viewer, path)
    }

    /// 比べる試験だけの、ほかの試験と分けたフォルダに置いた表（フォルダの中身を比べるため）。
    fn compare_fixture(name: &str, bytes: &[u8]) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("nene-ledger-compare-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join(format!("{name}.csv"));
        std::fs::write(&path, bytes).unwrap();
        std::fs::canonicalize(path).unwrap()
    }

    /// 表 `path` を置いたフォルダごと消す。
    fn remove_recorded(path: &Path) {
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// 計算の規則を書いた集計の表（4 行目は id が空で要確認）。
    const RULED: &str =
        "id,数量,単位,濃度\n1,0.3,箱,ND\n2,1,ケース,0\n3,3,個,< 0.1\n,5,袋,\n5,,箱,2.5\n";

    /// 丸め・換算・測定不能と空欄の規則を書いた集計の指定。
    const RULED_SUMS: &str = r#"sum 2 round 0 half each; sum 2 by 3 rate 箱=2.5,ケース=240 to 個; sum 4 unmeasured ND,"< 0.1" blank zero"#;

    /// 規則のある列の 1 つの区分の行（列の名前・単位・区分・合計・件数）。`zeroed` は `blank zero` の列。
    fn ruled_line(
        (label, unit): (&str, Option<&str>),
        (class, total): (nene_ledger_core::palette_sum_word::PaletteSumWord, &str),
        counts: [&str; 5],
        zeroed: bool,
    ) -> String {
        use nene_ledger_core::palette_sum_word::PaletteSumWord;
        let word = if zeroed {
            PaletteSumWord::RuledZeroed
        } else {
            PaletteSumWord::Ruled
        };
        let [used, zeros, blanks, unmeasured, unreadable] = counts;
        let class_text = sum_word(class, &[]);
        let part = sum_word(
            word,
            &[
                &class_text,
                total,
                used,
                zeros,
                blanks,
                unmeasured,
                unreadable,
            ],
        );
        match unit {
            Some(unit) => sum_word(PaletteSumWord::Line, &[label, unit, &part]),
            None => sum_word(PaletteSumWord::LineBare, &[label, &part]),
        }
    }

    /// [`RULED`] を [`RULED_SUMS`] で集計した、確認と完了の画面の集計の行（箱の幅で折る）。
    fn ruled_page_lines() -> Vec<String> {
        use nene_ledger_core::palette_sum_word::PaletteSumWord::{OkClass, ReviewClass, Rule};
        let quantity = ("数量", None);
        let pieces = ("数量", Some("個"));
        let bags = ("数量", Some("袋"));
        let level = ("濃度", None);
        let lines = [
            sum_word(Rule, &["数量", "round 0 half each"]),
            // 0.3 → 0、1、3 を足して 4。空欄 1 は除外。
            ruled_line(quantity, (OkClass, "4"), ["3", "0", "1", "0", "0"], false),
            ruled_line(
                quantity,
                (ReviewClass, "5"),
                ["1", "0", "0", "0", "0"],
                false,
            ),
            sum_word(Rule, &["数量", "rate 箱=2.5,ケース=240 to 個"]),
            // 0.3 箱 = 0.75 個、1 ケース = 240 個、3 個。袋は率が無いので別の単位。
            ruled_line(
                pieces,
                (OkClass, "243.75"),
                ["3", "0", "1", "0", "0"],
                false,
            ),
            ruled_line(bags, (ReviewClass, "5"), ["1", "0", "0", "0", "0"], false),
            sum_word(Rule, &["濃度", r#"unmeasured ND,"< 0.1" blank zero"#]),
            ruled_line(level, (OkClass, "2.5"), ["2", "1", "0", "2", "0"], true),
            ruled_line(level, (ReviewClass, "0"), ["1", "0", "1", "0", "0"], true),
        ];
        lines
            .iter()
            .flat_map(|line| nene_ledger_application::run_comparison::wrapped(line))
            .collect()
    }

    /// 記録 `run` は版 2 で、`totals` に規則をそのまま書き、規則のある集計の項目と件数の内訳を持つ。
    fn assert_ruled_record(run: &Path) {
        let record = std::fs::read_to_string(run).unwrap();
        assert!(
            record.starts_with("\u{FEFF}record_version,2\r\n"),
            "{record}"
        );
        let totals = format!("\r\ntotals,\"{}\"\r\n", RULED_SUMS.replace('"', "\"\""));
        for line in [
            totals.as_str(),
            "\r\nsum[2:数量:3=個:none:ok:rule=2],243.75\r\n",
            "\r\nsum_blank_zero[4:濃度::none:review:rule=3],1\r\n",
        ] {
            assert!(record.contains(line), "{line}\n{record}");
        }
    }

    /// 規則を書いた集計は、確認と完了の画面に規則と件数の内訳を出し、記録の `totals` に規則を残し、
    /// `:check-compare` が同じ規則で数え直して「同じ」と言う（ADR 0055 の決定 1）。
    #[test]
    fn check_split_sums_by_the_written_rules_and_check_compare_replays_them() {
        use nene_ledger_core::palette_compare_word::PaletteCompareWord;
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        let path = compare_fixture("ruled-sums", RULED.as_bytes());
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        query_table(&mut viewer, ":check 1 required");
        let confirm = split_command(&mut viewer, &format!(":check-split {RULED_SUMS}; record"));
        assert_eq!(
            confirm[0],
            split_sentence(PaletteSplitWord::ConfirmRecord, &[])
        );
        let expected = ruled_page_lines();
        let start = confirm
            .iter()
            .position(|line| *line == expected[0])
            .unwrap();
        assert_eq!(confirm[start..start + expected.len()], expected);
        viewer.intent(Intent::Confirm, window());
        let done = split_lines(&mut viewer);
        assert_eq!(done[0], split_sentence(PaletteSplitWord::DoneRecord, &[]));
        assert_eq!(done[1..], confirm[1..]);
        assert_ruled_record(&record_path(&path));
        assert_eq!(
            compare_command(&mut viewer, ":check-compare"),
            [compare_sentence(PaletteCompareWord::Same, &[])]
        );
        assert_eq!(std::fs::read(&path).unwrap(), RULED.as_bytes());
        drop(viewer);
        remove_recorded(&path);
    }

    #[test]
    fn check_compare_right_after_recording_is_the_same_and_writes_nothing() {
        use nene_ledger_core::palette_compare_word::PaletteCompareWord;
        let (mut viewer, path) = recorded_viewer("compare-same");
        let before = folder_files(&path);
        let shown = viewer.document.check_query();
        // 操作の一覧から名前で選んでも、命令を打っても同じ。
        for typed in ["previous run", ":check-compare"] {
            assert_eq!(
                compare_command(&mut viewer, typed),
                [compare_sentence(PaletteCompareWord::Same, &[])],
                "{typed}"
            );
        }
        assert_eq!(folder_files(&path), before);
        assert_eq!(viewer.document.check_query(), shown);
        assert!(!viewer.document.has_unsaved());
        drop(viewer);
        remove_recorded(&path);
    }

    #[test]
    fn check_compare_names_an_unsaved_edit_as_a_possible_cause() {
        use nene_ledger_core::palette_compare_word::PaletteCompareWord;
        let (mut viewer, path) = recorded_viewer("compare-edited");
        // 要確認の行の空の名前を埋める（保存しない）。
        let effect = viewer.document.reveal_match(
            nene_ledger_core::row_id::RowId::Source(2),
            1,
            viewer.active_view(window()),
        );
        drop(viewer.effect(effect));
        viewer.document.apply(Intent::Type('X'), window());
        viewer.document.apply(Intent::Confirm, window());
        assert!(viewer.document.has_unsaved());
        let lines = compare_command(&mut viewer, ":check-compare");
        let verdict = refused(&compare_sentence(PaletteCompareWord::UnsavedNow, &[]));
        assert_eq!(lines.get(..verdict.len()).unwrap(), verdict);
        let language = Preferences::load(None).0.language();
        let item = |key: &str| {
            let item = nene_ledger_application::run_item::RunItem::of(key);
            item.label(language, key)
        };
        let unsaved = item("unsaved_edits");
        let shown = |raw: &str| {
            nene_ledger_application::run_item::RunItem::of("unsaved_edits").shown(language, raw)
        };
        for expected in [
            compare_sentence(
                PaletteCompareWord::Change,
                &[&unsaved, &shown("no"), &shown("yes")],
            ),
            compare_sentence(
                PaletteCompareWord::Change,
                &[&item("faults[2:名前:blank]"), "1", &absent(language)],
            ),
        ] {
            assert!(shows(&lines, &expected), "{expected}\n{lines:?}");
        }
        drop(viewer);
        remove_recorded(&path);
    }

    /// 画面の行 `lines` に、文 `sentence` が折り返した形で並んでいるか。
    fn shows(lines: &[String], sentence: &str) -> bool {
        let wrapped = refused(sentence);
        lines.windows(wrapped.len()).any(|window| window == wrapped)
    }

    /// 片方に無い値の語。
    fn absent(language: nene_ledger_core::language::Language) -> String {
        use nene_ledger_core::palette_run_item_word::PaletteRunItemWord;
        String::from(nene_ledger_core::wording::text(
            language,
            nene_ledger_core::word::Word::Palette(
                nene_ledger_core::palette_word::PaletteWord::RunItem(PaletteRunItemWord::Absent),
            ),
        ))
    }

    #[test]
    fn check_compare_tells_a_changed_file_and_a_different_check_on_screen() {
        use nene_ledger_core::palette_compare_word::PaletteCompareWord;
        let (viewer, path) = recorded_viewer("compare-changed");
        drop(viewer);
        let changed = RECORDED.replace("2,,xyz,JPY", "002,横浜,50,JPY");
        replace(&path, changed.as_bytes());
        let mut reopened = checked_split_viewer(&path, TextEncoding::Utf8);
        // 画面の検査は記録の条件と違う。比べるのは記録の条件で。
        query_table(&mut reopened, ":check 1 required");
        let lines = compare_command(&mut reopened, ":check-compare");
        let language = Preferences::load(None).0.language();
        let label =
            |key: &str| nene_ledger_application::run_item::RunItem::of(key).label(language, key);
        let expected: Vec<String> = [
            compare_sentence(PaletteCompareWord::SourceChanged, &[]),
            compare_sentence(PaletteCompareWord::OtherConditions, &[]),
            compare_sentence(
                PaletteCompareWord::Change,
                &[
                    &label("source_bytes"),
                    &RECORDED.len().to_string(),
                    &changed.len().to_string(),
                ],
            ),
            compare_sentence(PaletteCompareWord::Change, &[&label("rows_ok"), "2", "3"]),
        ]
        .iter()
        .flat_map(|line| refused(line))
        .collect();
        assert_eq!(lines.get(..expected.len()).unwrap(), expected);
        let sum = compare_sentence(
            PaletteCompareWord::Change,
            &[&label("sum[3:金額:4=JPY:none:ok]"), "100", "150"],
        );
        assert!(shows(&lines, &sum), "{lines:?}");
        assert_eq!(std::fs::read(&path).unwrap(), changed.as_bytes());
        drop(reopened);
        remove_recorded(&path);
    }

    /// 断る文 `expected` を、画面と同じく折り返した行。
    fn refused(expected: &str) -> Vec<String> {
        nene_ledger_application::run_comparison::wrapped(expected)
    }

    #[test]
    fn check_compare_refuses_files_that_are_not_records_it_can_use() {
        use nene_ledger_core::palette_compare_word::PaletteCompareWord;
        let (mut viewer, path) = recorded_viewer("compare-refused");
        let run = record_path(&path);
        let name = crate::check_split_output::shown(&run);
        let record = std::fs::read_to_string(&run).unwrap();
        let before = folder_files(&path);
        let cases: [(Vec<u8>, String); 6] = [
            (
                b"id,name\r\n1,a\r\n".to_vec(),
                compare_sentence(PaletteCompareWord::NotRecord, &[&name]),
            ),
            (
                vec![0xFF_u8, 0xFE_u8],
                compare_sentence(PaletteCompareWord::NotRecord, &[&name]),
            ),
            (
                record
                    .replacen("record_version,1", "record_version,4", 1)
                    .into_bytes(),
                compare_sentence(PaletteCompareWord::Version, &[&name, "4"]),
            ),
            (
                record.replacen("rows_ok,2\r\n", "", 1).into_bytes(),
                compare_sentence(PaletteCompareWord::MissingKey, &[&name, "rows_ok"]),
            ),
            (
                format!("{record}rows_ok,2\r\n").into_bytes(),
                compare_sentence(PaletteCompareWord::RepeatedKey, &[&name, "rows_ok"]),
            ),
            (
                vec![b' '; nene_ledger_application::check_file::LIMIT + 1],
                compare_sentence(PaletteCompareWord::TooLarge, &[&name]),
            ),
        ];
        for (bytes, expected) in cases {
            std::fs::write(&run, &bytes).unwrap();
            let lines = compare_command(&mut viewer, ":check-compare");
            assert_eq!(lines, refused(&expected));
            assert!(viewer.check_compare.is_none());
        }
        // 断るときも、記録を置いたフォルダに何も足さない。
        assert_eq!(folder_files(&path).len(), before.len());
        drop(viewer);
        remove_recorded(&path);
    }

    #[test]
    fn check_compare_refuses_conditions_that_do_not_fit_and_an_unreadable_file() {
        use nene_ledger_core::palette_compare_word::PaletteCompareWord;
        let (mut viewer, path) = recorded_viewer("compare-unfit");
        let run = record_path(&path);
        let name = crate::check_split_output::shown(&run);
        let record = std::fs::read_to_string(&run).unwrap();
        // 記録の条件を今の表に当てられなければ、条件と集計の指定を全文で添えて断る。
        let conditions = RECORDED_QUERY.replacen("check 2 required", "check 9 required", 1);
        std::fs::write(&run, record.replacen(RECORDED_QUERY, &conditions, 1)).unwrap();
        let lines = compare_command(&mut viewer, ":check-compare");
        let mut expected = vec![compare_sentence(PaletteCompareWord::Inapplicable, &[])];
        expected.extend(refused(&compare_sentence(
            PaletteCompareWord::Conditions,
            &[&conditions],
        )));
        expected.extend(refused(&compare_sentence(
            PaletteCompareWord::Totals,
            &["sum 3 by 4"],
        )));
        assert_eq!(lines, expected);
        // 読めない（フォルダ）。
        std::fs::remove_file(&run).unwrap();
        std::fs::create_dir(&run).unwrap();
        assert_eq!(
            compare_command(&mut viewer, ":check-compare"),
            refused(&compare_sentence(PaletteCompareWord::Unreadable, &[&name]))
        );
        drop(viewer);
        remove_recorded(&path);
    }

    #[test]
    fn check_compare_refuses_a_table_without_a_file_and_rows_it_cannot_decode() {
        use nene_ledger_core::palette_compare_word::PaletteCompareWord;
        let format = crate::opening::blank_summary();
        let source = crate::opening::blank_source();
        let job = IndexJob::spawn(
            source.try_clone().unwrap(),
            format.format(),
            BlockSize::MEBIBYTE,
            Arc::new(Quiet),
        )
        .unwrap();
        let reader = Reader::new((source, None, None), format.format(), Arc::new(Quiet));
        let mut blank = Viewer::new(
            Document::blank(nene_ledger_core::language::Language::English, format),
            Workers::new(job, Box::new(Quiet)),
            reader,
            Preferences::load(None).0,
        );
        finish_index(&mut blank);
        assert_eq!(
            compare_command(&mut blank, ":check-compare"),
            refused(&compare_sentence(PaletteCompareWord::NoFile, &[]))
        );
        let (viewer, path) = recorded_viewer("compare-undecodable");
        drop(viewer);
        let mut broken = RECORDED.as_bytes().to_vec();
        let at = RECORDED.find("xyz").unwrap();
        broken[at] = 0xFF_u8;
        replace(&path, &broken);
        let mut reopened = checked_split_viewer(&path, TextEncoding::Utf8);
        let lines = compare_command(&mut reopened, ":check-compare");
        assert_eq!(
            lines,
            refused(&split_sentence(
                nene_ledger_core::palette_split_word::PaletteSplitWord::Undecodable,
                &["3"]
            ))
        );
        drop(reopened);
        remove_recorded(&path);
    }

    #[test]
    fn check_compare_stops_on_escape_and_when_the_file_changed_outside() {
        use nene_ledger_core::palette_compare_word::PaletteCompareWord;
        let mut text = String::from("id,name\n");
        for row in 0_u32..400_000 {
            text.push_str(&row.to_string());
            text.push_str(",a\n");
        }
        let path = compare_fixture("compare-cancel", text.as_bytes());
        let record = "record_version,1\r\napp_version,1\r\nsource_name,a.csv\r\nsource_bytes,1\r\nsource_sha256,a\r\nunsaved_edits,no\r\nconditions,:check 1 required\r\nscope,all\r\ntotals,\r\nrows_total,1\r\nrows_out_of_scope,0\r\nrows_ok,1\r\nrows_review,0\r\n";
        std::fs::write(record_path(&path), record).unwrap();
        let mut viewer = checked_split_viewer(&path, TextEncoding::Utf8);
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":check-compare", window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.check_compare.as_ref().unwrap().running());
        // 走っている間は Esc でやめるだけで、ほかの入力を受けない。
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.palette.is_some());
        assert_eq!(
            compare_lines(&mut viewer),
            refused(&compare_sentence(PaletteCompareWord::Cancelled, &[]))
        );
        // 開いた後に外で書き換わった原本とは比べない。
        replace(&path, b"id,name\n1,b\n");
        assert_eq!(
            compare_command(&mut viewer, ":check-compare"),
            refused(&compare_sentence(PaletteCompareWord::Changed, &[]))
        );
        drop(viewer);
        remove_recorded(&path);
    }

    fn run_palette_line(viewer: &mut Viewer, command: &str) -> Vec<String> {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(command, window());
        viewer.intent(Intent::Confirm, window());
        viewer
            .palette
            .as_ref()
            .map(|open| open.state().preview().to_vec())
            .unwrap_or_default()
    }

    /// 全行を検査した件数の文言（検査した行・正常）。画面の言語は OS に従うので、期待する側も同じ言語で作る。
    fn checked_all(viewer: &Viewer, counts: [&str; 2]) -> String {
        use nene_ledger_core::{
            palette_word::PaletteWord, validation_word::ValidationWord, word::Word, wording,
        };
        wording::fill(
            viewer.preferences.language(),
            Word::Palette(PaletteWord::Validation(ValidationWord::CheckedAll)),
            &counts,
        )
    }

    #[test]
    fn check_rules_follow_header_names_into_reordered_tables() {
        let first = fixture("checks-saved", b"id,price\n1,10\n2,x\n");
        let rules = first.with_file_name("reload-checks-saved.checks.txt");
        let _stale: std::io::Result<()> = std::fs::remove_file(&rules);
        let mut viewer = edited_viewer(&first);
        finish_index(&mut viewer);
        run_palette_line(&mut viewer, ":check 2 num");
        finish_query_table(&mut viewer);
        let saved = run_palette_line(&mut viewer, ":save-checks");
        assert!(
            rules.exists(),
            "{saved:?} {:?}",
            viewer.document.check_editor()
        );
        let stored = std::fs::read_to_string(&rules).unwrap();
        assert!(stored.contains("field 2 name=price num"), "{stored}");
        drop(viewer);
        let next = fixture("checks-next", b"price,memo,id\nx,a,1\n20,b,2\n");
        let target = next.with_file_name("reload-checks-next.checks.txt");
        std::fs::rename(&rules, &target).unwrap();
        let mut reordered = edited_viewer(&next);
        finish_index(&mut reordered);
        let preview = run_palette_line(&mut reordered, ":open-checks");
        let state = reordered.palette.as_ref().unwrap().state();
        assert_eq!(state.query(), ":checks 1 name=price num");
        assert!(
            preview
                .iter()
                .any(|line| line.contains('2') && line.contains('→') && line.contains("price")),
            "{preview:?}"
        );
        reordered.intent(Intent::Confirm, window());
        finish_query_table(&mut reordered);
        assert_eq!(
            reordered.document.check_editor().as_deref(),
            Some(":checks 1 name=price num")
        );
        check_frame_text(&reordered, &checked_all(&reordered, ["2", "1"]));
        // 見出しが無くなった表では検査欄を変えずに止める。
        std::fs::write(&next, b"cost,memo,id\nx,a,1\n").unwrap();
        drop(reordered);
        let mut renamed = edited_viewer(&next);
        finish_index(&mut renamed);
        let refused = run_palette_line(&mut renamed, ":open-checks");
        assert!(refused[0].contains("price"), "{refused:?}");
        assert_eq!(
            renamed.palette.as_ref().unwrap().state().query(),
            ":open-checks"
        );
        drop(renamed);
        for path in [first, next, target] {
            std::fs::remove_file(path).unwrap();
        }
    }

    fn prepare_rule(viewer: &mut Viewer, command: &str) {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(command, window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.table_match.is_none());
        assert!(
            viewer.pending_rule.is_some(),
            "{:?}",
            viewer.palette.as_ref().unwrap().state().preview()
        );
    }

    #[test]
    fn match_rule_reorders_next_month_and_requires_confirmation() {
        let left = fixture("rule-left", b"id,name\n001,old\n002,two\n");
        let right = fixture("rule-right", b"code,label\n001,new\n002,two\n");
        let rule = left.with_extension("nlmatch");
        let mut first = rules_viewer(&left, &right);
        let save = format!(":match-save 1=1 2=2 | {}", rule.display());
        prepare_rule(&mut first, &save);
        first.intent(Intent::Cancel, window());
        assert!(!rule.exists());
        prepare_rule(&mut first, &save);
        first.intent(Intent::Confirm, window());
        let stored = std::fs::read_to_string(&rule).unwrap();
        assert!(!stored.contains("001") && !stored.contains("rule-left"));
        drop(first);
        let a = fixture("next-left", b"name,id\nold,001\ntwo,002\n");
        let b = fixture("next-right", b"label,code\nnew,001\ntwo,002\n");
        let mut viewer = rules_viewer(&a, &b);
        prepare_rule(&mut viewer, &format!(":match-load {}", rule.display()));
        assert!(
            viewer
                .palette
                .as_ref()
                .unwrap()
                .state()
                .preview()
                .iter()
                .any(|s| s == ":match 2=2 1=1")
        );
        viewer.intent(Intent::Confirm, window());
        wait_match(&mut viewer);
        let automatic = viewer.palette.as_ref().unwrap().state().preview().to_vec();
        assert_eq!(viewer.table_match.as_ref().unwrap().entries().len(), 2);
        viewer.intent(Intent::Cancel, window());
        run_match(&mut viewer, ":match 2=2 1=1");
        assert_eq!(
            automatic,
            viewer.palette.as_ref().unwrap().state().preview()
        );
        assert_eq!(std::fs::read_to_string(&rule).unwrap(), stored);
        drop(viewer);
        for file in [left, right, rule, a, b] {
            std::fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn match_rule_preserves_existing_and_rechecks_before_execution() {
        let left = fixture("rule-safe-left", b"id,name\n1,a\n2,b\n");
        let right = fixture("rule-safe-right", b"code,label\n1,b\n2,c\n");
        let rule = left.with_extension("nlmatch");
        let mut viewer = rules_viewer(&left, &right);
        let save = format!(":match-save 1=1 | {}", rule.display());
        prepare_rule(&mut viewer, &save);
        std::fs::write(&rule, b"existing").unwrap();
        viewer.intent(Intent::Confirm, window());
        assert_eq!(std::fs::read(&rule).unwrap(), b"existing");
        viewer.intent(Intent::Cancel, window());
        std::fs::remove_file(&rule).unwrap();
        prepare_rule(&mut viewer, &save);
        viewer.intent(Intent::Confirm, window());
        viewer.intent(Intent::Cancel, window());
        prepare_rule(&mut viewer, &format!(":match-load {}", rule.display()));
        std::fs::write(&rule, b"unknown").unwrap();
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.table_match.is_none());
        assert!(viewer.pending_rule.is_none());
        assert_eq!(std::fs::read(&left).unwrap(), b"id,name\n1,a\n2,b\n");
        assert_eq!(std::fs::read(&right).unwrap(), b"code,label\n1,b\n2,c\n");
        drop(viewer);
        for file in [left, right, rule] {
            std::fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn match_rule_rejects_missing_duplicate_unknown_and_headerless() {
        use nene_ledger_application::match_rule::MatchRule;
        let left = fixture("bad-rule-left", b"id,name\n1,A\n2,B\n");
        let right = fixture("bad-rule-right", b"code,label\n1,A\n2,B\n");
        let mut viewer = rules_viewer(&left, &right);
        let docs = [&viewer.other_table().unwrap().document, &viewer.document];
        let valid = MatchRule::capture(":match 1=1", docs).unwrap();
        assert!(MatchRule::load(&valid.text.replace("Match 1", "Match 2"), docs).is_err());
        assert!(MatchRule::load(&valid.text.replace("code", "missing"), docs).is_err());
        viewer.document = document_from(&viewer.reader, None);
        assert!(
            MatchRule::load(
                &valid.text,
                [&viewer.other_table().unwrap().document, &viewer.document]
            )
            .is_err()
        );
        drop(viewer);
        let duplicate = fixture("rule-ambiguous", b"code,code\n1,A\n2,B\n");
        let v = rules_viewer(&left, &duplicate);
        assert!(
            MatchRule::load(
                &valid.text,
                [&v.other_table().unwrap().document, &v.document]
            )
            .is_err()
        );
        drop(v);
        for file in [left, right, duplicate] {
            std::fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn release_160_reuses_rules_reviews_sources_exports_and_checks_save() {
        use nene_ledger_application::match_kind::MatchKind;
        for (a, b, pairs, kind) in [
            (
                "invoice,due\n001,100\n002,30\n",
                "invoice,paid\n001,60\n001,40\n002,30\n",
                "1=1 2=2",
                MatchKind::Duplicate,
            ),
            (
                "warehouse,sku,qty\nA,01,8\nB,01,9\n",
                "warehouse,sku,qty\nA,01,7\nB,01,9\n",
                "1=1,2=2 3=3",
                MatchKind::Changed,
            ),
            (
                "sample,value\n001,8\n1,9\n",
                "sample,value\n1,9\n",
                "1=1 2=2",
                MatchKind::LeftOnly,
            ),
        ] {
            verify_match_workflow(a, b, pairs, kind);
        }
    }

    fn verify_match_workflow(
        a: &str,
        b: &str,
        pairs: &str,
        kind: nene_ledger_application::match_kind::MatchKind,
    ) {
        use nene_ledger_application::{cursor_step::CursorStep, match_kind::MatchKind};
        let left = fixture("workflow-left", a.as_bytes());
        let right = fixture("workflow-right", b.as_bytes());
        let rule = left.with_extension("nlmatch");
        let target = left.with_extension("exceptions.csv");
        let mut first = rules_viewer(&left, &right);
        prepare_rule(
            &mut first,
            &format!(":match-save {pairs} | {}", rule.display()),
        );
        first.intent(Intent::Confirm, window());
        drop(first);
        let mut viewer = rules_viewer(&left, &right);
        let load = format!(":match-load {}", rule.display());
        prepare_rule(&mut viewer, &load);
        viewer.intent(Intent::Confirm, window());
        wait_match(&mut viewer);
        verify_match_kinds(&viewer, kind);
        summary_move(&mut viewer, CursorStep::Down);
        summary_move(&mut viewer, CursorStep::Left);
        assert_eq!(viewer.reader.path(), Some(left.as_path()));
        assert_eq!(viewer.document.selection().cursor().body(), 0);
        prepare_rule(&mut viewer, &load);
        viewer.intent(Intent::Confirm, window());
        wait_match(&mut viewer);
        viewer.intent(Intent::SaveAs, window());
        viewer.intent(Intent::Confirm, window());
        wait_match(&mut viewer);
        verify_exception_csv(&target, kind == MatchKind::Duplicate);
        viewer.intent(Intent::Cancel, window());
        assert!(!summary_lines(&mut viewer, ":save-summary").is_empty());
        drop(viewer);
        assert_eq!(std::fs::read_to_string(&left).unwrap(), a);
        assert_eq!(std::fs::read_to_string(&right).unwrap(), b);
        for file in [left, right, rule, target] {
            std::fs::remove_file(file).unwrap();
        }
    }

    fn verify_exception_csv(target: &Path, split: bool) {
        let csv = std::fs::read_to_string(target).unwrap();
        assert!(csv.contains("left_source_row"));
        assert!(csv.contains("01"));
        if split {
            assert!(csv.contains("60") && csv.contains("40"));
        }
    }

    fn verify_match_kinds(viewer: &Viewer, kind: nene_ledger_application::match_kind::MatchKind) {
        use nene_ledger_application::match_kind::MatchKind;
        let entries = viewer.table_match.as_ref().unwrap().entries();
        assert_eq!(entries.len(), 2);
        assert!(entries.iter().any(|entry| entry.kind == kind));
        assert!(entries.iter().any(|entry| entry.kind == MatchKind::Equal));
    }

    fn wait_match(viewer: &mut Viewer) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while viewer
            .table_match
            .as_ref()
            .is_some_and(crate::table_match::TableMatch::running)
        {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
    }

    fn run_match(viewer: &mut Viewer, command: &str) {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(command, window());
        viewer.intent(Intent::Confirm, window());
        wait_match(viewer);
        assert!(
            viewer.table_match.is_some(),
            "{:?}",
            viewer.palette.as_ref().map(|o| o.state().preview())
        );
    }

    #[test]
    fn match_review_inventory_both_directions_and_export() {
        use nene_ledger_application::match_kind::MatchKind;
        let nov = include_bytes!("../../../docs/store/screenshots/1.5.0/ja/2026-11.csv");
        let dec = include_bytes!("../../../docs/store/screenshots/1.5.0/ja/2026-12.csv");
        for (a, b, only) in [
            (nov.as_slice(), dec.as_slice(), MatchKind::LeftOnly),
            (dec.as_slice(), nov.as_slice(), MatchKind::RightOnly),
        ] {
            let left = fixture("inventory-left", a);
            let right = fixture("inventory-right", b);
            let target = left.with_extension("exceptions.csv");
            let mut viewer = edited_viewer(&left);
            viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
            finish_index(&mut viewer);
            viewer.open_other(&right, window());
            finish_index(&mut viewer);
            run_match(&mut viewer, ":match 1=1,4=4 3=3");
            let entries = viewer.table_match.as_ref().unwrap().entries();
            for (kind, n) in [
                (MatchKind::Equal, 82_usize),
                (MatchKind::Changed, 3),
                (only, 35),
            ] {
                assert_eq!(
                    entries.iter().filter(|e| e.kind == kind).count(),
                    n,
                    "{kind:?}"
                );
            }
            viewer.intent(Intent::SaveAs, window());
            assert!(!target.exists());
            viewer.intent(Intent::Confirm, window());
            wait_match(&mut viewer);
            let csv = std::fs::read_to_string(&target).unwrap();
            assert_eq!(csv.lines().count(), 39, "{csv}");
            assert!(csv.contains("left_source_row"));
            assert_eq!(std::fs::read(&left).unwrap(), a);
            assert_eq!(std::fs::read(&right).unwrap(), b);
            drop(viewer);
            for path in [left, right, target] {
                std::fs::remove_file(path).unwrap();
            }
        }
    }

    #[test]
    fn match_review_export_declines_existing_and_changed_inputs() {
        let left = fixture("match-safe-left", b"id,value\n1,a\n2,b\n");
        let right = fixture("match-safe-right", b"id,value\n1,c\n2,b\n");
        let target = left.with_extension("exceptions.csv");
        let mut viewer = edited_viewer(&left);
        finish_index(&mut viewer);
        viewer.open_other(&right, window());
        finish_index(&mut viewer);
        run_match(&mut viewer, ":match 1=1 2=2");
        viewer.intent(Intent::SaveAs, window());
        std::fs::write(&target, b"existing").unwrap();
        viewer.intent(Intent::Confirm, window());
        wait_match(&mut viewer);
        assert_eq!(std::fs::read(&target).unwrap(), b"existing");
        std::fs::remove_file(&target).unwrap();
        viewer.intent(Intent::Cancel, window());
        run_match(&mut viewer, ":match 1=1 2=2");
        viewer.intent(Intent::SaveAs, window());
        replace(&left, b"other\nfile\n");
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.table_match.is_none());
        assert!(!target.exists());
        drop(viewer);
        for path in [left, right] {
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn match_review_duplicated_keys_are_unpaired_and_sorted_jump_is_exact() {
        use nene_ledger_application::cursor_step::CursorStep;
        let left = fixture("dup-review-left", b"id,value\n1,a\n2,b\n2,c\n");
        let right = fixture("dup-review-right", b"id,value\n1,a\n2,d\n3,e\n4,f\n");
        let mut viewer = edited_viewer(&left);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        viewer.open_other(&right, window());
        finish_index(&mut viewer);
        query_table(&mut viewer, ":sort 1 num desc");
        run_match(&mut viewer, ":match 1=1 2=2");
        for on_right in [false, false, true] {
            summary_move(&mut viewer, CursorStep::Down);
            let task = viewer.table_match.as_ref().unwrap();
            assert!(task.destination(on_right).is_some());
            assert!(task.destination(!on_right).is_none());
        }
        summary_move(&mut viewer, CursorStep::Right);
        assert!(viewer.document.projected());
        assert_eq!(viewer.document.selection().cursor().body(), 2);
        assert_eq!(viewer.reader.path(), Some(right.as_path()));
        drop(viewer);
        for path in [left, right] {
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn match_review_hidden_jump_and_multiline_exception() {
        use nene_ledger_application::cursor_step::CursorStep;
        let left = fixture("review-left", b"id,value\n1,a\n2,b\n");
        let right = fixture("review-right", b"id,value\n1,a\n2,\"y\nz\"\n");
        let mut viewer = edited_viewer(&left);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":filter 1 text = 1");
        viewer.open_other(&right, window());
        finish_index(&mut viewer);
        run_match(&mut viewer, ":match 1=1 2=2");
        summary_move(&mut viewer, CursorStep::Down);
        let lines = viewer.palette.as_ref().unwrap().state().preview();
        assert!(lines.iter().any(|s| s.contains("y↵z")), "{lines:?}");
        summary_move(&mut viewer, CursorStep::Left);
        assert!(viewer.palette.is_none());
        assert_eq!(viewer.reader.path(), Some(left.as_path()));
        assert_eq!(viewer.document.selection().cursor().body(), 1);
        assert_eq!(viewer.document.selection().cursor().column(), 1);
        drop(viewer);
        std::fs::remove_file(left).unwrap();
        std::fs::remove_file(right).unwrap();
    }

    #[test]
    fn match_tables_reject_missing_source_and_clear_on_external_change() {
        let left = fixture("match-discard-left", b"id,value\n1,a\n2,b\n");
        let right = fixture("match-discard-right", b"id,value\n1,c\n2,d\n");
        let mut viewer = edited_viewer(&left);
        finish_index(&mut viewer);
        viewer.open_other(&right, window());
        finish_index(&mut viewer);
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":match 1=1", window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.table_match.is_some());
        std::fs::remove_file(&left).unwrap();
        viewer.activated(window());
        viewer.refresh(window());
        assert!(viewer.table_match.is_none());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.table_match.is_none());
        assert_eq!(std::fs::read(&right).unwrap(), b"id,value\n1,c\n2,d\n");
        drop(viewer);
        std::fs::remove_file(right).unwrap();
    }

    #[test]
    fn match_tables_include_unsaved_edits_and_keep_left_when_right_active() {
        use nene_ledger_application::match_kind::MatchKind;
        let left = fixture("match-left", b"id,value\n1,one\n2,two\n3,three\n");
        let right = fixture("match-right", b"value,id\none,x\nchanged,2\nfour,4\n");
        let mut viewer = edited_viewer(&left);
        finish_index(&mut viewer);
        viewer.open_other(&right, window());
        finish_index(&mut viewer);
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":match 1=2 2=1", window());
        viewer.intent(Intent::Confirm, window());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while viewer
            .table_match
            .as_ref()
            .is_some_and(crate::table_match::TableMatch::running)
        {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        let entries = viewer.table_match.as_ref().unwrap().entries();
        assert_eq!(entries.len(), 4, "{entries:?}");
        for kind in [
            MatchKind::Equal,
            MatchKind::Changed,
            MatchKind::LeftOnly,
            MatchKind::RightOnly,
        ] {
            assert_eq!(
                entries.iter().filter(|e| e.kind == kind).count(),
                1,
                "{entries:?}"
            );
        }
        let lone = entries
            .iter()
            .find(|e| e.kind == MatchKind::LeftOnly)
            .unwrap();
        assert_eq!(lone.key.first().and_then(Option::as_deref), Some("3"));
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.table_match.is_none());
        assert!(viewer.other_table().unwrap().document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(left).unwrap();
        std::fs::remove_file(right).unwrap();
    }

    fn palette_command(viewer: &mut Viewer, command: &str) {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(command, window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.palette.is_none(), "{command}");
    }

    #[test]
    fn split_panes_keep_original_reading_until_commit() {
        use nene_ledger_core::pane_command::PaneCommand;
        let (mut viewer, path, settings) = memory_viewer("split-reading");
        finish_index(&mut viewer);
        viewer.pane_command(PaneCommand::SideBySide, window());
        drop(viewer.frame(window()));
        assert!(viewer.try_reading(ReadingChoice::Delimiter(b'|')));
        drop(viewer.frame(window()));
        viewer.commit_reading(ReadingChoice::Delimiter(b'|'));
        finish_index(&mut viewer);
        drop(viewer.frame(window()));
        viewer.pane_command(PaneCommand::Switch, window());
        assert_eq!(
            viewer.document.view().rows()[0].cells().get(0),
            Some("id;name")
        );
        drop(viewer);
        clean_memory_files(&path, &settings);
    }

    #[test]
    fn split_panes_share_projection_and_return_to_the_source_order() {
        use nene_ledger_core::pane_command::PaneCommand;
        let path = fixture("pane-projection", b"id,amount\n1,2\n2,10\n3,10\n4,bad\n");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        viewer.pane_command(PaneCommand::SideBySide, window());
        drop(viewer.frame(window()));
        query_table(&mut viewer, ":sort 2 num desc; filter 2 num >= 2");
        drop(viewer.frame(window()));
        viewer.pane_command(PaneCommand::Switch, window());
        assert!(viewer.document.projected());
        viewer.intent(Intent::SelectAll, window());
        let visible = viewer.intent(Intent::Copy, window()).unwrap();
        assert_eq!(
            visible.as_str().lines().collect::<Vec<_>>(),
            ["2\t10", "3\t10", "x\t2"]
        );
        viewer.intent(Intent::Cancel, window());
        viewer.pane_command(PaneCommand::Switch, window());
        assert!(!viewer.document.projected());
        assert_eq!(viewer.document.view().rows().len(), 4);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn separate_panes_lock_formula_input_and_share_committed_history() {
        use nene_ledger_core::pane_command::PaneCommand;
        let first = fixture("pane-formula-first", b"id,name\n1,one\n2,two\n");
        let second = fixture("pane-formula-second", b"id,name\n3,three\n4,four\n");
        let mut viewer = edited_viewer(&first);
        finish_index(&mut viewer);
        viewer.open_other(&second, window());
        finish_index(&mut viewer);
        viewer.intent(Intent::OpenPalette, window());
        viewer.open_columns(ColumnTask::Formula(FormulaPlace::Right));
        viewer.intent(
            Intent::Point {
                at: PixelPoint::new(45, 35),
                mode: SelectionMode::Collapse,
            },
            window(),
        );
        assert_eq!(viewer.reader.path(), Some(second.as_path()));
        viewer.intent(Intent::Cancel, window());
        viewer.intent(Intent::OpenPalette, window());
        viewer.open_columns(ColumnTask::Formula(FormulaPlace::Right));
        let formula = "label = [#2]&\"suffix\"";
        viewer.commit_text(formula, window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.palette.is_none());
        assert!(viewer.document.has_unsaved());
        viewer.pane_command(PaneCommand::Switch, window());
        assert_eq!(viewer.reader.path(), Some(first.as_path()));
        assert_eq!(viewer.formula_history, [formula]);
        drop(viewer);
        std::fs::remove_file(first).unwrap();
        std::fs::remove_file(second).unwrap();
    }

    #[test]
    fn separate_panes_clipboard_and_fullscreen_keep_the_edit_target() {
        use nene_ledger_core::pane_command::PaneCommand;
        let first = fixture("pane-copy", b"id,name\n1,one\n2,two\n");
        let second = fixture("pane-paste", b"id,name\n3,three\n4,four\n");
        let mut viewer = edited_viewer(&first);
        finish_index(&mut viewer);
        let copied = viewer.intent(Intent::Copy, window()).unwrap();
        assert_eq!(copied.as_str(), "2\r\n");
        viewer.open_other(&second, window());
        finish_index(&mut viewer);
        viewer.paste(copied.as_str(), window());
        let before = viewer.document.pane_position();
        viewer.intent(Intent::Root(RootCommand::ToggleFullscreen), window());
        assert!(viewer.take_fullscreen_toggle());
        assert_eq!(viewer.document.pane_position(), before);
        assert_eq!(viewer.reader.path(), Some(second.as_path()));
        assert_eq!(
            viewer.intent(Intent::Copy, window()).unwrap().as_str(),
            "2\r\n"
        );
        viewer.intent(Intent::Undo, window());
        assert_eq!(
            viewer.intent(Intent::Copy, window()).unwrap().as_str(),
            "3\r\n"
        );
        viewer.pane_command(PaneCommand::Switch, window());
        assert_eq!(
            viewer.intent(Intent::Copy, window()).unwrap().as_str(),
            "2\r\n"
        );
        drop(viewer);
        std::fs::remove_file(first).unwrap();
        std::fs::remove_file(second).unwrap();
    }

    #[test]
    fn separate_panes_sync_stops_at_shorter_file_and_can_be_disabled() {
        use nene_ledger_application::scroll::Scroll;
        use nene_ledger_core::pane_command::PaneCommand;
        let first = fixture(
            "pane-long",
            format!("id,name\n{}", "1,one\n".repeat(150)).as_bytes(),
        );
        let second = fixture(
            "pane-short",
            format!("id,name\n{}", "2,two\n".repeat(40)).as_bytes(),
        );
        let mut viewer = edited_viewer(&first);
        finish_index(&mut viewer);
        viewer.open_other(&second, window());
        finish_index(&mut viewer);
        viewer.pane_command(PaneCommand::Switch, window());
        viewer.pane_command(PaneCommand::ToggleSync, window());
        viewer.intent(Intent::Scroll(Scroll::Down { rows: 80 }), window());
        drop(viewer.frame(window()));
        let short = viewer.other_table().unwrap().document.view().first_body();
        assert!((1..40).contains(&short));
        assert_eq!(viewer.document.view().first_body(), 80);
        viewer.pane_command(PaneCommand::ToggleSync, window());
        viewer.intent(Intent::Scroll(Scroll::Up { rows: 80 }), window());
        drop(viewer.frame(window()));
        assert_eq!(viewer.document.view().first_body(), 0);
        assert_eq!(
            viewer.other_table().unwrap().document.view().first_body(),
            short
        );
        drop(viewer);
        std::fs::remove_file(first).unwrap();
        std::fs::remove_file(second).unwrap();
    }

    #[test]
    fn switching_to_a_replaced_pane_asks_before_reading_and_keeps_the_edit() {
        let first = fixture("outside-first", b"id,name\n1,one\n2,two\n");
        let second = fixture("outside-second", b"id,name\n3,three\n4,four\n");
        let mut viewer = edited_viewer(&first);
        finish_index(&mut viewer);
        viewer.open_other(&second, window());
        finish_index(&mut viewer);
        let external = b"id,name\n9,external\n";
        replace(&first, external);
        assert!(!viewer.document.outside_question());
        viewer.switch_pane(window());
        assert!(viewer.document.outside_question());
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.document.has_unsaved());
        assert!(!viewer.document.outside_question());
        assert_eq!(std::fs::read(&first).unwrap(), external);
        drop(viewer);
        std::fs::remove_file(first).unwrap();
        std::fs::remove_file(second).unwrap();
    }

    #[test]
    fn activation_protects_a_rewritten_neighbor_during_synchronized_scrolling() {
        use nene_ledger_core::pane_command::PaneCommand;
        let first = fixture("outside-sync-first", b"id,name\n1,one\n2,two\n");
        let second = fixture("outside-sync-second", b"id,name\n3,three\n4,four\n");
        let mut viewer = edited_viewer(&first);
        finish_index(&mut viewer);
        viewer.open_other(&second, window());
        finish_index(&mut viewer);
        let external = b"id,name\n9,external\n";
        std::fs::write(&first, external).unwrap();
        viewer.activated(window());
        assert!(viewer.other_table().unwrap().document.outside_question());
        assert!(!viewer.document.outside_question());
        viewer.pane_command(PaneCommand::ToggleSync, window());
        drop(viewer.frame(window()));
        viewer.switch_pane(window());
        assert_eq!(viewer.document.view().rows()[0].cells().get(1), Some("one"));
        assert!(viewer.document.outside_question());
        assert_eq!(
            viewer.document.apply(Intent::Confirm, window()),
            DocumentEffect::Stay
        );
        assert!(viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&first).unwrap(), external);
        drop(viewer);
        std::fs::remove_file(first).unwrap();
        std::fs::remove_file(second).unwrap();
    }

    #[test]
    fn neighbor_save_as_reserves_the_new_path_until_the_job_finishes() {
        let first = fixture("reserved-first", b"id,name\n1,one\n2,two\n");
        let second = fixture("reserved-second", b"id,name\n3,three\n4,four\n");
        let target = first.with_extension("new.csv");
        assert!(!target.exists());
        let mut viewer = edited_viewer(&first);
        finish_index(&mut viewer);
        viewer.open_other(&second, window());
        finish_index(&mut viewer);
        viewer.paste("005", window());
        viewer.start_saving_as(&target);
        assert!(viewer.saving.is_some());
        viewer.switch_pane(window());
        viewer.start_saving_as(&target);
        assert!(viewer.saving.is_none());
        assert!(viewer.document.has_unsaved());
        wait_for_neighbor_save(&mut viewer);
        assert!(viewer.reserved_by_other(&target));
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"id,name\n005,three\n4,four\n"
        );
        drop(viewer);
        std::fs::remove_file(first).unwrap();
        std::fs::remove_file(second).unwrap();
        std::fs::remove_file(target).unwrap();
    }

    fn wait_for_neighbor_save(viewer: &mut Viewer) {
        for _attempt in 0_u32..1000 {
            viewer.refresh(window());
            if viewer
                .other_table()
                .is_some_and(|other| other.saving.is_none())
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    #[test]
    fn separate_panes_write_only_the_target_even_after_switching() {
        use nene_ledger_core::pane_command::PaneCommand;
        let bytes = b"id,name\n1,one\n2,two\n";
        let first = fixture("pane-save-first", bytes);
        let second = fixture("pane-save-second", b"id,name\n3,three\n4,four\n");
        let mut viewer = edited_viewer(&first);
        finish_index(&mut viewer);
        viewer.open_other(&second, window());
        finish_index(&mut viewer);
        viewer.paste("005", window());
        viewer.start_saving_as(&first);
        assert!(viewer.saving.is_none());
        assert!(viewer.document.has_unsaved());
        viewer.start_saving();
        assert!(viewer.saving.is_some());
        viewer.intent(
            Intent::Root(RootCommand::Pane(PaneCommand::Switch)),
            window(),
        );
        wait_for_neighbor_save(&mut viewer);
        assert_eq!(viewer.reader.path(), Some(first.as_path()));
        assert!(viewer.document.has_unsaved());
        assert!(!viewer.other_table().unwrap().document.has_unsaved());
        drop(viewer);
        assert_eq!(std::fs::read(&first).unwrap(), bytes);
        assert_eq!(
            std::fs::read(&second).unwrap(),
            b"id,name\n005,three\n4,four\n"
        );
        std::fs::remove_file(first).unwrap();
        std::fs::remove_file(second).unwrap();
    }

    fn verify_neighbor_undo(viewer: &mut Viewer) {
        assert!(!viewer.document.has_unsaved());
        viewer.paste("005", window());
        assert!(viewer.document.has_unsaved());
        viewer.intent(Intent::Undo, window());
        assert!(!viewer.document.has_unsaved());
    }

    #[test]
    fn separate_panes_keep_edits_undo_and_close_prompts_with_their_sources() {
        use nene_ledger_core::pane_command::PaneCommand;
        let first = fixture("pane-first", b"id,name\n1,one\n2,two\n");
        let second = fixture("pane-second", b"id,name\n3,three\n4,four\n");
        let mut viewer = edited_viewer(&first);
        finish_index(&mut viewer);
        viewer.open_other(&second, window());
        finish_index(&mut viewer);
        assert_eq!(viewer.reader.path(), Some(second.as_path()));
        verify_neighbor_undo(&mut viewer);
        viewer.paste("006", window());
        viewer.intent(
            Intent::Root(RootCommand::Pane(PaneCommand::Close)),
            window(),
        );
        assert_eq!(viewer.document.close_state(), CloseState::Asking);
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.other_table().is_some());
        assert!(!viewer.close());
        viewer.intent(Intent::Type('d'), window());
        assert_eq!(viewer.reader.path(), Some(first.as_path()));
        assert_eq!(viewer.document.close_state(), CloseState::Asking);
        viewer.intent(Intent::Cancel, window());
        assert!(!viewer.finished());
        assert!(viewer.document.has_unsaved());
        drop(viewer);
        assert_eq!(
            std::fs::read(&second).unwrap(),
            b"id,name\n3,three\n4,four\n"
        );
        std::fs::remove_file(first).unwrap();
        std::fs::remove_file(second).unwrap();
    }

    fn click_right_cell(viewer: &mut Viewer) {
        use nene_ledger_core::draw_command::DrawCommand;
        let frame = viewer.frame(window());
        let cells: Vec<_> = frame
            .commands()
            .iter()
            .filter_map(|item| {
                if let DrawCommand::Text { text, baseline, .. } = item
                    && text == "one"
                {
                    return Some(*baseline);
                }
                None
            })
            .collect();
        assert_eq!(cells.len(), 2);
        let at = cells.into_iter().max_by_key(|at| at.x()).unwrap();
        viewer.intent(
            Intent::Point {
                at,
                mode: nene_ledger_application::selection_mode::SelectionMode::Collapse,
            },
            window(),
        );
    }

    #[test]
    fn split_panes_share_edits_but_keep_independent_selections() {
        use nene_ledger_core::draw_command::DrawCommand;
        use nene_ledger_core::pane_command::PaneCommand;
        let bytes = b"id,name\n1,one\n2,two\n";
        let path = fixture("split-shared", bytes);
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        viewer
            .document
            .set_detail(nene_ledger_application::detail_pane::DetailPane::Closed);
        let command = |action| Intent::Root(RootCommand::Pane(action));
        viewer.intent(command(PaneCommand::SideBySide), window());
        let before = viewer.document.selection();
        click_right_cell(&mut viewer);
        assert!(viewer.pair.as_ref().unwrap().second);
        assert_ne!(viewer.document.selection(), before);
        viewer.intent(Intent::Type('z'), window());
        viewer.intent(Intent::Confirm, window());
        viewer.intent(command(PaneCommand::Switch), window());
        assert_eq!(viewer.document.selection(), before);
        let edited = viewer.frame(window());
        assert_eq!(
            edited
                .commands()
                .iter()
                .filter(|c| matches!(c, DrawCommand::Text { text, .. } if text == "z"))
                .count(),
            2
        );
        viewer.intent(Intent::Undo, window());
        viewer.intent(command(PaneCommand::Stacked), window());
        let restored = viewer.frame(window());
        assert_eq!(
            restored
                .commands()
                .iter()
                .filter(|c| matches!(c, DrawCommand::Text { text, .. } if text == "one"))
                .count(),
            2
        );
        viewer.intent(command(PaneCommand::Close), window());
        assert!(viewer.pair.is_none());
        drop(viewer);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        std::fs::remove_file(path).unwrap();
    }

    fn first_width(viewer: &Viewer) -> u32 {
        let pair = viewer.pair.as_ref().unwrap();
        window()
            .split(pair.split, pair.ratio)
            .0
            .client()
            .size()
            .width()
    }

    fn split_viewer(name: &str) -> (Viewer, std::path::PathBuf) {
        use nene_ledger_core::pane_command::PaneCommand;
        let path = fixture(name, b"id,name\n1,one\n2,two\n");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        viewer.intent(
            Intent::Root(RootCommand::Pane(PaneCommand::SideBySide)),
            window(),
        );
        (viewer, path)
    }

    fn grip_point(viewer: &Viewer) -> PixelPoint {
        let pair = viewer.pair.as_ref().unwrap();
        let grip = window().split_grip(pair.split, pair.ratio);
        PixelPoint::new(grip.origin().x(), 300)
    }

    fn drag_divider(viewer: &mut Viewer, x: i32) {
        let press = Intent::Point {
            at: grip_point(viewer),
            mode: SelectionMode::Collapse,
        };
        viewer.intent(press, window());
        let at = nene_ledger_core::pointer_point::PointerPoint::new(x, 300);
        viewer.intent(Intent::Drag { at }, window());
    }

    #[test]
    fn dragging_the_divider_resizes_panes_without_touching_cells() {
        use nene_ledger_application::pointer_shape::PointerShape;
        let (mut viewer, path) = split_viewer("split-drag");
        let half = first_width(&viewer);
        let selection = viewer.document.selection();
        assert!(viewer.hover(Some(grip_point(&viewer)), window()));
        assert_eq!(viewer.pointer_shape(), PointerShape::ColumnResize);
        drag_divider(&mut viewer, 250);
        assert!(first_width(&viewer) < half);
        // Esc はドラッグを始める前に戻す。
        viewer.intent(Intent::Cancel, window());
        assert_eq!(first_width(&viewer), half);
        drag_divider(&mut viewer, 250);
        viewer.intent(Intent::Release, window());
        let narrow = first_width(&viewer);
        assert!(narrow < half);
        // 区切りを押しても、ペインも選択も変わらない。窓の大きさが変わっても割合を保つ。
        assert!(!viewer.pair.as_ref().unwrap().second);
        assert_eq!(viewer.document.selection(), selection);
        viewer.resized(window());
        assert_eq!(first_width(&viewer), narrow);
        // ダブルクリックで半分に戻す。
        viewer.intent(
            Intent::DoubleClick {
                at: grip_point(&viewer),
                count: nene_ledger_application::click_count::ClickCount::Second,
            },
            window(),
        );
        assert_eq!(first_width(&viewer), half);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    /// 区切りの（前, 後）で、強調の色で塗った所があるか。タイトルバーは除く。
    fn accented_sides(viewer: &mut Viewer) -> (bool, bool) {
        let accent = viewer.preferences.theme().palette().cursor();
        let pair = viewer.pair.as_ref().unwrap();
        let line = window().split(pair.split, pair.ratio).1.origin();
        let frame = viewer.frame(window());
        let (mut before, mut after) = (false, false);
        for command in frame.commands() {
            if let nene_ledger_core::draw_command::DrawCommand::Fill { rect, color } = command
                && *color == accent
                && rect.origin().y() >= line.y()
            {
                before |= rect.origin().x() < line.x();
                after |= rect.origin().x() >= line.x();
            }
        }
        (before, after)
    }

    #[test]
    fn only_the_active_pane_carries_the_accent_colour() {
        use nene_ledger_core::pane_command::PaneCommand;
        let (mut viewer, path) = split_viewer("split-accent");
        assert_eq!(accented_sides(&mut viewer), (true, false));
        viewer.intent(
            Intent::Root(RootCommand::Pane(PaneCommand::Switch)),
            window(),
        );
        assert_eq!(accented_sides(&mut viewer), (false, true));
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn pane_size_commands_replace_dragging_for_the_active_pane() {
        use nene_ledger_core::pane_command::PaneCommand;
        let (mut viewer, path) = split_viewer("split-keys");
        let command = |action| Intent::Root(RootCommand::Pane(action));
        let half = first_width(&viewer);
        viewer.intent(command(PaneCommand::Enlarge), window());
        assert!(first_width(&viewer) > half);
        viewer.intent(command(PaneCommand::Equalize), window());
        assert_eq!(first_width(&viewer), half);
        viewer.intent(command(PaneCommand::Shrink), window());
        assert!(first_width(&viewer) < half);
        viewer.intent(command(PaneCommand::Equalize), window());
        // 後のペインで操作中なら、大きくするのは後のペイン。
        viewer.intent(command(PaneCommand::Switch), window());
        viewer.intent(command(PaneCommand::Enlarge), window());
        assert!(first_width(&viewer) < half);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn fullscreen_preserves_pending_edit_and_selection_from_key_and_palette() {
        let path = fixture("fullscreen", b"a,b\n1,2\n3,4\n");
        let mut viewer = edited_viewer(&path);
        viewer.intent(Intent::Type('q'), window());
        let before = viewer.document.selection();
        viewer.intent(Intent::Root(RootCommand::ToggleFullscreen), window());
        assert!(viewer.take_fullscreen_toggle());
        assert!(!viewer.take_fullscreen_toggle());
        viewer.resized(window());
        assert_eq!(viewer.document.selection(), before);
        assert_eq!(viewer.document.editor().unwrap().field().text(), "q");
        viewer.intent(Intent::Cancel, window());
        viewer.intent(Intent::SelectRows, window());
        let selected = viewer.document.selection();
        palette_command(&mut viewer, "fullscreen");
        assert!(viewer.take_fullscreen_toggle());
        assert_eq!(viewer.document.selection(), selected);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn counted_insert_preserves_header_and_round_trips_in_one_step_per_axis() {
        let path = fixture("counted-save", b"id,value\n1,a\n2,b\n");
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        palette_command(&mut viewer, ":below 100");
        viewer.intent(Intent::Undo, window());
        assert!(!viewer.document.has_unsaved());
        viewer.intent(Intent::Redo, window());
        palette_command(&mut viewer, ":right 5");
        assert_eq!(viewer.document.widths().columns().len(), 7);
        viewer.intent(Intent::Undo, window());
        assert_eq!(viewer.document.widths().columns().len(), 2);
        viewer.intent(Intent::Redo, window());
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        let saved = std::fs::read_to_string(&path).unwrap();
        check_counted_rows(&saved);
        assert!(!viewer.document.has_unsaved());
        assert_eq!(viewer.document.widths().columns().len(), 7);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn check_counted_rows(saved: &str) {
        let lines = saved.lines().collect::<Vec<_>>();
        assert_eq!(lines.len(), 103);
        assert_eq!(lines[0], "id,,,,,,value");
        assert_eq!(lines[1], "1,,,,,,a");
        assert!(lines[2..102].iter().all(|line| *line == ",,,,,,"));
        assert_eq!(lines[102], "2,,,,,,b");
    }

    #[test]
    fn counted_insert_rejects_bad_counts_read_only_and_projected_views() {
        let path = fixture("counted-guards", b"id,value\n1,a\n2,b\n");
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":above 0", window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.palette.is_some());
        viewer.intent(Intent::Cancel, window());
        viewer.intent(Intent::ToggleReadOnly, window());
        palette_command(&mut viewer, ":left 2");
        assert!(!viewer.document.has_unsaved());
        viewer.intent(Intent::ToggleReadOnly, window());
        for query in [":sort 1 num desc", ":filter 1 num >= 2"] {
            query_table(&mut viewer, query);
            palette_command(&mut viewer, ":above 2");
            palette_command(&mut viewer, ":left 2");
            assert!(!viewer.document.has_unsaved());
            palette_command(&mut viewer, ":clear");
        }
        palette_command(&mut viewer, ":above 2");
        palette_command(&mut viewer, ":left 2");
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b",,id,value\n,,,\n,,,\n,,1,a\n,,2,b\n"
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn row_visibility_survives_filter_clear_and_preserves_hidden_edits_on_save() {
        let bytes = b"amount,id\n360,a\n1000,b\n300,c\n";
        let path = fixture("row-visibility-save", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":sort 1 num desc");
        palette_command(&mut viewer, ":hide");
        palette_command(&mut viewer, ":clear");
        assert!(viewer.document.projected());
        assert!(!viewer.document.has_unsaved());
        viewer.intent(Intent::SelectColumns, window());
        check_frame_text(&viewer, "合計 660");
        viewer.intent(Intent::SelectColumns, window());
        finish_column_totals(&mut viewer);
        check_frame_text(&viewer, "合計 1,660");
        palette_command(&mut viewer, ":show all");
        assert!(!viewer.document.projected());
        viewer.intent(Intent::SelectColumns, window());
        check_frame_text(&viewer, "合計 1,660");
        query_table(&mut viewer, ":filter 1 num >= 1000");
        viewer.intent(Intent::Type('9'), window());
        viewer.intent(Intent::Confirm, window());
        palette_command(&mut viewer, ":hide 3");
        viewer.intent(Intent::Cancel, window());
        viewer.intent(Intent::SelectColumns, window());
        let copy = viewer.intent(Intent::Copy, window()).unwrap();
        assert_eq!(copy.as_str().lines().collect::<Vec<_>>(), ["360", "300"]);
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"amount,id\n360,a\n9,b\n300,c\n"
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn row_visibility_recovers_after_hiding_every_row_and_respects_the_filter() {
        let bytes = b"id,n\n1,a\n2,b\n3,c\n4,d\n5,e\n6,f\n7,g\n";
        let path = fixture("row-visibility", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        let ids = |table: &mut Viewer| {
            table.intent(Intent::SelectColumns, window());
            let copy = table.intent(Intent::Copy, window()).unwrap();
            copy.as_str().lines().collect::<Vec<_>>().join(",")
        };
        palette_command(&mut viewer, ":hide 2-4");
        palette_command(&mut viewer, ":hide 8");
        assert_eq!(ids(&mut viewer), "4,5,6");
        palette_command(&mut viewer, ":show 2-4");
        assert_eq!(ids(&mut viewer), "1,2,3,4,5,6");
        query_table(&mut viewer, ":filter 1 num >= 5");
        palette_command(&mut viewer, ":show all");
        assert_eq!(ids(&mut viewer), "5,6,7");
        palette_command(&mut viewer, ":clear");
        palette_command(&mut viewer, ":hide 1-8");
        assert!(viewer.document.view().rows().is_empty());
        palette_command(&mut viewer, ":show all");
        assert_eq!(ids(&mut viewer), "1,2,3,4,5,6,7");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_totals_cancel_restart_and_switch_columns_before_delivery() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = format!("amount,price\n{}0,-0.25\n", "1,2.5\n".repeat(100_001));
        let path = fixture("restart-column", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        viewer.intent(Intent::SelectColumns, window());
        assert!(viewer.totals.is_some());
        viewer.intent(Intent::Cancel, window());
        finish_column_totals(&mut viewer);
        check_frame_text(&viewer, "合計の計算をやめました");
        viewer.intent(Intent::SelectColumns, window());
        assert!(
            viewer.totals.is_some(),
            "reselecting the column should resume the calculation"
        );
        viewer.intent(
            Intent::Move {
                step: CursorStep::Right,
                mode: SelectionMode::Collapse,
            },
            window(),
        );
        viewer.intent(Intent::SelectColumns, window());
        finish_column_totals(&mut viewer);
        check_frame_text(&viewer, "price（全行）");
        check_frame_text(&viewer, "合計 250,002.25");
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_totals_replace_an_inflight_job_over_the_row_limit() {
        let bytes = format!("amount,id\n{}1000,b\n", "1,a\n".repeat(100_001));
        let path = fixture("large-column-totals", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        // 最初の値を 1 から 2 に直す。絞り込みも両方の合計もこの値を使う。
        viewer.intent(Intent::Type('2'), window());
        viewer.intent(Intent::Confirm, window());
        query_table(&mut viewer, ":filter 1 num <= 2");
        viewer.intent(Intent::SelectColumns, window());
        assert!(viewer.totals.is_some());
        viewer.intent(Intent::SelectColumns, window());
        finish_column_totals(&mut viewer);
        check_frame_text(&viewer, "合計 101,002");
        viewer.intent(Intent::SelectColumns, window());
        finish_column_totals(&mut viewer);
        check_frame_text(&viewer, "合計 100,002");
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn open_calculation(viewer: &mut Viewer) {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":calc", window());
    }

    fn request_details(viewer: &mut Viewer) {
        open_calculation(viewer);
        viewer.commit_text(" more", window());
        assert!(viewer.intent(Intent::Copy, window()).is_none());
        viewer.intent(Intent::Confirm, window());
        finish_column_totals(viewer);
    }

    #[test]
    fn calculation_more_tracks_visible_and_all_rows_and_their_edits() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = b"price,id\n1,a\n001,a\n6,b\n8,b\ntext,c\n,c\n";
        let path = fixture("calc-more", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        viewer.intent(Intent::Type('9'), window());
        viewer.intent(Intent::Confirm, window());
        query_table(&mut viewer, ":filter 2 text = a");
        viewer.intent(Intent::SelectColumns, window());
        request_details(&mut viewer);
        assert_eq!(viewer.intent(Intent::Copy, window()).unwrap().as_str(), "5");
        summary_move(&mut viewer, CursorStep::Down);
        assert_eq!(viewer.intent(Intent::Copy, window()).unwrap().as_str(), "2");
        viewer.intent(Intent::Cancel, window());
        viewer.intent(Intent::SelectColumns, window());
        finish_column_totals(&mut viewer);
        request_details(&mut viewer);
        assert_eq!(viewer.intent(Intent::Copy, window()).unwrap().as_str(), "7");
        summary_move(&mut viewer, CursorStep::Down);
        assert_eq!(viewer.intent(Intent::Copy, window()).unwrap().as_str(), "5");
        viewer.intent(Intent::Cancel, window());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn calculation_rounding_uses_the_active_range_and_copies_only_valid_choices() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = b"x,id\n-125,a\n-165,b\n?,c\n";
        let path = fixture("calc-rounded", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        viewer.intent(Intent::SelectColumns, window());
        open_calculation(&mut viewer);
        viewer.commit_text(" average ", window());
        assert!(viewer.intent(Intent::Copy, window()).is_none());
        viewer.commit_text("-1", window());
        assert_eq!(
            viewer.intent(Intent::Copy, window()).unwrap().as_str(),
            "-150"
        );
        summary_move(&mut viewer, CursorStep::Down);
        assert_eq!(
            viewer.intent(Intent::Copy, window()).unwrap().as_str(),
            "-140"
        );
        summary_move(&mut viewer, CursorStep::Down);
        assert_eq!(
            viewer.intent(Intent::Copy, window()).unwrap().as_str(),
            "-150"
        );
        viewer.intent(Intent::Cancel, window());
        assert!(!viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn calculation_palette_follows_the_column_scope_and_copies_only_the_value() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = b"amount,id\n360,a\n1000,b\n300,c\ntext,d\n";
        let path = fixture("calc-scope", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        open_calculation(&mut viewer);
        assert!(viewer.intent(Intent::Copy, window()).is_none());
        viewer.intent(Intent::Cancel, window());
        query_table(&mut viewer, ":filter 1 num <= 360");
        viewer.intent(Intent::SelectColumns, window());
        open_calculation(&mut viewer);
        assert_eq!(
            viewer.intent(Intent::Copy, window()).unwrap().as_str(),
            "660"
        );
        summary_move(&mut viewer, CursorStep::Down);
        assert_eq!(
            viewer.intent(Intent::Copy, window()).unwrap().as_str(),
            "330"
        );
        viewer.intent(Intent::Cancel, window());
        viewer.intent(Intent::SelectColumns, window());
        open_calculation(&mut viewer);
        finish_column_totals(&mut viewer);
        let lines = viewer.palette.as_ref().unwrap().state().preview().join(" ");
        assert!(lines.contains("数でない 1"), "{lines}");
        assert_eq!(
            viewer.intent(Intent::Copy, window()).unwrap().as_str(),
            "1660"
        );
        viewer.intent(Intent::Cancel, window());
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_totals_switch_scope_without_changing_filter_copy_or_file() {
        let bytes = b"amount,id\n360,a\n1000,b\n300,c\n";
        let path = fixture("column-totals", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":filter 1 num <= 360");
        viewer.intent(Intent::SelectColumns, window());
        check_frame_text(&viewer, "合計 660");
        viewer.intent(Intent::SelectColumns, window());
        assert!(viewer.totals.is_some());
        finish_column_totals(&mut viewer);
        check_frame_text(&viewer, "合計 1,660");
        let text = viewer.intent(Intent::Copy, window()).unwrap();
        assert_eq!(text.as_str().lines().collect::<Vec<_>>(), ["360", "300"]);
        viewer.intent(Intent::SelectColumns, window());
        check_frame_text(&viewer, "合計 660");
        assert!(viewer.document.projected());
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn preview_transform(viewer: &mut Viewer, command: &str) {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(command, window());
        viewer.intent(Intent::Confirm, window());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while viewer.row_job.is_some() {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
    }

    #[test]
    fn transform_confirmation_drops_stale_read_only_and_zero_change_results() {
        let path = fixture("transform-confirm", b"id,name\n1,abc\n2,def\n");
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        preview_transform(&mut viewer, ":transform 2 lower");
        assert!(!viewer.transform_command());
        viewer.intent(Intent::Cancel, window());
        preview_transform(&mut viewer, ":transform 2 upper");
        viewer.document.apply(Intent::ToggleReadOnly, window());
        assert!(!viewer.transform_command());
        viewer.document.apply(Intent::ToggleReadOnly, window());
        viewer.intent(Intent::Cancel, window());
        preview_transform(&mut viewer, ":transform 2 upper");
        viewer.document.apply(Intent::Type('z'), window());
        viewer.document.apply(Intent::Confirm, window());
        assert!(!viewer.transform_command());
        viewer.intent(Intent::Cancel, window());
        viewer.intent(Intent::Undo, window());
        assert!(!viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn transform_apply_needs_confirmation_then_undo_redo_and_save_keep_other_bytes() {
        let original = b"\xef\xbb\xbfid,name\r\n1,\"abc\"\n2,XYZ\r\n3,def";
        let path = fixture("transform-apply", original);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        preview_transform(&mut viewer, ":transform 2 upper");
        let lines = viewer.palette.as_ref().unwrap().state().preview();
        assert_eq!(lines.len(), 4, "{lines:?}");
        assert!(lines[0].starts_with("2 / 3 "));
        assert!(!viewer.document.has_unsaved());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        viewer.intent(Intent::Undo, window());
        assert!(!viewer.document.has_unsaved());
        viewer.intent(Intent::Redo, window());
        assert!(viewer.document.has_unsaved());
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"\xef\xbb\xbfid,name\r\n1,\"ABC\"\n2,XYZ\r\n3,DEF"
        );
        assert!(!viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn transform_remove_one_invisible_keeps_bom_header_joiner_and_other_spaces() {
        let bytes =
            "\u{feff}id,h\u{200b}\r\n1,a\u{200b}b\u{200b}\r\n2,👩\u{200d}💻\u{a0}\u{feff}\t";
        let path = fixture("transform-remove", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        preview_transform(&mut viewer, ":transform 2 remove U+200B");
        let lines = viewer.palette.as_ref().unwrap().state().preview();
        assert!(lines[0].starts_with("1 / 2 "), "{lines:?}");
        assert!(lines[1].contains("\\u{200b}"));
        viewer.intent(Intent::Confirm, window());
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            bytes.replace("a\u{200b}b\u{200b}", "ab")
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn transform_replace_blocks_overflow_and_saves_captures_once() {
        let data = format!("id,x1\n1,x12\n2,X24\n3,{}\n4\n", "a".repeat(2048));
        let path = fixture("transform-replace", data.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        let command = format!(":transform 2 regex [ax],{}", "b".repeat(513));
        preview_transform(&mut viewer, &command);
        let lines = viewer.palette.as_ref().unwrap().state().preview();
        assert!(lines[1].contains("1 MiB"), "{lines:?}");
        assert!(!viewer.transform_command());
        assert!(!viewer.document.has_unsaved());
        viewer.intent(Intent::Cancel, window());
        preview_transform(&mut viewer, ":transform 2 regex x([0-9]+),ID-$1");
        viewer.intent(Intent::Confirm, window());
        preview_transform(&mut viewer, ":transform 2 replace ID,IID");
        viewer.intent(Intent::Confirm, window());
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            data.replace("1,x12", "1,IID-12").as_bytes()
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn transform_width_quotes_new_csv_delimiters_and_preserves_other_bytes() {
        for (mode, before, after) in [
            ("narrow", "Ａ，Ｂ＂ガパ　①", "\"A,B\"\"ｶﾞﾊﾟ ①\""),
            ("wide", "A Bｶﾞﾊﾟ①", "Ａ　Ｂガパ①"),
        ] {
            let data =
                |value| format!("\u{feff}id,Ａa,tag\r\n001,{value},\"東京,x\"\n2,あ,Ｘ\r\n3");
            let path = fixture(mode, data(before).as_bytes());
            let mut viewer = edited_viewer(&path);
            viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
            finish_index(&mut viewer);
            preview_transform(&mut viewer, &format!(":transform 2 {mode}"));
            let lines = viewer.palette.as_ref().unwrap().state().preview();
            assert!(lines[0].starts_with("1 / 3 "), "{lines:?}");
            viewer.intent(Intent::Confirm, window());
            viewer.intent(Intent::Save, window());
            finish_memory_save(&mut viewer);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), data(after));
            drop(viewer);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn transform_date_counts_unreadable_before_saving_and_preserves_clock() {
        let data = b"id,day\n1,01/02/2026\n2,2025-02-29\n3,2024.2.29T0:05\n4,\n5\n6,2026-02-01\n";
        let path = fixture("transform-date", data);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        preview_transform(&mut viewer, ":transform 2 date dmy iso");
        let lines = viewer.palette.as_ref().unwrap().state().preview();
        assert!(lines[0].starts_with("2 / 6 "), "{lines:?}");
        assert!(lines[1].starts_with("D/M/Y  ·  1 "), "{lines:?}");
        assert!(lines[2].contains("2026-02-01"));
        viewer.intent(Intent::Confirm, window());
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"id,day\n1,2026-02-01\n2,2025-02-29\n3,2024-02-29T0:05\n4,\n5\n6,2026-02-01\n"
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn transform_case_and_spaces_save_only_explicit_changes() {
        for (rule, expected) in [
            ("upper", "ABC  D"),
            ("first", "ABc  d"),
            ("lower", "abc  d"),
            ("compact", "aBc d"),
            ("trim", "aBc  d"),
        ] {
            let path = fixture("transform-rules", b"id,name\n1,aBc  d\n2,  \n");
            let mut viewer = edited_viewer(&path);
            viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
            finish_index(&mut viewer);
            preview_transform(&mut viewer, &format!(":transform 2 {rule}"));
            viewer.intent(Intent::Confirm, window());
            assert!(viewer.palette.is_none(), "{rule}");
            viewer.intent(Intent::Save, window());
            finish_memory_save(&mut viewer);
            let spaces = match rule {
                "compact" => " ",
                "trim" => "",
                _ => "  ",
            };
            assert_eq!(
                std::fs::read_to_string(&path).unwrap(),
                format!("id,name\n1,{expected}\n2,{spaces}\n"),
                "{rule}"
            );
            drop(viewer);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn transform_preview_includes_edits_and_hidden_rows_without_replacing_projection() {
        let bytes = b"id,amount\nZ,1\na,2\nY,3\n";
        let path = fixture("transform-preview", bytes);
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        query_table(&mut viewer, ":filter 2 num = 3");
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":transform 1 upper", window());
        viewer.intent(Intent::Confirm, window());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while viewer.row_job.is_some() {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        let lines = viewer.palette.as_ref().unwrap().state().preview();
        assert!(lines[0].starts_with("2 / 3 "), "{lines:?}");
        assert_eq!(lines[1], r#""x" → "X""#);
        viewer.intent(Intent::Cancel, window());
        assert_eq!(viewer.document.export_counts(), Some((3, 1)));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn row_query_regex_range_rejects_broken_input_without_losing_results() {
        let bytes = "id,amount\nZ,1\nＡ１,2\na2,3\na3,4\n";
        let path = fixture("regex-range", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        query_table(
            &mut viewer,
            ":filter 1 text regex ^(x|a[0-9])$; filter 2 num between 1..3; sort 2 num desc",
        );
        assert_eq!(viewer.document.export_counts(), Some((4, 3)));
        assert_eq!(viewer.document.cursor_target().record(), 3);
        for invalid in [":filter 1 text not regex [", ":filter 2 num between 3..1"] {
            viewer.intent(Intent::OpenPalette, window());
            viewer.commit_text(invalid, window());
            viewer.intent(Intent::Confirm, window());
            assert!(viewer.palette.is_some() && viewer.row_job.is_none());
            viewer.intent(Intent::Cancel, window());
            assert_eq!(viewer.document.export_counts(), Some((4, 3)));
        }
        assert!(viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn row_query_table_uses_edits_and_returns_to_original_order() {
        let bytes = b"id,amount\n1,2\n2,10\n3,10\n4,bad\n";
        let path = fixture("row-query", bytes);
        let mut viewer = edited_viewer(&path);
        query_table(&mut viewer, ":sort 2 num desc; filter 2 num >= 2");
        let rows = viewer.document.view().rows();
        assert_eq!(
            rows.iter()
                .map(nene_ledger_application::view_row::ViewRow::row)
                .collect::<Vec<_>>(),
            [2, 3, 1].map(nene_ledger_core::row_id::RowId::Source)
        );
        assert_eq!(viewer.document.cursor_target().record(), 2);
        // 全選択のコピーには、並べ替えとは別に原本の索引の完了が要る（#863）。
        finish_index(&mut viewer);
        viewer.intent(Intent::SelectAll, window());
        let text = viewer.intent(Intent::Copy, window()).unwrap();
        assert_eq!(
            text.as_str().lines().collect::<Vec<_>>(),
            ["2\t10", "3\t10", "x\t2"]
        );
        viewer.intent(Intent::Cancel, window());
        assert!(!viewer.document.projected());
        assert_eq!(viewer.document.cursor_target().record(), 1);
        assert!(viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn summary_move(viewer: &mut Viewer, step: nene_ledger_application::cursor_step::CursorStep) {
        viewer.intent(
            Intent::Move {
                step,
                mode: SelectionMode::Collapse,
            },
            window(),
        );
    }

    fn start_summary(viewer: &mut Viewer, column: usize) {
        let menu = CommandPalette::column_menu_for(
            column,
            viewer.preferences.language(),
            &viewer.document,
        );
        viewer.palette = Some(viewer.opened(menu, viewer.preferences.theme().palette()));
        summary_move(
            viewer,
            nene_ledger_application::cursor_step::CursorStep::Bottom,
        );
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.row_job.is_some());
    }

    #[test]
    fn column_summary_switches_scope_counts_edits_and_cancels_cleanly() {
        let path = fixture("summary-scope", b"code,city\n001,A\nx,A\n3,B\nx,A\n");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        query_table(&mut viewer, ":filter 2 text = A");
        palette_command(&mut viewer, ":hide 5");
        start_summary(&mut viewer, 1);
        finish_value_picker(&mut viewer);
        let menu = viewer.palette.as_ref().unwrap().state();
        assert_eq!(menu.summary_visible(), Some(true));
        assert!(menu.preview().first().unwrap().ends_with('2'));
        assert!(menu.preview().get(1).unwrap().contains('2'));
        viewer.intent(Intent::Confirm, window());
        finish_value_picker(&mut viewer);
        let all_rows = viewer.palette.as_ref().unwrap().state();
        assert_eq!(all_rows.summary_visible(), Some(false));
        assert!(all_rows.preview().first().unwrap().ends_with('4'));
        assert!(all_rows.preview().get(1).unwrap().contains('3'));
        viewer.intent(Intent::Cancel, window());
        start_summary(&mut viewer, 2);
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.palette.is_none() && viewer.row_job.is_none());
        assert_eq!(viewer.document.export_counts(), Some((4, 2)));
        assert!(viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn numeric_scope(viewer: &Viewer, visible: bool, expected: &[(usize, &str)]) {
        let state = viewer.palette.as_ref().unwrap().state();
        assert_eq!(state.summary_visible(), Some(visible));
        for &(index, suffix) in expected {
            assert!(
                state.preview().get(index).unwrap().ends_with(suffix),
                "{:?}",
                state.preview()
            );
        }
    }

    #[test]
    fn column_summary_uses_explicit_date_view_for_scope_and_filter() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = b"id,day\n1,2024/2/29\n2,2025-02-29\n3,2024-03-01T07:00\n4,\n5\n";
        let path = fixture("as-date", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        palette_command(&mut viewer, ":as 2 date");
        palette_command(&mut viewer, ":hide 4");
        start_summary(&mut viewer, 2);
        finish_value_picker(&mut viewer);
        numeric_scope(
            &viewer,
            true,
            &[
                (4, "50.0%   ›"),
                (5, "2024-02-29 00:00:00"),
                (6, "2024-02-29 00:00:00"),
            ],
        );
        viewer.intent(Intent::Confirm, window());
        finish_value_picker(&mut viewer);
        numeric_scope(
            &viewer,
            false,
            &[(2, "1   ›"), (4, "66.7%   ›"), (6, "2024-03-01 07:00:00")],
        );
        for _ in 0_u8..2_u8 {
            summary_move(&mut viewer, CursorStep::Down);
        }
        viewer.intent(Intent::Confirm, window());
        finish_value_picker(&mut viewer);
        assert_eq!(viewer.document.export_counts(), Some((5, 1)));
        assert_eq!(viewer.document.cursor_target().record(), 2);
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_summary_preferred_number_can_return_to_text_without_reset() {
        use nene_ledger_application::cursor_step::CursorStep;
        let path = fixture("as-number", b"id,amount\n1,002\n2,10\n");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        palette_command(&mut viewer, ":as 2 num");
        start_summary(&mut viewer, 2);
        finish_value_picker(&mut viewer);
        numeric_scope(&viewer, true, &[(5, " 2"), (6, " 10"), (7, " 12")]);
        summary_move(&mut viewer, CursorStep::Down);
        viewer.intent(Intent::Confirm, window());
        finish_value_picker(&mut viewer);
        numeric_scope(&viewer, true, &[(8, "2 – 3")]);
        viewer.intent(Intent::Cancel, window());
        assert_eq!(viewer.document.resolve_row_query(":sort 2"), ":sort 2 num");
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_summary_numbers_pick_only_nonempty_rows_by_readability() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = "key,amount\na,001\nb,３\nc,-4\nd,bad\ne,\nf\n";
        let path = fixture("summary-readable", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        for (steps, expected) in [(2_u8, 1), (4_u8, 3)] {
            start_summary(&mut viewer, 2);
            finish_value_picker(&mut viewer);
            for count in [4, steps] {
                (0..count).for_each(|_| summary_move(&mut viewer, CursorStep::Down));
                viewer.intent(Intent::Confirm, window());
                finish_value_picker(&mut viewer);
            }
            assert_eq!(viewer.document.export_counts(), Some((6, expected)));
            assert!(!viewer.document.has_unsaved());
            palette_command(&mut viewer, ":clear");
        }
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_summary_numbers_switch_scopes_without_changing_cells() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = "Name,Value\na,001\nb,３\nc,-4\nd,bad\ne,\nf\n";
        let path = fixture("numeric-summary", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        palette_command(&mut viewer, ":hide 4");
        start_summary(&mut viewer, 2);
        finish_value_picker(&mut viewer);
        for _ in 0..4_u8 {
            summary_move(&mut viewer, CursorStep::Down);
        }
        viewer.intent(Intent::Confirm, window());
        finish_value_picker(&mut viewer);
        numeric_scope(
            &viewer,
            true,
            &[
                (7, " 4"),
                (8, " 2"),
                (9, " 2"),
                (10, " 1"),
                (11, " 3"),
                (14, "[1, 1.5)"),
            ],
        );
        viewer.intent(Intent::Confirm, window());
        finish_value_picker(&mut viewer);
        numeric_scope(
            &viewer,
            false,
            &[
                (5, " -4"),
                (7, " 0"),
                (8, " 0"),
                (9, " 1"),
                (10, " -4"),
                (11, " 3"),
                (14, "[-4, -2.25)"),
            ],
        );
        summary_move(&mut viewer, CursorStep::Down);
        viewer.intent(Intent::Confirm, window());
        finish_value_picker(&mut viewer);
        let overview = viewer.palette.as_ref().unwrap().state();
        assert_eq!(overview.summary_visible(), Some(false));
        assert!(overview.preview().get(8).unwrap().contains("1 – 3"));
        viewer.intent(Intent::Cancel, window());
        assert_eq!(viewer.document.export_counts(), Some((6, 5)));
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_summary_ranked_rows_use_the_original_multiline_value() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = "row,code\na,\"x;\ny\"\nb,\"x;\ny\"\nc,x;↵y\nd,\ne\n";
        let path = fixture("ranked", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        start_summary(&mut viewer, 2);
        finish_value_picker(&mut viewer);
        let menu = viewer.palette.as_ref().unwrap().state();
        assert!(menu.preview().get(10).unwrap().contains("66.7%"));
        summary_move(&mut viewer, CursorStep::Bottom);
        summary_move(&mut viewer, CursorStep::Up);
        viewer.intent(Intent::Confirm, window());
        finish_value_picker(&mut viewer);
        assert_eq!(viewer.document.export_counts(), Some((5, 2)));
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_summary_singletons_use_the_chosen_scope_and_keep_other_filters() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = b"group,code\nA,001\nA,001\nA,1\nB,1\nA,2\nB,3\nA,\nA\n";
        let path = fixture("summary-single", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        for (all, singles, shown) in [(false, "3", 3), (true, "2", 1)] {
            query_table(&mut viewer, ":filter 1 text = A");
            palette_command(&mut viewer, ":hide 3");
            start_summary(&mut viewer, 2);
            finish_value_picker(&mut viewer);
            if all {
                viewer.intent(Intent::Confirm, window());
                finish_value_picker(&mut viewer);
            }
            let menu = viewer.palette.as_ref().unwrap().state();
            assert!(menu.preview()[5].contains(singles));
            for _ in 0..5_u8 {
                summary_move(&mut viewer, CursorStep::Down);
            }
            viewer.intent(Intent::Confirm, window());
            finish_value_picker(&mut viewer);
            assert_eq!(viewer.document.export_counts(), Some((8, shown)));
            palette_command(&mut viewer, ":clear");
            palette_command(&mut viewer, ":show all");
        }
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_summary_filters_repeats_singletons_or_blanks_and_restores_all() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = b"row,code\na,001\nb,001\nc,1\nd,\ne\n";
        let path = fixture("summary-filter", bytes);
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        for (steps, count) in [(1_u8, 2), (2_u8, 1), (5_u8, 1)] {
            start_summary(&mut viewer, 2);
            finish_value_picker(&mut viewer);
            let menu = viewer.palette.as_ref().unwrap().state();
            assert!(menu.preview().get(3).unwrap().ends_with('1'));
            for _ in 0..steps {
                summary_move(&mut viewer, CursorStep::Down);
            }
            viewer.intent(Intent::Confirm, window());
            finish_value_picker(&mut viewer);
            assert!(viewer.palette.is_none());
            assert_eq!(viewer.document.export_counts(), Some((5, count)));
            palette_command(&mut viewer, ":clear");
            assert!(!viewer.document.projected());
        }
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }
    fn violation_dashes(viewer: &Viewer) -> usize {
        use nene_ledger_core::draw_command::DrawCommand;
        let palette = viewer.preferences.theme().palette();
        let frame = viewer.document.frame(window(), palette);
        frame
            .commands()
            .iter()
            .filter(|c| {
                matches!(c,
                    DrawCommand::Fill { rect, color } if *color == palette.danger()
                    && rect.size() == PixelSize::new(5, 2)
                )
            })
            .count()
    }

    fn recall(viewer: &mut Viewer) {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":checks", window());
        viewer.intent(Intent::Confirm, window());
    }
    fn empty_check_editor(viewer: &mut Viewer) {
        recall(viewer);
        assert!(
            viewer
                .palette
                .as_ref()
                .unwrap()
                .state()
                .preview()
                .first()
                .unwrap()
                .contains("⚠")
        );
        viewer.intent(Intent::Cancel, window());
    }

    #[test]
    fn column_check_header_order_rejects_before_scan_and_keeps_results() {
        let data = b"id,Unit Price\n001,42\n002,bad\n003,30\n";
        let path = fixture("check-header", data);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        let input = r#":check 1 name=id; check 2 name="Unit Price" num"#;
        query_table(&mut viewer, input);
        assert_eq!(viewer.document.view().rows().len(), 1);
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":check 2 name=id required", window());
        viewer.intent(Intent::Confirm, window());
        let lines = viewer.palette.as_ref().unwrap().state().preview();
        assert!(
            lines[0].contains('2') && lines[0].contains("\"id\""),
            "{lines:?}"
        );
        assert!(lines[1].contains("Unit Price"), "{lines:?}");
        assert!(viewer.row_job.is_none());
        assert_eq!(viewer.document.view().rows().len(), 1);
        assert!(!viewer.document.has_unsaved());
        viewer.intent(Intent::Cancel, window());
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.view().rows().len(), 1);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_recall_copies_only_rules_and_preserves_scope_on_edit() {
        let bytes = b"id,n,region\nx,1,A\ny,2,A\nz,3,B\nx,,A\n";
        let path = fixture("recall-check", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        empty_check_editor(&mut viewer);
        query_table(
            &mut viewer,
            r#":filter 3 = A; check 1 one-of=x,"a,b"; sort 2 num desc; check 2 num"#,
        );
        assert_eq!(viewer.document.export_counts(), Some((4, 1)));
        recall(&mut viewer);
        let copied = viewer.intent(Intent::Copy, window()).unwrap();
        assert_eq!(copied.as_str(), r#":check 1 one-of=x,"a,b"; check 2 num"#);
        viewer.commit_text("; sort 1 text", window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.palette.is_some() && viewer.row_job.is_none());
        viewer.intent(Intent::Cancel, window());
        assert_eq!(viewer.document.export_counts(), Some((4, 1)));
        recall(&mut viewer);
        viewer.commit_text(" required", window());
        viewer.intent(Intent::Confirm, window());
        finish_query_table(&mut viewer);
        assert_eq!(viewer.document.export_counts(), Some((4, 2)));
        assert!(
            viewer
                .document
                .column_query(":recheck")
                .contains("sort 2 num desc")
        );
        query_table(&mut viewer, copied.as_str());
        assert_eq!(viewer.document.export_counts(), Some((4, 2)));
        assert!(!viewer.document.column_query(":recheck").contains("filter"));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn check_both_reasons(viewer: &Viewer) {
        let items = viewer.palette.as_ref().unwrap().state().preview();
        assert_eq!(items.len(), 2);
        assert!(items[0].contains("数値"));
        assert!(items[1].contains("日付"));
    }

    #[test]
    fn column_check_faults_reveal_the_chosen_column_and_refresh_after_edits() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = b"price,day,group\nbad,bad,x\n7,2025-02-29,x\n6,2020/3/4,x\n";
        let path = fixture("check-faults", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        assert_eq!(viewer.document.fault_lines().len(), 1);
        query_table(&mut viewer, ":check 1 num; check 2 date");
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":faults", window());
        check_both_reasons(&viewer);
        summary_move(&mut viewer, CursorStep::Down);
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.palette.is_none());
        assert_eq!(viewer.document.selection().cursor().column(), 1);
        viewer.commit_text("2024-02-29", window());
        viewer.intent(Intent::Confirm, window());
        summary_move(&mut viewer, CursorStep::Up);
        assert_eq!(viewer.document.fault_lines().len(), 1);
        palette_command(&mut viewer, ":faults");
        assert_eq!(viewer.document.selection().cursor().column(), 0);
        viewer.intent(Intent::Undo, window());
        assert_eq!(viewer.document.fault_lines().len(), 2);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_multiple_columns_share_rows_and_prioritize_the_active_fault() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes=b"price,day,group\nbad,bad,x\n7,2025-02-29,x\nbad,2024-02-29,x\n6,2020/3/4,x\nbad,bad,y\n";
        let path = fixture("check-multiple", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":check 1 num; filter 3 = x; check 2 date");
        assert_eq!(viewer.document.export_counts(), Some((5, 3)));
        assert_eq!(violation_dashes(&viewer), 12);
        check_frame_text(&viewer, "数値として読めません");
        summary_move(&mut viewer, CursorStep::Right);
        check_frame_text(&viewer, "日付として読めません");
        summary_move(&mut viewer, CursorStep::Left);
        viewer.intent(Intent::Type('1'), window());
        viewer.intent(Intent::Confirm, window());
        assert_eq!(violation_dashes(&viewer), 9);
        check_frame_text(&viewer, "日付として読めません");
        viewer.intent(Intent::Undo, window());
        assert_eq!(violation_dashes(&viewer), 12);
        viewer.intent(Intent::Redo, window());
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.export_counts(), Some((5, 3)));
        assert_eq!(violation_dashes(&viewer), 9);
        let command = viewer.document.column_query(":sort 1 num");
        query_table(&mut viewer, &command);
        assert_eq!(viewer.document.export_counts(), Some((5, 3)));
        assert_eq!(violation_dashes(&viewer), 9);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_dashes_follow_raw_text_missing_cells_and_undo() {
        let bytes = b"id,code\na,\tab\nb\nc,ok\nd,\n";
        let path = fixture("check-dash", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        assert_eq!(violation_dashes(&viewer), 0);
        query_table(&mut viewer, ":check 2 required trim");
        check_frame_text(&viewer, "前後に空白");
        assert_eq!(violation_dashes(&viewer), 9);
        viewer.intent(Intent::Type('x'), window());
        viewer.intent(Intent::Confirm, window());
        assert_eq!(violation_dashes(&viewer), 6);
        viewer.intent(Intent::Undo, window());
        assert_eq!(violation_dashes(&viewer), 9);
        palette_command(&mut viewer, ":clear");
        assert_eq!(violation_dashes(&viewer), 0);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_allowed_values_keep_exact_text_and_csv_quotes() {
        let bytes = "code,id\n001,1\n1,2\nＸ,3\nX,4\nx,5\n\"A,B\",6\nBlue Sky,7\n,8\n";
        let path = fixture("check-choices", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, r#":check 1 one-of=001,X,"A,B",Blue Sky"#);
        assert_eq!(viewer.document.export_counts(), Some((8, 3)));
        assert_eq!(viewer.document.cursor_target().record(), 2);
        check_frame_text(&viewer, "選択肢にない値です");
        viewer.intent(Intent::Type('X'), window());
        viewer.intent(Intent::Confirm, window());
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.export_counts(), Some((8, 2)));
        query_table(
            &mut viewer,
            r#":check 1 required one-of=001,X,"A,B",Blue Sky"#,
        );
        assert_eq!(viewer.document.export_counts(), Some((8, 3)));
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_unique_reports_all_copies_before_filter_and_rechecks_changes() {
        let bytes = b"id,city\n001,A\n1,B\n001,B\n,A\n,A\nid,B\n";
        let path = fixture("check-unique", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":check 1 unique; filter 2 text = A");
        assert_eq!(viewer.document.export_counts(), Some((6, 1)));
        assert_eq!(viewer.document.cursor_target().record(), 1);
        check_frame_text(&viewer, "同じ値が複数の行にあります");
        query_table(
            &mut viewer,
            ":check 1 name=id required unique; filter 2 text filled",
        );
        assert!(viewer.document.filtered_deletion().is_some());
        assert_eq!(viewer.document.export_counts(), Some((6, 4)));
        viewer.intent(Intent::Type('9'), window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.document.filtered_deletion().is_none());
        let lines = viewer.document.fault_lines();
        assert!(lines.iter().all(|s| !s.contains("同じ値")), "{lines:?}");
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.export_counts(), Some((6, 2)));
        query_table(&mut viewer, ":check 2 unique; check 1 unique");
        assert_eq!(viewer.document.export_counts(), Some((6, 6)));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn preset_shopify_customer_header_and_flags() {
        let mut fields = ["other"; 18];
        fields[..4].copy_from_slice(&[
            "First Name",
            "Last Name",
            "Email",
            "Accepts Email Marketing",
        ]);
        fields[13] = "Accepts SMS Marketing";
        fields[14] = "Accepts WhatsApp Marketing";
        fields[17] = "Tax Exempt";
        let mut data = fields.join(",");
        for answer in ["yes", "no", "", "on"] {
            let mut row = [""; 18];
            row[0] = "Sample";
            row[3] = answer;
            row[13] = "no";
            row[14] = "no";
            row[17] = "yes";
            data.push('\n');
            data.push_str(&row.join(","));
        }
        check_preset(
            "shopify-customers",
            &data,
            Some(HeaderRows::single(0)),
            (4, 1),
        );
    }

    #[test]
    fn preset_yayoi_journal_has_no_header() {
        let mut data = String::new();
        for (flag, money, memo) in [
            ("2000", "100", 32_usize),
            ("2111", "100", 32),
            ("2000", "0.5", 32),
            ("2000", "100", 33),
        ] {
            let mut row = [""; 25];
            let text = "あ".repeat(memo);
            row[0] = flag;
            row[3] = "2026/12/15";
            row[4] = "旅費交通費";
            row[7] = "対象外";
            row[8] = money;
            row[10] = "現金";
            row[13] = "対象外";
            row[14] = "100";
            row[16] = &text;
            row[19] = "0";
            row[24] = "no";
            data.push_str(&row.join(","));
            data.push('\n');
        }
        check_preset("yayoi-journal", &data, None, (4, 3));
    }

    fn check_preset(name: &str, data: &str, header: Option<HeaderRows>, counts: (u64, u64)) {
        let path = fixture(name, data.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, header);
        finish_index(&mut viewer);
        let source = path.with_extension("checks.txt");
        let rules = match name {
            "shopify-customers" => {
                include_str!("../../../packaging/checks/shopify-customers.checks.txt")
            }
            "yayoi-journal" => include_str!("../../../packaging/checks/yayoi-journal.checks.txt"),
            _ => panic!("unknown test preset"),
        };
        std::fs::write(&source, rules).unwrap();
        let (command, info) = crate::check_files::read(
            &source,
            viewer.document.widths().columns().len(),
            Some(&viewer.cp932),
        )
        .unwrap();
        assert!(info.is_some());
        query_table(&mut viewer, &command);
        assert_eq!(viewer.document.export_counts(), Some(counts));
        assert_eq!(std::fs::read(&path).unwrap(), data.as_bytes());
        drop(viewer);
        std::fs::remove_file(source).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_readings_follow_comparison_and_keep_leading_zeros() {
        let bytes = b"amount,day\n001,2024/2/29\n-0.25,2025-02-29\nbad,20260301\n,\n";
        let path = fixture("check-typed", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        for (column, method, position, reason) in [
            (1_usize, "num", 3, "数値として読めません"),
            (2_usize, "date", 2, "日付として読めません"),
        ] {
            query_table(
                &mut viewer,
                &format!(":filter {column} {method} unreadable"),
            );
            assert_eq!(viewer.document.export_counts(), Some((4, 1)));
            assert_eq!(viewer.document.cursor_target().record(), position);
            query_table(&mut viewer, &format!(":check {column} {method}"));
            assert_eq!(viewer.document.cursor_target().record(), position);
            check_frame_text(&viewer, reason);
            query_table(&mut viewer, &format!(":check {column} required {method}"));
            assert_eq!(viewer.document.export_counts(), Some((4, 2)));
        }
        viewer.intent(Intent::Type('2'), window());
        viewer.commit_text("024-02-29", window());
        viewer.intent(Intent::Confirm, window());
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.export_counts(), Some((4, 1)));
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_pattern_keeps_empty_optional_and_checks_edits() {
        let bytes = "id,tag\nA12,x\na13,x\nB99,x\n,A\nA12X,y\n";
        let path = fixture("check-pattern", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":check 1 regex=^A[0-9]+$");
        assert_eq!(viewer.document.export_counts(), Some((5, 2)));
        check_frame_text(&viewer, "正規表現に一致しません");
        viewer.intent(Intent::Type('A'), window());
        viewer.commit_text("10", window());
        viewer.intent(Intent::Confirm, window());
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.export_counts(), Some((5, 1)));
        query_table(&mut viewer, ":check 1 required regex=^A[0-9]+$");
        assert_eq!(viewer.document.export_counts(), Some((5, 2)));
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_emoji_distinguishes_keycaps_and_rechecks_edits() {
        let bytes = "name,id\n123,1\n1\u{fe0f}\u{20e3},2\n👩‍💻,3\n©,4\n©\u{fe0f},5\n,6\n";
        let path = fixture("check-emoji", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":check 1 no-emoji");
        assert_eq!(viewer.document.export_counts(), Some((6, 3)));
        check_frame_text(&viewer, "絵文字を含みます");
        palette_command(&mut viewer, ":faults");
        viewer.intent(Intent::Type('1'), window());
        viewer.intent(Intent::Confirm, window());
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.export_counts(), Some((6, 2)));
        query_table(&mut viewer, ":check 1 required no-emoji");
        assert_eq!(viewer.document.export_counts(), Some((6, 3)));
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_cp932_uses_the_saving_encoder_and_jumps_to_bad_text() {
        let bytes = "id,name\n1,髙﨑¥ﾊﾟ\n2,東京😀\n3,𠮷\n4,é\n5,\n";
        let path = fixture("check-cp932", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":check 2 cp932");
        assert_eq!(viewer.document.export_counts(), Some((5, 3)));
        check_frame_text(&viewer, "CP932 で表せません U+1F600");
        summary_move(
            &mut viewer,
            nene_ledger_application::cursor_step::CursorStep::Left,
        );
        palette_command(&mut viewer, ":faults");
        assert_eq!(viewer.document.selection().cursor().column(), 1);
        viewer.intent(Intent::Type('東'), window());
        viewer.intent(Intent::Confirm, window());
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.export_counts(), Some((5, 2)));
        check_frame_text(&viewer, "CP932 で表せません U+20BB7");
        query_table(&mut viewer, ":check 2 required cp932");
        assert_eq!(viewer.document.export_counts(), Some((5, 3)));
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_jis0201_rechecks_the_original_characters() {
        let bytes = "name,id\n¥‾,1\nﾊﾟ,2\nア,3\nA\\,4\n😀,5\n,6\n";
        let path = fixture("check-jis", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":check 1 jis0201");
        assert_eq!(viewer.document.export_counts(), Some((6, 3)));
        check_frame_text(&viewer, "JIS X 0201 外 U+30A2");
        viewer.intent(Intent::Type('ｱ'), window());
        viewer.intent(Intent::Confirm, window());
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.export_counts(), Some((6, 2)));
        check_frame_text(&viewer, "JIS X 0201 外 U+005C");
        summary_move(
            &mut viewer,
            nene_ledger_application::cursor_step::CursorStep::Down,
        );
        check_frame_text(&viewer, "JIS X 0201 外 U+1F600");
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_length_and_kana_share_recheck_without_rewriting() {
        let bytes = "name,id\nﾊﾟ,1\n東京A,2\n0001,3\n東01,4\n,5\n";
        let path = fixture("check-width", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":check 1 max-width=4 max-chars=3 no-half-kana");
        assert_eq!(viewer.document.export_counts(), Some((5, 3)));
        check_frame_text(&viewer, "半角カナを含む");
        viewer.intent(Intent::Type('パ'), window());
        viewer.intent(Intent::Confirm, window());
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.export_counts(), Some((5, 2)));
        check_frame_text(&viewer, "全角2で4を超過");
        summary_move(
            &mut viewer,
            nene_ledger_application::cursor_step::CursorStep::Down,
        );
        check_frame_text(&viewer, "3文字を超過");
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_explains_rows_rechecks_edits_and_keeps_hidden_values() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = "Name,Code\na,001\nb,1\nc,\nd,１２３\ne, 012\nf\n";
        let path = fixture("validate", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        palette_command(&mut viewer, ":hide 4");
        query_table(&mut viewer, ":check 2 required digits=3 trim");
        assert_eq!(viewer.document.export_counts(), Some((6, 4)));
        assert!(!viewer.document.has_unsaved());
        check_frame_text(&viewer, "3 行目 · 2 列目 · 半角数字3桁が必要");
        check_frame_text(&viewer, "前回の検査 5 · 非表示 1");
        for reason in ["半角数字以外を含む", "前後に空白", "必須列が欠落"] {
            summary_move(&mut viewer, CursorStep::Down);
            check_frame_text(&viewer, reason);
        }
        for _ in 0..3_u8 {
            summary_move(&mut viewer, CursorStep::Up);
        }
        viewer.intent(Intent::Type('0'), window());
        viewer.commit_text("09", window());
        viewer.intent(Intent::Confirm, window());
        summary_move(&mut viewer, CursorStep::Up);
        check_frame_text(&viewer, "修正済み");
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.export_counts(), Some((6, 3)));
        palette_command(&mut viewer, ":show all");
        check_frame_text(&viewer, "必須欄が空");
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            bytes.replace("b,1", "b,009")
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_menu_compare_sort_scans_only_visible_rows_and_waits_for_a_choice() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = b"group,date\nA,bad\nA,2024-02-29\nA,20230101\nB,2022-01-01\nA,\nA\nA,20\n";
        let path = fixture("compare-sort", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":filter 1 text = A");
        palette_command(&mut viewer, ":hide 8");
        let menu = CommandPalette::column_menu(2, viewer.preferences.language());
        viewer.palette = Some(viewer.opened(menu, viewer.preferences.theme().palette()));
        summary_move(&mut viewer, CursorStep::Bottom);
        summary_move(&mut viewer, CursorStep::Up);
        summary_move(&mut viewer, CursorStep::Up);
        viewer.intent(Intent::Confirm, window());
        finish_value_picker(&mut viewer);
        numeric_scope(
            &viewer,
            true,
            &[
                (0, "100.0%"),
                (2, "33.3%"),
                (4, "66.7%"),
                (6, "5"),
                (7, "3"),
            ],
        );
        assert_eq!(viewer.document.cursor_target().record(), 1);
        for _ in 0..4_u8 {
            summary_move(&mut viewer, CursorStep::Down);
        }
        viewer.intent(Intent::Confirm, window());
        finish_value_picker(&mut viewer);
        assert_eq!(viewer.document.cursor_target().record(), 3);
        assert_eq!(viewer.document.export_counts(), Some((7, 5)));
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_check_menu_combines_filter_and_cancel_preserves_projection() {
        use nene_ledger_application::cursor_step::CursorStep;
        let path = fixture(
            "check-menu",
            format!("Code,City\n1,B\n{}", "001,A\n".repeat(100_000)).as_bytes(),
        );
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":filter 2 text = A");
        let menu = CommandPalette::column_menu(1, viewer.preferences.language());
        viewer.palette = Some(viewer.opened(menu, viewer.preferences.theme().palette()));
        summary_move(&mut viewer, CursorStep::Bottom);
        summary_move(&mut viewer, CursorStep::Up);
        viewer.intent(Intent::Confirm, window());
        summary_move(&mut viewer, CursorStep::Bottom);
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.row_job.is_some());
        finish_value_picker(&mut viewer);
        assert_eq!(viewer.document.export_counts(), Some((100_001, 0)));
        check_frame_text(&viewer, "前回の検査 0");
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":recheck", window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.row_job.is_some());
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.row_job.is_none());
        assert_eq!(viewer.document.export_counts(), Some((100_001, 0)));
        query_table(&mut viewer, ":check 1 digits=3");
        assert_eq!(viewer.document.export_counts(), Some((100_001, 1)));
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }
    fn start_value_picker(viewer: &mut Viewer) {
        let menu = CommandPalette::column_menu(1, viewer.preferences.language());
        viewer.palette = Some(viewer.opened(menu, viewer.preferences.theme().palette()));
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.row_job.is_some());
    }

    fn finish_value_picker(viewer: &mut Viewer) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while viewer.row_job.is_some() {
            viewer.refresh(window());
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
    }

    #[test]
    fn value_picker_keeps_hidden_filtered_and_unsaved_values_but_skips_header() {
        let path = fixture("picker-all", b"code,city\n001,A\n1,B\n3,A\n4,B\n");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        query_table(&mut viewer, ":filter 2 text = A");
        palette_command(&mut viewer, ":hide 4");
        start_value_picker(&mut viewer);
        finish_value_picker(&mut viewer);
        let menu = viewer.palette.as_ref().unwrap().state();
        assert_eq!(menu.preview().get(3..).unwrap(), ["1", "3", "4", "x"]);
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.document.projected());
        assert!(viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn value_picker_cancel_and_overflow_never_apply_a_partial_list() {
        let mut bytes = String::from("code,city\n");
        for i in 0_u32..12_000 {
            use core::fmt::Write;
            writeln!(bytes, "{i},B").unwrap();
        }
        let path = fixture("picker-stop", bytes.as_bytes());
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        start_value_picker(&mut viewer);
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.row_job.is_none() && viewer.palette.is_none());
        start_value_picker(&mut viewer);
        finish_value_picker(&mut viewer);
        let menu = viewer.palette.as_ref().unwrap().state();
        assert_eq!(menu.loading_column(), None);
        assert_eq!(
            menu.preview(),
            CommandPalette::column_menu(1, viewer.preferences.language()).preview()
        );
        assert!(!viewer.document.projected());
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn selection_format(viewer: &mut Viewer) -> ExportFormat {
        use nene_ledger_application::cursor_step::CursorStep;
        use nene_ledger_application::export_aspect::ExportAspect;
        viewer.palette =
            Some(viewer.opened(CommandPalette::open(), viewer.preferences.theme().palette()));
        viewer.open_export();
        let state = viewer.palette.as_mut().unwrap().state_mut();
        state.handle(
            Intent::Move {
                step: CursorStep::Left,
                mode: SelectionMode::Collapse,
            },
            0,
        );
        let PaletteOutcome::Export(format) = state.click(5, 0) else {
            panic!("selection choice")
        };
        viewer.close_palette();
        assert_eq!(format.scope(), ExportScope::Selection);
        assert_eq!(
            format.turned(ExportAspect::Rows, true).scope(),
            ExportScope::All
        );
        format
    }

    #[test]
    fn row_query_sort_exports_all_five_methods_in_both_directions() {
        let bytes="id,name,n,day\n1,a10,2,20240229\n2,a2,02,2024-02-29\n3,a02,-1,2023-02-29\n4,a２,bad,2023-12-31\n5,A,\n".as_bytes();
        let path = fixture("sort-five", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        for (index, (query, ids)) in [
            ("2 text asc", "53124"),
            ("2 text desc", "42135"),
            ("2 natural asc", "52341"),
            ("2 natural desc", "12345"),
            ("2 len asc", "52413"),
            ("2 len desc", "13245"),
            ("3 num asc", "31245"),
            ("3 num desc", "12345"),
            ("4 date asc", "41235"),
            ("4 date desc", "12435"),
            ("2 natural asc; sort 3 num asc", "53241"),
        ]
        .into_iter()
        .enumerate()
        {
            let target = path.with_extension(format!("sorted-{index}"));
            query_table(&mut viewer, &format!(":sort {query}"));
            viewer.start_exporting(&target, visible_export_format(&viewer), window());
            finish_memory_save(&mut viewer);
            let written = std::fs::read_to_string(&target).unwrap();
            let actual: String = written
                .lines()
                .skip(1)
                .filter_map(|line| line.chars().next())
                .collect();
            assert_eq!(actual, ids, "{query} {written}");
            std::fs::remove_file(target).unwrap();
        }
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_template_export_uses_named_selection_in_filtered_order() {
        let data = b"id,skip,code\n1,a,001\n2,b,002\n3,c,003\n";
        let path = fixture("template-export", data);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":sort 1 num desc; filter 1 num >= 2");
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":template id,noSuchHeader", window());
        viewer.intent(Intent::Confirm, window());
        let state = viewer.palette.as_ref().unwrap().state();
        assert!(state.preview()[0].contains('2'));
        assert!(state.querying());
        viewer.intent(Intent::Cancel, window());
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":template code,id", window());
        viewer.intent(Intent::Confirm, window());
        let export_menu = viewer.palette.as_mut().unwrap().state_mut();
        let PaletteOutcome::Export(format) = export_menu.click(5, 0) else {
            panic!("export")
        };
        assert_eq!(format.scope(), ExportScope::Selection);
        let target = path.with_extension("template");
        viewer.start_exporting(&target, format, window());
        finish_memory_save(&mut viewer);
        assert_eq!(std::fs::read(&target).unwrap(), b"code,id\n003,3\n002,2\n");
        assert_eq!(std::fs::read(&path).unwrap(), data);
        assert!(!viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn selected_export_writes_a_rectangle_or_whole_column_in_display_order() {
        use nene_ledger_application::cursor_step::CursorStep;
        let bytes = b"id,code,note\n1,001,a\n2,002,b\n3,003,c\n";
        let path = fixture("selected-export", bytes);
        let target = path.with_extension("range");
        let column = path.with_extension("column");
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":sort 1 num desc");
        summary_move(&mut viewer, CursorStep::Right);
        for step in [CursorStep::Right, CursorStep::Down] {
            viewer.intent(
                Intent::Move {
                    step,
                    mode: SelectionMode::Extend,
                },
                window(),
            );
        }
        let format = selection_format(&mut viewer);
        assert!(
            format
                .describe_in(viewer.preferences.language())
                .contains("2 × 2")
        );
        viewer.start_exporting(&target, format, window());
        finish_memory_save(&mut viewer);
        assert_eq!(std::fs::read(&target).unwrap(), b"003,c\n002,b\n");
        summary_move(&mut viewer, CursorStep::RowStart);
        viewer.intent(Intent::SelectColumns, window());
        let whole = selection_format(&mut viewer);
        assert!(
            whole
                .describe_in(viewer.preferences.language())
                .contains("4 × 1")
        );
        viewer.start_exporting(&column, whole, window());
        finish_memory_save(&mut viewer);
        assert_eq!(std::fs::read(&column).unwrap(), b"id\n3\n2\n1\n");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        for file in [path, target, column] {
            std::fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn selected_export_inspection_keeps_the_original_range_after_cursor_moves() {
        use nene_ledger_application::encoding_list_state::EncodingListState;
        use nene_ledger_application::{cursor_step::CursorStep, export_aspect::ExportAspect};
        let bytes = "id,code\n1,😀\n2,😀\n3,😀\n".as_bytes();
        let path = fixture("selected-inspect", bytes);
        let target = path.with_extension("selected");
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        let sjis = |format: ExportFormat| {
            format
                .turned(ExportAspect::Encoding, true)
                .turned(ExportAspect::Encoding, true)
        };
        summary_move(&mut viewer, CursorStep::Right);
        viewer.intent(
            Intent::Move {
                step: CursorStep::Down,
                mode: SelectionMode::Extend,
            },
            window(),
        );
        let format = sjis(selection_format(&mut viewer));
        viewer.start_exporting(&target, format, window());
        finish_memory_save(&mut viewer);
        assert!(!target.exists());
        summary_move(&mut viewer, CursorStep::Left);
        viewer.inspect_encoding();
        finish_encoding_inspection(&mut viewer);
        let listing = viewer.palette.as_ref().unwrap().state().encoding().unwrap();
        let EncodingListState::Ready(page) = listing.state() else {
            panic!("inspection")
        };
        assert_eq!(page.total(), 2);
        assert_eq!(page.findings().first(), Some((1, 1)));
        viewer.intent(Intent::Cancel, window());
        summary_move(&mut viewer, CursorStep::RowStart);
        viewer.intent(Intent::SelectColumns, window());
        let safe = sjis(selection_format(&mut viewer));
        viewer.start_exporting(&target, safe, window());
        finish_memory_save(&mut viewer);
        assert_eq!(std::fs::read(&target).unwrap(), b"id\n1\n2\n3\n");
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        for file in [path, target] {
            std::fs::remove_file(file).unwrap();
        }
    }

    fn visible_export_format(viewer: &Viewer) -> ExportFormat {
        let start = ExportFormat::starting(
            viewer.reader.format(),
            Some(nene_ledger_core::line_ending::LineEnding::Lf),
        )
        .with_counts(viewer.document.export_counts());
        let mut menu = CommandPalette::open();
        menu.enter_export(start);
        assert!(!start.visible_only());
        menu.handle(Intent::Confirm, 0);
        let PaletteOutcome::Export(format) = menu.click(5, 0) else {
            panic!("export row");
        };
        assert!(format.visible_only());
        format
    }

    #[test]
    fn visible_export_inspection_only_reports_selected_rows_at_source_positions() {
        use nene_ledger_application::encoding_list_state::EncodingListState;
        use nene_ledger_application::export_aspect::ExportAspect;
        let bytes = "id,name\n1,😀\n2,東京\n3,😀\n".as_bytes();
        let path = fixture("export-inspection", bytes);
        let target = path.with_extension("sjis");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        palette_command(&mut viewer, ":hide 2");
        let format = visible_export_format(&viewer)
            .turned(ExportAspect::Encoding, true)
            .turned(ExportAspect::Encoding, true);
        assert_eq!(format.encoding(), TextEncoding::ShiftJis);
        viewer.start_exporting(&target, format, window());
        finish_memory_save(&mut viewer);
        assert!(!target.exists());
        viewer.inspect_encoding();
        finish_encoding_inspection(&mut viewer);
        let listing = viewer.palette.as_ref().unwrap().state().encoding().unwrap();
        let EncodingListState::Ready(page) = listing.state() else {
            panic!("inspection failed");
        };
        assert_eq!(page.total(), 1);
        assert_eq!(page.findings().first(), Some((3, 1)));
        viewer.intent(Intent::Cancel, window());
        palette_command(&mut viewer, ":hide 4");
        viewer.start_exporting(
            &target,
            visible_export_format(&viewer)
                .turned(ExportAspect::Encoding, true)
                .turned(ExportAspect::Encoding, true),
            window(),
        );
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"id,name\n2,\x93\x8c\x8b\x9e\n"
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn visible_copy_keeps_header_quotes_bom_endings_and_unsaved_edits() {
        let bytes = b"\xef\xbb\xbfcode,amount\r\n001,3\r\n002,5\n\"003\",4\n004,1\r\n";
        let path = fixture("copy-visible", bytes);
        let target = path.with_extension("copy");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        query_table(&mut viewer, ":sort 2 num desc; filter 2 num >= 3");
        palette_command(&mut viewer, ":hide 3");
        let format = ExportFormat::visible_copy(
            viewer.reader.format(),
            viewer.document.export_counts().unwrap(),
        )
        .unwrap();
        viewer.start_exporting(&path, format, window());
        assert!(viewer.saving.is_none());
        viewer.start_exporting(&target, format, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"\xef\xbb\xbfcode,amount\r\n\"003\",4\nx,3\r\n"
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(viewer.reader.path(), Some(path.as_path()));
        assert_eq!(viewer.document.export_counts(), Some((4, 2)));
        assert!(viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn visible_copy_cancel_and_changed_target_leave_files_untouched() {
        let bytes = format!("id,amount\n{}", "1,2\n".repeat(100_000));
        let path = fixture("copy-cancel", bytes.as_bytes());
        let target = path.with_extension("copy");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        palette_command(&mut viewer, ":hide 2");
        let format = ExportFormat::visible_copy(
            viewer.reader.format(),
            viewer.document.export_counts().unwrap(),
        )
        .unwrap();
        viewer.start_exporting(&target, format, window());
        viewer.intent(Intent::Cancel, window());
        finish_memory_save(&mut viewer);
        assert!(!target.exists());
        let destination = WriteDestination::new(&target).unwrap();
        std::fs::write(&target, b"external").unwrap();
        viewer.start_export_request(destination, format, window());
        if viewer.saving.is_some() {
            finish_memory_save(&mut viewer);
        }
        assert_eq!(std::fs::read(&target).unwrap(), b"external");
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn visible_copy_euc_requires_confirmation_and_preserves_original_history() {
        let bytes = b"id,name\r\n1,keep\r\n2,hide\r\n";
        let path = fixture("visible-euc", bytes);
        let target = path.with_extension("copy");
        let mut viewer = normalization_viewer(
            &path,
            TextFormat::new(TextEncoding::EucJp, Dialect::rfc4180()),
        );
        finish_index(&mut viewer);
        rename_first_header(&mut viewer, "¥‾−");
        palette_command(&mut viewer, ":hide 3");
        let format = ExportFormat::visible_copy(
            viewer.reader.format(),
            viewer.document.export_counts().unwrap(),
        )
        .unwrap();
        for proceed in [false, true] {
            viewer.start_exporting(&target, format, window());
            finish_memory_save(&mut viewer);
            assert!(viewer.pending_export.is_some());
            assert!(!target.exists());
            settle_euc_test_warning(&mut viewer, proceed);
        }
        let result = std::fs::read(&target).unwrap();
        assert_eq!(
            nene_ledger_scan::decoding::decode(TextEncoding::EucJp, &result).text(),
            "\\~－,name\r\n1,keep\r\n"
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(viewer.document.column_name(0).as_deref(), Some("¥‾−"));
        viewer.intent(Intent::Undo, window());
        assert!(!viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn visible_copy_requires_nonempty_projection() {
        let path = fixture("copy-no-view", b"id,amount\n001,3\n002,5\n");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":save-visible", window());
        viewer.intent(Intent::Confirm, window());
        assert!(
            viewer
                .palette
                .as_ref()
                .unwrap()
                .state()
                .preview()
                .first()
                .unwrap()
                .contains("100,000")
        );
        assert!(ExportFormat::visible_copy(viewer.reader.format(), (1, 0)).is_none());
        assert!(ExportFormat::visible_copy(viewer.reader.format(), (100_001, 100_001)).is_none());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn visible_export_cancel_preserves_source_and_does_not_publish_partial_output() {
        let bytes = format!("id,amount\n{}", "1,2\n".repeat(100_000));
        let path = fixture("visible-cancel", bytes.as_bytes());
        let target = path.with_extension("filtered");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        palette_command(&mut viewer, ":hide 2");
        let format = visible_export_format(&viewer);
        viewer.start_exporting(&target, format, window());
        viewer.intent(Intent::Cancel, window());
        finish_memory_save(&mut viewer);
        assert!(!target.exists());
        assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
        assert!(viewer.document.has_unsaved());
        assert_eq!(viewer.document.export_counts(), Some((100_000, 99_999)));
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn visible_export_preserves_ties_and_unsaved_changes_without_affecting_save() {
        let bytes = b"code,amount\n001,3\n002,5\n003,3\n004,1\n005,7\n";
        let path = fixture("visible-order", bytes);
        let target = path.with_extension("filtered");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        query_table(&mut viewer, ":sort 2 num desc; filter 2 num >= 3");
        palette_command(&mut viewer, ":hide 3");
        assert_eq!(viewer.document.export_counts(), Some((5, 3)));
        let format = visible_export_format(&viewer);
        let selection = viewer.document.selection();
        viewer.start_exporting(&target, format, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&target).unwrap(),
            b"code,amount\n005,7\nx,3\n003,3\n"
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert!(viewer.document.has_unsaved());
        assert_eq!(viewer.document.selection(), selection);
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"code,amount\nx,3\n002,5\n003,3\n004,1\n005,7\n"
        );
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn visible_export_rejects_source_and_writes_only_header_for_no_matches() {
        let bytes = b"id,amount\n1,2\n2,3\n";
        let path = fixture("visible-empty", bytes);
        let target = path.with_extension("filtered");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        query_table(&mut viewer, ":filter 2 num >= 10");
        assert_eq!(viewer.document.export_counts(), Some((2, 0)));
        let format = visible_export_format(&viewer);
        viewer.start_exporting(&path, format, window());
        assert!(viewer.saving.is_none());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        viewer.start_exporting(&target, format, window());
        finish_memory_save(&mut viewer);
        assert_eq!(std::fs::read(&target).unwrap(), b"id,amount\n");
        assert!(viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn row_query_escape_closes_before_worker_and_discards_late_result() {
        use std::sync::mpsc::channel;
        use std::time::Duration;
        let bytes = b"id,amount\n1,2\n2,10\n";
        let path = fixture("query-stopping", bytes);
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":sort 1", window());
        let (release, blocked) = channel();
        let (done, stopped) = channel();
        viewer.row_job = Some(
            EncodingCheckJob::spawn(
                move |control| {
                    let released = blocked.recv_timeout(Duration::from_secs(5));
                    done.send((released, control.stopped())).unwrap();
                    Ok(RowQuery::distinct(1).finish())
                },
                viewer.reader.wakeup(),
            )
            .unwrap(),
        );
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.row_job.is_none() && viewer.palette.is_none());
        assert!(viewer.stopping_query.is_some());
        viewer.refresh_row_query();
        assert!(viewer.stopping_query.is_some());
        release.send(()).unwrap();
        assert_eq!(
            stopped.recv_timeout(Duration::from_secs(5)).unwrap(),
            (Ok(()), true)
        );
        let start = std::time::Instant::now();
        while viewer.stopping_query.is_some() {
            assert!(start.elapsed() < Duration::from_secs(5));
            viewer.refresh_row_query();
            std::thread::yield_now();
        }
        assert!(viewer.document.export_view().is_none());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn row_query_cancel_keeps_source() {
        let bytes = b"id,amount\n1,2\n2,10\n";
        let path = fixture("query-cancel", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":sort 1", window());
        viewer.intent(Intent::Confirm, window());
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.row_job.is_none());
        assert!(viewer.palette.is_none());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn row_query_any_keeps_menu_sort_edits_recheck_and_source_order() {
        let path = fixture(
            "any-query",
            b"city,code\nTokyo,01\nKyoto,1\nOsaka,2\nOsaka,003\n",
        );
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(
            &mut viewer,
            ":any 1 text = Tokyo; any 2 num not <= 1; check 2 digits=3",
        );
        assert_eq!(viewer.document.export_counts(), Some((4, 2)));
        let sorted = viewer.document.column_query(":sort 2 num desc");
        query_table(&mut viewer, &sorted);
        assert_eq!(viewer.document.cursor_target().record(), 3);
        viewer.intent(Intent::Type('0'), window());
        viewer.commit_text("02", window());
        viewer.intent(Intent::Confirm, window());
        query_table(&mut viewer, ":recheck");
        assert_eq!(viewer.document.export_counts(), Some((4, 1)));
        assert_eq!(viewer.document.cursor_target().record(), 1);
        viewer.intent(Intent::Cancel, window());
        assert!(!viewer.document.projected());
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"city,code\nTokyo,01\nKyoto,1\nOsaka,002\nOsaka,003\n"
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_view_applies_only_to_subsequent_implicit_comparisons() {
        let bytes = b"id,n,date\n001,2,2025/1/2\n002,10,2024/01/01\n003,02,invalid\n";
        let path = fixture("column-view", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":filter 2 = 2");
        assert_eq!(viewer.document.export_counts(), Some((3, 1)));
        palette_command(&mut viewer, ":as 2 num");
        assert_eq!(viewer.document.export_counts(), Some((3, 1)));
        query_table(&mut viewer, ":filter 2 = 2");
        assert_eq!(viewer.document.export_counts(), Some((3, 2)));
        query_table(&mut viewer, ":sort 2 desc");
        assert_eq!(viewer.document.cursor_target().record(), 2);
        query_table(&mut viewer, ":sort 2 text desc");
        assert_eq!(viewer.document.cursor_target().record(), 1);
        palette_command(&mut viewer, ":as 3 date");
        query_table(&mut viewer, ":any 3 unreadable; any 2 = 10");
        assert_eq!(viewer.document.export_counts(), Some((3, 2)));
        let clean = !viewer.document.has_unsaved();
        viewer.intent(Intent::Save, window());
        assert!(clean && viewer.saving.is_none());
        let target = path.with_extension("copy");
        viewer.start_saving_as(&target);
        finish_memory_save(&mut viewer);
        assert_eq!(std::fs::read(&target).unwrap(), bytes);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(target).unwrap();
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn column_view_reports_current_choice_and_rejects_outside_range() {
        let path = fixture("column-method", b"id,n\n001,2\n002,10\n");
        let mut viewer = edited_viewer(&path);
        finish_index(&mut viewer);
        palette_command(&mut viewer, ":as 2 num");
        for (input, expected) in [
            (":as 2", ":as 2 num"),
            (":as 3 num", "1…2"),
            (":as 2 bad", "1…2"),
        ] {
            viewer.intent(Intent::OpenPalette, window());
            viewer.commit_text(input, window());
            viewer.intent(Intent::Confirm, window());
            let state = viewer.palette.as_ref().unwrap().state();
            assert!(state.preview().first().unwrap().contains(expected));
            viewer.intent(Intent::Cancel, window());
        }
        assert_eq!(viewer.document.resolve_row_query(":sort 2"), ":sort 2 num");
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn row_query_where_survives_heading_sort_and_rejected_input() {
        let bytes = b"id,n,tag\nx,10,T\nz,02,T\ny,1,\nw,4,T\n";
        let path = fixture("where-test", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        palette_command(&mut viewer, ":as 2 num");
        query_table(
            &mut viewer,
            ":where (a | b) & !c; a 1 regex ^(x|y)$; b 2 between 1..2; c 3 empty; sort 2 desc",
        );
        assert_eq!(viewer.document.export_counts(), Some((4, 2)));
        assert_eq!(viewer.document.cursor_target().record(), 1);
        let command = viewer.document.column_query(":sort 1 text desc");
        query_table(&mut viewer, &command);
        assert_eq!(viewer.document.cursor_target().record(), 2);
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":where a|; a 1 text = A", window());
        viewer.intent(Intent::Confirm, window());
        let state = viewer.palette.as_ref().unwrap().state();
        assert!(state.preview().first().unwrap().contains(":where"));
        viewer.intent(Intent::Cancel, window());
        assert_eq!(viewer.document.export_counts(), Some((4, 2)));
        confirm_two_rows(&mut viewer);
        viewer.intent(Intent::Undo, window());
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn duplicates_keep_first_or_last_after_count_undo_and_save() {
        let bytes = b"id,key,part\n1,a,x\n2,b,x\n3,b,x\n4,a,y\n5,a,x\n";
        for (mode, expected) in [
            ("first", "id,key,part\n1,a,x\n2,b,x\n4,a,y\n"),
            ("last", "id,key,part\n3,b,x\n4,a,y\n5,a,x\n"),
        ] {
            let path = fixture(mode, bytes);
            let mut viewer = edited_viewer(&path);
            viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
            finish_index(&mut viewer);
            query_table(&mut viewer, &format!(":duplicates {mode} 2 3"));
            assert_eq!(viewer.document.view().rows().len(), 2);
            confirm_two_rows(&mut viewer);
            viewer.intent(Intent::Undo, window());
            assert!(!viewer.document.has_unsaved());
            viewer.intent(Intent::Redo, window());
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
            viewer.intent(Intent::Save, window());
            finish_memory_save(&mut viewer);
            assert_eq!(std::fs::read(&path).unwrap(), expected.as_bytes());
            drop(viewer);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn duplicates_edit_before_deletion_requires_rescan() {
        let path = fixture("duplicates-stale", b"key,id\na,1\na,2\nb,3\nb,4\n");
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":duplicates last 1");
        viewer.intent(Intent::Type('z'), window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.document.has_unsaved());
        assert!(viewer.document.filtered_deletion().is_none());
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":delete-filtered", window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.palette.as_ref().unwrap().state().preview()[0].contains(":duplicates"));
        viewer.intent(Intent::Cancel, window());
        query_table(&mut viewer, ":duplicates last 1");
        assert_eq!(viewer.document.view().rows().len(), 1);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn delete_filtered_requires_a_fresh_count_before_save() {
        let bytes = b"id,amount\n001,2\n002,10\n003,2\n004,bad\n";
        let path = fixture("delete-filtered", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":filter 2 num = 2");
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":delete-filtered 2", window());
        viewer.intent(Intent::Confirm, window());
        let state = viewer.palette.as_ref().unwrap().state();
        assert_eq!(state.query(), ":delete-filtered ");
        assert!(state.preview().first().unwrap().contains('2'));
        viewer.intent(Intent::Cancel, window());
        assert!(!viewer.document.has_unsaved());
        confirm_two_rows(&mut viewer);
        viewer.intent(Intent::Undo, window());
        assert!(!viewer.document.has_unsaved());
        viewer.intent(Intent::Redo, window());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"id,amount\n002,10\n004,bad\n"
        );
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn confirm_two_rows(viewer: &mut Viewer) {
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":delete-filtered", window());
        viewer.intent(Intent::Confirm, window());
        viewer.commit_text("3", window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.document.projected() && !viewer.document.has_unsaved());
        viewer.commit_text("2", window());
        viewer.intent(Intent::Confirm, window());
        assert!(viewer.palette.is_none() && viewer.document.has_unsaved());
    }

    #[test]
    fn apply_sort_keeps_the_file_until_save_and_round_trips_undo() {
        let bytes = b"id,amount\n001,2\n002,10\n003,2\n004,bad\n";
        let path = fixture("apply-sort", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":sort 2 num desc");
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":apply-sort", window());
        let note = viewer
            .palette
            .as_ref()
            .unwrap()
            .state()
            .preview()
            .first()
            .unwrap();
        assert!(note.contains("Ctrl+Z") && note.contains("Ctrl+S"));
        viewer.intent(Intent::Cancel, window());
        assert!(viewer.document.projected() && !viewer.document.has_unsaved());
        palette_command(&mut viewer, ":apply-sort");
        assert!(!viewer.document.projected() && viewer.document.has_unsaved());
        viewer.intent(Intent::Undo, window());
        assert!(!viewer.document.has_unsaved());
        viewer.intent(Intent::Redo, window());
        assert!(viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"id,amount\n002,10\n001,2\n003,2\n004,bad\n"
        );
        assert!(!viewer.document.has_unsaved());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn apply_sort_rejects_a_filtered_view_without_changing_the_document() {
        let bytes = b"id,amount\n1,2\n2,10\n3,5\n";
        let path = fixture("apply-filtered", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":sort 2 num desc; filter 2 num >= 5");
        viewer.intent(Intent::OpenPalette, window());
        viewer.commit_text(":apply-sort", window());
        viewer.intent(Intent::Confirm, window());
        assert!(
            viewer
                .palette
                .as_ref()
                .unwrap()
                .state()
                .preview()
                .first()
                .unwrap()
                .contains("100,000")
        );
        viewer.intent(Intent::Cancel, window());
        assert_eq!(viewer.document.export_counts(), Some((3, 2)));
        assert!(!viewer.document.has_unsaved());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn row_query_edits_undo_and_save_keep_file_order() {
        let path = fixture("query-save", b"id,amount\n1,2\n2,10\n3,5\n");
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        query_table(&mut viewer, ":sort 2 num desc; filter 2 num >= 5");
        assert!(!viewer.document.has_unsaved());
        viewer.intent(Intent::Type('z'), window());
        viewer.intent(Intent::Confirm, window());
        viewer.intent(Intent::Undo, window());
        assert!(!viewer.document.has_unsaved());
        assert_eq!(viewer.document.cursor_target().record(), 2);
        viewer.intent(Intent::Redo, window());
        viewer.intent(Intent::Save, window());
        finish_memory_save(&mut viewer);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"id,amount\n1,2\nz,10\n3,5\n"
        );
        assert!(viewer.document.projected());
        assert_eq!(viewer.document.view().rows().len(), 2);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn row_query_problem_navigation_follows_visible_order() {
        use nene_ledger_core::structure_problem::StructureProblem;
        let bytes = b"id,amount\na,1,x\nb,5\nc,3,x\nd,2,x\ne,4,x\n";
        let path = fixture("query-problem", bytes);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        query_table(&mut viewer, ":sort 2 num desc; filter 2 num >= 3");
        assert_eq!(viewer.document.cursor_target().record(), 2);
        viewer.settle(PaletteOutcome::Problem(StructureProblem::Columns), window());
        finish_search_jobs(&mut viewer);
        assert_eq!(viewer.document.cursor_target().record(), 5);
        for (forward, expected) in [(true, 3), (true, 5), (false, 3), (false, 5)] {
            viewer.find_ragged(forward);
            finish_search_jobs(&mut viewer);
            assert_eq!(viewer.document.cursor_target().record(), expected);
        }
        assert!(viewer.document.projected());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn hidden_find_skips_the_hidden_match_in_both_directions_and_wraps() {
        use nene_ledger_core::find_options::FindOptions;
        let path = fixture("hidden-find", b"id,value\na,1\na,2\na,3\na,4\n");
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        finish_index(&mut viewer);
        palette_command(&mut viewer, ":hide 3");
        for (forward, expected) in [(true, 3), (false, 1), (false, 4), (true, 1)] {
            viewer
                .document
                .find(FindQuery::new("a", FindOptions::standard()), forward);
            viewer.start_find_pass();
            finish_search_jobs(&mut viewer);
            assert_eq!(viewer.document.cursor_target().record(), expected);
        }
        palette_command(&mut viewer, ":show all");
        viewer
            .document
            .find(FindQuery::new("a", FindOptions::standard()), true);
        viewer.start_find_pass();
        finish_search_jobs(&mut viewer);
        assert_eq!(viewer.document.cursor_target().record(), 2);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn row_query_search_follows_visible_order() {
        use nene_ledger_core::find_options::FindOptions;
        let path = fixture("query-find", b"id,amount\na,2\na,5\na,3\na,4\n");
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
        query_table(&mut viewer, ":sort 2 num desc; filter 2 num >= 3");
        for expected in [4, 3, 2] {
            viewer
                .document
                .find(FindQuery::new("a", FindOptions::standard()), true);
            viewer.start_find_pass();
            finish_search_jobs(&mut viewer);
            assert_eq!(viewer.document.cursor_target().record(), expected);
        }
        query_table(&mut viewer, ":filter 2 num >= 100");
        assert!(viewer.document.view().rows().is_empty());
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    fn finish_search_jobs(viewer: &mut Viewer) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while viewer.finding.is_some() || viewer.replacing.is_some() {
            viewer.finding_report(window());
            viewer.replacing_report();
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
    }

    #[test]
    fn added_search_and_replace_use_the_background_pipeline_without_writing_source() {
        use nene_ledger_application::{
            cursor_step::CursorStep, row_place::RowPlace, selection_mode::SelectionMode,
        };
        use nene_ledger_core::{
            cell_value::CellValue, column_id::ColumnId, find_options::FindOptions,
        };
        let original = b"keep\n";
        let path = fixture("added-background", original);
        let mut viewer = edited_viewer(&path);
        viewer.document = document_from(&viewer.reader, None);
        viewer
            .document
            .report(JobReport::Finished(IndexSummary::new(1, None)));
        viewer
            .document
            .apply(Intent::InsertRows(RowPlace::End), window());
        viewer
            .document
            .show(0, vec![CellRow::new(&["keep"]), CellRow::empty()]);
        viewer.document.commit_text("tail");
        viewer.document.apply(Intent::Confirm, window());
        let added = viewer.document.changes().order().row_at(1).unwrap();
        viewer.document.apply(
            Intent::Move {
                step: CursorStep::Top,
                mode: SelectionMode::Collapse,
            },
            window(),
        );
        viewer
            .document
            .find(FindQuery::new("tail", FindOptions::standard()), true);
        viewer.start_find_pass();
        finish_search_jobs(&mut viewer);
        assert_eq!(viewer.document.selection().cursor().body(), 1);
        viewer
            .document
            .replace_all(FindQuery::new("tail", FindOptions::standard()), "new");
        viewer.start_replace_count();
        finish_search_jobs(&mut viewer);
        assert!(!viewer.document.replace_detail().is_empty());
        assert_eq!(
            viewer.document.edits().get(added, ColumnId::Source(0)),
            Some(&CellValue::Text(String::from("tail")))
        );
        viewer.document.apply(Intent::Confirm, window());
        assert_eq!(
            viewer.document.edits().get(added, ColumnId::Source(0)),
            Some(&CellValue::Text(String::from("new")))
        );
        viewer.document.apply(Intent::Undo, window());
        assert_eq!(
            viewer.document.edits().get(added, ColumnId::Source(0)),
            Some(&CellValue::Text(String::from("tail")))
        );
        assert_eq!(std::fs::read(&path).unwrap(), original);
        drop(viewer);
        std::fs::remove_file(path).unwrap();
    }

    /// 手順のファイル（ADR 0052・GitHub #1407）。
    mod procedure_tests {
        use super::*;
        use nene_ledger_application::procedure::Procedure;
        use nene_ledger_application::procedure_plan::ProcedurePlan;
        use nene_ledger_application::procedure_refusal::{ProcedureRefusal, fault, fill};
        use nene_ledger_application::run_comparison::wrapped;
        use nene_ledger_core::palette_procedure_fault_word::PaletteProcedureFaultWord as Fault;
        use nene_ledger_core::palette_procedure_word::PaletteProcedureWord as Said;

        const MONTH_A: &[u8] = b"code,date,amount\nC1,2024-01-03,100\n,2024-01-01,30\nC3,2024-01-02,250\n,2024-01-05,-5\n,2024-01-04,40\n";
        /// 翌月の表：同じ行で、列の順だけが違う。
        const MONTH_B: &[u8] = b"amount,code,date\n100,C1,2024-01-03\n30,,2024-01-01\n250,C3,2024-01-02\n-5,,2024-01-05\n40,,2024-01-04\n";
        const OTHER: &[u8] = b"cd,name\nC1,x\nC3,y\nC9,z\n";
        /// 月 A で手で当てた順を保存した手順。
        const SAVED: &str = "NeNe Ledger procedure 1\nrole main\nrole other\n\
            step formula main \"double\" = [amount]*2\n\
            step checks main \"code\" required\n\
            step filter main \"amount\" num >= 1\n\
            step sort main \"date\" date desc\n\
            step template main \"date\",\"double\"\n\
            step match \"code\"=\"cd\"\n\
            step output csv utf-8 lf as-needed selection\n";
        const WORDS: &str = "csv utf-8 lf as-needed selection";

        fn language() -> nene_ledger_core::language::Language {
            Preferences::load(None).0.language()
        }

        /// 見出し `name` の列の番号（1 から）。
        fn column(viewer: &Viewer, name: &str) -> usize {
            (0..viewer.document.widths().columns().len())
                .find(|&i| viewer.document.column_name(i).as_deref() == Some(name))
                .unwrap()
                + 1
        }

        /// 手順の裏の仕事（件数・当てる途中）が終わるまで待ち、パレットの下の行を返す。
        fn procedure_lines(viewer: &mut Viewer) -> Vec<String> {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while viewer
                .procedure_run
                .as_ref()
                .is_some_and(crate::procedure_run::ProcedureRun::running)
                || viewer
                    .pending_procedure
                    .as_ref()
                    .is_some_and(crate::procedure_file::ProcedureFile::counting)
            {
                viewer.refresh(window());
                assert!(std::time::Instant::now() < deadline);
                std::thread::yield_now();
            }
            viewer
                .palette
                .as_ref()
                .map(|open| open.state().preview().to_vec())
                .unwrap_or_default()
        }

        /// 欄に `typed` を打って Enter を押し、手順の行を返す。
        fn recipe_command(viewer: &mut Viewer, typed: &str) -> Vec<String> {
            if viewer.palette.is_some() {
                viewer.intent(Intent::Cancel, window());
            }
            viewer.intent(Intent::OpenPalette, window());
            viewer.commit_text(typed, window());
            viewer.intent(Intent::Confirm, window());
            procedure_lines(viewer)
        }

        /// 同じ欄でもう一度 Enter を押す。
        fn again(viewer: &mut Viewer) -> Vec<String> {
            viewer.intent(Intent::Confirm, window());
            procedure_lines(viewer)
        }

        fn add_formula(viewer: &mut Viewer, text: &str) {
            viewer.intent(Intent::OpenPalette, window());
            viewer.open_columns(ColumnTask::Formula(FormulaPlace::Right));
            viewer.commit_text(text, window());
            viewer.intent(Intent::Confirm, window());
            assert!(viewer.palette.is_none(), "{text}");
        }

        fn recipe_path(table: &Path, name: &str) -> PathBuf {
            let path = table.with_file_name(format!("{name}.nlrecipe"));
            drop(std::fs::remove_file(&path));
            path
        }

        fn load_command(recipe: &Path) -> String {
            format!(":recipe-load {}", recipe.display())
        }

        /// 見出しを 1 行目に読んだ表。
        fn headed_viewer(path: &Path) -> Viewer {
            let mut viewer = edited_viewer(path);
            viewer.document = document_from(&viewer.reader, Some(HeaderRows::single(0)));
            finish_index(&mut viewer);
            viewer
        }

        /// 隣の表 `other` を開き、`path` の表を操作中に戻す。
        fn paired_viewer(path: &Path, other: &Path) -> Viewer {
            let mut viewer = rules_viewer(path, other);
            viewer.switch_pane(window());
            viewer
        }

        /// 照合した隣の表を閉じて別の表を開いたら、前の照合を手順に保存しない。同じ表を開き直せば保存する（#1489）。
        #[test]
        fn a_match_against_a_closed_other_table_is_not_saved() {
            let a = fixture("stale-match-a", b"code,amount\nC1,1\n");
            let x = fixture("stale-match-x", b"cd,name\nC1,x\n");
            let y = fixture("stale-match-y", b"name,cd\nx,C1\n");
            let recipe = recipe_path(&a, "stale-match");
            let mut viewer = headed_viewer(&a);
            viewer.open_other(&x, window());
            finish_index(&mut viewer);
            viewer.switch_pane(window());
            run_match(&mut viewer, ":match 1=1");
            viewer.palette = None;
            let saved = |pane: &mut Viewer| {
                recipe_command(pane, &format!(":recipe-save {}", recipe.display()))
                    .iter()
                    .any(|line| line.contains("step match"))
            };
            assert!(saved(&mut viewer));
            viewer.palette = None;
            let reopen = |pane: &mut Viewer, next: &Path| {
                pane.switch_pane(window());
                pane.close_pane(window());
                assert!(pane.pair.is_none());
                pane.open_other(next, window());
                finish_index(pane);
                pane.switch_pane(window());
                assert!(
                    pane.reader
                        .path()
                        .unwrap()
                        .ends_with(a.file_name().unwrap())
                );
            };
            reopen(&mut viewer, &y);
            assert!(!saved(&mut viewer));
            viewer.palette = None;
            reopen(&mut viewer, &x);
            assert!(saved(&mut viewer));
            drop(viewer);
            for path in [a, x, y] {
                std::fs::remove_file(path).unwrap();
            }
            let _gone = std::fs::remove_file(recipe);
        }

        /// 表の今の状態（手順を断ったときに何も変わらないことを確かめる）。
        fn state(viewer: &Viewer) -> (u64, Option<String>, Option<Vec<Option<String>>>, usize) {
            (
                viewer.document.content_revision(),
                viewer.document.row_query_text(),
                viewer.document.template_names(),
                viewer.document.widths().columns().len(),
            )
        }

        /// 表を、形式 `words` で `out` に書き出す。
        fn export_as(viewer: &mut Viewer, words: &str, out: &Path) {
            let chosen = viewer.export_format_of(words).unwrap();
            viewer.start_exporting(out, chosen, window());
            finish_memory_save(viewer);
        }

        /// 月 A に、式 → 検査・絞り込み・並べ替え → 並べ方 → 書き出し → 照合を手で当てる。照合の行を返す。
        fn manual_month(manual: &mut Viewer, other: &Path, out: &Path) -> Vec<String> {
            add_formula(manual, "double = [amount]*2");
            let (code, amount, date) = (
                column(manual, "code"),
                column(manual, "amount"),
                column(manual, "date"),
            );
            let typed =
                format!(":check {code} required; filter {amount} num >= 1; sort {date} date desc");
            query_table(manual, &typed);
            manual.intent(Intent::OpenPalette, window());
            manual.commit_text(":template date,double", window());
            manual.intent(Intent::Confirm, window());
            let menu = manual.palette.as_mut().unwrap().state_mut();
            let PaletteOutcome::Export(chosen) = menu.click(5, 0) else {
                panic!("export")
            };
            assert_eq!(chosen.words(), WORDS);
            manual.start_exporting(out, chosen, window());
            finish_memory_save(manual);
            // 書き出しの形式を選んだ段を閉じる（開いた欄での Esc ではないので、検査は外れない）。
            manual.palette = None;
            manual.open_other(other, window());
            finish_index(manual);
            manual.switch_pane(window());
            run_match(manual, ":match 1=1");
            manual.palette.as_ref().unwrap().state().preview().to_vec()
        }

        /// 保存は、一度目の Enter で中身を見せ、二度目で新しいファイルに書く。既にあるファイルは置き換えない。
        fn save_recipe(viewer: &mut Viewer, recipe: &Path) {
            let typed = format!(":recipe-save {}", recipe.display());
            let preview = recipe_command(viewer, &typed);
            let ready = wrapped(&fill(language(), Said::SaveReady, &[]));
            assert_eq!(preview[..ready.len()], ready);
            assert_eq!(
                preview[ready.len() + 1..],
                *SAVED.lines().map(String::from).collect::<Vec<_>>()
            );
            assert!(!recipe.exists());
            assert_eq!(again(viewer)[0], fill(language(), Said::Saved, &[]));
            assert_eq!(std::fs::read_to_string(recipe).unwrap(), SAVED);
            assert_eq!(Procedure::parse(SAVED).unwrap().render(), SAVED);
            recipe_command(viewer, &typed);
            let shown = recipe.display().to_string();
            assert_eq!(
                again(viewer),
                wrapped(&fault(language(), Fault::Exists, &[&shown]))
            );
            assert_eq!(std::fs::read_to_string(recipe).unwrap(), SAVED);
        }

        /// 月 B：一度目の Enter は確かめるだけで表を変えず、二度目で当てる。出力は欄に命令を入れるだけ。
        fn apply_next(next: &mut Viewer, recipe: &Path, manual_match: &[String]) {
            let before = state(next);
            let checked = recipe_command(next, &load_command(recipe));
            let ready = wrapped(&fill(language(), Said::LoadReady, &[]));
            assert_eq!(checked[..ready.len()], ready);
            assert_eq!(checked[ready.len()], recipe.display().to_string());
            let mapped = format!("  {}", fill(language(), Said::Column, &["amount", "1"]));
            assert!(checked.contains(&mapped), "{checked:?}");
            let shown = format!("  {}", fill(language(), Said::Shown, &["2", "3", "5"]));
            assert!(checked.contains(&shown), "{checked:?}");
            assert_eq!(state(next), before);
            let applied = again(next);
            assert_eq!(applied[0], fill(language(), Said::Applied, &[]));
            assert_eq!(applied[1..=manual_match.len()], *manual_match);
            let field = next.palette.as_ref().unwrap().state().query();
            assert_eq!(field, format!(":export {WORDS}"));
        }

        /// 手で順に当てた月 A と、その手順を保存して列の順の違う月 B に当てた結果が同じ（AUTO-01・AUTO-02）。
        #[test]
        fn procedure_applied_to_reordered_columns_equals_the_manual_sequence() {
            let a = fixture("procedure-month-a", MONTH_A);
            let b = fixture("procedure-month-b", MONTH_B);
            let other = fixture("procedure-other", OTHER);
            let recipe = recipe_path(&a, "procedure-month");
            let (manual_out, next_out) =
                (a.with_extension("manual-out"), b.with_extension("next-out"));
            let mut manual = headed_viewer(&a);
            let manual_match = manual_month(&mut manual, &other, &manual_out);
            save_recipe(&mut manual, &recipe);
            let mut next = paired_viewer(&b, &other);
            apply_next(&mut next, &recipe, &manual_match);
            export_as(&mut next, WORDS, &next_out);
            let expected = b"date,double\n2024-01-04,80\n2024-01-01,60\n";
            assert_eq!(std::fs::read(&manual_out).unwrap(), expected);
            assert_eq!(std::fs::read(&next_out).unwrap(), expected);
            assert_eq!(std::fs::read(&b).unwrap(), MONTH_B);
            drop((manual, next));
            for path in [a, b, other, recipe, manual_out, next_out] {
                std::fs::remove_file(path).unwrap();
            }
        }

        /// 手順 `text` を読ませると、段階 `step` と理由 `word` を示して断り、表を変えない。
        fn assert_refused(
            viewer: &mut Viewer,
            recipe: &Path,
            text: &str,
            (step, word): (usize, Fault),
        ) {
            std::fs::write(recipe, text).unwrap();
            let before = state(viewer);
            let refusal = ProcedurePlan::new(
                &Procedure::parse(text).unwrap(),
                (&viewer.document, None),
                (&viewer.cp932, language()),
            )
            .unwrap_err();
            assert_eq!((refusal.step(), refusal.word()), (step, word), "{text}");
            let lines = recipe_command(viewer, &load_command(recipe));
            let shown = recipe.display().to_string();
            assert_eq!(
                lines,
                wrapped(&refusal.sentence(language(), &shown)),
                "{text}"
            );
            assert_eq!(state(viewer), before, "{text}");
        }

        /// 列が無い・見出しが二つある・知らない版・式の誤り・隣の表が無いときは、段階と理由を示し、表を変えない。
        #[test]
        fn procedure_refusals_name_the_step_and_change_nothing() {
            let a = fixture("procedure-refuse", b"code,code,amount\nC1,x,1\n");
            let recipe = recipe_path(&a, "procedure-refuse");
            let mut viewer = headed_viewer(&a);
            query_table(&mut viewer, ":check 3 required");
            let head = "NeNe Ledger procedure 1\nrole main\n";
            for (steps, refused) in [
                ("step filter main \"note\" num >= 1\n", (1, Fault::Missing)),
                ("step sort main \"code\" text asc\n", (1, Fault::Ambiguous)),
                ("step formula main \"x\" = [amount]+\n", (1, Fault::Formula)),
                (
                    "role other\nstep formula main \"x\" = [amount]+1\nstep match \"amount\"=\"cd\"\n",
                    (2, Fault::NoOther),
                ),
            ] {
                assert_refused(&mut viewer, &recipe, &format!("{head}{steps}"), refused);
            }
            let before = state(&viewer);
            std::fs::write(&recipe, "NeNe Ledger procedure 2\nrole main\n").unwrap();
            let lines = recipe_command(&mut viewer, &load_command(&recipe));
            let shown = recipe.display().to_string();
            let expected =
                ProcedureRefusal::whole(Fault::Version, "2").sentence(language(), &shown);
            assert_eq!(lines, wrapped(&expected));
            assert_eq!(state(&viewer), before);
            drop(viewer);
            std::fs::remove_file(recipe).unwrap();
            std::fs::remove_file(a).unwrap();
        }

        /// 式の列の上限（見出しを含めて 10 万行）を超える表では、1 回目の Enter で上限の理由を示して断り、表を変えない。
        /// 前は確かめが通り、当てるときに理由なく止まった（#1476）。上限に収まる表には当てられる。
        #[test]
        fn a_formula_step_over_the_row_limit_is_refused_when_checked() {
            use nene_ledger_application::document::MAX_COPY_ROWS;
            let limit = usize::try_from(MAX_COPY_ROWS).unwrap();
            let table = |rows: usize| {
                let body: Vec<String> = (0..rows).map(|i| format!("C{i},{i}\n")).collect();
                format!("code,amount\n{}", body.concat())
            };
            let over = fixture("procedure-formula-limit", table(limit).as_bytes());
            let recipe = recipe_path(&over, "procedure-formula-limit");
            let text =
                "NeNe Ledger procedure 1\nrole main\nstep formula main \"double\" = [amount]*2\n";
            let mut refused = headed_viewer(&over);
            assert_eq!(
                refused.document.column_lines_over_limit(),
                Some(MAX_COPY_ROWS + 1)
            );
            assert_refused(&mut refused, &recipe, text, (1, Fault::FormulaRows));
            let sentence = ProcedureRefusal::at(
                1,
                Fault::FormulaRows,
                &nene_ledger_application::status_line::formula_limit(language(), MAX_COPY_ROWS + 1),
            )
            .sentence(language(), &recipe.display().to_string());
            assert_eq!(
                recipe_command(&mut refused, &load_command(&recipe)),
                wrapped(&sentence)
            );
            drop(refused);
            let fits = fixture("procedure-formula-fits", table(limit - 1).as_bytes());
            let mut applied = headed_viewer(&fits);
            assert_eq!(applied.document.column_lines_over_limit(), None);
            recipe_command(&mut applied, &load_command(&recipe));
            assert_eq!(again(&mut applied)[0], fill(language(), Said::Applied, &[]));
            assert_eq!(applied.document.widths().columns().len(), 3);
            drop(applied);
            for path in [over, fits, recipe] {
                std::fs::remove_file(path).unwrap();
            }
        }

        /// 行の条件で 0 行になる表では、列の並べ方の段で止め、残る行が無いという理由を示して表を戻す（#1480）。
        #[test]
        fn a_template_step_after_no_rows_says_why_it_stopped() {
            let a = fixture("procedure-empty-filter", MONTH_A);
            let recipe = recipe_path(&a, "procedure-empty-filter");
            let text = "NeNe Ledger procedure 1\nrole main\n\
                step filter main \"amount\" num >= 999999\n\
                step template main \"date\",\"amount\"\n";
            std::fs::write(&recipe, text).unwrap();
            let mut viewer = headed_viewer(&a);
            let before = state(&viewer);
            let checked = recipe_command(&mut viewer, &load_command(&recipe));
            let shown = format!("  {}", fill(language(), Said::Shown, &["0", "5", "5"]));
            assert!(checked.contains(&shown), "{checked:?}");
            let reason = fault(language(), Fault::NoRowsLeft, &[]);
            let stopped = fill(language(), Said::Stopped, &["2", &reason]);
            assert_eq!(again(&mut viewer), wrapped(&stopped));
            assert_eq!(state(&viewer), before);
            drop(viewer);
            for path in [a, recipe] {
                std::fs::remove_file(path).unwrap();
            }
        }

        /// 書き出しの行の範囲 `visible` には行の条件の段、`selection` には列の並べ方の段が要る。手で書いた手順で欠けていれば、
        /// 確かめの時点で書き出しの段の番号と理由を示して断り、表を変えない（#1485）。
        #[test]
        fn an_export_range_without_its_step_is_refused_when_checked() {
            let a = fixture("procedure-export-scope", MONTH_A);
            let recipe = recipe_path(&a, "procedure-export-scope");
            let mut viewer = headed_viewer(&a);
            let head = "NeNe Ledger procedure 1\nrole main\n";
            for steps in [
                "step output csv utf-8 lf as-needed visible\n",
                "step formula main \"x\" = [amount]*2\nstep output csv utf-8 lf as-needed visible\n",
                "step filter main \"amount\" num >= 1\nstep output csv utf-8 lf as-needed selection\n",
            ] {
                let text = format!("{head}{steps}");
                let step = text.lines().count() - 2;
                assert_refused(&mut viewer, &recipe, &text, (step, Fault::OutputScope));
            }
            let fits = format!(
                "{head}step filter main \"amount\" num >= 1\nstep output csv utf-8 lf as-needed visible\n"
            );
            std::fs::write(&recipe, &fits).unwrap();
            recipe_command(&mut viewer, &load_command(&recipe));
            assert_eq!(again(&mut viewer)[0], fill(language(), Said::Applied, &[]));
            assert_eq!(
                viewer.palette.as_ref().unwrap().state().query(),
                ":export csv utf-8 lf as-needed visible"
            );
            drop(viewer);
            for path in [a, recipe] {
                std::fs::remove_file(path).unwrap();
            }
        }

        /// 式 2 つと照合の手順を置いた、千行の表と隣の表。
        fn cancel_fixture(name: &str) -> (PathBuf, PathBuf, PathBuf) {
            let rows: Vec<String> = (0_u32..1_000).map(|i| format!("C{i},{i}\n")).collect();
            let bytes = format!("code,amount\n{}", rows.concat());
            let a = fixture(name, bytes.as_bytes());
            let other = fixture(&format!("{name}-other"), OTHER);
            let recipe = recipe_path(&a, name);
            std::fs::write(
                &recipe,
                "NeNe Ledger procedure 1\nrole main\nrole other\n\
                 step formula main \"double\" = [amount]*2\n\
                 step formula main \"triple\" = [amount]*3\n\
                 step match \"code\"=\"cd\"\n",
            )
            .unwrap();
            (a, other, recipe)
        }

        /// 確かめた後に表を変えれば当てずに確かめ直し、当てている途中の Esc では当てる前の表に戻る。
        #[test]
        fn procedure_edit_after_check_and_cancel_midway_leave_the_table() {
            let (a, other, recipe) = cancel_fixture("procedure-cancel");
            let mut viewer = paired_viewer(&a, &other);
            let before = state(&viewer);
            recipe_command(&mut viewer, &load_command(&recipe));
            viewer.intent(Intent::Cancel, window());
            viewer.intent(Intent::Type('z'), window());
            viewer.intent(Intent::Confirm, window());
            let edited = state(&viewer);
            assert_ne!(edited.0, before.0);
            let checked = recipe_command(&mut viewer, &load_command(&recipe));
            assert_eq!(
                checked[0],
                wrapped(&fill(language(), Said::LoadReady, &[]))[0]
            );
            // 二度目の Enter で式を足して照合を始めたところで Esc：式の列も消えた当てる前の表に戻る。
            viewer.intent(Intent::Confirm, window());
            assert!(viewer.procedure_run.is_some());
            viewer.intent(Intent::Cancel, window());
            assert!(viewer.procedure_run.is_none());
            assert_eq!(state(&viewer), edited);
            let preview = viewer.palette.as_ref().unwrap().state().preview();
            assert_eq!(preview, [fill(language(), Said::Cancelled, &[])]);
            drop(viewer);
            for path in [a, other, recipe] {
                std::fs::remove_file(path).unwrap();
            }
        }

        /// 途中の失敗（隣の表のファイルが外で変わった）は当てる前の表に戻し、式だけの手順は Ctrl+Z 1 回で戻る。
        #[test]
        fn procedure_failure_midway_restores_and_one_undo_removes_formulas() {
            let (a, other, recipe) = cancel_fixture("procedure-failure");
            let mut viewer = paired_viewer(&a, &other);
            let before = state(&viewer);
            recipe_command(&mut viewer, &load_command(&recipe));
            std::fs::write(&other, b"cd,name\nC1,changed-outside\n").unwrap();
            let failed = again(&mut viewer);
            let stopped = fill(language(), Said::Stopped, &["3", ""]);
            let prefix = stopped.split(':').next().unwrap();
            assert!(failed[0].starts_with(prefix), "{failed:?}");
            assert_eq!(state(&viewer), before);
            std::fs::write(
                &recipe,
                "NeNe Ledger procedure 1\nrole main\n\
                 step formula main \"double\" = [amount]*2\n\
                 step formula main \"triple\" = [amount]*3\n",
            )
            .unwrap();
            recipe_command(&mut viewer, &load_command(&recipe));
            assert_eq!(again(&mut viewer)[0], fill(language(), Said::Applied, &[]));
            assert_eq!(viewer.document.widths().columns().len(), before.3 + 2);
            viewer.intent(Intent::Cancel, window());
            viewer.intent(Intent::Undo, window());
            assert_eq!(viewer.document.widths().columns().len(), before.3);
            drop(viewer);
            for path in [a, other, recipe] {
                std::fs::remove_file(path).unwrap();
            }
        }

        /// 離れた列を並べて選び、絞り込み、行を隠した画面から当てても、何もしていない画面から当てたのと同じ（決定 18）。
        #[test]
        fn procedure_result_does_not_depend_on_the_display_before_it() {
            let a = fixture("procedure-display", MONTH_A);
            let recipe = recipe_path(&a, "procedure-display");
            std::fs::write(
                &recipe,
                "NeNe Ledger procedure 1\nrole main\n\
                 step formula main \"double\" = [amount]*2\n\
                 step output csv utf-8 lf as-needed all-rows\n",
            )
            .unwrap();
            let reset = wrapped(&fill(language(), Said::ResetDisplay, &[]));
            let mut plain = headed_viewer(&a);
            let checked = recipe_command(&mut plain, &load_command(&recipe));
            assert!(!checked.contains(&reset[0]), "{checked:?}");
            assert_eq!(again(&mut plain)[0], fill(language(), Said::Applied, &[]));
            let mut changed = headed_viewer(&a);
            query_table(&mut changed, ":filter 1 = C1");
            let hidden = changed.document.change_row_visibility(":hide 3").unwrap();
            let _clipboard = changed.effect(hidden);
            let input = ":template amount,code".trim_start_matches(":template ");
            changed.document.select_template(input, window()).unwrap();
            let shown = recipe_command(&mut changed, &load_command(&recipe));
            assert!(
                shown.windows(reset.len()).any(|lines| lines == reset),
                "{shown:?}"
            );
            assert_eq!(again(&mut changed)[0], fill(language(), Said::Applied, &[]));
            assert_eq!(state(&changed), state(&plain));
            assert!(!changed.document.display_changed());
            assert!(!changed.document.has_hidden_rows());
            drop((plain, changed));
            for path in [a, recipe] {
                std::fs::remove_file(path).unwrap();
            }
        }

        /// 何もしていない表では、ファイルの名前を聞かずに、保存するものが無いと言う。
        #[test]
        fn procedure_save_without_any_step_says_what_to_do() {
            let a = fixture("procedure-nothing", MONTH_A);
            let mut viewer = headed_viewer(&a);
            let said = wrapped(&fault(language(), Fault::NothingToSave, &[]));
            assert_eq!(recipe_command(&mut viewer, ":recipe-save"), said);
            drop(viewer);
            std::fs::remove_file(a).unwrap();
        }

        /// 2 つのファイルへの書き出しの計算の規則は、保存した手順に残り、列の順の違う表でも同じ規則で書き出す。
        #[test]
        fn procedure_keeps_the_calculation_rules_of_a_split_output() {
            let a = fixture("procedure-rules", MONTH_A);
            let b = fixture("procedure-rules-next", MONTH_B);
            let recipe = recipe_path(&a, "procedure-rules");
            let mut viewer = headed_viewer(&a);
            query_table(&mut viewer, ":check 1 required");
            split_command(
                &mut viewer,
                ":check-split sum 3 round -2 half each unmeasured ND",
            );
            viewer.intent(Intent::Confirm, window());
            split_lines(&mut viewer);
            recipe_command(&mut viewer, &format!(":recipe-save {}", recipe.display()));
            assert_eq!(again(&mut viewer)[0], fill(language(), Said::Saved, &[]));
            let step = "step output split sum \"amount\" round -2 half each unmeasured ND\n";
            let saved = std::fs::read_to_string(&recipe).unwrap();
            assert!(saved.ends_with(step), "{saved}");
            let mut next = headed_viewer(&b);
            recipe_command(&mut next, &load_command(&recipe));
            assert_eq!(again(&mut next)[0], fill(language(), Said::Applied, &[]));
            assert_eq!(
                next.palette.as_ref().unwrap().state().query(),
                ":check-split sum 1 round -2 half each unmeasured ND"
            );
            drop((viewer, next));
            for path in split_paths(&a).into_iter().chain([a, b, recipe]) {
                std::fs::remove_file(path).unwrap();
            }
        }

        /// 記録の項目の手順と式の列の部分（`recipe_*` と `formula[…]`）。
        fn made_entries(viewer: &Viewer) -> Vec<(String, String)> {
            viewer.document.made_by().entries()
        }

        /// 記録に書く「当てた後の変更」の値（手順の項目が無ければ `None`）。
        fn changed_after(viewer: &Viewer) -> Option<String> {
            made_entries(viewer)
                .into_iter()
                .find(|(key, _)| key == "recipe_changed_after")
                .map(|(_, value)| value)
        }

        /// 手順 `recipe` を確かめて当て、パレットを閉じる。当てた直後の手順と式の列の項目を返す。
        fn apply_recipe(viewer: &mut Viewer, recipe: &Path) -> Vec<(String, String)> {
            recipe_command(viewer, &load_command(recipe));
            assert_eq!(again(viewer)[0], fill(language(), Said::Applied, &[]));
            viewer.intent(Intent::Cancel, window());
            made_entries(viewer)
        }

        /// カーソルのセルに 1 文字を打って確定する（1 手）。
        fn edit_cell(viewer: &mut Viewer, character: char) {
            viewer.intent(Intent::Type(character), window());
            viewer.intent(Intent::Confirm, window());
        }

        /// 式の列を足し、検査をして、`:check-split record` を欄に入れる手順。
        const RECORDED_RECIPE: &str = "NeNe Ledger procedure 1\nrole main\n\
            step formula main \"double\" = [amount]*2\n\
            step checks main \"code\" required\n\
            step output split record\n";

        /// 欄の `:check-split record` で数え、確認の画面に手順の名前と式が出ることを確かめてから書く。
        fn write_recorded_split(viewer: &mut Viewer) {
            use nene_ledger_core::palette_split_word::PaletteSplitWord;
            assert_eq!(
                viewer.palette.as_ref().unwrap().state().query(),
                ":check-split record"
            );
            viewer.intent(Intent::Confirm, window());
            let confirm = split_lines(viewer);
            let recipe_line = split_sentence(PaletteSplitWord::RecordRecipe, &["月次.nlrecipe"]);
            let formula_line =
                split_sentence(PaletteSplitWord::RecordFormula, &["double", "[amount]*2"]);
            assert!(confirm.contains(&recipe_line), "{confirm:?}");
            assert!(confirm.contains(&formula_line), "{confirm:?}");
            viewer.intent(Intent::Confirm, window());
            let done = split_lines(viewer);
            assert_eq!(done[0], split_sentence(PaletteSplitWord::DoneRecord, &[]));
        }

        /// 手順を当てた表で 3 つのファイルを書くと、記録に手順の名前・版・読んだバイト列の SHA-256・当てた後の変更の
        /// 有無と式の列の式が入り、確認の画面にも出る。すぐ後に比べると同じ（ADR 0054 の追記 #1410）。
        #[test]
        fn recipe_and_formulas_are_recorded_and_compare_as_the_same() {
            use nene_ledger_core::palette_compare_word::PaletteCompareWord;
            let a = compare_fixture("recipe-record", MONTH_A);
            let recipe = recipe_path(&a, "月次");
            std::fs::write(&recipe, RECORDED_RECIPE).unwrap();
            let mut viewer = headed_viewer(&a);
            recipe_command(&mut viewer, &load_command(&recipe));
            assert_eq!(again(&mut viewer)[0], fill(language(), Said::Applied, &[]));
            write_recorded_split(&mut viewer);
            let record = std::fs::read_to_string(record_path(&a)).unwrap();
            // SHA-256 は、記録を書く道と別に、手順のファイルのバイト列から 1 度に求めた値と同じ。
            let (_, sha) = file_sha256(&recipe);
            let expected = format!(
                "\r\nrecipe_name,月次.nlrecipe\r\nrecipe_version,1\r\nrecipe_sha256,{sha}\r\n\
                 recipe_changed_after,no\r\nformula[1:double],[amount]*2\r\nrows_total,"
            );
            assert!(
                record.starts_with("\u{FEFF}record_version,3\r\n"),
                "{record}"
            );
            assert!(record.contains(&expected), "{record}");
            assert!(!record.contains(&a.parent().unwrap().display().to_string()));
            assert_eq!(
                compare_command(&mut viewer, ":check-compare"),
                [compare_sentence(PaletteCompareWord::Same, &[])]
            );
            assert_eq!(std::fs::read(&a).unwrap(), MONTH_A);
            drop(viewer);
            remove_recorded(&a);
        }

        /// 当てた後にセルを変えると「当てた後の変更」が `yes` になり、その手を戻すと `no` に戻る。当てた手（式の列）を
        /// 戻すと手順の項目は無くなり、やり直すと戻る。戻した後に別の手を積めば、もう戻らない。
        #[test]
        fn recipe_record_follows_edits_and_undo() {
            let a = fixture("recipe-undo", MONTH_A);
            let recipe = recipe_path(&a, "recipe-undo");
            std::fs::write(&recipe, RECORDED_RECIPE).unwrap();
            let mut viewer = headed_viewer(&a);
            assert!(made_entries(&viewer).is_empty());
            let applied = apply_recipe(&mut viewer, &recipe);
            assert_eq!(changed_after(&viewer).as_deref(), Some("no"));
            edit_cell(&mut viewer, 'z');
            assert_eq!(changed_after(&viewer).as_deref(), Some("yes"));
            viewer.intent(Intent::Undo, window());
            assert_eq!(made_entries(&viewer), applied);
            // 式の列を足した 1 手を戻すと、当てる前の表：手順も式の列も記録に書かない。
            viewer.intent(Intent::Undo, window());
            assert!(made_entries(&viewer).is_empty());
            // やり直すと手順は戻る。列を戻した時に検査の結果は外れるので、当てた直後と条件が違う（`yes`）。同じ検査を
            // 当て直せば、当てた直後と同じ。
            viewer.intent(Intent::Redo, window());
            assert_eq!(changed_after(&viewer).as_deref(), Some("yes"));
            query_table(&mut viewer, ":check 1 required");
            assert_eq!(made_entries(&viewer), applied);
            viewer.intent(Intent::Undo, window());
            edit_cell(&mut viewer, 'y');
            viewer.intent(Intent::Undo, window());
            assert!(made_entries(&viewer).is_empty());
            drop(viewer);
            for path in [a, recipe] {
                std::fs::remove_file(path).unwrap();
            }
        }

        /// 別の手順を当てる途中で Esc を押すと、前に当てた手順の状態のまま（当てる前の表ごと戻す）。
        #[test]
        fn a_cancelled_application_keeps_the_former_recipe() {
            let a = fixture("recipe-cancel", MONTH_A);
            let recipe = recipe_path(&a, "recipe-cancel");
            std::fs::write(&recipe, RECORDED_RECIPE).unwrap();
            let other = recipe_path(&a, "recipe-cancel-other");
            std::fs::write(
                &other,
                "NeNe Ledger procedure 1\nrole main\nstep checks main \"amount\" required\n",
            )
            .unwrap();
            let mut viewer = headed_viewer(&a);
            let kept = apply_recipe(&mut viewer, &recipe);
            assert_eq!(changed_after(&viewer).as_deref(), Some("no"));
            recipe_command(&mut viewer, &load_command(&other));
            viewer.intent(Intent::Confirm, window());
            assert!(viewer.procedure_run.is_some());
            viewer.intent(Intent::Cancel, window());
            assert!(viewer.procedure_run.is_none());
            assert_eq!(made_entries(&viewer), kept);
            drop(viewer);
            for path in [a, recipe, other] {
                std::fs::remove_file(path).unwrap();
            }
        }

        /// 当てている途中に原本が外で変わったら、当てる前の表に戻して止め、外での変更の知らせを残す（#1501）。
        #[test]
        fn an_outside_change_while_applying_stays_on_the_restored_table() {
            let a = fixture("procedure-outside", MONTH_A);
            let recipe = recipe_path(&a, "procedure-outside");
            std::fs::write(
                &recipe,
                "NeNe Ledger procedure 1\nrole main\nstep checks main \"amount\" required\n",
            )
            .unwrap();
            let mut viewer = headed_viewer(&a);
            let before = viewer.document.content_revision();
            recipe_command(&mut viewer, &load_command(&recipe));
            viewer.intent(Intent::Confirm, window());
            assert!(viewer.procedure_run.is_some());
            let mut changed = MONTH_A.to_vec();
            changed.extend_from_slice(b"Z9,1\n");
            std::fs::write(&a, changed).unwrap();
            viewer.check_outside();
            viewer.refresh_procedure(window());
            assert!(viewer.procedure_run.is_none());
            assert_eq!(viewer.document.content_revision(), before);
            assert!(viewer.document.outside().is_some());
            drop(viewer);
            for path in [a, recipe] {
                std::fs::remove_file(path).unwrap();
            }
        }

        /// 式の段階で作った列を、後の段階の絞り込みに使える（件数は当ててから数える）。
        #[test]
        fn procedure_later_step_uses_a_formula_column() {
            let a = fixture("procedure-formula-rows", MONTH_A);
            let recipe = recipe_path(&a, "procedure-formula-rows");
            std::fs::write(
                &recipe,
                "NeNe Ledger procedure 1\nrole main\n\
                 step formula main \"double\" = [amount]*2\n\
                 step filter main \"double\" num >= 200\n\
                 step template main \"code\",\"double\"\n\
                 step output csv utf-8 lf as-needed selection\n",
            )
            .unwrap();
            let mut viewer = headed_viewer(&a);
            let checked = recipe_command(&mut viewer, &load_command(&recipe));
            let later = format!("  {}", fill(language(), Said::CountLater, &[]));
            assert!(checked.contains(&later), "{checked:?}");
            assert_eq!(again(&mut viewer)[0], fill(language(), Said::Applied, &[]));
            let out = a.with_extension("formula-out");
            export_as(&mut viewer, WORDS, &out);
            assert_eq!(
                std::fs::read(&out).unwrap(),
                b"code,double\nC1,200\nC3,500\n"
            );
            drop(viewer);
            for path in [a, recipe, out] {
                std::fs::remove_file(path).unwrap();
            }
        }
    }
}
