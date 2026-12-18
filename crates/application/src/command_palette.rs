//! コマンドパレットの状態（AUTO-03・Issue #41）。

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use nene_ledger_core::dialect_candidate::DialectCandidate;
use nene_ledger_core::draw_command::DrawCommand;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette::Palette;
use nene_ledger_core::palette_encoding_word::PaletteEncodingWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::preedit::Preedit;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::about_line::AboutLine;
use crate::column_task::ColumnTask;
use crate::command_id::CommandId;
use crate::cursor_step::CursorStep;
use crate::detail_key::DetailKey;
use crate::detail_pane::DetailPane;
use crate::export_format::ExportFormat;
use crate::export_line::ExportLine;
use crate::find_toggle::FindToggle;
use crate::formula_place::FormulaPlace;
use crate::formula_recall::FormulaRecall;
use crate::go_to_target::GoToTarget;
use crate::guide_note::GuideNote;
use crate::intent::Intent;
use crate::note_tone::NoteTone;
use crate::palette_heading::PaletteHeading;
use crate::palette_item::PaletteItem;
use crate::palette_mode::PaletteMode;
use crate::palette_outcome::PaletteOutcome;
use crate::palette_painter::PalettePainter;
use crate::palette_search::{
    self, SECTION_FIRST, commands_with_recent, key_list, readings, section_items, themes,
};
use crate::reading_aspect::ReadingAspect;
use crate::reading_choice::ReadingChoice;
use crate::scroll::Scroll;
use crate::window_view::WindowView;
use nene_ledger_core::find_options::FindOptions;
use nene_ledger_core::find_query::FindQuery;

/// `PageUp` / `PageDown` で動く候補の数。
const PAGE: usize = 10;

/// コマンドパレットの状態。段・検索の文字列・選んでいる候補・判別の候補（候補を選ぶ段で見せる）。
/// 開いている間は、どのキーもここへ来る（表には届かない）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandPalette {
    mode: PaletteMode,
    query: String,
    transform: Option<(u64, nene_ledger_core::column_transform::ColumnTransform)>,
    deletion: Option<(u64, crate::query_results::QueryResults)>,
    lesson: Option<crate::vim_help::Lesson>,
    selected: usize,
    candidates: Vec<DialectCandidate>,
    find_options: FindOptions,
    replacement: String,
    /// 窓の下へ寄せているか（表の端の当たりが箱の下に入ったとき・GitHub Issue #286）。閉じるまでそのまま。
    low: bool,
    /// 探す欄の文字を全部選んでいるか（前に探した文字を入れて開いたとき）。打てば置き換わり、Backspace で消える
    /// （Excel・VS Code と同じ・GitHub Issue #287）。ほかのキーで選びを外す。
    whole_selected: bool,
    /// 最近使った操作（新しい順・多くて `RECENT` 個・GitHub Issue #309）。何も打っていない操作の一覧の上に出す。
    recent: Vec<CommandId>,
    /// 式で列を作る段で ↑ ↓ が呼び戻す式の履歴（ADR 0046 の補足）。
    formulas: FormulaRecall,
    /// 式の段の Tab で欄に入れる式と候補の総数（合成ルートが、打つたびに表から作る）。
    completion: Option<(String, usize)>,
    /// 補完候補を見本に切り出すときの先頭。選択位置は候補全体で数える。
    formula_first: usize,
    /// 式の見本と一緒に更新する、入力中の関数と引数の位置。
    argument: Option<(nene_ledger_core::formula_function::FormulaFunction, usize)>,
    /// 表示言語（ADR 0011）。文言と、文言の幅で決まる当たり判定に使う。作ったばかりのパレットは日本語。
    language: Language,
    /// 検索と置換で照らす列の名札（「範囲: 販売価格」・列を選んで開いたとき・GitHub Issue #411）。
    scope: Option<String>,
    /// 列の分割の段で、候補の所に出す見本の行（見えている行の分け方・合成ルートが打つたびに渡す・ADR 0037 の決定 2）。
    preview: Vec<String>,
    /// 見本の行を項目に分けるときの、項目の頭の行の番目（昇順・空なら全部の行が項目・グループ集計の箱・ADR 0055 の決定 2）。
    /// 続きの行は選べないので、↑ ↓ は項目ごとに動く。
    entries: Vec<usize>,
    preedit: Option<Preedit>,
    menu_column: Option<alloc::boxed::Box<crate::column_menu::ColumnMenu>>,
    /// 見せている最初の候補の番目（前に描いたときのもの）。選びが見せている所の中にある間は動かさない。配置
    /// （`PaletteLayout`）が描くたびに直して覚え直す（GitHub Issue #434）。
    top: Cell<usize>,
    encoding: Option<crate::encoding_listing::EncodingListing>,
    /// 操作の一覧で入っている分類（分類の段・`None` なら最初の画面・GitHub Issue #1448）。打てば全部の操作から探す。
    section: Option<PaletteHeading>,
}

/// 候補 `items` の `index` 番目から、`forward` の向きに見て最初の選べる候補（見出しでない）の番目。無ければ `None`。
fn selectable_from(
    items: &[PaletteItem],
    index: usize,
    (forward, entries): (bool, &[usize]),
) -> Option<usize> {
    let heading = |at: &usize| {
        matches!(items.get(*at), Some(PaletteItem::Heading(_)))
            || matches!(items.get(*at), Some(PaletteItem::Preview(line))
                if !entries.is_empty() && entries.binary_search(line).is_err())
    };
    if forward {
        (index..items.len()).find(|at| !heading(at))
    } else {
        (0..=index.min(items.len().saturating_sub(1)))
            .rev()
            .find(|at| !heading(at))
    }
}

/// 覚えておく最近使った操作の数。
pub const RECENT: usize = 5;

impl CommandPalette {
    /// 飛ぶ先を打つ段で開く（Ctrl+G・Issue #54）。
    #[must_use]
    pub fn open_go_to() -> Self {
        Self {
            mode: PaletteMode::GoTo,
            query: String::new(),
            transform: None,
            deletion: None,
            selected: 0,
            lesson: None,
            candidates: Vec::new(),
            find_options: FindOptions::standard(),
            replacement: String::new(),
            low: false,
            whole_selected: false,
            recent: Vec::new(),
            formulas: FormulaRecall::empty(),
            completion: None,
            formula_first: 0,
            argument: None,
            language: Language::Japanese,
            scope: None,
            preview: Vec::new(),
            entries: Vec::new(),
            preedit: None,
            menu_column: None,
            top: Cell::new(0),
            encoding: None,
            section: None,
        }
    }

    /// 探す文字を打つ段で開く（Ctrl+F・ADR 0030 の決定 1）。前に探した文字 `text` と条件 `options` を入れておく。
    /// 前に探した文字は全部選んでおく（打てば置き換わる・GitHub Issue #287）。
    #[must_use]
    pub fn open_find(text: &str, options: FindOptions) -> Self {
        Self {
            mode: PaletteMode::Find,
            query: String::from(text),
            transform: None,
            deletion: None,
            selected: 0,
            lesson: None,
            candidates: Vec::new(),
            find_options: options,
            replacement: String::new(),
            low: false,
            whole_selected: !text.is_empty(),
            recent: Vec::new(),
            formulas: FormulaRecall::empty(),
            completion: None,
            formula_first: 0,
            argument: None,
            language: Language::Japanese,
            scope: None,
            preview: Vec::new(),
            entries: Vec::new(),
            preedit: None,
            menu_column: None,
            top: Cell::new(0),
            encoding: None,
            section: None,
        }
    }

    /// 探す文字と置き換える文字を打つ段で開く（Ctrl+H・ADR 0030 の決定 6）。前に探した文字 `text`・置き換えた文字
    /// `replacement`・条件 `options` を入れておく。いつも探す欄から打ち、前に探した文字は全部選んでおく（打てば置き換わる・
    /// GitHub Issue #287。前は前に探した文字があると置き換える欄から始め、どちらに打っているかを取り違えた）。
    #[must_use]
    pub fn open_replace(text: &str, replacement: &str, options: FindOptions) -> Self {
        Self {
            mode: PaletteMode::Replace { with: false },
            query: String::from(text),
            transform: None,
            deletion: None,
            selected: 0,
            lesson: None,
            candidates: Vec::new(),
            find_options: options,
            replacement: String::from(replacement),
            low: false,
            whole_selected: !text.is_empty(),
            recent: Vec::new(),
            formulas: FormulaRecall::empty(),
            completion: None,
            formula_first: 0,
            argument: None,
            language: Language::Japanese,
            scope: None,
            preview: Vec::new(),
            entries: Vec::new(),
            preedit: None,
            menu_column: None,
            top: Cell::new(0),
            encoding: None,
            section: None,
        }
    }

    /// 置き換える文字を `text` にする（検索の欄から置換の欄へ切り替えたときに、前に置き換えた文字を入れておく）。
    pub fn set_replacement(&mut self, text: &str) {
        self.replacement.clear();
        self.replacement.push_str(text);
    }

    /// 前に描いたときに見せていた最初の候補の番目（GitHub Issue #434）。
    #[must_use]
    pub fn top(&self) -> usize {
        self.top.get()
    }

    /// 見せている最初の候補の番目を覚える（配置が決めた値・GitHub Issue #434）。
    pub fn remember_top(&self, first: usize) {
        self.top.set(first);
    }

    /// 検索と置換で照らす列の名札（`None` なら全部の列）。
    pub fn set_scope(&mut self, scope: Option<String>) {
        self.scope = scope;
    }

    /// 検索と置換で照らす列の名札。
    #[must_use]
    pub fn scope(&self) -> Option<&str> {
        self.scope.as_deref()
    }

    /// 箱を窓の下へ寄せる（`low`）か上へ戻す。表を送っても見つけたセルが箱の下に残るときに、反対の端へ寄せる
    /// （GitHub Issue #286）。閉じるまでそのまま。
    pub fn set_low(&mut self, low: bool) {
        self.low = low;
    }

    /// 全部選んだ探す欄は、字と Backspace と条件の切り替えのほかで選びを外す（GitHub Issue #287）。
    fn keep_selection_for(&mut self, intent: Intent) {
        if intent == Intent::SelectAll && matches!(self.mode, PaletteMode::SaveAs { .. }) {
            self.whole_selected = !self.query.is_empty();
            return;
        }
        if !matches!(
            intent,
            Intent::Type(_) | Intent::Erase | Intent::FindToggle(_)
        ) {
            self.whole_selected = false;
        }
    }

    /// 操作の一覧で開く（Ctrl+Shift+P）。最近使った操作 `recent`（新しい順）を、何も打っていない一覧の上に出す
    /// （GitHub Issue #309）。
    #[must_use]
    pub fn open_with_recent(recent: &[CommandId]) -> Self {
        let mut palette = Self::open();
        palette.recent = recent.iter().copied().take(RECENT).collect();
        palette
    }

    /// 最近使った操作（新しい順）。決めた操作を頭に足したもの。合成ルートが次に開くときに渡す。
    #[must_use]
    pub fn recent(&self) -> &[CommandId] {
        &self.recent
    }

    /// 欄を押した（`with` は置換の段の置き換える欄）。置換の段ならその欄へ打つ先を移し、全部の選びを外す
    /// （GitHub Issue #287）。ほかの段の欄はそのまま。
    pub fn click_field(&mut self, with: bool) -> PaletteOutcome {
        self.whole_selected = false;
        if let PaletteMode::Replace { .. } = self.mode {
            self.mode = PaletteMode::Replace { with };
        }
        PaletteOutcome::Stay
    }

    /// 探す欄の文字を全部選んでいるか（打てば置き換わる・GitHub Issue #287）。
    #[must_use]
    pub const fn whole_selected(&self) -> bool {
        self.whole_selected
    }

    /// 箱を窓の下へ寄せているか。
    #[must_use]
    pub const fn is_low(&self) -> bool {
        self.low
    }

    /// 置き換える文字（置換の段）。
    #[must_use]
    pub fn replacement(&self) -> &str {
        &self.replacement
    }

    /// 欄に見せる文字列（置換の段で置き換える欄を打っている間は置き換える文字、ほかは検索の文字列）。
    #[must_use]
    pub fn field_text(&self) -> &str {
        match self.mode {
            PaletteMode::Replace { with: true } => &self.replacement,
            PaletteMode::EncodingIssues | PaletteMode::RoundtripWarning { .. } => {
                self.scope.as_deref().unwrap_or(&self.query)
            }
            PaletteMode::Commands
            | PaletteMode::GoTo
            | PaletteMode::Find
            | PaletteMode::Replace { with: false }
            | PaletteMode::VimHelp
            | PaletteMode::Keys
            | PaletteMode::Problems { .. }
            | PaletteMode::About
            | PaletteMode::Themes { .. }
            | PaletteMode::Languages { .. }
            | PaletteMode::Reading { .. }
            | PaletteMode::Candidates { .. }
            | PaletteMode::Export { .. }
            | PaletteMode::Columns { .. }
            | PaletteMode::SaveAs { .. } => &self.query,
        }
    }

    /// 検索の条件（探す段で切り替える）。
    #[must_use]
    pub const fn find_options(&self) -> FindOptions {
        self.find_options
    }

    /// 検索と置換の段で、表の当たったセルと字に印を付ける問い（打った文字と今の条件・GitHub Issue #189）。ほかの段と、
    /// 空の問いは `None`。
    #[must_use]
    pub fn found(&self) -> Option<FindQuery> {
        match self.mode {
            PaletteMode::Find | PaletteMode::Replace { .. } => {
                let query = FindQuery::new(&self.query, self.find_options);
                (!query.is_empty()).then_some(query)
            }
            PaletteMode::Commands
            | PaletteMode::GoTo
            | PaletteMode::VimHelp
            | PaletteMode::Keys
            | PaletteMode::EncodingIssues
            | PaletteMode::Problems { .. }
            | PaletteMode::About
            | PaletteMode::Themes { .. }
            | PaletteMode::Languages { .. }
            | PaletteMode::Reading { .. }
            | PaletteMode::Candidates { .. }
            | PaletteMode::RoundtripWarning { .. }
            | PaletteMode::Export { .. }
            | PaletteMode::Columns { .. }
            | PaletteMode::SaveAs { .. } => None,
        }
    }

    /// 名前を付けて保存の保存先を打つ段で開く（X11・ADR 0028 の決定 4）。初めの道筋は `initial`（今のファイルのフォルダ）。
    #[must_use]
    pub fn open_save_as(initial: String) -> Self {
        Self::open_target(initial, None)
    }

    /// 書き出す先を打つ段で開く（X11・ADR 0036 の決定 2）。初めの道筋は `initial`、形式は `format`。
    #[must_use]
    pub fn open_export_to(initial: String, format: ExportFormat) -> Self {
        Self::open_target(initial, Some(format))
    }

    /// 保存先（`export` があれば書き出す先）を打つ段で開く。
    fn open_target(initial: String, export: Option<ExportFormat>) -> Self {
        Self {
            mode: PaletteMode::SaveAs {
                overwrite: false,
                export,
            },
            query: initial,
            transform: None,
            deletion: None,
            selected: 0,
            lesson: None,
            candidates: Vec::new(),
            find_options: FindOptions::standard(),
            replacement: String::new(),
            low: false,
            whole_selected: false,
            recent: Vec::new(),
            formulas: FormulaRecall::empty(),
            completion: None,
            formula_first: 0,
            argument: None,
            language: Language::Japanese,
            scope: None,
            preview: Vec::new(),
            entries: Vec::new(),
            preedit: None,
            menu_column: None,
            top: Cell::new(0),
            encoding: None,
            section: None,
        }
    }

    /// 打った道筋のファイルが既にあるので、上書きしてよいかを尋ねる（もう一度 Enter で上書き・ADR 0028 の決定 5）。
    /// 道筋を打ち直せば尋ねるのをやめる。
    pub fn ask_overwrite(&mut self) {
        if let PaletteMode::SaveAs { export, .. } = self.mode {
            self.mode = PaletteMode::SaveAs {
                overwrite: true,
                export,
            };
        }
    }

    /// 操作の一覧を、何も打たずに開く。
    #[must_use]
    pub fn open() -> Self {
        Self {
            mode: PaletteMode::Commands,
            query: String::new(),
            transform: None,
            deletion: None,
            selected: 0,
            lesson: None,
            candidates: Vec::new(),
            find_options: FindOptions::standard(),
            replacement: String::new(),
            low: false,
            whole_selected: false,
            recent: Vec::new(),
            formulas: FormulaRecall::empty(),
            completion: None,
            formula_first: 0,
            argument: None,
            language: Language::Japanese,
            scope: None,
            preview: Vec::new(),
            entries: Vec::new(),
            preedit: None,
            menu_column: None,
            top: Cell::new(0),
            encoding: None,
            section: None,
        }
    }

    /// 往復文字の確認を、表示言語 `language` で開く。初めは「やめる」を選ぶ。
    #[must_use]
    pub fn open_roundtrip_warning(
        language: Language,
        cells: u64,
        kind: crate::write_kind::WriteKind,
        encoding: nene_ledger_core::text_encoding::TextEncoding,
    ) -> Self {
        let mut palette = Self::open();
        palette.mode = PaletteMode::RoundtripWarning { cells, kind };
        palette.language = language;
        let question = match kind {
            crate::write_kind::WriteKind::Save => PaletteEncodingWord::ContinueSave,
            crate::write_kind::WriteKind::Export => PaletteEncodingWord::ContinueExport,
        };
        palette.scope = Some(wording::fill(
            language,
            Word::Palette(PaletteWord::Encoding(question)),
            &[crate::status_line::encoding_name(encoding)],
        ));
        palette
    }

    /// 段。
    #[must_use]
    pub fn mode(&self) -> PaletteMode {
        self.mode
    }

    /// 検索の文字列。
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// 操作欄の先頭のコロンで表を検索する。
    #[must_use]
    pub fn querying(&self) -> bool {
        self.menu_column.is_none()
            && self.mode == PaletteMode::Commands
            && self.query.starts_with(':')
    }

    /// 範囲の計算は入力中から表示し、未完成の指定ではコピーを受け付けない。
    #[must_use]
    pub fn calculating(&self) -> bool {
        self.querying() && self.query.split_ascii_whitespace().next() == Some(":calc")
    }

    /// 行操作の入力を解決する。検査を呼び戻した段階ではまだ実行しない。
    pub fn row_input(
        &mut self,
        document: &crate::document::Document,
        from_menu: bool,
    ) -> Option<String> {
        if self.recall_checks(document) {
            return None;
        }
        let input = if let Some(command) = self.check_command() {
            document.column_query(&command)
        } else if from_menu || self.query() == ":recheck" {
            document.column_query(self.query())
        } else {
            document.resolve_row_query(self.query())
        };
        Some(input)
    }

    /// 検査の編集欄へ移る。規則がない場合は入力例を表示して元の表示を保つ。
    fn recall_checks(&mut self, document: &crate::document::Document) -> bool {
        if self.query != ":checks" {
            return false;
        }
        if let Some(input) = document.check_editor() {
            self.edit_checks(input);
        } else {
            self.query_note(String::from("⚠  :check 1 required; check 2 date"));
        }
        true
    }

    /// 検証済みの検査欄を開き、適用は次の確定まで待つ。
    pub fn edit_checks(&mut self, input: String) {
        self.query = input;
        self.whole_selected = false;
        self.selected = 0;
        self.reset_query();
    }

    /// 検査だけの独立したコマンド。貼り付け先では元の表の絞り込みを再現しない。
    #[must_use]
    pub fn check_command(&self) -> Option<String> {
        let input = self.query.strip_prefix(":checks ")?;
        let mut parts = input.split(';');
        parts.next()?;
        parts
            .all(|part| part.trim_start().starts_with("check "))
            .then(|| alloc::format!(":check {input}"))
    }

    /// 行の調査を組み立て、対象の見出しを先に確認する。
    pub fn prepare_query(
        &mut self,
        input: &str,
        doc: &crate::document::Document,
        cp932: &crate::cp932::Cp932,
    ) -> Option<crate::row_query::RowQuery> {
        use crate::row_query::RowQuery;
        let width = doc.widths().columns().len();
        let Some(query) = self
            .column_scan()
            .or_else(|| RowQuery::transform(input, width))
            .or_else(|| RowQuery::parse_with_cp932(input, width, Some(cp932)))
        else {
            self.query_note(RowQuery::syntax_hint(input, width));
            return None;
        };
        (!self.reject_header_mismatch(&query, doc)).then_some(query)
    }

    /// 見出しの違いは行の抽出前に示し、現在の結果を維持する。
    fn reject_header_mismatch(
        &mut self,
        query: &crate::row_query::RowQuery,
        doc: &crate::document::Document,
    ) -> bool {
        use nene_ledger_core::{
            palette_word::PaletteWord, validation_word::ValidationWord, word::Word, wording,
        };
        let Some((column, expected, actual)) = query.header_mismatch(doc) else {
            return false;
        };
        let label = wording::fill(
            self.language,
            Word::Palette(PaletteWord::Validation(ValidationWord::HeaderExpected)),
            &[&alloc::format!("{column}")],
        );
        let current = crate::column_check::label(self.language, ValidationWord::HeaderActual);
        self.query_note(alloc::format!("⚠  {label}  {expected:?}"));
        self.preview.push(alloc::format!("{current}  {actual:?}"));
        true
    }

    /// 一覧の更新時に古い行への移動先も捨てる。
    pub fn query_note(&mut self, note: String) {
        self.transform = None;
        self.preview = alloc::vec![note];
        self.entries.clear();
        self.selected = 0;
    }

    /// 見出しの列の並べ替えと値による絞り込みを開く。
    #[must_use]
    pub fn column_menu(column: usize, language: Language) -> Self {
        let mut menu = Self::open();
        menu.language = language;
        menu.menu_column = Some(alloc::boxed::Box::new(crate::column_menu::ColumnMenu {
            column,
            condition: None,
            anchor: None,
            loading: false,
            values: None,
            summary_visible: None,
            mode: crate::summary_menu::Mode::Text,
            preferred: crate::summary_menu::Mode::Text,
            checking: false,
        }));
        menu.reset_query();
        menu
    }

    /// 列の見方は要約を開くときだけ初期選択に使い、個別の操作は上書きしない。
    #[must_use]
    pub fn column_menu_for(
        column: usize,
        language: Language,
        document: &crate::document::Document,
    ) -> Self {
        use crate::summary_menu::Mode;
        use nene_ledger_core::comparison::Comparison;
        let mut state = Self::column_menu(column, language);
        if let Some(menu) = state.menu_column.as_mut() {
            menu.preferred = match document.column_view(column.saturating_sub(1)) {
                Comparison::Number => Mode::Numbers,
                Comparison::Date(_) => Mode::Dates,
                Comparison::Text | Comparison::Length | Comparison::Natural => Mode::Text,
            };
        }
        state
    }

    /// 列のメニューが開いている。
    #[must_use]
    pub const fn choosing_column_query(&self) -> bool {
        self.menu_column.is_some()
    }

    /// 列の見出しの下端。
    pub fn anchor_column(&mut self, at: nene_ledger_core::pixel_point::PixelPoint) {
        if let Some(menu) = self.menu_column.as_mut() {
            menu.anchor = Some(at);
        }
    }

    pub(crate) fn choosing_values(&self) -> bool {
        self.menu_column
            .as_ref()
            .and_then(|menu| menu.values.as_ref())
            .is_some_and(|values| !values.overflow && values.summary.is_none())
    }

    pub(crate) fn column_checked(&self, index: usize) -> Option<bool> {
        let values = self
            .menu_column
            .as_ref()?
            .values
            .as_ref()
            .filter(|v| !v.overflow && v.summary.is_none())?;
        if index == 2 {
            return Some(values.all());
        }
        let value = values.visible.get(index.checked_sub(3)?)?;
        Some(values.checked.contains(value))
    }

    /// 数値要約の末尾は等幅の区間。件数と棒を同じ添字から得る。
    pub(crate) fn histogram_bin(&self, index: usize) -> Option<(u64, u64)> {
        let menu = self.menu_column.as_ref()?;
        if menu.loading || menu.mode != crate::summary_menu::Mode::Numbers {
            return None;
        }
        let stats = menu.values.as_ref()?.summary.as_ref()?;
        let bins = stats.histogram?;
        let (low, high) = stats.numeric?.extremes()?;
        let size = if low.total_cmp(high).is_eq() {
            1
        } else {
            bins.len()
        };
        let first = self.preview.len().checked_sub(size)?;
        let offset = index.checked_sub(first)?;
        let count = bins.get(..size)?.get(offset)?;
        Some((*count, *bins.iter().max()?))
    }

    /// 一覧の先頭3行は適用・取消・全選択。全選択の右に件数の対象を示す。
    pub(crate) fn column_aside(&self, index: usize) -> Option<String> {
        if let Some((count, _)) = self.histogram_bin(index) {
            return Some(crate::status_line::group_digits(count));
        }
        let values = self
            .menu_column
            .as_ref()?
            .values
            .as_ref()
            .filter(|v| !v.overflow && v.summary.is_none())?;
        if index == 2 {
            return Some(String::from(crate::column_menu::count_scope(self.language)));
        }
        let value = values.visible.get(index.checked_sub(3)?)?;
        values
            .counts
            .values()
            .get(value)
            .copied()
            .map(crate::status_line::group_digits)
    }

    pub(crate) fn column_anchor(&self) -> Option<nene_ledger_core::pixel_point::PixelPoint> {
        self.menu_column.as_ref()?.anchor
    }

    pub(crate) fn column_prompt(&self) -> Option<&'static str> {
        Some(self.menu_column.as_ref()?.prompt(self.language))
    }

    /// 列要約で表示行を数えるか。通常の値一覧は None。
    #[must_use]
    pub fn summary_visible(&self) -> Option<bool> {
        self.menu_column.as_ref()?.summary_visible
    }

    /// 見出しから要求された走査。候補と要約で上限に達したときの扱いが異なる。
    #[must_use]
    pub fn column_scan(&self) -> Option<crate::row_query::RowQuery> {
        use crate::row_query::RowQuery;
        use crate::summary_menu::Mode;
        let column = self.loading_column()?;
        Some(match self.menu_column.as_ref()?.mode {
            Mode::Sort => RowQuery::readings(column),
            Mode::Numbers => RowQuery::numbers(column),
            Mode::Dates => RowQuery::dates(column),
            Mode::Text if self.summary_visible().is_some() => RowQuery::summary(column),
            Mode::Text => RowQuery::distinct(column),
        })
    }

    /// 候補を走査中の列（1 始まり）。
    #[must_use]
    pub fn loading_column(&self) -> Option<usize> {
        self.menu_column
            .as_ref()
            .filter(|menu| menu.loading)
            .map(|menu| menu.column)
    }

    /// 全行から得た値の候補を表示し、適用済みの選択を復元する。
    pub fn show_values(
        &mut self,
        results: crate::query_results::QueryResults,
        document: &crate::document::Document,
    ) {
        let Some(menu) = self.menu_column.as_mut() else {
            return;
        };
        menu.loading = false;
        menu.values = results.into_values();
        if let Some(values) = menu.values.as_mut()
            && values.summary.is_none()
        {
            values.checked = document.checked_values(menu.column, values.counts.values());
        }
        self.selected = if menu.summary_visible.is_some() { 0 } else { 2 };
        self.reset_query();
    }

    fn reset_query(&mut self) {
        if let Some(menu) = self.menu_column.as_mut() {
            self.preview = menu.rows(self.language, &self.query);
            self.entries.clear();
            return;
        }

        if self.mode == PaletteMode::Commands {
            self.reset_command_preview();
        }
    }

    fn reset_command_preview(&mut self) {
        self.transform = None;
        if !self.query.starts_with(":delete-filtered ") {
            self.deletion = None;
        }
        self.preview.clear();
        self.entries.clear();
        if let Some(prefix) = palette_search::query_prefix(&self.query) {
            self.preview.push(alloc::format!("{prefix}  ↵"));
        } else if self
            .query
            .strip_prefix(':')
            .and_then(|s| s.chars().next())
            .is_some_and(|c| c.is_ascii_digit() || ".$+-'".contains(c))
        {
            self.preview.push(String::from(
                "Vim   :5   :+2   :$      5G5|     Ctrl+G  5,5",
            ));
        } else if matches!(self.query.as_str(), ":h" | ":help" | ":help vim") {
            self.preview.push(String::from(
                CommandId::VimHelp.name_in(crate::detail_pane::DetailPane::Closed, self.language),
            ));
        } else if self.query.starts_with(":%s")
            || self.query.starts_with(":s/")
            || self.query == ":vim"
        {
            self.preview.push(String::from(
                ":s/abc/def/g    :%s/abc/def/gi    :vim  Ctrl+Shift+Space",
            ));
        } else if crate::insert_count::parse(&self.query).is_some() {
            self.preview
                .push(String::from(crate::insert_count::EXAMPLES));
        } else if self.querying() {
            self.preview_row_query();
        }
    }

    /// 書き換え可能な全件の並べ替えがない場合の案内。
    pub fn sort_unavailable(&mut self) {
        use nene_ledger_core::{
            column_menu_word::ColumnMenuWord, palette_word::PaletteWord, word::Word, wording,
        };
        let limit = crate::status_line::group_digits(crate::document::MAX_COPY_ROWS);
        self.query_note(wording::fill(
            self.language,
            Word::Palette(PaletteWord::ColumnMenu(ColumnMenuWord::ApplySortLimit)),
            &[&limit],
        ));
    }

    /// 最初の決定は件数を示すだけ。次の決定で表示と入力が一致したときだけ削除する。
    pub fn confirm_filtered_deletion(
        &mut self,
        document: &mut crate::document::Document,
    ) -> Option<crate::document_effect::DocumentEffect> {
        if document.stale_unique_checks() {
            self.deletion = None;
            self.query_note(String::from("⚠  F1 :recheck"));
            return None;
        }
        if document.stale_duplicates() {
            self.deletion = None;
            self.query_note(String::from(crate::column_menu::message(
                self.language,
                nene_ledger_core::column_menu_word::ColumnMenuWord::RecheckDuplicates,
            )));
            return None;
        }
        if let Some((revision, view)) = self.deletion.take()
            && self.query == alloc::format!(":delete-filtered {}", view.len())
        {
            let effect = document.delete_filtered_rows(revision, &view);
            if effect.is_none() {
                self.deletion_unavailable();
            }
            return effect;
        }
        self.deletion = document.filtered_deletion();
        if self.deletion.is_some() {
            self.query = String::from(":delete-filtered ");
            self.whole_selected = false;
            self.reset_command_preview();
        } else {
            self.deletion_unavailable();
        }
        None
    }

    /// 対象がないか、確認後に表示が変わった。
    pub fn deletion_unavailable(&mut self) {
        use nene_ledger_core::{
            column_menu_word::ColumnMenuWord, palette_word::PaletteWord, word::Word, wording,
        };
        self.deletion = None;
        let limit = crate::status_line::group_digits(crate::document::MAX_COPY_ROWS);
        self.query_note(wording::fill(
            self.language,
            Word::Palette(PaletteWord::ColumnMenu(ColumnMenuWord::DeleteLimit)),
            &[&limit],
        ));
    }

    fn deletion_preview(&self) -> String {
        use nene_ledger_core::{
            column_menu_word::ColumnMenuWord, palette_word::PaletteWord, word::Word, wording,
        };
        let Some((_, view)) = &self.deletion else {
            return String::from(crate::column_menu::message(
                self.language,
                ColumnMenuWord::DeleteFiltered,
            ));
        };
        wording::fill(
            self.language,
            Word::Palette(PaletteWord::ColumnMenu(ColumnMenuWord::DeleteCount)),
            &[&alloc::format!("{}", view.len())],
        )
    }

    /// 元の形式で写す表示行の件数が範囲外のとき。
    pub fn visible_copy_unavailable(&mut self) {
        use nene_ledger_core::{
            column_menu_word::ColumnMenuWord, palette_word::PaletteWord, word::Word, wording,
        };
        let limit = crate::status_line::group_digits(crate::document::MAX_COPY_ROWS);
        self.query_note(wording::fill(
            self.language,
            Word::Palette(PaletteWord::ColumnMenu(ColumnMenuWord::SaveVisibleLimit)),
            &[&limit],
        ));
    }

    /// 影響件数は表に反映せずパレット内に表示する。
    pub fn show_transform(
        &mut self,
        preview: &crate::transform_preview::TransformPreview,
        doc: &crate::document::Document,
    ) {
        use nene_ledger_core::column_menu_word::ColumnMenuWord;
        if !self.query_matches(preview) {
            return;
        }
        let label = crate::column_menu::message(
            self.language,
            nene_ledger_core::column_menu_word::ColumnMenuWord::TransformPreview,
        );
        self.query_note(alloc::format!(
            "{} / {}   {label}",
            preview.changed,
            preview.rows
        ));
        if let nene_ledger_core::transform::Transform::Date(order, _) = preview.rule {
            use nene_ledger_core::date_order::DateOrder;
            let read = match order {
                DateOrder::YearFirst => "Y/M/D",
                DateOrder::MonthDayYear => "M/D/Y",
                DateOrder::DayMonthYear => "D/M/Y",
            };
            let kept = crate::column_menu::message(self.language, ColumnMenuWord::UnreadDates);
            self.preview
                .push(alloc::format!("{read}  ·  {}  {kept}", preview.unreadable));
        }
        if matches!(
            preview.rule,
            nene_ledger_core::transform::Transform::Replace(_)
        ) {
            if preview.unreadable > 0 {
                let limit =
                    crate::column_menu::message(self.language, ColumnMenuWord::ReplaceLimit);
                self.preview
                    .push(alloc::format!("{}  {limit}", preview.unreadable));
                return;
            }
            self.preview.push(String::from(crate::column_menu::message(
                self.language,
                ColumnMenuWord::ReplaceSkipped,
            )));
        }
        if let Some(example) = &preview.example {
            self.preview.push(example.clone());
        }
        if preview.changed > 0
            && let Some(rule) = doc.transform_target(preview)
        {
            self.transform = Some((doc.content_revision(), rule));
            for key in [
                ColumnMenuWord::TransformEffect,
                ColumnMenuWord::TransformConfirm,
            ] {
                self.preview.push(String::from(crate::column_menu::message(
                    self.language,
                    key,
                )));
            }
        }
    }

    fn query_matches(&self, preview: &crate::transform_preview::TransformPreview) -> bool {
        crate::transform_preview::TransformPreview::parse(&self.query, usize::MAX)
            .is_some_and(|(column, parsed)| column == preview.column && parsed.rule == preview.rule)
    }

    /// 前回確認した規則だけを適用する。入力の変更や別の編集後は再走査が必要。
    pub fn confirm_transform(&mut self, doc: &mut crate::document::Document) -> bool {
        let Some((revision, rule)) = self.transform.take() else {
            return false;
        };
        let Some((_, parsed)) =
            crate::transform_preview::TransformPreview::parse(&self.query, usize::MAX)
        else {
            return false;
        };
        revision == doc.content_revision()
            && doc.transform_target(&parsed).as_ref() == Some(&rule)
            && doc.apply_transform(rule)
    }

    /// テンプレートの表示順を選択して書き出し設定を開く。範囲が得られないときは全件への切替をしない。
    pub fn enter_template(
        &mut self,
        doc: &mut crate::document::Document,
        window: crate::window_view::WindowView,
    ) -> bool {
        use crate::column_template_error::ColumnTemplateError;
        let input = self.query.strip_prefix(":template ").unwrap_or_default();
        if let Err(reason) = doc.select_template(input, window) {
            self.template_error(reason);
            return false;
        }
        let Some(range) = doc.export_selection() else {
            self.template_error(ColumnTemplateError::Unavailable);
            return false;
        };
        let summary = doc.format_summary();
        let format = ExportFormat::starting(summary.format(), summary.line_endings().dominant())
            .with_counts(doc.export_counts())
            .with_selection(Some(&range))
            .turned(crate::export_aspect::ExportAspect::Rows, false);
        if format.scope() != crate::export_scope::ExportScope::Selection {
            self.template_error(ColumnTemplateError::Unavailable);
            return false;
        }
        self.enter_export(format);
        true
    }

    /// 列名による対応付けを中止した理由。
    pub fn template_error(&mut self, reason: crate::column_template_error::ColumnTemplateError) {
        use crate::column_template_error::ColumnTemplateError;
        use nene_ledger_core::{
            palette_export_word::PaletteExportWord as Key, palette_word::PaletteWord, word::Word,
            wording,
        };
        let (key, number) = match reason {
            ColumnTemplateError::Missing(n) => (Key::TemplateMissing, n),
            ColumnTemplateError::Ambiguous(n) => (Key::TemplateAmbiguous, n),
            ColumnTemplateError::Repeated(n) => (Key::TemplateRepeated, n),
            ColumnTemplateError::Unavailable => (Key::TemplateWait, 0),
            ColumnTemplateError::Invalid => {
                let hint = if self.query.starts_with(":match") {
                    "⚠  :match-save 1=2 | file.nlmatch   ·   :match-load file.nlmatch"
                } else {
                    "⚠  :template id,name"
                };
                self.query_note(String::from(hint));
                return;
            }
        };
        self.query_note(wording::fill(
            self.language,
            Word::Palette(PaletteWord::Export(key)),
            &[&alloc::format!("{number}")],
        ));
    }

    fn preview_row_query(&mut self) {
        if self.query.starts_with(":match") {
            let help = crate::match_report::name(
                self.language,
                nene_ledger_core::palette_export_word::PaletteExportWord::MatchHelp,
            );
            self.preview.push(String::from(help));
            self.preview.push(String::from(
                ":match-save 1=2 | file.nlmatch   ·   :match-load file.nlmatch",
            ));
            self.preview
                .push(String::from(":match 1=2   ·   :match 1=2,3=4 5=6"));
            return;
        }
        if self.query.starts_with(":template") {
            use nene_ledger_core::{
                palette_export_word::PaletteExportWord, palette_word::PaletteWord, word::Word,
                wording,
            };
            let tip = wording::text(
                self.language,
                Word::Palette(PaletteWord::Export(PaletteExportWord::Template)),
            );
            self.preview.push(String::from(":template id,name"));
            self.preview.push(String::from(tip));
            return;
        }
        if self.query.starts_with(":duplicates") {
            use nene_ledger_core::column_menu_word::ColumnMenuWord;
            for (mode, key) in [
                ("first", ColumnMenuWord::KeepFirst),
                ("last", ColumnMenuWord::KeepLast),
            ] {
                let tip = crate::column_menu::message(self.language, key);
                self.preview
                    .push(alloc::format!(":duplicates {mode} 1 2  ·  {tip}"));
            }
            self.preview.push(self.deletion_preview());
            return;
        }
        if self.query.starts_with(":transform") {
            self.preview.push(String::from(
                crate::transform_preview::TransformPreview::HELP,
            ));
            self.preview.push(String::from(
                ":transform 2 date dmy iso   ·   ymd  mdy  dmy",
            ));
            self.preview.push(String::from("iso  slash  compact  jp"));
            self.preview
                .push(String::from(":transform 2 wide   ·   narrow"));
            self.preview
                .push(String::from(":transform 2 replace old,new"));
            self.preview
                .push(String::from(":transform 2 regex ([0-9]+),ID-$1"));
            return;
        }
        self.preview_table_command();
    }

    fn preview_save_command(&mut self) {
        if self.query.starts_with(":save-visible") {
            self.preview.push(String::from(crate::column_menu::message(
                self.language,
                nene_ledger_core::column_menu_word::ColumnMenuWord::SaveVisible,
            )));
        } else {
            self.preview
                .push(String::from(":save-summary   ·   :save-summary visible"));
        }
    }

    fn preview_table_command(&mut self) {
        if self.query.starts_with(":as") {
            self.preview.push(String::from(crate::column_menu::message(
                self.language,
                nene_ledger_core::column_menu_word::ColumnMenuWord::ColumnView,
            )));
            self.preview
                .push(String::from(":as 2 num   ·   :as 2 date   ·   :as 2 text"));
        } else if self.query.starts_with(":save") {
            self.preview_save_command();
        } else if self.query.starts_with(":delete-filtered") {
            self.preview.push(self.deletion_preview());
        } else if self.query.starts_with(":apply-sort") {
            self.preview.push(String::from(crate::column_menu::message(
                self.language,
                nene_ledger_core::column_menu_word::ColumnMenuWord::ApplySort,
            )));
        } else if self.query.starts_with(":where") {
            self.preview
                .push(String::from(crate::row_query::RowQuery::WHERE_EXAMPLE));
            self.preview
                .push(String::from("! NOT   & AND   | OR   ( )   ·   a…z ×1"));
        } else if self.query.starts_with(":any") {
            self.preview
                .push(String::from(crate::row_query::RowQuery::ANY_EXAMPLE));
        } else if self.query.starts_with(":checks") {
            self.preview
                .push(String::from(":checks  ↵   ·   Ctrl+C  →  :check   ·   Esc"));
        } else if self.query.starts_with(":check")
            || self.query.starts_with(":recheck")
            || crate::group_command::GroupCommand::is_command(&self.query)
        {
            self.preview.push(String::from(check_hint(&self.query)));
        } else if self.query.starts_with(":hide") || self.query.starts_with(":show") {
            self.preview
                .push(String::from(":hide   :hide 2-4   :show 8   :show all  ↵"));
        } else {
            self.preview
                .push(String::from(":sort 2 num desc; filter 1 text = Tokyo  ↵"));
        }
    }

    /// 今の候補（絞り込んだ順）。
    #[must_use]
    pub fn items(&self) -> Vec<PaletteItem> {
        match self.mode {
            PaletteMode::Commands if !self.preview.is_empty() => {
                (0..self.preview.len()).map(PaletteItem::Preview).collect()
            }
            PaletteMode::Commands => match self.section {
                Some(section) if self.query.trim().is_empty() => section_items(section),
                Some(_) | None => commands_with_recent(self.language, &self.query, &self.recent),
            },
            // 飛ぶ先は候補ではなく、打った番号そのもの。
            // 飛ぶ先と保存先は候補ではなく、打った文字列そのもの。
            PaletteMode::GoTo
            | PaletteMode::Find
            | PaletteMode::Replace { .. }
            | PaletteMode::SaveAs { .. } => Vec::new(),
            PaletteMode::Columns { .. } => {
                (0..self.preview.len()).map(PaletteItem::Preview).collect()
            }
            PaletteMode::RoundtripWarning { .. } => alloc::vec![
                PaletteItem::RoundtripDecision(false),
                PaletteItem::RoundtripDecision(true),
                PaletteItem::InspectEncoding,
            ],
            PaletteMode::Export { format } => ExportLine::items(format.offers_rows()),
            PaletteMode::VimHelp => {
                crate::vim_help::items(self.language, &self.query, self.lesson.as_ref())
            }
            PaletteMode::Keys => key_list(self.language, &self.query),
            PaletteMode::About => AboutLine::ALL.map(PaletteItem::About).to_vec(),
            PaletteMode::Problems { check } => crate::structure_wording::problem_items(check),
            PaletteMode::EncodingIssues => self
                .encoding
                .as_ref()
                .map_or_else(Vec::new, crate::encoding_wording::items),
            PaletteMode::Themes { .. } => themes(&self.query),
            PaletteMode::Languages { .. } => palette_search::languages(&self.query),
            PaletteMode::Reading { aspect, .. } => readings(self.language, aspect, &self.query),
            PaletteMode::Candidates { .. } => {
                palette_search::candidates(self.language, &self.candidates, &self.query)
            }
        }
    }

    /// 判別の候補（候補を選ぶ段で見せる全部・点数の順）。ほかの段では空。
    #[must_use]
    pub fn candidates(&self) -> &[DialectCandidate] {
        &self.candidates
    }

    /// 選んでいる候補の番目（候補の数に収める）。
    #[must_use]
    pub fn selected(&self) -> usize {
        if self.completion.is_some() {
            return self.selected.saturating_sub(self.formula_first);
        }
        let items = self.items();
        let index = self.selected.min(items.len().saturating_sub(1));
        // 見出しは選べない。見出しを指していれば、その下の最初の候補（GitHub Issue #420）。
        selectable_from(&items, index, (true, &self.entries)).unwrap_or(index)
    }

    /// 意図を受ける。`current_theme` は今の配色の位置（配色を選ぶ段へ入るとき、元に戻す先として覚える）。
    pub fn handle(&mut self, intent: Intent, current_theme: usize) -> PaletteOutcome {
        // パレットの欄では Ctrl+Enter も Enter と同じ（表の一括の入力・EDIT-02 は表の上だけ）。
        let intent = if intent == Intent::FillSelection {
            Intent::Confirm
        } else {
            intent
        };
        self.common_intent(intent, current_theme)
    }

    /// 段ごとの扱い（手ほどきの Esc・段の固有の操作）。決まればその結果。
    fn before_common(&mut self, intent: Intent) -> Option<PaletteOutcome> {
        if self.lesson.is_some() && intent == Intent::Cancel {
            return Some(self.back_to_guide());
        }
        self.keep_selection_for(intent);
        self.mode_intent(intent)
    }

    fn common_intent(&mut self, intent: Intent, current_theme: usize) -> PaletteOutcome {
        if let Some(outcome) = self.before_common(intent) {
            return outcome;
        }
        match intent {
            Intent::Type(character) => self.insert_text(character.encode_utf8(&mut [0_u8; 4])),
            Intent::Erase => self.erase_query(),
            Intent::Move { step, .. } => self.step(step),
            Intent::Scroll(scroll) => self.wheel(scroll),
            Intent::Confirm => self.confirmed(current_theme),
            // 分類の段の Esc は最初の画面へ戻る（GitHub Issue #1448）。
            Intent::Cancel if self.in_section() => self.leave_section(),
            Intent::Cancel => self.cancelled(),
            Intent::OpenPalette | Intent::OpenGoTo | Intent::OpenFind { .. } => {
                self.switched(intent)
            }
            Intent::Point { .. }
            | Intent::DoubleClick { .. }
            | Intent::Drag { .. }
            | Intent::Release
            | Intent::SelectAll
            | Intent::SelectRows
            | Intent::SelectColumns
            | Intent::MoveColumns(_)
            | Intent::ResetColumns
            | Intent::ResetWidths
            | Intent::FreezeColumns
            | Intent::UnfreezeColumns
            | Intent::GoTo(_)
            | Intent::Copy
            | Intent::Cut
            | Intent::FindAgain { .. }
            | Intent::FindToggle(_)
            | Intent::ReplaceAll
            | Intent::Detail(DetailKey::Toggle | DetailKey::SwitchTyping)
            | Intent::Vim(_)
            | Intent::ToggleReadOnly
            | Intent::Theme(_)
            | Intent::Zoom(_)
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
            | Intent::TrimExtraCells => PaletteOutcome::Stay,
        }
    }

    /// Enter：保存先の段は道筋で保存する（空なら何もしない）、ほかの段は選んでいる候補を決める。
    fn confirmed(&mut self, current_theme: usize) -> PaletteOutcome {
        match self.mode {
            PaletteMode::SaveAs { .. } if self.query.trim().is_empty() => PaletteOutcome::Stay,
            PaletteMode::Columns { task } => PaletteOutcome::Columns(task),
            PaletteMode::SaveAs { overwrite, export } => {
                PaletteOutcome::SaveAs { overwrite, export }
            }
            PaletteMode::Commands
            | PaletteMode::GoTo
            | PaletteMode::Find
            | PaletteMode::Replace { .. }
            | PaletteMode::VimHelp
            | PaletteMode::Keys
            | PaletteMode::EncodingIssues
            | PaletteMode::Problems { .. }
            | PaletteMode::About
            | PaletteMode::Reading { .. }
            | PaletteMode::Candidates { .. }
            | PaletteMode::RoundtripWarning { .. }
            | PaletteMode::Export { .. }
            | PaletteMode::Languages { .. }
            | PaletteMode::Themes { .. } => self.confirm(current_theme),
        }
    }

    /// 段に固有の意図：探す段の Enter・Shift+Enter・F3・条件、飛ぶ先の段の Enter、置換の段の全部。共通の扱いなら `None`。
    fn mode_intent(&mut self, intent: Intent) -> Option<PaletteOutcome> {
        match self.mode {
            PaletteMode::Replace { .. } if intent == (Intent::OpenFind { replace: false }) => {
                self.mode = PaletteMode::Find;
                Some(PaletteOutcome::Stay)
            }
            PaletteMode::Replace { with } => self.replace_intent(intent, with),
            // 検索の欄で Ctrl+H は置換の欄へ。打った文字と条件を引き継ぐ（GitHub Issue #187）。
            PaletteMode::Find if intent == (Intent::OpenFind { replace: true }) => {
                self.mode = PaletteMode::Replace {
                    with: !self.query.is_empty(),
                };
                Some(PaletteOutcome::Stay)
            }
            PaletteMode::Find => matches!(
                intent,
                Intent::Confirm
                    | Intent::Advance(CursorStep::Up)
                    | Intent::FindAgain { .. }
                    | Intent::FindToggle(_)
            )
            .then(|| self.find_intent(intent)),
            PaletteMode::GoTo => (intent == Intent::Confirm).then(|| {
                GoToTarget::parse(&self.query).map_or(PaletteOutcome::Stay, |target| {
                    PaletteOutcome::Run(Intent::GoTo(target))
                })
            }),
            PaletteMode::Export { format } => self.export_intent(intent, format),
            // 式の段の ↑ ↓ は列や関数の候補を選び、候補がなければ履歴を呼び戻す。
            PaletteMode::Columns {
                task: ColumnTask::Formula(_),
            } if matches!(intent, Intent::Move { .. }) => self.recalled(intent),
            // Tab で分け方の種類（式なら書く先）を替える（見本は合成ルートが作り直す）。
            PaletteMode::Columns { task }
                if matches!(
                    intent,
                    Intent::Advance(CursorStep::Right | CursorStep::Left)
                ) =>
            {
                Some(self.column_tab(task))
            }
            PaletteMode::RoundtripWarning { .. }
            | PaletteMode::Commands
            | PaletteMode::Columns { .. }
            | PaletteMode::VimHelp
            | PaletteMode::Keys
            | PaletteMode::EncodingIssues
            | PaletteMode::Problems { .. }
            | PaletteMode::About
            | PaletteMode::Themes { .. }
            | PaletteMode::Languages { .. }
            | PaletteMode::Reading { .. }
            | PaletteMode::Candidates { .. }
            | PaletteMode::SaveAs { .. } => None,
        }
    }

    /// 書き出しの段の意図。← → は選んでいる面の値を前・次に替える。字は打てない（候補を絞らない）。ほかは `None`。
    fn export_intent(&mut self, intent: Intent, format: ExportFormat) -> Option<PaletteOutcome> {
        if matches!(intent, Intent::Type(_) | Intent::Erase) {
            return Some(PaletteOutcome::Stay);
        }
        let Intent::Move { step, .. } = intent else {
            return None;
        };
        let forward = match step {
            CursorStep::Right => true,
            CursorStep::Left => false,
            CursorStep::Up
            | CursorStep::Down
            | CursorStep::PageUp
            | CursorStep::PageDown
            | CursorStep::RowStart
            | CursorStep::RowEnd
            | CursorStep::Top
            | CursorStep::Bottom => return None,
        };
        if let Some(&PaletteItem::Export(ExportLine::Aspect(aspect))) =
            self.items().get(self.selected())
        {
            self.mode = PaletteMode::Export {
                format: format.turned(aspect, forward),
            };
        }
        Some(PaletteOutcome::Stay)
    }

    /// 書き出しの段で決めた行 `line`。形式の面なら値を次に替え、書き出す行なら閉じて書き出す先を選ばせる。
    fn export_confirmed(&mut self, line: ExportLine) -> PaletteOutcome {
        let PaletteMode::Export { format } = self.mode else {
            return PaletteOutcome::Stay;
        };
        match line {
            ExportLine::Aspect(aspect) => {
                self.mode = PaletteMode::Export {
                    format: format.turned(aspect, true),
                };
                PaletteOutcome::Stay
            }
            ExportLine::Write => PaletteOutcome::Export(format),
        }
    }

    /// 文字コードの問題一覧へ入る。前の段の検索文字や保存先は消す。
    pub fn enter_encoding(&mut self, listing: crate::encoding_listing::EncodingListing) {
        self.mode = PaletteMode::EncodingIssues;
        self.query.clear();
        self.scope = Some(crate::encoding_wording::target_name(
            self.language,
            &listing,
        ));
        self.selected = 0;
        self.top.set(0);
        self.encoding = Some(listing);
    }

    /// 文字コードの問題一覧の状態。
    #[must_use]
    pub fn encoding(&self) -> Option<&crate::encoding_listing::EncodingListing> {
        self.encoding.as_ref()
    }

    /// 完了した一覧で選んだ候補だけをコピーする。値・選択・保存許可は変えない。
    #[must_use]
    pub fn copy_encoding_candidate(&self) -> Option<crate::clipboard_text::ClipboardText> {
        if self.mode != PaletteMode::EncodingIssues {
            return None;
        }
        let PaletteItem::EncodingIssue(issue) = *self.items().get(self.selected)? else {
            return None;
        };
        Some(crate::clipboard_text::ClipboardText::new(alloc::format!(
            "{}",
            issue.candidate()?.character()
        )))
    }

    /// 次のページを待つ間、前の選択とスクロールを残さない。
    pub fn begin_encoding_page(&mut self, key: (u64, u64)) {
        if let Some(listing) = self.encoding_mut() {
            listing.begin(key);
        }
        self.selected = 0;
        self.top.set(0);
    }

    /// ページの操作を上に見せ、完了時は最初の問題セルを選ぶ。古い受取で選択を戻さない。
    pub fn complete_encoding_page(
        &mut self,
        key: (u64, u64),
        result: Result<crate::encoding_page::EncodingPage, String>,
    ) {
        let Some(listing) = self.encoding_mut() else {
            return;
        };
        if !listing.complete(key, result) {
            return;
        }
        self.selected = listing.pages().len();
        self.top.set(0);
    }

    /// 見出しへの移動は本体の選択と区別して表示する。
    pub fn encoding_location(&mut self, issue: crate::encoding_issue::EncodingIssue, header: bool) {
        let place = if header {
            PaletteEncodingWord::InHeader
        } else {
            PaletteEncodingWord::InTable
        };
        self.show_encoding_location(issue, place);
    }

    /// 表示されていない行は元の位置だけを案内する。
    pub fn hidden_encoding_location(&mut self, issue: crate::encoding_issue::EncodingIssue) {
        self.show_encoding_location(issue, PaletteEncodingWord::HiddenRow);
    }

    fn show_encoding_location(
        &mut self,
        issue: crate::encoding_issue::EncodingIssue,
        place: PaletteEncodingWord,
    ) {
        if let Some(listing) = self.encoding() {
            self.scope = Some(wording::fill(
                self.language,
                Word::Palette(PaletteWord::Encoding(place)),
                &[
                    &crate::encoding_wording::target_name(self.language, listing),
                    &alloc::format!("{}", issue.position().0.saturating_add(1)),
                    &alloc::format!("{}", issue.position().1.saturating_add(1)),
                ],
            ));
        }
    }

    /// 開いている検査一覧へだけ結果を渡す。
    pub fn encoding_mut(&mut self) -> Option<&mut crate::encoding_listing::EncodingListing> {
        if self.mode == PaletteMode::EncodingIssues {
            self.encoding.as_mut()
        } else {
            None
        }
    }

    /// 問題の一覧を開く。
    pub fn enter_problems(&mut self, check: crate::structure_check::StructureCheck) {
        self.mode = PaletteMode::Problems { check };
        self.query.clear();
        self.selected = 0;
    }

    /// 開いている問題の一覧だけ、検査の進捗で更新する。
    pub fn refresh_problems(&mut self, check: crate::structure_check::StructureCheck) {
        if matches!(self.mode, PaletteMode::Problems { .. }) {
            self.mode = PaletteMode::Problems { check };
            self.selected = self.selected.min(self.items().len().saturating_sub(1));
        }
    }

    /// 列の分割か結合の段へ入る（ADR 0037）。欄は空から始める。
    pub fn enter_columns(&mut self, task: ColumnTask) {
        self.argument = None;
        self.completion = None;
        self.mode = PaletteMode::Columns { task };
        self.query.clear();
        self.preview.clear();
        self.entries.clear();
        self.selected = 0;
    }

    /// 式で列を作る段へ入る（ADR 0046）。↑ ↓ で呼び戻す式の履歴 `past`（新しい順）と、欄に初めから入れる式 `text`
    /// （式で作った列を書き直すとき。ほかは空）を受け取る。
    pub fn enter_formula(&mut self, place: FormulaPlace, past: Vec<String>, text: &str) {
        self.enter_columns(ColumnTask::Formula(place));
        self.formulas = FormulaRecall::of(past);
        self.query.push_str(text);
    }

    /// 式の段の ↑ ↓ は候補があれば列や関数を選び、なければ式の履歴をたどる。
    fn recalled(&mut self, intent: Intent) -> Option<PaletteOutcome> {
        let Intent::Move { step, .. } = intent else {
            return None;
        };
        if let Some((_, count)) = &self.completion {
            self.selected = if step == CursorStep::Up {
                self.selected.saturating_sub(1)
            } else if step == CursorStep::Down {
                self.selected.saturating_add(1).min(count.saturating_sub(1))
            } else {
                return None;
            };
            return Some(PaletteOutcome::Stay);
        }
        let text = if step == CursorStep::Up {
            self.formulas.older(&self.query).map(String::from)
        } else if step == CursorStep::Down {
            self.formulas.newer().map(String::from)
        } else {
            return None;
        };
        if let Some(text) = text {
            self.query = text;
        }
        Some(PaletteOutcome::Stay)
    }

    /// 段の Tab。式の段で列名や関数名を補完できれば、選択中の候補を欄に入れる。ほかは、分け方の種類（式なら
    /// 書く先）を替える。
    fn column_tab(&mut self, task: ColumnTask) -> PaletteOutcome {
        if let Some((text, _)) = self.completion.take() {
            self.selected = 0;
            self.query = text;
        } else {
            self.mode = PaletteMode::Columns {
                task: task.turned(),
            };
        }
        PaletteOutcome::Stay
    }

    /// 式の段でパレットの外の見出しを押したときだけ、段を閉じずに列を入れる。
    pub fn click_formula_header(
        &mut self,
        document: &crate::document::Document,
        at: nene_ledger_core::pixel_point::PixelPoint,
        view: WindowView,
    ) -> Option<PaletteOutcome> {
        let PaletteMode::Columns {
            task: ColumnTask::Formula(place),
        } = self.mode
        else {
            return None;
        };
        let text = document.formula_header((&self.query, place), at, view)?;
        if text == self.query {
            return Some(PaletteOutcome::Stay);
        }
        self.preedit = None;
        self.query = text;
        Some(self.after_input())
    }

    /// 選んだ候補の案内と Tab の補完を一緒に更新する。入力が変わると `after_input` が先頭に戻す。
    pub fn sync_formula(
        &mut self,
        document: &crate::document::Document,
        place: FormulaPlace,
        limit: usize,
    ) {
        self.argument = nene_ledger_core::formula_complete::active_argument(&self.query);
        self.formula_first = self
            .formula_first
            .min(self.selected)
            .max(self.selected.saturating_add(1).saturating_sub(limit.max(1)));
        (self.preview, self.completion) = document.formula_preview(
            (&self.query, place),
            limit,
            (self.formula_first, self.selected),
        );
    }

    /// 補完中の候補の位置（1 始まり）と全件数。
    pub(crate) fn completion_position(&self) -> Option<(usize, usize)> {
        self.completion
            .as_ref()
            .map(|(_, count)| (self.selected.saturating_add(1), *count))
    }

    /// 式の入力中は引数の位置と意味を、ほかは段の操作を案内する。
    pub(crate) fn columns_hint(&self, task: ColumnTask) -> String {
        if let Some((function, at)) = self.argument {
            crate::column_task::argument_hint(self.language, function, at)
        } else {
            task.hint(self.language)
        }
    }

    /// 列の分割の段の見本の行を替える（合成ルートが、打つたびに見えている行から作る・ADR 0037 の決定 2）。
    pub fn set_preview(&mut self, lines: Vec<String>) {
        self.preview = lines;
        self.entries.clear();
    }

    /// 見本の行 `lines` を項目に分けて出す。`entries` は項目の頭の行の番目（昇順）で、続きの行は選べない。
    /// 選びは `selected` 番目の項目の頭（無ければ最初の項目）に置く（グループ集計の箱・ADR 0055 の決定 2）。
    pub fn set_entries(&mut self, lines: Vec<String>, (entries, selected): (Vec<usize>, usize)) {
        self.preview = lines;
        self.selected = entries
            .get(selected)
            .or_else(|| entries.first())
            .copied()
            .unwrap_or(0);
        self.entries = entries;
    }

    /// 選んでいる項目の番目（[`Self::set_entries`] で出した箱のとき）。
    #[must_use]
    pub fn entry(&self) -> Option<usize> {
        if self.entries.is_empty() || self.mode != PaletteMode::Commands {
            return None;
        }
        self.entries.binary_search(&self.selected()).ok()
    }

    /// 列の分割の段の見本の行。
    #[must_use]
    pub fn preview(&self) -> &[String] {
        &self.preview
    }

    /// 書き出しの形式を選ぶ段へ入る。`format` は初めの形式（今のファイルの形式・ADR 0036 の決定 1）。
    pub fn enter_export(&mut self, format: ExportFormat) {
        self.mode = PaletteMode::Export { format };
        self.query.clear();
        self.selected = 0;
    }

    fn switch_replace(&mut self, with: bool) {
        self.mode = PaletteMode::Replace { with };
    }

    /// 置換の欄で Ctrl+F は検索の欄へ（打った文字と条件を引き継ぐ）。探す文字が空なら、Enter と Alt+A は閉じずに「探す」
    /// 欄へ戻す（黙って閉じない）。どちらも GitHub Issue #187。
    /// 置換の段の意図（`with` は置き換える欄を打っている間）。字と Backspace は打っている欄へ、Tab / Shift+Tab は欄を替え、
    /// Enter は置き換えて次へ、Alt+A は全部、Shift+Enter・F3・Shift+F3・Alt+C・Alt+W は探す段と同じ。ほかは `None`
    /// （Esc などはパレットの共通の扱い）。
    fn replace_intent(&mut self, intent: Intent, with: bool) -> Option<PaletteOutcome> {
        match intent {
            Intent::Erase if with => drop(self.replacement.pop()),
            Intent::Advance(CursorStep::Right | CursorStep::Left) => self.switch_replace(!with),
            Intent::Confirm | Intent::ReplaceAll if self.query.is_empty() => {
                self.switch_replace(false);
            }
            Intent::Confirm => return Some(PaletteOutcome::Replace { all: false }),
            Intent::ReplaceAll => return Some(PaletteOutcome::Replace { all: true }),
            Intent::Advance(CursorStep::Up) | Intent::FindAgain { .. } | Intent::FindToggle(_) => {
                return Some(self.find_intent(intent));
            }
            Intent::Type(_)
            | Intent::Erase
            | Intent::Scroll(_)
            | Intent::Move { .. }
            | Intent::Point { .. }
            | Intent::DoubleClick { .. }
            | Intent::Drag { .. }
            | Intent::Release
            | Intent::SelectAll
            | Intent::SelectRows
            | Intent::SelectColumns
            | Intent::MoveColumns(_)
            | Intent::ResetColumns
            | Intent::ResetWidths
            | Intent::FreezeColumns
            | Intent::UnfreezeColumns
            | Intent::GoTo(_)
            | Intent::Copy
            | Intent::Cut
            | Intent::OpenFind { .. }
            | Intent::Detail(DetailKey::Toggle | DetailKey::SwitchTyping)
            | Intent::Vim(_)
            | Intent::ToggleReadOnly
            | Intent::Theme(_)
            | Intent::Zoom(_)
            | Intent::OpenPalette
            | Intent::OpenGoTo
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
            | Intent::TrimExtraCells => return None,
        }
        Some(PaletteOutcome::Stay)
    }

    /// 探す段の Enter（次）・Shift+Enter（前）・F3・Shift+F3 と、Alt+C・Alt+W・Alt+R・Alt+Z・Alt+K の条件の切り替え
    /// （ADR 0030 の決定 1・3）。
    fn find_intent(&mut self, intent: Intent) -> PaletteOutcome {
        if let Intent::FindToggle(toggle) = intent {
            self.find_options = match toggle {
                FindToggle::Case => self.find_options.toggled_case(),
                FindToggle::WholeCell => self.find_options.toggled_whole_cell(),
                FindToggle::Regex => self.find_options.toggled_regex(),
                FindToggle::Width => self.find_options.toggled_width(),
                FindToggle::Kana => self.find_options.toggled_kana(),
            };
            return PaletteOutcome::Stay;
        }
        let forward = if let Intent::FindAgain { forward } = intent {
            forward
        } else {
            intent == Intent::Confirm
        };
        PaletteOutcome::Find { forward }
    }

    /// 窓 `view` に重ねる描画命令。色 `colors` はパレットを開いたときの配色（試しても動かない）。`detail` は詳細ペインの開閉。
    #[must_use]
    pub fn paint(&self, view: WindowView, colors: Palette, detail: DetailPane) -> Vec<DrawCommand> {
        self.paint_noted(view, (colors, detail), None)
    }

    /// [`Self::paint`] に、置換の段の 1 行目のキーの案内の代わりの 1 行 `note`（全部の置換の件数と確かめ・GitHub
    /// Issue #189）を出した命令。
    #[must_use]
    pub fn paint_noted(
        &self,
        view: WindowView,
        (colors, detail): (Palette, DetailPane),
        note: Option<&str>,
    ) -> Vec<DrawCommand> {
        self.paint_replacing(
            view,
            (colors, detail),
            GuideNote {
                text: note,
                tone: NoteTone::Prompt,
                lines: &[],
            },
        )
    }

    /// [`Self::paint_noted`] に、知らせの種類（色・GitHub Issue #305）と、全部の置換の内訳の行 `lines`（条件の札の代わり・
    /// 注意は `true`・GitHub Issue #289）を足した命令。
    #[must_use]
    pub fn paint_replacing(
        &self,
        view: WindowView,
        (colors, detail): (Palette, DetailPane),
        note: GuideNote<'_>,
    ) -> Vec<DrawCommand> {
        self.paint_measured((view, &|_| None), (colors, detail), note)
    }

    /// 確定前の文字は表示だけに使い、検索・絞り込みは確定まで変えない。
    pub fn compose(&mut self, preedit: Option<Preedit>) {
        self.preedit = preedit.filter(|part| !part.text().is_empty());
    }

    pub(crate) fn preedit(&self) -> Option<&Preedit> {
        self.preedit.as_ref()
    }

    /// Tab でそのまま末尾に足せる部分。関数名だけは英字の大小を区別しない。
    pub(crate) fn formula_ghost(&self) -> Option<&str> {
        if self.preedit.is_some() || self.whole_selected || self.query.is_empty() {
            return None;
        }
        let (completed, _) = self.completion.as_ref()?;
        let (prefix, suffix) = completed.split_at_checked(self.query.len())?;
        let extends = prefix == self.query
            || (completed.ends_with('(') && prefix.eq_ignore_ascii_case(&self.query));
        (extends && !suffix.is_empty()).then_some(suffix)
    }

    /// 候補窓の基準となる入力位置。描画と同じ欄・字の送り・省略を使う。
    #[must_use]
    pub fn input_area(
        &self,
        view: WindowView,
        colors: Palette,
        measure: crate::session::TextMeasure<'_>,
    ) -> Option<nene_ledger_core::pixel_rect::PixelRect> {
        PalettePainter::new(self, view, colors, measure).input_area()
    }

    /// 入力欄と右寄せには UI が実際に描く文字列の幅を使う。
    #[must_use]
    pub fn paint_measured(
        &self,
        (view, measure): (WindowView, crate::session::TextMeasure<'_>),
        (colors, detail): (Palette, DetailPane),
        note: GuideNote<'_>,
    ) -> Vec<DrawCommand> {
        PalettePainter::new(self, view, colors, measure)
            .with_note(note.text)
            .with_tone(note.tone)
            .with_lines(note.lines)
            .paint(detail)
    }

    /// 表示言語。
    #[must_use]
    pub const fn language(&self) -> Language {
        self.language
    }

    /// 表示言語を `language` にする（開いた直後と、言語の段で試したとき）。
    pub fn set_language(&mut self, language: Language) {
        self.language = language;
    }

    /// 表示言語の段へ入る。`current` は今の希望の、選択肢の中の位置で、それを選んだ状態にする（ADR 0011）。
    pub fn enter_languages(&mut self, current: usize) {
        self.mode = PaletteMode::Languages { original: current };
        self.query.clear();
        self.selected = current;
    }

    /// 読み方の面 `aspect` を選ぶ段へ入る。`current` は今の読み方で、それを選んだ状態にする（Issue #52）。
    pub fn enter_reading(&mut self, aspect: ReadingAspect, current: ReadingChoice) {
        self.mode = PaletteMode::Reading { aspect, current };
        self.query.clear();
        self.selected = aspect
            .options()
            .iter()
            .position(|&choice| choice == current)
            .unwrap_or(0);
    }

    /// 判別の候補 `candidates`（点数の順）を選ぶ段へ入る。`current` は今の読み方で、候補にあればそれを選んだ状態にする（Issue #3）。
    pub fn enter_candidates(&mut self, candidates: Vec<DialectCandidate>, current: ReadingChoice) {
        self.selected = candidates
            .iter()
            .position(|candidate| ReadingChoice::dialect(candidate.dialect()) == current)
            .unwrap_or(0);
        self.candidates = candidates;
        self.mode = PaletteMode::Candidates { current };
        self.query.clear();
    }

    /// 候補の `index` 番目をクリックした（選んで決める）。
    pub fn click(&mut self, index: usize, current_theme: usize) -> PaletteOutcome {
        if let Some(lesson) = self.lesson.as_mut() {
            if index == crate::vim_help::BACK {
                return self.back_to_guide();
            }
            if index == crate::vim_help::ACTION {
                lesson.demonstrate();
                self.query.clear();
                self.selected = 0;
            } else if index == 3 && lesson.clear_error() {
                self.query.clear();
            }
            return PaletteOutcome::Stay;
        }
        // 見出しは押しても何もしない（選んでいる候補も動かさない・GitHub Issue #420）。
        if matches!(self.items().get(index), Some(PaletteItem::Heading(_))) {
            return PaletteOutcome::Stay;
        }
        self.selected = index;
        self.confirm(current_theme)
    }

    /// 選んでいる候補を `step` で動かす。
    fn step(&mut self, step: CursorStep) -> PaletteOutcome {
        let items = self.items();
        let last = items.len().saturating_sub(1);
        let current = self.selected();
        let wanted = match step {
            CursorStep::Up => current.saturating_sub(1),
            CursorStep::Down => current.saturating_add(1).min(last),
            CursorStep::PageUp => current.saturating_sub(PAGE),
            CursorStep::PageDown => current.saturating_add(PAGE).min(last),
            CursorStep::RowStart | CursorStep::Top => 0,
            CursorStep::RowEnd | CursorStep::Bottom => last,
            CursorStep::Left | CursorStep::Right => current,
        };
        // ↑ で最初の候補から上へ、↓ で最後の候補から下へは、反対の端へ回る（GitHub Issue #432）。PageUp/Down・Home/End は回らない。
        let first = selectable_from(&items, 0, (true, &self.entries)).unwrap_or(0);
        let final_item = selectable_from(&items, last, (false, &self.entries)).unwrap_or(last);
        match step {
            CursorStep::Up if current <= first => return self.retarget(final_item),
            CursorStep::Down if current >= final_item => return self.retarget(first),
            CursorStep::Up
            | CursorStep::Down
            | CursorStep::PageUp
            | CursorStep::PageDown
            | CursorStep::RowStart
            | CursorStep::Top
            | CursorStep::RowEnd
            | CursorStep::Bottom
            | CursorStep::Left
            | CursorStep::Right => {}
        }
        self.landed(&items, current, wanted)
    }

    /// ホイール `scroll` で選びを行の数だけ動かす（見えている所は、選びが外へ出たときだけ送る）。端でいったん止まり、端で
    /// もう 1 度回せば反対の端へ回る。横のホイールは何もしない（GitHub Issue #432・#434）。
    fn wheel(&mut self, scroll: Scroll) -> PaletteOutcome {
        let (rows, down) = match scroll {
            Scroll::Up { rows } => (rows, false),
            Scroll::Down { rows } => (rows, true),
            Scroll::Left { .. } | Scroll::Right { .. } => return PaletteOutcome::Stay,
        };
        let items = self.items();
        let current = self.selected();
        // 端にいるときにもう 1 度回したら反対の端へ回る。勢いで回っても端でいったん止まる（施主・GitHub Issue #434）。
        let first = selectable_from(&items, 0, (true, &self.entries)).unwrap_or(0);
        let final_item = selectable_from(
            &items,
            items.len().saturating_sub(1),
            (false, &self.entries),
        )
        .unwrap_or(0);
        if down && current >= final_item {
            return self.retarget(first);
        }
        if !down && current <= first {
            return self.retarget(final_item);
        }
        let rows = usize::try_from(rows).unwrap_or(usize::MAX);
        let wanted = if down {
            current
                .saturating_add(rows)
                .min(items.len().saturating_sub(1))
        } else {
            current.saturating_sub(rows)
        };
        self.landed(&items, current, wanted)
    }

    /// `current` から `wanted` へ動いた先。見出しは飛ばす。動いた向きに候補が無ければ（いちばん上の見出し）、反対の向きの
    /// 最初の候補（GitHub Issue #420）。
    fn landed(&mut self, items: &[PaletteItem], current: usize, wanted: usize) -> PaletteOutcome {
        let forward = wanted >= current;
        let next = selectable_from(items, wanted, (forward, &self.entries))
            .or_else(|| selectable_from(items, wanted, (!forward, &self.entries)))
            .unwrap_or(current);
        self.retarget(next)
    }

    /// `index` 番目を選ぶ。配色の段なら、その配色をその場で試す。
    fn retarget(&mut self, index: usize) -> PaletteOutcome {
        self.selected = index;
        match self.items().get(self.selected()) {
            Some(&PaletteItem::Theme(position)) => PaletteOutcome::Preview(position),
            Some(&PaletteItem::Language(position)) => PaletteOutcome::PreviewLanguage(position),
            Some(&PaletteItem::Reading(choice)) => PaletteOutcome::PreviewReading(choice),
            Some(&PaletteItem::Candidate(candidate)) => {
                PaletteOutcome::PreviewReading(ReadingChoice::dialect(candidate.dialect()))
            }
            Some(
                &PaletteItem::Command(_)
                | &PaletteItem::Key(_)
                | &PaletteItem::InspectEncoding
                | &PaletteItem::EncodingIssue(_)
                | &PaletteItem::EncodingPage(_)
                | &PaletteItem::Problem(_, _)
                | &PaletteItem::About(_)
                | &PaletteItem::RoundtripDecision(_)
                | &PaletteItem::Export(_)
                | &PaletteItem::Preview(_)
                | &PaletteItem::Heading(_)
                | &PaletteItem::Section(_)
                | &PaletteItem::Back,
            )
            | None => PaletteOutcome::Stay,
        }
    }

    /// 文字列 `text` を、打っている欄（置換の段で置き換える欄を打っていればそちら、ほかは検索の欄）に足す。字を打つ・
    /// 貼る・IME の確定の、欄に字を足すただ 1 つの道（ARC-001）。改行・タブなどの制御文字は打たない。検索の欄なら上書きを
    /// 尋ねていればやめ、候補を頭から選び直す。長い文字列でも候補を探し直すのは 1 回だけ（1 字ごとに探し直すと、字の数の
    /// 2 乗の手間になり窓が止まった・GitHub Issue #207）。
    pub fn insert_text(&mut self, text: &str) -> PaletteOutcome {
        if self.summary_visible().is_some()
            || self.menu_column.as_ref().is_some_and(|menu| menu.checking)
        {
            return PaletteOutcome::Stay;
        }
        self.preedit = None;
        if matches!(
            self.mode,
            PaletteMode::RoundtripWarning { .. } | PaletteMode::EncodingIssues
        ) {
            return PaletteOutcome::Stay;
        }
        let typing = text.chars().any(|character| !character.is_control());
        let whole = typing && core::mem::take(&mut self.whole_selected);
        let field = if self.mode == (PaletteMode::Replace { with: true }) {
            &mut self.replacement
        } else {
            &mut self.query
        };
        // 全部選んだ欄に打てば置き換わる（GitHub Issue #287）。
        if whole {
            field.clear();
        }
        let before = field.len();
        field.extend(text.chars().filter(|character| !character.is_control()));
        if field.len() == before || self.mode == (PaletteMode::Replace { with: true }) {
            return PaletteOutcome::Stay;
        }
        self.after_input()
    }

    /// 検索の欄の最後の字を 1 つ消す。上書きを尋ねていればやめ、候補を頭から選び直す。
    fn erase_query(&mut self) -> PaletteOutcome {
        // 分類の段で空の欄の Backspace は最初の画面へ戻る（GitHub Issue #1448）。
        if self.in_section() && self.query.is_empty() && !self.whole_selected {
            return self.leave_section();
        }
        // 全部選んでいれば全部を消す（GitHub Issue #287）。
        if core::mem::take(&mut self.whole_selected) {
            self.query.clear();
        } else {
            self.query.pop();
        }
        self.after_input()
    }

    fn after_input(&mut self) -> PaletteOutcome {
        if let Some(lesson) = self.lesson.as_mut() {
            if lesson.done() || lesson.advance(&self.query, false) {
                self.query.clear();
            }
            self.selected = 0;
            return PaletteOutcome::Stay;
        }
        self.reset_query();
        self.stop_asking();
        let browsing_section = self.in_section() && self.query.trim().is_empty();
        let first = if self.choosing_values() {
            2
        } else if browsing_section {
            SECTION_FIRST
        } else {
            0
        };
        self.retarget(first)
    }

    /// Esc（とパレットを開くキー）。試していれば元に戻して閉じる。
    fn cancelled(&self) -> PaletteOutcome {
        match self.mode {
            PaletteMode::Commands
            | PaletteMode::GoTo
            | PaletteMode::Find
            | PaletteMode::Replace { .. }
            | PaletteMode::VimHelp
            | PaletteMode::Keys
            | PaletteMode::EncodingIssues
            | PaletteMode::Problems { .. }
            | PaletteMode::About
            | PaletteMode::RoundtripWarning { .. }
            | PaletteMode::Export { .. }
            | PaletteMode::Columns { .. }
            | PaletteMode::SaveAs { .. } => PaletteOutcome::Close,
            PaletteMode::Themes { original } => PaletteOutcome::Revert(original),
            PaletteMode::Languages { original } => PaletteOutcome::RevertLanguage(original),
            PaletteMode::Reading { .. } | PaletteMode::Candidates { .. } => {
                PaletteOutcome::RevertReading
            }
        }
    }

    /// パレットを開くキー（Ctrl+Shift+P・Ctrl+G・Ctrl+F・Ctrl+H）。今の段を開くキーなら閉じ、ほかの段のキーなら閉じずに
    /// その段で開き直す（GitHub Issue #290・Superhuman の「同じキーでもう一度押すと閉じる」）。閉じると、続けて打った字が
    /// 表のセルに入ってしまう。配色・読み方・判別の候補・保存先の段は、今までどおり戻して閉じる（試しを元に戻す）。
    /// 検索と置換の行き来（Ctrl+F・Ctrl+H）は `mode_intent` が打った文字を引き継いで先に扱う。
    fn switched(&self, intent: Intent) -> PaletteOutcome {
        let same = match self.mode {
            PaletteMode::Commands
            | PaletteMode::VimHelp
            | PaletteMode::Keys
            | PaletteMode::EncodingIssues
            | PaletteMode::Problems { .. }
            | PaletteMode::About => intent == Intent::OpenPalette,
            PaletteMode::GoTo => intent == Intent::OpenGoTo,
            PaletteMode::Find => intent == (Intent::OpenFind { replace: false }),
            PaletteMode::Replace { .. } => intent == (Intent::OpenFind { replace: true }),
            PaletteMode::Themes { .. }
            | PaletteMode::Languages { .. }
            | PaletteMode::Reading { .. }
            | PaletteMode::Candidates { .. }
            | PaletteMode::RoundtripWarning { .. }
            | PaletteMode::Export { .. }
            | PaletteMode::Columns { .. }
            | PaletteMode::SaveAs { .. } => true,
        };
        if same {
            self.cancelled()
        } else {
            PaletteOutcome::Run(intent)
        }
    }

    /// 道筋を打ち直したので、上書きを尋ねるのをやめる。
    fn stop_asking(&mut self) {
        if let PaletteMode::SaveAs {
            overwrite: true,
            export,
        } = self.mode
        {
            self.mode = PaletteMode::SaveAs {
                overwrite: false,
                export,
            };
        }
    }

    /// オフラインで読める Vim 操作ガイドを開く。
    pub fn open_vim_help(&mut self) {
        self.mode = PaletteMode::VimHelp;
        self.back_to_guide();
    }

    pub(crate) fn practice_done(&self) -> bool {
        self.lesson
            .as_ref()
            .is_some_and(crate::vim_help::Lesson::done)
    }

    pub(crate) fn practice_prompt(&self) -> Option<&'static str> {
        use nene_ledger_core::vim_help_word::VimHelpWord;
        self.lesson.as_ref().map(|lesson| {
            let word = if lesson.done() {
                VimHelpWord::Done
            } else {
                VimHelpWord::Task
            };
            crate::vim_help::label(self.language, word)
        })
    }

    pub(crate) fn guide_text(&self, index: usize) -> (String, String) {
        self.lesson.as_ref().map_or_else(
            || crate::vim_help::topic(self.language, index),
            |lesson| lesson.text(self.language, index),
        )
    }

    pub(crate) fn guide_highlight(&self, index: usize) -> bool {
        self.lesson.as_ref().map_or_else(
            || self.items().get(self.selected()) == Some(&PaletteItem::Preview(index)),
            |lesson| lesson.highlighted(index),
        )
    }

    fn back_to_guide(&mut self) -> PaletteOutcome {
        self.lesson = None;
        self.preedit = None;
        self.whole_selected = false;
        self.query.clear();
        self.selected = 0;
        PaletteOutcome::Stay
    }

    fn guide_confirm(&mut self) -> PaletteOutcome {
        if let Some(lesson) = self.lesson.as_mut() {
            if self.preedit.is_some() {
                return PaletteOutcome::Stay;
            }
            if lesson.done() {
                return self.back_to_guide();
            }
            if lesson.advance(&self.query, true) {
                self.query.clear();
            }
            self.selected = 0;
        } else if self.items().get(self.selected()) == Some(&PaletteItem::Preview(0)) {
            self.query.clear();
            self.selected = 0;
            self.lesson = Some(crate::vim_help::Lesson::new());
        }
        PaletteOutcome::Stay
    }

    /// 選んでいる候補で決める。候補が無ければ何もしない。配色を選ぶは 2 段目へ入り、今の配色を選んだ状態にする。
    fn confirm(&mut self, current_theme: usize) -> PaletteOutcome {
        if self.mode == PaletteMode::VimHelp {
            return self.guide_confirm();
        }
        if self.choosing_column_query() {
            let index = self.selected();
            let Some(menu) = self.menu_column.as_mut() else {
                return PaletteOutcome::Stay;
            };
            if index == 1
                && menu
                    .values
                    .as_ref()
                    .is_some_and(|v| !v.overflow && v.summary.is_none())
            {
                return PaletteOutcome::Close;
            }
            if let Some(input) = menu.choose(index, &self.query) {
                self.menu_column = None;
                self.query = input;
            } else if menu.checking {
                self.selected = 0;
            }
            self.reset_query();
            return PaletteOutcome::Stay;
        }
        if self.mode == PaletteMode::Commands
            && let Some(prefix) = palette_search::query_prefix(&self.query)
        {
            self.query = String::from(prefix);
            self.reset_query();
            return PaletteOutcome::Stay;
        }
        if self.querying() {
            return PaletteOutcome::Stay;
        }
        match self.items().get(self.selected()) {
            // パレットに無いキーの行は読むだけ。
            // 見出しは選べない（指で押しても何もしない・GitHub Issue #420）。
            None
            | Some(
                &PaletteItem::Key(_)
                | &PaletteItem::About(_)
                | &PaletteItem::Preview(_)
                | &PaletteItem::Heading(_),
            ) => PaletteOutcome::Stay,
            Some(&PaletteItem::InspectEncoding) => PaletteOutcome::InspectEncoding,
            Some(&PaletteItem::EncodingIssue(issue)) => PaletteOutcome::EncodingIssue(issue),
            Some(&PaletteItem::EncodingPage(request)) => PaletteOutcome::EncodingPage(request),
            Some(&PaletteItem::Theme(position)) => PaletteOutcome::Commit(position),
            Some(&PaletteItem::Language(position)) => PaletteOutcome::CommitLanguage(position),
            Some(&PaletteItem::Reading(choice)) => PaletteOutcome::CommitReading(choice),
            Some(&PaletteItem::Candidate(candidate)) => {
                PaletteOutcome::CommitReading(ReadingChoice::dialect(candidate.dialect()))
            }
            Some(&PaletteItem::RoundtripDecision(false)) => PaletteOutcome::Close,
            Some(&PaletteItem::RoundtripDecision(true)) => PaletteOutcome::ContinueWriting,
            Some(&PaletteItem::Export(line)) => self.export_confirmed(line),
            Some(&PaletteItem::Problem(kind, _)) => PaletteOutcome::Problem(kind),
            Some(&PaletteItem::Command(command)) => self.choose(command, current_theme),
            Some(&PaletteItem::Section(section)) => self.enter_section(section),
            Some(&PaletteItem::Back) => self.leave_section(),
        }
    }

    /// 分類 `section` の段へ進む。最初の操作を選ぶ（「戻る」ではなく・GitHub Issue #1448）。
    fn enter_section(&mut self, section: PaletteHeading) -> PaletteOutcome {
        self.section = Some(section);
        self.query.clear();
        self.top.set(0);
        self.selected = SECTION_FIRST;
        PaletteOutcome::Stay
    }

    /// 分類の段から最初の画面へ戻り、入っていた分類の行を選ぶ（GitHub Issue #1448）。
    fn leave_section(&mut self) -> PaletteOutcome {
        let left = self.section.take();
        self.query.clear();
        self.whole_selected = false;
        self.reset_query();
        self.top.set(0);
        self.selected = left
            .and_then(|section| {
                self.items()
                    .iter()
                    .position(|item| *item == PaletteItem::Section(section))
            })
            .unwrap_or(0);
        PaletteOutcome::Stay
    }

    /// 操作の一覧で分類の段に入っているか（打っていても）。
    fn in_section(&self) -> bool {
        self.mode == PaletteMode::Commands && self.menu_column.is_none() && self.section.is_some()
    }

    /// 入っている分類（操作の一覧の分類の段でなければ `None`・GitHub Issue #1448）。
    #[must_use]
    pub fn section(&self) -> Option<PaletteHeading> {
        self.section.filter(|_| self.in_section())
    }

    /// 操作の一覧を何も打たずに見ているか（最初の画面か分類の段）。見せる行を増やす（GitHub Issue #1448）。
    #[must_use]
    pub fn browsing(&self) -> bool {
        self.mode == PaletteMode::Commands
            && self.menu_column.is_none()
            && self.preview.is_empty()
            && self.query.trim().is_empty()
    }

    /// 欄に命令を入れて合成ルートに続きを任せる操作（検査の結果の書き出し・前の記録との比較・手順の読み込みと保存）なら、
    /// 欄をその命令にして結果を返す。ほかの操作なら `None`。
    fn typed_outcome(&mut self, command: CommandId) -> Option<PaletteOutcome> {
        let (typed, outcome) = if command == CommandId::SplitCheckResult {
            (crate::check_split::COMMAND, PaletteOutcome::OpenCheckSplit)
        } else if command == CommandId::CompareRunRecord {
            (
                crate::run_comparison::COMMAND,
                PaletteOutcome::OpenCheckCompare,
            )
        } else if command == CommandId::LoadRecipe {
            (crate::procedure::LOAD, PaletteOutcome::OpenRecipe(false))
        } else if command == CommandId::SaveRecipe {
            (crate::procedure::SAVE, PaletteOutcome::OpenRecipe(true))
        } else if command == CommandId::GroupRows {
            (crate::group_command::COMMAND_START, PaletteOutcome::Stay)
        } else {
            return None;
        };
        self.edit_checks(String::from(typed));
        Some(outcome)
    }

    /// 操作 `command` で決める。意図があれば実行し、2 段目のある操作はその段へ入る（読み方と判別の候補は合成ルートが候補を渡す）。
    fn choose(&mut self, command: CommandId, current_theme: usize) -> PaletteOutcome {
        // 最近使った操作の頭へ（同じ操作は 1 つだけ・GitHub Issue #309）。
        self.recent.retain(|&seen| seen != command);
        self.recent.insert(0, command);
        self.recent.truncate(RECENT);
        if let Some(intent) = command.intent() {
            return PaletteOutcome::Run(intent);
        }
        if let Some(aspect) = command.reading_aspect() {
            return PaletteOutcome::OpenReading(aspect);
        }
        if command == CommandId::ChooseDialect {
            return PaletteOutcome::OpenCandidates;
        }
        if command == CommandId::EncodingIssues {
            return PaletteOutcome::InspectEncoding;
        }
        if command == CommandId::Problems {
            return PaletteOutcome::OpenProblems;
        }
        if command == CommandId::ExportAs {
            return PaletteOutcome::OpenExport;
        }
        if let Some(outcome) = self.typed_outcome(command) {
            return outcome;
        }
        if command == CommandId::ChooseLanguage {
            return PaletteOutcome::OpenLanguages;
        }
        if let Some(task) = command.column_task() {
            return PaletteOutcome::OpenColumns(task);
        }
        self.query.clear();
        if matches!(command, CommandId::ShowKeys | CommandId::VimHelp) {
            self.mode = if command == CommandId::VimHelp {
                PaletteMode::VimHelp
            } else {
                PaletteMode::Keys
            };
            self.selected = 0;
            return PaletteOutcome::Stay;
        }
        if command == CommandId::ShowAbout {
            self.mode = PaletteMode::About;
            self.selected = 0;
            return PaletteOutcome::Stay;
        }
        self.mode = PaletteMode::Themes {
            original: current_theme,
        };
        self.selected = current_theme;
        PaletteOutcome::Stay
    }
}

/// 検査の命令の見本。2 つのファイルへの書き出しは集計と実行の記録の指定の形を見せる（GitHub Issue #1454・#1459）。
/// グループ集計（ADR 0055 の決定 2）も同じ所に書き方を見せる。
fn check_hint(query: &str) -> &'static str {
    if crate::group_command::GroupCommand::is_command(query) {
        ":group by 2, 3 month; sum 5 round 0 half each  ↵   ·   year | month | day"
    } else if query.starts_with(crate::check_split::COMMAND) {
        ":check-split  ↵   ·   :check-split sum 4; sum 6 by 5; record  ↵"
    } else {
        ":check 2 required digits=3 trim   ·   :recheck  ↵"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selection_mode::SelectionMode;
    use crate::zoom_step::ZoomStep;

    fn down() -> Intent {
        Intent::Move {
            step: CursorStep::Down,
            mode: SelectionMode::Collapse,
        }
    }

    #[test]
    fn save_summary_commands_are_discoverable() {
        let mut palette = CommandPalette::open();
        typed(&mut palette, ":save");
        assert!(
            palette
                .preview()
                .iter()
                .any(|line| line.contains(":save-summary visible"))
        );
    }

    fn typed(palette: &mut CommandPalette, text: &str) {
        for character in text.chars() {
            palette.handle(Intent::Type(character), 0);
        }
    }

    /// 探す段：Enter で次・Shift+Enter と Shift+F3 で前・Alt+C と Alt+W で条件を切り替え、Esc で閉じる（ADR 0030 の決定 1・3）。
    #[test]
    fn the_find_step_searches_both_ways_and_toggles_its_options() {
        let mut palette = CommandPalette::open_find("tok", FindOptions::standard());
        assert_eq!(
            (palette.mode(), palette.query()),
            (PaletteMode::Find, "tok")
        );
        // 前に探した文字は全部選んであり、打てば置き換わる（GitHub Issue #287・下のテスト）。
        typed(&mut palette, "to");
        typed(&mut palette, "kyo");
        assert_eq!(palette.query(), "tokyo");
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Find { forward: true }
        );
        assert_eq!(
            palette.handle(Intent::Advance(CursorStep::Up), 0),
            PaletteOutcome::Find { forward: false }
        );
        assert_eq!(
            palette.handle(Intent::FindAgain { forward: false }, 0),
            PaletteOutcome::Find { forward: false }
        );
        assert_eq!(
            palette.handle(Intent::FindToggle(FindToggle::Case), 0),
            PaletteOutcome::Stay
        );
        palette.handle(Intent::FindToggle(FindToggle::WholeCell), 0);
        assert!(palette.find_options().match_case() && palette.find_options().whole_cell());
        assert!(palette.items().is_empty());
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
    }

    /// 前に探した文字を入れて開いた探す欄は全部選んであり、打てば置き換わり、その後は足していく（GitHub Issue #287）。
    #[test]
    fn a_previous_query_is_selected_and_typing_replaces_it() {
        let palette = CommandPalette::open_find("tok", FindOptions::standard());
        assert!(palette.whole_selected());
        assert!(!CommandPalette::open_find("", FindOptions::standard()).whole_selected());
        let (typed, _) = typed_one_by_one(&palette, "os");
        assert_eq!((typed.query(), typed.whole_selected()), ("os", false));
    }

    /// 全角半角とひらがなカタカナも 1 つずつ切り替わる。既定は全角半角を区別せず、かなは区別する（ADR 0030 の決定 3・
    /// GitHub Issue #199）。
    #[test]
    fn width_and_kana_toggle_one_each() {
        let mut palette = CommandPalette::open_find("か", FindOptions::standard());
        assert!(!palette.find_options().match_width() && palette.find_options().match_kana());
        assert_eq!(
            palette.handle(Intent::FindToggle(FindToggle::Width), 0),
            PaletteOutcome::Stay
        );
        assert!(palette.find_options().match_width() && palette.find_options().match_kana());
        palette.handle(Intent::FindToggle(FindToggle::Kana), 0);
        assert!(palette.find_options().match_width() && !palette.find_options().match_kana());
        assert_eq!(palette.query(), "か");
    }

    /// 置換の段は 2 つの欄を Tab で替えて打つ（ADR 0030 の決定 6）。
    #[test]
    fn the_replace_step_types_into_two_fields() {
        let mut palette = CommandPalette::open_replace("", "", FindOptions::standard());
        assert_eq!(palette.mode(), PaletteMode::Replace { with: false });
        typed(&mut palette, "tok");
        palette.handle(Intent::Advance(CursorStep::Right), 0);
        assert_eq!(palette.mode(), PaletteMode::Replace { with: true });
        typed(&mut palette, "osa");
        palette.handle(Intent::Erase, 0);
        assert_eq!((palette.query(), palette.replacement()), ("tok", "os"));
        assert_eq!(palette.field_text(), "os");
        palette.handle(Intent::Advance(CursorStep::Left), 0);
        assert_eq!(palette.field_text(), "tok");
        // 前に探した文字があっても探す欄から打ち、その文字は全部選んである（GitHub Issue #287）。
        let mut again = CommandPalette::open_replace("tok", "os", FindOptions::standard());
        assert_eq!(
            (again.mode(), again.field_text(), again.whole_selected()),
            (PaletteMode::Replace { with: false }, "tok", true)
        );
        // Backspace で全部消える。Tab では選びが外れ、置き換える欄は選ばない。
        again.handle(Intent::Erase, 0);
        assert_eq!(again.query(), "");
        let mut tabbed = CommandPalette::open_replace("tok", "os", FindOptions::standard());
        tabbed.handle(Intent::Advance(CursorStep::Right), 0);
        typed(&mut tabbed, "aka");
        assert_eq!((tabbed.query(), tabbed.replacement()), ("tok", "osaka"));
        // 条件の切り替えでは選んだまま。
        let mut toggled = CommandPalette::open_find("tok", FindOptions::standard());
        toggled.handle(Intent::FindToggle(FindToggle::Case), 0);
        assert!(toggled.whole_selected());
    }

    /// 検索の欄の Ctrl+H は置換の欄へ、置換の欄の Ctrl+F は検索の欄へ、打った文字と条件を引き継いで切り替える。同じ欄を
    /// 開くキーは閉じる。探す文字が空なら Enter と Alt+A は閉じずに「探す」欄へ戻す（GitHub Issue #187・施主の実機）。
    #[test]
    fn find_and_replace_switch_without_losing_what_was_typed() {
        let options = FindOptions::standard().toggled_case();
        let mut palette = CommandPalette::open_find("", options);
        palette.set_replacement("東京");
        typed(&mut palette, "00");
        assert_eq!(
            palette.handle(Intent::OpenFind { replace: true }, 0),
            PaletteOutcome::Stay
        );
        assert_eq!(palette.mode(), PaletteMode::Replace { with: true });
        assert_eq!((palette.query(), palette.replacement()), ("00", "東京"));
        assert!(palette.find_options().match_case());
        assert_eq!(
            palette.handle(Intent::OpenFind { replace: false }, 0),
            PaletteOutcome::Stay
        );
        assert_eq!((palette.mode(), palette.query()), (PaletteMode::Find, "00"));
        assert_eq!(
            palette.handle(Intent::OpenFind { replace: false }, 0),
            PaletteOutcome::Close
        );
    }

    /// 置換の欄で探す文字が空なら、Enter と Alt+A は閉じずに「探す」欄へ戻す（黙って閉じない・GitHub Issue #187）。
    #[test]
    fn an_empty_find_text_keeps_the_replace_step_open() {
        let mut empty = CommandPalette::open_replace("", "x", FindOptions::standard());
        empty.handle(Intent::Advance(CursorStep::Right), 0);
        for intent in [Intent::ReplaceAll, Intent::Confirm] {
            assert_eq!(empty.handle(intent, 0), PaletteOutcome::Stay);
            assert_eq!(empty.mode(), PaletteMode::Replace { with: false });
        }
        assert_eq!(
            empty.handle(Intent::OpenFind { replace: true }, 0),
            PaletteOutcome::Close
        );
    }

    /// 置換の段の Enter は 1 つ、Alt+A は全部、Shift+Enter は前を探す、条件の切り替えは探す段と同じ。
    #[test]
    fn the_replace_step_replaces_one_or_all_and_finds_like_the_find_step() {
        let mut palette = CommandPalette::open_replace("tok", "os", FindOptions::standard());
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Replace { all: false }
        );
        assert_eq!(
            palette.handle(Intent::ReplaceAll, 0),
            PaletteOutcome::Replace { all: true }
        );
        assert_eq!(
            palette.handle(Intent::Advance(CursorStep::Up), 0),
            PaletteOutcome::Find { forward: false }
        );
        palette.handle(Intent::FindToggle(FindToggle::Case), 0);
        assert!(palette.find_options().match_case());
        assert!(palette.items().is_empty());
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
    }

    fn histogram_palette(data: &[&str]) -> CommandPalette {
        let mut state = CommandPalette::column_menu(1, Language::English);
        let menu = state.menu_column.as_mut().unwrap();
        menu.summary_visible = Some(true);
        menu.mode = crate::summary_menu::Mode::Numbers;
        let mut values = crate::column_values::ColumnValues::new();
        let mut summary = crate::column_summary::ColumnSummary::empty();
        summary.numeric = Some(crate::selection_stats::SelectionStats::empty());
        values.summary = Some(alloc::boxed::Box::new(summary));
        for text in data {
            values.visit_cell(Some(text));
        }
        menu.values = Some(values.finish());
        state.reset_query();
        state
    }

    #[test]
    fn histogram_bins_match_intervals_counts_and_peak() {
        let state = histogram_palette(&["-4", "-2", "-2", "2", "3", "4", "bad", ""]);
        let start = state.preview().len() - 4;
        assert_eq!(state.histogram_bin(start - 1), None);
        for (i, (label, count)) in [
            ("[-4, -2)", 1),
            ("[-2, 0)", 2),
            ("[0, 2)", 0),
            ("[2, 4]", 3),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(state.preview()[start + i], label);
            assert_eq!(state.histogram_bin(start + i), Some((count, 3)));
            assert_eq!(
                state.column_aside(start + i),
                Some(alloc::format!("{count}"))
            );
        }
    }

    #[test]
    fn histogram_constant_has_one_bin_and_no_numbers_have_none() {
        let state = histogram_palette(&["1", "1.0", "001", "bad"]);
        let last = state.preview().len() - 1;
        assert_eq!(state.preview()[last], "= 1");
        assert_eq!(state.histogram_bin(last), Some((3, 3)));
        assert_eq!(state.histogram_bin(last - 1), None);
        let empty = histogram_palette(&["bad", ""]);
        assert_eq!(empty.histogram_bin(empty.preview().len() - 1), None);
    }

    #[test]
    fn row_query_any_preview_only_for_queries() {
        let mut palette = CommandPalette::open();
        palette.insert_text(":any");
        assert_eq!(palette.preview(), [crate::row_query::RowQuery::ANY_EXAMPLE]);
        let mut ordinary = CommandPalette::open();
        ordinary.insert_text("any");
        assert!(ordinary.preview().is_empty());
    }

    #[test]
    fn row_query_alias_opens_the_input() {
        for (word, prefix) in [
            ("ソート", ":sort "),
            ("filter", ":filter "),
            ("絞り込み", ":filter "),
            ("重複の削除", ":duplicates "),
            ("dedup", ":duplicates "),
            ("Remove duplicates", ":duplicates "),
        ] {
            let mut palette = CommandPalette::open();
            palette.insert_text(word);
            assert_eq!(palette.items(), [PaletteItem::Preview(0)]);
            assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
            assert_eq!(palette.query(), prefix);
        }
    }

    #[test]
    fn typing_filters_and_enter_runs_the_selected_command() {
        let mut palette = CommandPalette::open();
        typed(&mut palette, "zoom");
        assert_eq!(palette.query(), "zoom");
        assert_eq!(palette.items().len(), 3);
        assert_eq!(palette.handle(down(), 0), PaletteOutcome::Stay);
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Run(Intent::Zoom(ZoomStep::Out))
        );
        palette.handle(Intent::Erase, 0);
        assert_eq!(palette.query(), "zoo");
        assert_eq!(palette.selected(), 0);
    }

    #[test]
    fn nothing_matching_makes_enter_do_nothing_and_escape_closes() {
        let mut palette = CommandPalette::open();
        typed(&mut palette, "xyz");
        assert!(palette.items().is_empty());
        assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
        assert_eq!(
            palette.handle(Intent::OpenPalette, 0),
            PaletteOutcome::Close
        );
        // 開いている間の他のキーは表に届かない。
        assert_eq!(palette.handle(Intent::Copy, 0), PaletteOutcome::Stay);
    }

    /// 「列の数が見出しと違う次の行へ」は、閉じて合成ルートに探させる（GitHub Issue #338）。
    #[test]
    fn the_next_ragged_row_command_asks_the_root_to_search() {
        let mut palette = CommandPalette::open();
        typed(&mut palette, "ragged");
        assert_eq!(
            palette.items().first(),
            Some(&PaletteItem::Command(CommandId::NextRaggedRow))
        );
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Run(Intent::Root(crate::root_command::RootCommand::FindRagged {
                forward: true
            }))
        );
        let mut back = CommandPalette::open();
        typed(&mut back, "れつのかずがみだしとちがうまえ");
        assert_eq!(
            back.items().first(),
            Some(&PaletteItem::Command(CommandId::PreviousRaggedRow))
        );
        assert_eq!(
            back.handle(Intent::Confirm, 0),
            PaletteOutcome::Run(Intent::Root(crate::root_command::RootCommand::FindRagged {
                forward: false
            }))
        );
    }

    /// 決めた操作は最近使った操作の頭へ入り（同じ操作は 1 つ・多くて 5 つ）、次に開いた一覧の上に出る（GitHub Issue #309）。
    #[test]
    fn chosen_commands_become_recent() {
        let mut palette = CommandPalette::open_with_recent(&[CommandId::Copy, CommandId::Undo]);
        typed(&mut palette, "chikan");
        assert!(matches!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Run(_)
        ));
        assert_eq!(
            palette.recent(),
            &[CommandId::Replace, CommandId::Copy, CommandId::Undo]
        );
        let many = [
            CommandId::Top,
            CommandId::Bottom,
            CommandId::GoTo,
            CommandId::SelectAll,
            CommandId::SelectRows,
            CommandId::Copy,
        ];
        let mut full = CommandPalette::open_with_recent(&many);
        assert_eq!(full.recent().len(), RECENT);
        typed(&mut full, "copy");
        let _run = full.handle(Intent::Confirm, 0);
        assert_eq!(full.recent().first(), Some(&CommandId::Copy));
        assert_eq!(full.recent().len(), RECENT);
        let again = CommandPalette::open_with_recent(full.recent());
        assert_eq!(
            again.items().get(..2),
            Some(
                &[
                    PaletteItem::Heading(PaletteHeading::Recent),
                    PaletteItem::Command(CommandId::Copy)
                ][..]
            )
        );
    }

    /// 今の段を開くキーは閉じ、ほかの段のキーは閉じずにその段で開き直す（GitHub Issue #290）。
    #[test]
    fn another_step_key_switches_and_the_same_key_closes() {
        let find = Intent::OpenFind { replace: false };
        let replace = Intent::OpenFind { replace: true };
        let cases = [
            (
                CommandPalette::open(),
                Intent::OpenPalette,
                [Intent::OpenGoTo, find, replace],
            ),
            (
                CommandPalette::open_go_to(),
                Intent::OpenGoTo,
                [Intent::OpenPalette, find, replace],
            ),
            (
                CommandPalette::open_find("", FindOptions::standard()),
                find,
                [Intent::OpenPalette, Intent::OpenGoTo, Intent::OpenGoTo],
            ),
            (
                CommandPalette::open_replace("a", "b", FindOptions::standard()),
                replace,
                [Intent::OpenPalette, Intent::OpenGoTo, Intent::OpenGoTo],
            ),
        ];
        for (palette, same, others) in cases {
            let mut closing = palette.clone();
            assert_eq!(closing.handle(same, 0), PaletteOutcome::Close);
            for other in others {
                let mut switching = palette.clone();
                assert_eq!(switching.handle(other, 0), PaletteOutcome::Run(other));
            }
        }
        // 配色の段は、どのキーでも試しを戻して閉じる。
        let mut themes = CommandPalette::open();
        typed(&mut themes, "theme");
        let _entered = themes.handle(Intent::Confirm, 3);
        assert!(matches!(themes.mode(), PaletteMode::Themes { .. }));
        assert_eq!(
            themes.handle(Intent::OpenGoTo, 3),
            PaletteOutcome::Revert(3)
        );
    }

    #[test]
    fn vim_help_is_searchable_and_lesson_is_local() {
        let mut palette = CommandPalette::open();
        typed(&mut palette, "チュートリアル");
        assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        assert_eq!(palette.mode(), PaletteMode::VimHelp);
        typed(&mut palette, "5G5|");
        assert_eq!(palette.items().len(), 1);
        let mut palette_list = CommandPalette::open();
        palette_list.open_vim_help();
        assert_eq!(palette_list.click(0, 0), PaletteOutcome::Stay);
        typed(&mut palette_list, "k");
        palette_list.handle(Intent::Confirm, 0);
        assert!(palette_list.guide_text(3).0.contains("Backspace"));
        palette_list.handle(Intent::Erase, 0);
        assert!(!palette_list.guide_text(3).0.contains("Backspace"));
        typed(&mut palette_list, "j");
        assert!(palette_list.guide_highlight(5));
        palette_list.handle(Intent::Cancel, 0);
        assert!(palette_list.practice_prompt().is_none());
        assert_eq!(
            palette_list.handle(Intent::Cancel, 0),
            PaletteOutcome::Close
        );
    }

    fn practice_keys(palette: &mut CommandPalette, keys: &str) {
        if keys == "/Kyoto" {
            assert!(!palette.guide_text(2).0.contains(keys));
        }
        typed(palette, keys);
        if keys.starts_with(['/', ':']) {
            assert_eq!(palette.query(), keys);
            assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        }
    }

    #[test]
    fn vim_help_moves_immediately_and_confirms_search_and_substitution() {
        let mut palette = CommandPalette::open();
        palette.open_vim_help();
        palette.handle(Intent::Confirm, 0);
        for (keys, active, city) in [
            ("j", 5, "Osaka"),
            ("k", 4, "Tokyo"),
            ("2j", 6, "Kyoto"),
            ("gg", 4, "Tokyo"),
            ("/Osaka", 5, "Osaka"),
            (":s/Osaka/Nara/", 5, "Nara"),
            ("u", 5, "Osaka"),
            ("/Kyoto", 6, "Kyoto"),
        ] {
            practice_keys(&mut palette, keys);
            assert!(palette.query().is_empty());
            assert!(palette.guide_highlight(active));
            assert!(palette.guide_text(active).0.contains(city));
            assert!(palette.guide_text(7).0.contains(keys));
        }
        assert!(palette.practice_done());
        palette.handle(Intent::Confirm, 0);
        assert!(palette.practice_prompt().is_none());
    }

    #[test]
    fn vim_help_ignores_composition_enter_and_offers_a_keyboard_hint() {
        use nene_ledger_core::preedit::Preedit;
        let mut palette = CommandPalette::open();
        palette.open_vim_help();
        palette.handle(Intent::Confirm, 0);
        typed(&mut palette, "jk2jgg/Osaka");
        palette.compose(Some(Preedit::new("語", 1)));
        palette.handle(Intent::Confirm, 0);
        assert_eq!(palette.query(), "/Osaka");
        assert!(palette.guide_highlight(4));
        palette.compose(None);
        palette.handle(Intent::Confirm, 0);
        practice_keys(&mut palette, ":s/Osaka/Nara/");
        typed(&mut palette, "u?");
        assert!(palette.guide_text(2).0.contains("/Kyoto"));
        assert!(palette.query().is_empty());
        assert!(!palette.practice_done());
    }

    #[test]
    fn vim_help_can_demo_clear_reveal_and_restart_by_mouse() {
        let mut palette = CommandPalette::open();
        palette.open_vim_help();
        palette.click(0, 0);
        palette.insert_text("ｊ");
        palette.click(3, 0);
        assert!(palette.query().is_empty());
        for _ in 0..7_usize {
            palette.click(2, 0);
        }
        assert!(palette.guide_text(2).0.contains("ヒント"));
        palette.click(2, 0);
        assert!(palette.guide_text(2).0.contains("/Kyoto"));
        palette.click(2, 0);
        assert!(palette.practice_done());
        palette.click(2, 0);
        assert!(palette.guide_highlight(4));
        palette.click(8, 0);
        assert!(palette.practice_prompt().is_none());
    }

    #[test]
    fn the_key_list_runs_commands_and_only_shows_the_other_keys() {
        use crate::key_guide::KeyGuide;
        let mut palette = CommandPalette::open();
        typed(&mut palette, "keys");
        assert_eq!(palette.items(), [PaletteItem::Command(CommandId::ShowKeys)]);
        assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        assert_eq!(palette.mode(), PaletteMode::Keys);
        assert_eq!(palette.query(), "");
        // キーのある操作が先で、Enter で実行する。
        assert_eq!(
            palette.items().first(),
            Some(&PaletteItem::Command(CommandId::Top))
        );
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Run(CommandId::Top.intent().unwrap())
        );
        // パレットに無いキーの行は読むだけ（閉じない）。Esc で閉じる。
        palette.handle(
            Intent::Move {
                step: CursorStep::Bottom,
                mode: SelectionMode::Collapse,
            },
            0,
        );
        assert_eq!(
            palette.items().get(palette.selected()),
            Some(&PaletteItem::Key(KeyGuide::Advance))
        );
        assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
    }

    #[test]
    fn typing_one_symbol_offers_it_as_the_delimiter_and_letters_still_search() {
        let mut palette = CommandPalette::open();
        palette.enter_reading(ReadingAspect::Delimiter, ReadingChoice::Delimiter(b','));
        // 1 字の記号はその字で区切る候補になり、その場で試す。Enter で開き直す。
        assert_eq!(
            palette.handle(Intent::Type('#'), 0),
            PaletteOutcome::PreviewReading(ReadingChoice::Delimiter(b'#'))
        );
        assert_eq!(
            palette.items(),
            alloc::vec![PaletteItem::Reading(ReadingChoice::Delimiter(b'#'))]
        );
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::CommitReading(ReadingChoice::Delimiter(b'#'))
        );
        // 2 字目からは検索。英字 1 字も検索（`t` はタブの検索語）。
        palette.handle(Intent::Type('#'), 0);
        assert_eq!(
            palette.items().len(),
            ReadingAspect::Delimiter.options().len()
        );
        palette.handle(Intent::Erase, 0);
        palette.handle(Intent::Erase, 0);
        palette.handle(Intent::Type('t'), 0);
        assert!(
            palette
                .items()
                .contains(&PaletteItem::Reading(ReadingChoice::Delimiter(b'\t')))
        );
        // 空白 1 つは空白区切り。ほかの面では字を区切りにしない。
        palette.handle(Intent::Erase, 0);
        palette.handle(Intent::Type(' '), 0);
        assert_eq!(
            palette.items(),
            alloc::vec![PaletteItem::Reading(ReadingChoice::Delimiter(b' '))]
        );
        palette.enter_reading(
            ReadingAspect::Encoding,
            ReadingChoice::Encoding(nene_ledger_core::text_encoding::TextEncoding::Utf8),
        );
        palette.handle(Intent::Type('#'), 0);
        assert_eq!(
            palette.items().len(),
            ReadingAspect::Encoding.options().len()
        );
    }

    /// ↑↓・PageUp/Down・Home/End は見出しを飛ばし、見出しを選ぶことは無い（GitHub Issue #420）。
    #[test]
    fn page_and_end_keys_move_through_the_list_and_skip_headings() {
        let mut palette = CommandPalette::open();
        let moving = |step| Intent::Move {
            step,
            mode: SelectionMode::Collapse,
        };
        let items = palette.items();
        let chosen = |open: &CommandPalette| items[open.selected()];
        // 開いた直後は「よく使う」の見出しの下の最初の操作。
        assert_eq!(items[0], PaletteItem::Heading(PaletteHeading::Frequent));
        assert_eq!(chosen(&palette), PaletteItem::Command(CommandId::OpenFile));
        palette.handle(moving(CursorStep::Bottom), 0);
        assert_eq!(palette.selected(), items.len() - 1);
        assert_eq!(chosen(&palette), PaletteItem::Section(PaletteHeading::Help));
        palette.handle(moving(CursorStep::Top), 0);
        assert_eq!(palette.selected(), 1);
        // ↑ で最初から最後へ、↓ で最後から最初へ回る。PageUp と Home は回らない（GitHub Issue #432）。
        palette.handle(moving(CursorStep::Up), 0);
        assert_eq!(palette.selected(), items.len() - 1);
        palette.handle(moving(CursorStep::Down), 0);
        assert_eq!(palette.selected(), 1);
        palette.handle(moving(CursorStep::PageUp), 0);
        assert_eq!(palette.selected(), 1);
        // 押した見出しは何もしない。
        assert_eq!(palette.click(0, 0), PaletteOutcome::Stay);
    }

    /// ホイールは選びを行の数だけ動かし、見出しを飛ばし、端でいったん止まってから回る（GitHub Issue #432・#434）。
    #[test]
    fn the_wheel_moves_the_selection_and_stops_at_the_ends() {
        let mut palette = CommandPalette::open();
        let last = palette.items().len() - 1;
        palette.handle(Intent::Scroll(Scroll::Down { rows: 3 }), 0);
        assert_eq!(palette.selected(), 4);
        palette.handle(Intent::Scroll(Scroll::Down { rows: 4 }), 0);
        // 8 番目は「分類から選ぶ」の見出しなので、その下の 9 番目へ（GitHub Issue #1448）。
        assert_eq!(
            palette.items()[8],
            PaletteItem::Heading(PaletteHeading::Categories)
        );
        assert_eq!(palette.selected(), 9);
        // 横のホイールは何もしない。
        palette.handle(Intent::Scroll(Scroll::Right { columns: 3 }), 0);
        assert_eq!(palette.selected(), 9);
        // 勢いよく回しても端でいったん止まり、端でもう 1 度回せば反対の端へ（GitHub Issue #434）。
        palette.handle(Intent::Scroll(Scroll::Down { rows: 1_000 }), 0);
        assert_eq!(palette.selected(), last);
        palette.handle(Intent::Scroll(Scroll::Down { rows: 3 }), 0);
        assert_eq!(palette.selected(), 1);
        palette.handle(Intent::Scroll(Scroll::Up { rows: 3 }), 0);
        assert_eq!(palette.selected(), last);
        palette.handle(Intent::Scroll(Scroll::Up { rows: 1_000 }), 0);
        assert_eq!(palette.selected(), 1);
    }

    /// どのキーで動いても、見出しを選ぶことは無い（GitHub Issue #420）。
    #[test]
    fn no_key_ever_selects_a_heading() {
        let mut palette = CommandPalette::open();
        let moving = |step| Intent::Move {
            step,
            mode: SelectionMode::Collapse,
        };
        let items = palette.items();
        let chosen = |open: &CommandPalette| items[open.selected()];
        for step in [
            CursorStep::PageUp,
            CursorStep::Up,
            CursorStep::PageDown,
            CursorStep::Down,
        ] {
            for _ in 0..items.len() {
                palette.handle(moving(step), 0);
                assert!(
                    !matches!(chosen(&palette), PaletteItem::Heading(_)),
                    "{step:?}"
                );
            }
        }
    }

    #[test]
    fn choosing_a_theme_previews_commits_and_reverts() {
        let mut palette = CommandPalette::open();
        typed(&mut palette, "theme");
        // 「配色を選ぶ…」で 2 段目へ。今の配色（5 番目）を選んだ状態で、試しはまだしない。
        assert_eq!(palette.handle(Intent::Confirm, 5), PaletteOutcome::Stay);
        assert_eq!(palette.mode(), PaletteMode::Themes { original: 5 });
        assert_eq!(palette.query(), "");
        assert_eq!(palette.selected(), 5);
        assert_eq!(palette.handle(down(), 5), PaletteOutcome::Preview(6));
        assert_eq!(
            palette.handle(Intent::Confirm, 6),
            PaletteOutcome::Commit(6)
        );
        assert_eq!(palette.handle(Intent::Cancel, 6), PaletteOutcome::Revert(5));
        // 名前で絞ると、先頭の候補を試す。
        let solarized = nene_ledger_core::theme_catalog::position_of("solarized-dark").unwrap();
        palette.handle(Intent::Erase, 5);
        typed(&mut palette, "solarized");
        assert_eq!(
            palette.items().first(),
            Some(&PaletteItem::Theme(solarized))
        );
        assert_eq!(palette.click(0, 5), PaletteOutcome::Commit(solarized));
    }

    #[test]
    fn choosing_a_reading_opens_its_list_previews_and_commits() {
        let mut palette = CommandPalette::open();
        typed(&mut palette, "delimiter");
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::OpenReading(ReadingAspect::Delimiter)
        );
        // 合成ルートが今の読み方（カンマ）を渡して段に入る。カンマを選んだ状態。
        palette.enter_reading(ReadingAspect::Delimiter, ReadingChoice::Delimiter(b','));
        assert_eq!(palette.selected(), 0);
        assert_eq!(
            palette.handle(down(), 0),
            PaletteOutcome::PreviewReading(ReadingChoice::Delimiter(b'\t'))
        );
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::CommitReading(ReadingChoice::Delimiter(b'\t'))
        );
        assert_eq!(
            palette.handle(Intent::Cancel, 0),
            PaletteOutcome::RevertReading
        );
        // 英字で絞る。
        typed(&mut palette, "pipe");
        assert_eq!(
            palette.items(),
            alloc::vec![PaletteItem::Reading(ReadingChoice::Delimiter(b'|'))]
        );
    }

    #[test]
    fn the_candidate_list_marks_the_current_dialect_previews_and_commits() {
        use nene_ledger_core::delimiter::Delimiter;
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::quoting::Quoting;
        let mut palette = CommandPalette::open();
        typed(&mut palette, "candidates");
        assert_eq!(
            palette.items(),
            alloc::vec![PaletteItem::Command(CommandId::ChooseDialect)]
        );
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::OpenCandidates
        );
        let comma = DialectCandidate::new(Dialect::rfc4180(), 900, 5);
        let tab = DialectCandidate::new(
            Dialect::new(Delimiter::TAB, Quoting::Doubled, b'"').unwrap(),
            400,
            2,
        );
        // 合成ルートが候補と今の読み方（タブ）を渡す。2 番目を選んだ状態で、試しはまだしない。
        let current = ReadingChoice::dialect(tab.dialect());
        palette.enter_candidates(alloc::vec![comma, tab], current);
        assert_eq!(palette.mode(), PaletteMode::Candidates { current });
        assert_eq!(palette.query(), "");
        assert_eq!(palette.selected(), 1);
        assert_eq!(palette.candidates(), [comma, tab]);
        let up = Intent::Move {
            step: CursorStep::Up,
            mode: SelectionMode::Collapse,
        };
        assert_eq!(
            palette.handle(up, 0),
            PaletteOutcome::PreviewReading(ReadingChoice::dialect(comma.dialect()))
        );
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::CommitReading(ReadingChoice::dialect(comma.dialect()))
        );
        assert_eq!(
            palette.handle(Intent::Cancel, 0),
            PaletteOutcome::RevertReading
        );
    }

    #[test]
    fn a_current_dialect_outside_the_candidates_selects_the_first_and_typing_filters() {
        use nene_ledger_core::delimiter::Delimiter;
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::quoting::Quoting;
        let mut palette = CommandPalette::open();
        let comma = DialectCandidate::new(Dialect::rfc4180(), 900, 5);
        let tab = DialectCandidate::new(
            Dialect::new(Delimiter::TAB, Quoting::Doubled, b'"').unwrap(),
            400,
            2,
        );
        palette.enter_candidates(alloc::vec![comma, tab], ReadingChoice::Delimiter(b'#'));
        assert_eq!(palette.selected(), 0);
        // 英字で絞ると先頭の候補を試し、クリックで開き直す。
        assert_eq!(
            palette.handle(Intent::Type('t'), 0),
            PaletteOutcome::PreviewReading(ReadingChoice::dialect(tab.dialect()))
        );
        typed(&mut palette, "ab");
        assert_eq!(palette.items(), alloc::vec![PaletteItem::Candidate(tab)]);
        assert_eq!(
            palette.click(0, 0),
            PaletteOutcome::CommitReading(ReadingChoice::dialect(tab.dialect()))
        );
    }

    #[test]
    fn the_go_to_stage_runs_a_jump_for_a_readable_number() {
        let mut palette = CommandPalette::open_go_to();
        assert!(palette.items().is_empty());
        typed(&mut palette, "x");
        assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        palette.handle(Intent::Erase, 0);
        typed(&mut palette, "12,2");
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Run(Intent::GoTo(GoToTarget::parse("12,2").unwrap()))
        );
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
    }

    /// 書き出しの段は、初めの形式から始め、Enter と ← → で選んでいる面の値だけを替え、字では絞らない。書き出す行の
    /// Enter で、選んだ形式を合成ルートへ渡す（ADR 0036 の決定 1）。
    #[test]
    fn the_export_stage_turns_values_and_hands_over_the_chosen_format() {
        let start = ExportFormat::starting(
            nene_ledger_core::text_format::TextFormat::new(
                nene_ledger_core::text_encoding::TextEncoding::ShiftJis,
                nene_ledger_core::dialect::Dialect::rfc4180(),
            ),
            None,
        );
        let mut palette = CommandPalette::open();
        palette.enter_export(start);
        assert_eq!(
            palette.items(),
            ExportLine::ALL.map(PaletteItem::Export).to_vec()
        );
        let side = |step| Intent::Move {
            step,
            mode: SelectionMode::Collapse,
        };
        // 文字コード：Enter で次（EUC-JP）、← で前（Shift_JIS）。字を打っても絞らない。
        let stays = [
            Intent::Confirm,
            side(CursorStep::Left),
            Intent::Type('x'),
            Intent::Erase,
        ]
        .map(|intent| palette.handle(intent, 0));
        assert_eq!(stays, [PaletteOutcome::Stay; 4]);
        assert_eq!(palette.query(), "");
        assert_eq!(palette.mode(), PaletteMode::Export { format: start });
        // 区切り：→ でタブ。
        palette.handle(side(CursorStep::Down), 0);
        palette.handle(side(CursorStep::Right), 0);
        let tab = start.turned(crate::export_aspect::ExportAspect::Delimiter, true);
        assert_eq!(palette.mode(), PaletteMode::Export { format: tab });
        // 書き出す行：← → は何も替えず、Enter で形式を渡す。
        palette.handle(side(CursorStep::Bottom), 0);
        palette.handle(side(CursorStep::Right), 0);
        assert_eq!(palette.mode(), PaletteMode::Export { format: tab });
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Export(tab)
        );
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
    }

    /// 列の分割の段は、Tab で分け方の種類を替え、見本の行は読むだけ（選べない）。Enter で、打った文字列の仕事を合成ルート
    /// へ渡す（ADR 0037 の決定 1・2）。
    #[test]
    fn the_split_stage_turns_its_kind_with_tab_and_hands_over_the_task() {
        use nene_ledger_core::split_kind::SplitKind;
        let mut palette = CommandPalette::open();
        palette.insert_text("split column");
        let literal = ColumnTask::Split(SplitKind::Literal);
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::OpenColumns(literal)
        );
        palette.enter_columns(literal);
        assert!(palette.items().is_empty());
        palette.insert_text("-");
        palette.set_preview(alloc::vec![String::from("a-b → a ｜ b")]);
        assert_eq!(palette.items(), [PaletteItem::Preview(0)]);
        palette.handle(Intent::Advance(CursorStep::Right), 0);
        let pattern = ColumnTask::Split(SplitKind::Pattern);
        assert_eq!(palette.mode(), PaletteMode::Columns { task: pattern });
        assert_eq!(palette.query(), "-");
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Columns(pattern)
        );
        // 見本の行を押しても何もしない。
        assert_eq!(palette.click(0, 0), PaletteOutcome::Stay);
    }

    /// 列の結合の段は、Tab で替わるものが無く、空の欄でも Enter で仕事を渡す（ADR 0037 の決定 4）。
    #[test]
    fn the_join_stage_hands_over_even_an_empty_separator() {
        let mut palette = CommandPalette::open();
        palette.insert_text("join columns");
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::OpenColumns(ColumnTask::Join)
        );
        palette.enter_columns(ColumnTask::Join);
        palette.handle(Intent::Advance(CursorStep::Right), 0);
        assert_eq!(
            palette.mode(),
            PaletteMode::Columns {
                task: ColumnTask::Join
            }
        );
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Columns(ColumnTask::Join)
        );
    }

    #[test]
    fn formula_ghost_never_suggests_a_replacement_as_an_append() {
        let mut palette = CommandPalette::open();
        for (typed, completed, expected) in [
            ("[単", "[単価]", Some("価]")),
            ("[価", "[単価]", None),
            ("[a", "[A1]", None),
            ("ro", "ROUND(", Some("UND(")),
            ("ＲＯ", "ROUND(", None),
        ] {
            palette.enter_formula(FormulaPlace::Right, Vec::new(), typed);
            palette.completion = Some((String::from(completed), 1));
            assert_eq!(palette.formula_ghost(), expected);
            assert_eq!(palette.query(), typed);
        }
    }

    /// 操作の一覧の「式で列を作る…」は式の段を開かせ、Tab では仕事が替わらず、Enter で打った式を渡す（ADR 0046）。
    #[test]
    fn the_formula_stage_hands_over_the_typed_formula() {
        let mut palette = CommandPalette::open();
        palette.insert_text("formula");
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::OpenColumns(ColumnTask::Formula(FormulaPlace::Right))
        );
        palette.enter_formula(FormulaPlace::Right, Vec::new(), "");
        palette.insert_text("[a]*2");
        palette.handle(Intent::Advance(CursorStep::Right), 0);
        assert_eq!(
            palette.mode(),
            PaletteMode::Columns {
                task: ColumnTask::Formula(FormulaPlace::Right)
            }
        );
        assert_eq!(palette.query(), "[a]*2");
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Columns(ColumnTask::Formula(FormulaPlace::Right))
        );
    }

    /// 式の段の ↑ ↓ は前に書いた式を欄に呼び戻し、いちばん下は打ちかけの文字列に戻る。式で作った列では、初めから式が
    /// 入り、Tab で書く先（その列を書き直す・右に新しい列）が替わる（ADR 0046 の補足）。
    #[test]
    fn the_formula_stage_recalls_earlier_formulas_and_turns_its_place() {
        let up = Intent::Move {
            step: CursorStep::Up,
            mode: SelectionMode::Collapse,
        };
        let down = Intent::Move {
            step: CursorStep::Down,
            mode: SelectionMode::Collapse,
        };
        let mut palette = CommandPalette::open();
        let past = Vec::from([String::from("[b]*2"), String::from("[a]+1")]);
        palette.enter_formula(FormulaPlace::Rewrite, past, "[a]");
        assert_eq!(palette.query(), "[a]");
        for (key, shown) in [
            (up, "[b]*2"),
            (up, "[a]+1"),
            (up, "[a]+1"),
            (down, "[b]*2"),
            (down, "[a]"),
            (down, "[a]"),
        ] {
            assert_eq!(palette.handle(key, 0), PaletteOutcome::Stay);
            assert_eq!(palette.query(), shown);
        }
        palette.handle(Intent::Advance(CursorStep::Right), 0);
        assert_eq!(
            palette.mode(),
            PaletteMode::Columns {
                task: ColumnTask::Formula(FormulaPlace::Beside)
            }
        );
        palette.handle(Intent::Advance(CursorStep::Right), 0);
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Columns(ColumnTask::Formula(FormulaPlace::Rewrite))
        );
    }

    /// 式の段で列の名前を打っている途中の Tab は、候補を欄に入れる（書く先は替えない）。入れた後の Tab は今までどおり。
    #[test]
    fn tab_takes_the_column_candidate_before_turning_the_place() {
        let mut palette = CommandPalette::open();
        palette.enter_formula(FormulaPlace::Rewrite, Vec::new(), "[a");
        palette.completion = Some((String::from("[abc]"), 1));
        palette.handle(Intent::Advance(CursorStep::Right), 0);
        assert_eq!(palette.query(), "[abc]");
        assert_eq!(
            palette.mode(),
            PaletteMode::Columns {
                task: ColumnTask::Formula(FormulaPlace::Rewrite)
            }
        );
        palette.handle(Intent::Advance(CursorStep::Right), 0);
        assert_eq!(
            palette.mode(),
            PaletteMode::Columns {
                task: ColumnTask::Formula(FormulaPlace::Beside)
            }
        );
    }

    /// 操作の一覧の「形式を変えて書き出す…」は、書き出しの段を開かせる（形式は合成ルートが渡す）。
    #[test]
    fn the_export_command_asks_the_root_to_open_the_stage() {
        let mut palette = CommandPalette::open();
        palette.insert_text("export");
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::OpenExport
        );
    }

    /// 書き出す先の欄は、上書きを尋ねても打ち直しても形式を持ち続ける（ADR 0036 の決定 2）。
    #[test]
    fn visible_export_target_select_all_replaces_the_name_and_drops_overwrite_permission() {
        let text = nene_ledger_core::text_format::TextFormat::new(
            nene_ledger_core::text_encoding::TextEncoding::Utf8,
            nene_ledger_core::dialect::Dialect::rfc4180(),
        );
        let format = ExportFormat::starting(text, None)
            .with_counts(Some((12_345, 2)))
            .turned(crate::export_aspect::ExportAspect::Rows, true);
        assert!(
            format
                .describe_in(Language::English)
                .starts_with("2 / 12,345")
        );
        let mut menu = CommandPalette::open_export_to(String::from("previous.csv"), format);
        menu.ask_overwrite();
        menu.handle(Intent::SelectAll, 0);
        assert!(menu.whole_selected());
        menu.insert_text("output.csv");
        assert_eq!(menu.query(), "output.csv");
        assert_eq!(
            menu.handle(Intent::Confirm, 0),
            PaletteOutcome::SaveAs {
                overwrite: false,
                export: Some(format)
            }
        );
    }

    #[test]
    fn the_export_target_stage_keeps_the_format() {
        let tab = ExportFormat::starting(
            nene_ledger_core::text_format::TextFormat::new(
                nene_ledger_core::text_encoding::TextEncoding::Utf8,
                nene_ledger_core::dialect::Dialect::rfc4180(),
            ),
            None,
        )
        .turned(crate::export_aspect::ExportAspect::Delimiter, true);
        let mut target = CommandPalette::open_export_to(String::from("/tmp/a.tsv"), tab);
        target.ask_overwrite();
        assert_eq!(
            target.handle(Intent::Confirm, 0),
            PaletteOutcome::SaveAs {
                overwrite: true,
                export: Some(tab),
            }
        );
        target.handle(Intent::Type('x'), 0);
        assert_eq!(
            target.handle(Intent::Confirm, 0),
            PaletteOutcome::SaveAs {
                overwrite: false,
                export: Some(tab),
            }
        );
    }

    /// 名前を付けて保存の欄は、既にあるファイルなら一度尋ね、もう一度 Enter を受けるまで上書きの結果を出さない。
    /// 道筋を打ち直せば尋ねるのをやめる（ADR 0028 の決定 5・強制の 3 つ目）。
    #[test]
    fn saving_as_needs_a_second_enter_to_overwrite() {
        let mut palette = CommandPalette::open_save_as(String::from("/tmp/"));
        assert_eq!(palette.query(), "/tmp/");
        for character in "a.csv".chars() {
            palette.handle(Intent::Type(character), 0);
        }
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::SaveAs {
                overwrite: false,
                export: None,
            }
        );
        // 合成ルートがファイルを見つけて尋ねる。
        palette.ask_overwrite();
        assert_eq!(
            palette.mode(),
            PaletteMode::SaveAs {
                overwrite: true,
                export: None,
            }
        );
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::SaveAs {
                overwrite: true,
                export: None,
            }
        );
        // 打ち直すと、もう一度確かめる。
        palette.handle(Intent::Erase, 0);
        assert_eq!(
            palette.mode(),
            PaletteMode::SaveAs {
                overwrite: false,
                export: None,
            }
        );
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::SaveAs {
                overwrite: false,
                export: None,
            }
        );
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
    }

    /// 空の欄では何もしない。ほかの段で尋ねる印は付かない。
    #[test]
    fn saving_as_ignores_an_empty_path_and_other_modes_never_ask() {
        let mut empty = CommandPalette::open_save_as(String::from("  "));
        assert_eq!(empty.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        let mut commands = CommandPalette::open();
        commands.ask_overwrite();
        assert_eq!(commands.mode(), PaletteMode::Commands);
    }

    /// 表の印に使う問いは、探す段と置換の段で打った文字と今の条件。空の問いとほかの段は無い（GitHub Issue #189）。
    #[test]
    fn only_the_find_and_replace_steps_mark_the_table() {
        let options = FindOptions::standard().toggled_case();
        assert_eq!(
            CommandPalette::open_find("tok", options).found(),
            Some(FindQuery::new("tok", options))
        );
        assert_eq!(
            CommandPalette::open_replace("tok", "x", options).found(),
            Some(FindQuery::new("tok", options))
        );
        assert_eq!(CommandPalette::open_find("", options).found(), None);
        assert_eq!(CommandPalette::open().found(), None);
        assert_eq!(CommandPalette::open_go_to().found(), None);
    }

    /// パレットの欄では Ctrl+Enter も Enter と同じ（表の一括の入力・EDIT-02 は表の上だけ・GitHub Issue #203）。
    #[test]
    fn ctrl_enter_confirms_in_the_palette_like_enter() {
        let mut by_enter = CommandPalette::open_go_to();
        let mut by_ctrl_enter = CommandPalette::open_go_to();
        for palette in [&mut by_enter, &mut by_ctrl_enter] {
            palette.handle(Intent::Type('3'), 0);
        }
        assert_eq!(
            by_ctrl_enter.handle(Intent::FillSelection, 0),
            by_enter.handle(Intent::Confirm, 0)
        );
    }

    /// 配色の段で貼った文字列は、合う配色を試す（`Preview`）。上書きを尋ねている欄に貼れば尋ねるのをやめる。
    #[test]
    fn pasting_previews_a_theme_and_stops_asking_to_overwrite() {
        let mut themes = choosing_a_theme();
        assert!(matches!(
            themes.insert_text("light"),
            PaletteOutcome::Preview(_)
        ));
        let mut asking = asking_to_overwrite();
        asking.insert_text("x");
        assert_eq!(
            asking.mode(),
            PaletteMode::SaveAs {
                overwrite: false,
                export: None,
            }
        );
    }

    /// 名前を付けて保存の段で、上書きを尋ねている欄（打てば尋ねるのをやめる）。
    fn asking_to_overwrite() -> CommandPalette {
        let mut palette = CommandPalette::open_save_as(String::from("/tmp/a.csv"));
        palette.ask_overwrite();
        palette
    }

    /// 配色を選ぶ段（打つと候補を試す `Preview` を返す）。
    fn choosing_a_theme() -> CommandPalette {
        let mut palette = CommandPalette::open();
        typed(&mut palette, "theme");
        palette.handle(Intent::Confirm, 5);
        palette
    }

    /// `start` から `text` を 1 字ずつ打った欄と、最後の答え（制御文字は打たない）。
    fn typed_one_by_one(start: &CommandPalette, text: &str) -> (CommandPalette, PaletteOutcome) {
        let mut typed = start.clone();
        let mut last = PaletteOutcome::Stay;
        for character in text.chars().filter(|character| !character.is_control()) {
            last = typed.handle(Intent::Type(character), 0);
        }
        (typed, last)
    }

    /// 貼った文字列を一度に足すと、1 字ずつ打ったときと同じ欄・同じ答えになる（制御文字は打たない・GitHub Issue #207）。
    #[test]
    fn inserting_text_at_once_equals_typing_it() {
        let options = FindOptions::standard();
        let starts = [
            CommandPalette::open(),
            CommandPalette::open_go_to(),
            CommandPalette::open_find("a", options),
            CommandPalette::open_replace("", "", options),
            CommandPalette::open_replace("a", "b", options),
            CommandPalette::open_save_as(String::from("/tmp/")),
            asking_to_overwrite(),
            choosing_a_theme(),
        ];
        for text in ["", "hozon", "12,3", "東京\tx\r\ny", "about", "da", "light"] {
            for start in &starts {
                let (typed, last) = typed_one_by_one(start, text);
                let mut inserted = start.clone();
                let outcome = inserted.insert_text(text);
                assert_eq!(inserted, typed, "{text:?} {:?}", start.mode());
                assert_eq!(outcome, last, "{text:?} {:?}", start.mode());
            }
        }
    }

    #[test]
    fn structure_problem_list_updates_then_selects_a_kind() {
        use crate::structure_check::StructureCheck;
        use crate::structure_counts::StructureCounts;
        use nene_ledger_core::structure_problem::StructureProblem;
        let mut palette = CommandPalette::open();
        typed(&mut palette, "problems");
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::OpenProblems
        );
        palette.enter_problems(StructureCheck::Counting);
        assert!(palette.items().is_empty());
        assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        let mut counts = StructureCounts::empty();
        counts.add(StructureProblem::Columns);
        counts.add(StructureProblem::InvalidEncoding);
        palette.refresh_problems(StructureCheck::Counted(counts));
        assert_eq!(
            palette.items(),
            [
                PaletteItem::Problem(StructureProblem::Columns, 1),
                PaletteItem::Problem(StructureProblem::InvalidEncoding, 1)
            ]
        );
        palette.handle(down(), 0);
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Problem(StructureProblem::InvalidEncoding)
        );
        palette.refresh_problems(StructureCheck::Edited);
        assert!(palette.items().is_empty());
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
    }
    #[test]
    fn encoding_page_controls_are_visible_before_issues_but_do_not_take_initial_selection() {
        let target = crate::encoding_target::EncodingTarget::new(
            crate::write_kind::WriteKind::Save,
            nene_ledger_core::text_encoding::TextEncoding::ShiftJis,
        );
        let mut palette = CommandPalette::open();
        palette.enter_encoding(crate::encoding_listing::EncodingListing::new(
            target,
            (1, 1),
        ));
        let mut collector = crate::encoding_page_collector::EncodingPageCollector::new(
            crate::encoding_page_request::EncodingPageRequest::First,
        );
        for row in 0..257 {
            collector.add(crate::encoding_issue::EncodingIssue::new(
                (row, 0),
                crate::encoding_issue_kind::EncodingIssueKind::Unrepresentable('😀'),
            ));
        }
        palette.complete_encoding_page((1, 1), Ok(collector.finish()));
        assert_eq!(
            palette.items()[0],
            PaletteItem::EncodingPage(crate::encoding_page_request::EncodingPageRequest::After((
                99, 0
            )))
        );
        assert_eq!(palette.selected(), 2);
        assert!(matches!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::EncodingIssue(_)
        ));
        palette.selected = 5;
        palette.complete_encoding_page((0, 1), Err(String::from("old")));
        assert_eq!(palette.selected(), 5);
    }

    #[test]
    fn encoding_candidate_copy_is_reference_only_and_stale_pages_cannot_copy() {
        use crate::encoding_candidate::EncodingCandidate;
        use crate::encoding_issue::EncodingIssue;
        use crate::encoding_issue_kind::EncodingIssueKind;
        let mut palette = CommandPalette::open();
        palette.enter_encoding(crate::encoding_listing::EncodingListing::new(
            crate::encoding_target::EncodingTarget::new(
                crate::write_kind::WriteKind::Save,
                nene_ledger_core::text_encoding::TextEncoding::ShiftJis,
            ),
            (1, 1),
        ));
        let mut collector = crate::encoding_page_collector::EncodingPageCollector::new(
            crate::encoding_page_request::EncodingPageRequest::First,
        );
        collector.add(EncodingIssue::new(
            (0, 1),
            EncodingIssueKind::Roundtrip('¥'),
        ));
        let page = collector
            .finish()
            .with_candidates(|_issue| Some(EncodingCandidate::Readback('\\')));
        let issue = page.issues()[0];
        palette.complete_encoding_page((1, 1), Ok(page));
        let before = palette.clone();
        assert_eq!(palette.copy_encoding_candidate().unwrap().as_str(), "\\");
        assert_eq!(palette.items(), before.items());
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::EncodingIssue(issue)
        );
        palette.begin_encoding_page((1, 2));
        assert!(palette.copy_encoding_candidate().is_none());
        palette.complete_encoding_page((1, 2), Err(String::from("changed")));
        assert!(palette.copy_encoding_candidate().is_none());
    }

    #[test]
    fn encoding_palette_opens_from_warning_without_authorizing_a_write() {
        let mut palette = CommandPalette::open_roundtrip_warning(
            Language::Japanese,
            2,
            crate::write_kind::WriteKind::Save,
            nene_ledger_core::text_encoding::TextEncoding::ShiftJis,
        );
        palette.selected = 2;
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::InspectEncoding
        );
        let target = crate::encoding_target::EncodingTarget::new(
            crate::write_kind::WriteKind::Save,
            nene_ledger_core::text_encoding::TextEncoding::ShiftJis,
        );
        palette.enter_encoding(crate::encoding_listing::EncodingListing::new(
            target,
            (1, 1),
        ));
        palette.insert_text("do not filter");
        assert!(palette.query().is_empty());
        assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        let mut collector = crate::encoding_page_collector::EncodingPageCollector::new(
            crate::encoding_page_request::EncodingPageRequest::First,
        );
        let issue = crate::encoding_issue::EncodingIssue::new(
            (0, 1),
            crate::encoding_issue_kind::EncodingIssueKind::Unrepresentable('😀'),
        );
        collector.add(issue);
        palette
            .encoding_mut()
            .unwrap()
            .complete((1, 1), Ok(collector.finish()));
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::EncodingIssue(issue)
        );
        palette.encoding_location(issue, true);
        assert!(palette.field_text().contains("見出し 1 行・2 列"));
        palette.begin_encoding_page((1, 2));
        assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
    }

    #[test]
    fn roundtrip_warning_names_the_actual_target_encoding_and_operation() {
        use crate::write_kind::WriteKind;
        use nene_ledger_core::text_encoding::TextEncoding;
        for (kind, action) in [(WriteKind::Save, "保存"), (WriteKind::Export, "書き出し")] {
            for encoding in [TextEncoding::ShiftJis, TextEncoding::EucJp] {
                let mut palette =
                    CommandPalette::open_roundtrip_warning(Language::Japanese, 1, kind, encoding);
                assert!(
                    palette
                        .field_text()
                        .starts_with(crate::status_line::encoding_name(encoding))
                );
                assert!(palette.field_text().contains(action));
                let before = String::from(palette.field_text());
                palette.insert_text("change");
                assert_eq!(palette.field_text(), before);
                assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Close);
            }
        }
    }

    #[test]
    fn roundtrip_warning_defaults_to_cancel_and_requires_selecting_continue() {
        let mut palette = CommandPalette::open_roundtrip_warning(
            Language::Japanese,
            7,
            crate::write_kind::WriteKind::Export,
            nene_ledger_core::text_encoding::TextEncoding::ShiftJis,
        );
        assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Close);
        palette.handle(
            Intent::Move {
                step: CursorStep::Down,
                mode: crate::selection_mode::SelectionMode::Collapse,
            },
            0,
        );
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::ContinueWriting
        );
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
        palette.insert_text("anything");
        assert!(palette.query().is_empty());
        assert_eq!(
            palette.mode(),
            PaletteMode::RoundtripWarning {
                cells: 7,
                kind: crate::write_kind::WriteKind::Export
            }
        );
    }

    /// 「language」と打って決めると、表示言語の段を開く合図が返る（ADR 0011 の決定 3・5・GitHub Issue #784）。
    #[test]
    fn choosing_the_language_command_asks_to_open_the_list() {
        let mut palette = CommandPalette::open();
        for letter in "language".chars() {
            palette.handle(Intent::Type(letter), 0);
        }
        assert_eq!(
            palette.items().first(),
            Some(&PaletteItem::Command(CommandId::ChooseLanguage))
        );
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::OpenLanguages
        );
    }

    /// 表示言語の段では、選んだ行をその場で試し、Enter で決め、Esc で開いたときの希望に戻す（GitHub Issue #784）。
    #[test]
    fn the_language_list_tries_the_selected_row() {
        let mut palette = CommandPalette::open();
        // 今の希望は「OS に従う」（位置 0）。
        palette.enter_languages(0);
        assert_eq!(palette.mode(), PaletteMode::Languages { original: 0 });
        assert_eq!(palette.query(), "");
        assert_eq!(
            palette.items(),
            (0..7).map(PaletteItem::Language).collect::<Vec<_>>()
        );
        assert_eq!(
            palette.handle(down(), 0),
            PaletteOutcome::PreviewLanguage(1)
        );
        assert_eq!(
            palette.handle(down(), 0),
            PaletteOutcome::PreviewLanguage(2)
        );
        assert_eq!(
            palette.clone().handle(Intent::Confirm, 0),
            PaletteOutcome::CommitLanguage(2)
        );
        assert_eq!(
            palette.clone().handle(Intent::Cancel, 0),
            PaletteOutcome::RevertLanguage(0)
        );
    }

    /// 表示言語の段は、言語の語か自分の名前で絞れる（GitHub Issue #784）。
    #[test]
    fn the_language_list_filters_by_tag_or_native_name() {
        let mut palette = CommandPalette::open();
        palette.enter_languages(0);
        for letter in "zh".chars() {
            palette.handle(Intent::Type(letter), 0);
        }
        assert_eq!(
            palette.items(),
            [PaletteItem::Language(3), PaletteItem::Language(4)]
        );
        assert_eq!(palette.click(1, 0), PaletteOutcome::CommitLanguage(4));
        assert_eq!(
            palette_search::languages("한국"),
            [PaletteItem::Language(5)]
        );
        assert_eq!(
            palette_search::languages("system"),
            [PaletteItem::Language(0)]
        );
    }

    /// 最初の画面の分類の行の番目。
    fn section_row(palette: &CommandPalette, section: PaletteHeading) -> usize {
        palette
            .items()
            .iter()
            .position(|item| *item == PaletteItem::Section(section))
            .unwrap()
    }

    /// ↓ で分類 `section` の行まで動き、Enter で入る。動いた先の番目を返す。
    fn enter_by_keys(palette: &mut CommandPalette, section: PaletteHeading) -> usize {
        let row = section_row(palette, section);
        while palette.selected() < row {
            palette.handle(down(), 0);
        }
        assert_eq!(palette.selected(), row);
        assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        row
    }

    /// 分類の行を選ぶと、その分類の段（「戻る」・分類の名前・操作）へ進み、最初の操作を選ぶ。「戻る」・Esc・空の欄の
    /// Backspace のどれでも最初の画面へ戻り、入っていた分類の行を選んだまま。最初の画面の Esc は閉じる（GitHub Issue #1448）。
    #[test]
    fn a_section_opens_and_three_ways_lead_back_to_it() {
        let backs: [fn(&mut CommandPalette) -> PaletteOutcome; 3] = [
            |palette| palette.click(0, 0),
            |palette| palette.handle(Intent::Cancel, 0),
            |palette| palette.handle(Intent::Erase, 0),
        ];
        let cases = backs
            .into_iter()
            .enumerate()
            .flat_map(|(way, back)| PaletteHeading::SECTIONS.map(|section| (way, back, section)));
        for (way, back, section) in cases {
            let mut palette = CommandPalette::open_with_recent(&[CommandId::Copy]);
            let first_screen = palette.items();
            let row = enter_by_keys(&mut palette, section);
            assert_eq!(palette.section(), Some(section));
            assert_eq!(palette.items(), palette_search::section_items(section));
            assert_eq!(palette.selected(), SECTION_FIRST);
            assert_eq!(back(&mut palette), PaletteOutcome::Stay, "{way}");
            assert_eq!(palette.section(), None, "{way} {section:?}");
            assert_eq!(palette.items(), first_screen);
            assert_eq!(palette.selected(), row, "{way} {section:?}");
        }
    }

    /// 最初の画面の Esc は今までどおり閉じる。押した分類の行でも進み、「戻る」の行を押せば戻る（GitHub Issue #1448）。
    #[test]
    fn a_section_row_and_the_back_row_answer_clicks() {
        let mut palette = CommandPalette::open();
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
        // 押した分類の行でも進み、「戻る」の行を押せば戻る。
        let row = section_row(&palette, PaletteHeading::Edit);
        assert_eq!(palette.click(row, 0), PaletteOutcome::Stay);
        assert_eq!(palette.section(), Some(PaletteHeading::Edit));
        assert_eq!(palette.click(0, 0), PaletteOutcome::Stay);
        assert_eq!(palette.selected(), row);
    }

    /// 分類の段で打てば、最初の画面で打ったときと同じ全部の操作から探す（結果も順も同じ）。欄を空にすれば、同じ分類の段へ
    /// 戻り、最初の操作を選ぶ（GitHub Issue #1448）。
    #[test]
    fn typing_in_a_section_searches_every_command() {
        for query in [
            "hozon",
            "行 消す",
            "split side",
            "theme",
            ":sort",
            "重複",
            "xyz",
        ] {
            let mut first = CommandPalette::open();
            typed(&mut first, query);
            let mut inside = CommandPalette::open();
            inside.click(section_row(&inside, PaletteHeading::Help), 0);
            typed(&mut inside, query);
            assert_eq!(inside.items(), first.items(), "{query}");
            assert_eq!(inside.selected(), first.selected(), "{query}");
            for _ in query.chars() {
                inside.handle(Intent::Erase, 0);
            }
            assert_eq!(inside.section(), Some(PaletteHeading::Help), "{query}");
            assert_eq!(
                inside.items(),
                palette_search::section_items(PaletteHeading::Help)
            );
            assert_eq!(inside.selected(), SECTION_FIRST);
        }
        // 分類の段から選んだ操作は、ほかの段と同じに決まる。
        let mut palette = CommandPalette::open();
        palette.click(section_row(&palette, PaletteHeading::Find), 0);
        assert_eq!(
            palette.handle(Intent::Confirm, 0),
            PaletteOutcome::Run(Intent::OpenFind { replace: false })
        );
    }
}
