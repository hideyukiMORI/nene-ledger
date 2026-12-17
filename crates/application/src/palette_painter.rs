//! コマンドパレットを描画命令に変える（Issue #41・デザインの相談の結果）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nene_ledger_core::color::Color;
use nene_ledger_core::dialect_candidate::DialectCandidate;
use nene_ledger_core::display_width::display_columns;
use nene_ledger_core::draw_command::DrawCommand;
use nene_ledger_core::find_options::FindOptions;
use nene_ledger_core::find_query::FindQuery;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::language::Language;
use nene_ledger_core::language_choice::LanguageChoice;
use nene_ledger_core::palette::Palette;
use nene_ledger_core::palette_aspect_word::PaletteAspectWord;
use nene_ledger_core::palette_field_word::PaletteFieldWord;
use nene_ledger_core::palette_find_word::PaletteFindWord;
use nene_ledger_core::palette_hint_word::PaletteHintWord;
use nene_ledger_core::palette_reading_word::PaletteReadingWord;
use nene_ledger_core::palette_row_word::PaletteRowWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::pixel_size::PixelSize;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::text_role::TextRole;
use nene_ledger_core::theme_catalog::{COUNT, at};
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::command_id::CommandId;
use crate::command_palette::CommandPalette;
use crate::detail_pane::DetailPane;
use crate::export_aspect::ExportAspect;
use crate::export_format::ExportFormat;
use crate::export_line::ExportLine;
use crate::find_toggle::FindToggle;
use crate::go_to_target::GoToTarget;
/// 候補の行のスクロールバーの幅・行との隙間・つまみの最小の長さ（論理 px・パレットの余白 12 の中に収める）。
const SCROLLBAR: u32 = 4;
const SCROLLBAR_GAP: u32 = 4;
const SCROLLBAR_MIN: u32 = 12;

/// 操作の行の右の字：キー（最近使った操作は見出しで分かるので印を付けない・GitHub Issue #420）。
fn command_aside(command: CommandId) -> String {
    String::from(command.keys().unwrap_or(""))
}

#[cfg(test)]
use crate::guide_note::GuideNote;
use crate::note_tone::NoteTone;
use crate::palette_heading::PaletteHeading;
use crate::palette_item::PaletteItem;
use crate::palette_layout::{CHIP_MARK_COLUMNS, CHIP_PAD, FIND_CHIPS, PaletteLayout, chip_name};
use crate::palette_mode::PaletteMode;
use crate::palette_search::{self, key_list, planned_feature};
use crate::reading_aspect::ReadingAspect;
use crate::reading_choice::ReadingChoice;
use crate::status_line::group_digits;

/// 選んでいる候補の左の帯の太さ（詳細ペインの帯と同じ）。
const BAR: u32 = 3;
/// 候補の文字の左の空き（帯の後ろ）。
const TEXT_INSET: u32 = 12;
/// 上辺の強調の線の太さ（影の代わり）。
const ACCENT: u32 = 2;
/// 配色の見本の 1 辺と間。
/// 書き出しの段の、値の列の左（名前の左からの画素・面の名前「文字コード」より広く取る）。
const EXPORT_VALUE: u32 = 112;
const SWATCH: u32 = 12;
const SWATCH_GAP: u32 = 2;

/// コマンドパレットの描画命令を、描く順に積む。色はパレットを開いたときの配色に固定する（配色を試しても動かない）。
pub(crate) struct PalettePainter<'state> {
    measure: crate::session::TextMeasure<'state>,
    palette: &'state CommandPalette,
    layout: PaletteLayout,
    metrics: GlyphMetrics,
    colors: Palette,
    note: Option<&'state str>,
    tone: NoteTone,
    lines: &'state [(String, bool)],
    input_area: Option<PixelRect>,
    commands: Vec<DrawCommand>,
}

impl<'state> PalettePainter<'state> {
    pub(crate) fn new(
        palette: &'state CommandPalette,
        view: crate::window_view::WindowView,
        colors: Palette,
        measure: crate::session::TextMeasure<'state>,
    ) -> Self {
        Self {
            measure,
            palette,
            layout: PaletteLayout::new(view, palette),
            metrics: view.metrics(),
            colors,
            note: None,
            tone: NoteTone::Prompt,
            lines: &[],
            input_area: None,
            commands: Vec::new(),
        }
    }

    /// 置換の段の 1 行目のキーの案内の代わりに出す、全部の置換の短い 1 行（件数と確かめ・GitHub Issue #189）。
    pub(crate) fn with_note(self, note: Option<&'state str>) -> Self {
        Self { note, ..self }
    }

    /// 知らせの種類（色・GitHub Issue #305）。
    pub(crate) fn with_tone(self, tone: NoteTone) -> Self {
        Self { tone, ..self }
    }

    /// 知らせの種類の色：確かめは強調、済んだは緑、注意は赤。
    /// 表示言語での、パレットの語 `word` の文言。
    const fn word(&self, word: PaletteWord) -> &'static str {
        wording::text(self.palette.language(), Word::Palette(word))
    }

    /// 表示言語での、パレットの語 `word` の型紙の穴を `arguments` で埋めた文。
    fn filled(&self, word: PaletteWord, arguments: &[&str]) -> String {
        wording::fill(self.palette.language(), Word::Palette(word), arguments)
    }

    fn tone_color(&self, tone: NoteTone) -> Color {
        match tone {
            NoteTone::Prompt => self.colors.cursor(),
            NoteTone::Done => self.colors.success(),
            NoteTone::Problem => self.colors.danger(),
        }
    }

    /// 置換の段の条件の札の代わりに出す、全部の置換の内訳の行（注意は `true`・GitHub Issue #289）。
    pub(crate) fn with_lines(self, lines: &'state [(String, bool)]) -> Self {
        Self { lines, ..self }
    }

    /// 面・検索欄・試しの案内・候補の行の命令。`detail` は詳細ペインの開閉（開閉の操作の名前が変わる）。
    pub(crate) fn paint(mut self, detail: DetailPane) -> Vec<DrawCommand> {
        self.frame();
        self.field();
        self.hint();
        let items = self.palette.items();
        if items.is_empty() {
            self.no_match();
        }
        for slot in 0..self.layout.visible() {
            let index = self.layout.item_index(slot);
            if let Some(&item) = items.get(index) {
                self.row(slot, item, detail);
            }
        }
        self.scrollbar(items.len());
        self.commands
    }

    /// 候補が見せている数より多ければ、候補の行の右の余白に細いスクロールバー（下にまだ続くことと、今どこかを見せる・
    /// 専門家ペルソナと文献の相談・GitHub Issue #424）。押せない（↑↓・PageUp/Down・ホイールで動く）。
    fn scrollbar(&mut self, total: usize) {
        let visible = self.layout.visible();
        if total <= visible || visible == 0 {
            return;
        }
        let top_row = self.layout.row(0);
        let bottom_row = self.layout.row(visible.saturating_sub(1));
        let track_top = top_row.origin().y();
        let track_height = bottom_row
            .origin()
            .y()
            .saturating_add(bottom_row.size().height())
            .saturating_sub(track_top);
        let part = |count: usize| {
            u32::try_from(
                u64::from(track_height)
                    .saturating_mul(u64::try_from(count).unwrap_or(u64::MAX))
                    .checked_div(u64::try_from(total).unwrap_or(u64::MAX))
                    .unwrap_or(0),
            )
            .unwrap_or(track_height)
        };
        let width = self.px(SCROLLBAR);
        let left = top_row
            .origin()
            .x()
            .saturating_add(top_row.size().width())
            .saturating_add(self.px(SCROLLBAR_GAP));
        self.fill(
            PixelRect::new(
                PixelPoint::new(left, track_top),
                PixelSize::new(width, track_height),
            ),
            self.colors.grid(),
        );
        let thumb_height = part(visible).max(self.px(SCROLLBAR_MIN)).min(track_height);
        let thumb_top = track_top.saturating_add(part(self.layout.first())).min(
            track_top
                .saturating_add(track_height)
                .saturating_sub(thumb_height),
        );
        self.fill(
            PixelRect::new(
                PixelPoint::new(left, thumb_top),
                PixelSize::new(width, thumb_height),
            ),
            self.colors.gutter_text(),
        );
    }

    /// 表から浮かせる外側の空き（背景）・縁（窓の縁）・面・上辺の強調の線。下の表は暗くしない。
    fn frame(&mut self) {
        let panel = self.layout.panel();
        self.fill(grown(panel, self.px(2)), self.colors.background());
        self.fill(grown(panel, self.px(1)), self.colors.border());
        self.fill(panel, self.colors.gutter());
        let top = PixelRect::new(
            panel.origin(),
            PixelSize::new(panel.size().width(), self.px(ACCENT)),
        );
        self.fill(top, self.colors.cursor());
    }

    /// 検索欄。背景で塗り、下辺は強調の色。打った字の後ろに入力の印。空なら案内文。右端に該当と全部の数。
    /// 置換の段は欄を 2 つ縦に並べ、左に名札（「探す」「置換後」）を付け、打っている欄だけ下辺を強調の色にして入力の印を
    /// 置く（GitHub Issue #287）。全部選んだ探す欄は、字の後ろを選択の色で塗る。
    fn field_prompt(&self, mode: PaletteMode) -> &'static str {
        if let Some(prompt) = self.palette.practice_prompt() {
            return prompt;
        }
        if let Some(prompt) = self.palette.column_prompt() {
            prompt
        } else {
            placeholder(self.palette.language(), mode)
        }
    }

    pub(crate) fn input_area(mut self) -> Option<PixelRect> {
        self.field();
        self.input_area
    }

    fn field(&mut self) {
        if self.palette.practice_done() {
            let field = self.layout.field();
            self.field_background(field, false);
            let left = field.origin().x().saturating_add(self.px(TEXT_INSET));
            self.text_at(
                from_left(field, left),
                format!("✓   {}", self.field_prompt(self.palette.mode())),
                self.colors.success(),
            );
            return;
        }
        let mode = self.palette.mode();
        let Some(second) = self.layout.second() else {
            let query = self.palette.field_text();
            self.input(
                self.layout.field(),
                (None, query, self.field_prompt(mode)),
                (
                    mode != PaletteMode::EncodingIssues,
                    self.palette.whole_selected(),
                ),
            );
            self.field_count();
            return;
        };
        let with = mode == (PaletteMode::Replace { with: true });
        let label = Some(self.label_width());
        self.input(
            self.layout.field(),
            (
                label.map(|width| {
                    (
                        self.word(PaletteWord::Find(PaletteFindWord::FindLabel)),
                        width,
                    )
                }),
                self.palette.query(),
                self.word(PaletteWord::Find(PaletteFindWord::FindText)),
            ),
            (!with, self.palette.whole_selected()),
        );
        self.input(
            second,
            (
                label.map(|width| {
                    (
                        self.word(PaletteWord::Find(PaletteFindWord::ReplaceLabel)),
                        width,
                    )
                }),
                self.palette.replacement(),
                self.word(PaletteWord::Find(PaletteFindWord::ReplaceText)),
            ),
            (with, false),
        );
    }

    /// 名札の列の幅（長いほうの名札と、字との空き）。
    fn label_width(&self) -> u32 {
        self.width_of(self.word(PaletteWord::Find(PaletteFindWord::ReplaceLabel)))
            .max(self.width_of(self.word(PaletteWord::Find(PaletteFindWord::FindLabel))))
            .saturating_add(self.px(TEXT_INSET).saturating_mul(2))
    }

    fn field_background(&mut self, field: PixelRect, active: bool) {
        self.fill(field, self.colors.background());
        let line_top = bottom(field).saturating_sub(self.px(1));
        self.fill(
            PixelRect::new(
                PixelPoint::new(field.origin().x(), line_top),
                PixelSize::new(field.size().width(), self.px(1)),
            ),
            if active {
                self.colors.cursor()
            } else {
                self.colors.border()
            },
        );
    }

    /// 入力の欄 1 つ。`label` は名札とその列の幅、`text` は中身、`hint` は空のときの案内。`active` なら下辺を強調の色に
    /// して入力の印を置き、そうでなければ下辺は縁の色。`selected` なら字の後ろを選択の色で塗る。
    fn input(
        &mut self,
        field: PixelRect,
        (label, text, hint): (Option<(&str, u32)>, &str, &str),
        (active, selected): (bool, bool),
    ) {
        self.field_background(field, active);
        let left = self.label(field, label, active);
        let room = field
            .size()
            .width()
            .saturating_sub(left.saturating_sub(field.origin().x()))
            .saturating_sub(self.px(TEXT_INSET))
            .saturating_sub(self.px(2));
        let width = |part: &str| self.width_of(part);
        let preedit = self.palette.preedit().filter(|_| active);
        let (shown, advance, underline) = Self::input_text((text, selected), preedit, room, &width);
        let line_height = self.metrics.line_height();
        let caret_top = field
            .origin()
            .y()
            .saturating_add(field.size().height().saturating_sub(line_height) / 2);
        if let Some((start, end)) = underline {
            let point = PixelPoint::new(
                left.saturating_add(start),
                caret_top.saturating_add(line_height),
            );
            self.fill(
                PixelRect::new(point, PixelSize::new(end.saturating_sub(start), self.px(1))),
                self.colors.cursor(),
            );
        } else if selected && !text.is_empty() {
            self.fill(
                PixelRect::new(
                    PixelPoint::new(left, caret_top),
                    PixelSize::new(advance, line_height),
                ),
                self.colors.selection(),
            );
        }
        if shown.is_empty() {
            self.text_at(
                from_left(field, left),
                String::from(hint),
                self.colors.gutter_text(),
            );
        } else {
            self.text_at(from_left(field, left), shown, self.colors.text());
        }
        if active {
            let x = left.saturating_add(advance);
            self.draw_ghost(field, x, room.saturating_sub(advance));
            self.input_area = Some(PixelRect::new(
                PixelPoint::new(x, field.origin().y()),
                PixelSize::new(self.px(2), field.size().height()),
            ));
            self.fill(
                PixelRect::new(
                    PixelPoint::new(x, caret_top),
                    PixelSize::new(self.px(2), line_height),
                ),
                self.colors.cursor(),
            );
        }
    }

    /// 収まる候補だけをカーソルの右に描き、入力の送りと IME の位置には含めない。
    fn draw_ghost(&mut self, field: PixelRect, x: u32, remaining: u32) {
        let Some(suffix) = self.palette.formula_ghost() else {
            return;
        };
        if self.width_of(suffix) <= remaining {
            self.text_at(
                from_left(field, x.saturating_add(self.px(2))),
                String::from(suffix),
                self.colors.gutter_text(),
            );
        }
    }

    /// 確定前の文字とカーソルはセルと同じ `TextEdit` で組む。省略した後の表示文字列で送りを測る。
    fn input_text(
        (text, selected): (&str, bool),
        preedit: Option<&nene_ledger_core::preedit::Preedit>,
        room: u32,
        width: &dyn Fn(&str) -> u32,
    ) -> (String, u32, Option<(u32, u32)>) {
        let Some(part) = preedit else {
            let (shown, advance) = Self::tail_within(text, room, width);
            return (shown, advance, None);
        };
        let edit = nene_ledger_core::text_edit::TextEdit::showing(if selected { "" } else { text });
        let (display, caret) = edit.with_preedit(Some(part.clone())).display();
        let (shown, end) = Self::tail_within(&display, room, width);
        let (base, last) = caret
            .underline()
            .unwrap_or((caret.cursor(), caret.cursor()));
        let position = |index: usize| {
            let after = last.saturating_sub(index);
            if after == 0 {
                return end;
            }
            let at = shown
                .char_indices()
                .rev()
                .nth(after.saturating_sub(1))
                .map_or(0, |(at, _)| at);
            width(shown.get(..at).unwrap_or("")).min(end)
        };
        let start = position(base);
        let advance = position(caret.cursor());
        (shown, advance, Some((start, end)))
    }

    /// 欄の左の名札（打っている欄は濃い字）。字を書き始める左端を返す（名札が無ければ内側の余白の後ろ）。
    fn label(&mut self, field: PixelRect, label: Option<(&str, u32)>, active: bool) -> u32 {
        let inset = field.origin().x().saturating_add(self.px(TEXT_INSET));
        let Some((name, width)) = label else {
            return inset;
        };
        let color = if active {
            self.colors.text()
        } else {
            self.colors.gutter_text()
        };
        self.text_at(from_left(field, inset), String::from(name), color);
        field.origin().x().saturating_add(width)
    }

    /// 段の候補の全部の数（検索欄の右端の「該当 / 全部」）。飛ぶ先の段は数を出さない。
    fn field_count(&mut self) {
        if self.palette.querying() || self.palette.choosing_column_query() {
            return;
        }
        let Some(total) = self.total() else {
            return;
        };
        // 何も打っていなければ、最初の画面は全部の操作の数、分類の段はその分類の操作の数だけ（GitHub Issue #420・#1448）。
        let count = if self.palette.mode() == PaletteMode::Commands
            && self.palette.query().trim().is_empty()
        {
            format!(
                "{}",
                self.palette
                    .section()
                    .map_or(total, palette_search::section_size)
            )
        } else {
            format!("{} / {total}", self.palette.items().len())
        };
        self.field_right(count, self.colors.gutter_text());
    }

    fn total(&self) -> Option<usize> {
        match self.palette.mode() {
            PaletteMode::GoTo
            | PaletteMode::Find
            | PaletteMode::Replace { .. }
            | PaletteMode::EncodingIssues
            | PaletteMode::Problems { .. }
            | PaletteMode::About
            | PaletteMode::RoundtripWarning { .. }
            | PaletteMode::Export { .. }
            | PaletteMode::Columns { .. }
            | PaletteMode::VimHelp
            | PaletteMode::SaveAs { .. } => None,
            PaletteMode::Commands => Some(CommandId::ALL.len()),
            PaletteMode::Keys => Some(key_list(self.palette.language(), "").len()),
            PaletteMode::Themes { .. } => Some(COUNT),
            PaletteMode::Languages { .. } => Some(LanguageChoice::ALL.len()),
            PaletteMode::Reading { aspect, .. } => Some(aspect.options().len()),
            PaletteMode::Candidates { .. } => Some(self.palette.candidates().len()),
        }
    }

    /// 配色の段の、試しの案内（試している配色の名前と、決める・戻すのキー）。
    fn hint(&mut self) {
        let Some(hint) = self.layout.hint() else {
            return;
        };
        if self.palette.mode() == PaletteMode::EncodingIssues {
            self.encoding_hint(hint);
            return;
        }
        let text = match self.palette.items().get(self.palette.selected()) {
            Some(&PaletteItem::Theme(position)) => self.filled(
                PaletteWord::Hint(PaletteHintWord::TryTheme),
                &[at(position).name()],
            ),
            Some(&PaletteItem::Language(_)) => {
                String::from(wording::text(self.palette.language(), Word::TryHint))
            }
            Some(&PaletteItem::Reading(choice)) => self.trying(choice),
            Some(&PaletteItem::Candidate(candidate)) => {
                self.trying(ReadingChoice::dialect(candidate.dialect()))
            }
            Some(&PaletteItem::Export(ExportLine::Aspect(_))) => {
                String::from(self.word(PaletteWord::Hint(PaletteHintWord::ExportTurn)))
            }
            Some(&PaletteItem::Export(ExportLine::Write)) => {
                String::from(self.word(PaletteWord::Hint(PaletteHintWord::ExportChoose)))
            }
            // 列の分割と結合の段は、見本の行が無くても案内を出す。ほかの段では空。
            Some(
                &PaletteItem::RoundtripDecision(_)
                | &PaletteItem::Command(_)
                | &PaletteItem::Key(_)
                | &PaletteItem::InspectEncoding
                | &PaletteItem::EncodingIssue(_)
                | &PaletteItem::EncodingPage(_)
                | &PaletteItem::Problem(_, _)
                | &PaletteItem::About(_)
                | &PaletteItem::Preview(_)
                | &PaletteItem::Heading(_)
                | &PaletteItem::Section(_)
                | &PaletteItem::Back,
            )
            | None => self.columns_hint(),
        };
        // 候補の行と同じ左の余白（GitHub Issue #312・前は 12 px 左にずれていた）。
        let left = hint.origin().x().saturating_add(self.px(TEXT_INSET));
        self.text_at(from_left(hint, left), text, self.colors.gutter_text());
    }

    /// 読み方 `choice` を試している間の案内（開き直す・戻すのキーと、試している読み方の名前）。
    fn trying(&self, choice: ReadingChoice) -> String {
        self.filled(
            PaletteWord::Hint(PaletteHintWord::TryReopen),
            &[&choice.name(self.palette.language())],
        )
    }

    /// 候補が無いときの知らせ（Backspace で戻れる）。
    fn no_match(&mut self) {
        if self.palette.mode() == PaletteMode::GoTo {
            self.go_to_line();
            return;
        }
        if let PaletteMode::Find | PaletteMode::Replace { .. } = self.palette.mode() {
            self.find_line();
            return;
        }
        if let PaletteMode::SaveAs { overwrite, export } = self.palette.mode() {
            self.save_as_line(overwrite, export);
            return;
        }
        if let PaletteMode::Columns { task } = self.palette.mode() {
            self.note_line(task.empty_note(self.palette.language()));
            return;
        }
        if self.palette.mode() == PaletteMode::EncodingIssues {
            self.note_line(&self.encoding_message());
            return;
        }
        if let PaletteMode::Problems { check } = self.palette.mode() {
            self.note_line(&crate::structure_wording::check_message(
                self.palette.language(),
                check,
            ));
            return;
        }
        // まだ無いが予定のある機能の言葉なら、そう言う（Excel の言葉で探す人に・GitHub Issue #426）。
        let planned = (self.palette.mode() == PaletteMode::Commands)
            .then(|| planned_feature(self.palette.language(), self.palette.query()))
            .flatten();
        let text = planned.map_or_else(
            || {
                self.filled(
                    PaletteWord::Hint(PaletteHintWord::NoMatch),
                    &[self.palette.query(), self.kind()],
                )
            },
            |name| self.filled(PaletteWord::Hint(PaletteHintWord::Planned), &[name]),
        );
        let row = self.layout.row(0);
        let left = row.origin().x().saturating_add(self.px(TEXT_INSET));
        self.text_at(from_left(row, left), text, self.colors.gutter_text());
    }

    /// 文字コードの問題の一覧の案内（一覧が無ければ空）。
    fn encoding_message(&self) -> String {
        self.palette.encoding().map_or_else(String::new, |listing| {
            crate::encoding_wording::message(self.palette.language(), listing)
        })
    }

    /// 候補が無いときの知らせに入れる、段の候補の呼び名。
    fn kind(&self) -> &'static str {
        let row = |word| self.word(PaletteWord::Row(word));
        match self.palette.mode() {
            PaletteMode::GoTo
            | PaletteMode::Find
            | PaletteMode::Replace { .. }
            | PaletteMode::Commands
            | PaletteMode::RoundtripWarning { .. }
            | PaletteMode::Export { .. }
            | PaletteMode::Columns { .. }
            | PaletteMode::SaveAs { .. } => row(PaletteRowWord::Command),
            PaletteMode::VimHelp | PaletteMode::Keys => row(PaletteRowWord::Key),
            PaletteMode::About => row(PaletteRowWord::Line),
            PaletteMode::Problems { .. } => row(PaletteRowWord::Kind),
            PaletteMode::EncodingIssues => row(PaletteRowWord::Problem),
            PaletteMode::Themes { .. } => self.word(PaletteWord::Theme),
            PaletteMode::Languages { .. } => row(PaletteRowWord::Language),
            PaletteMode::Reading { aspect, .. } => aspect.noun(self.palette.language()),
            PaletteMode::Candidates { .. } => row(PaletteRowWord::Candidate),
        }
    }

    /// 飛ぶ先の段の 1 行。打った番号が読めれば飛ぶ先、読めなければ書き方の案内（空なら何も出さない）。
    fn go_to_line(&mut self) {
        // 表の範囲と書き方（打つ前）・範囲の外の番号（注意）は合成ルートが渡す（GitHub Issue #307）。
        if let Some(note) = self.note {
            let color = match self.tone {
                NoteTone::Problem => self.colors.danger(),
                NoteTone::Prompt | NoteTone::Done => self.colors.gutter_text(),
            };
            let row = self.layout.row(0);
            let left = row.origin().x().saturating_add(self.px(TEXT_INSET));
            self.text_at(from_left(row, left), String::from(note), color);
            return;
        }
        let query = self.palette.query();
        if query.is_empty() {
            return;
        }
        let text = GoToTarget::parse(query).map_or_else(
            || String::from(self.word(PaletteWord::Hint(PaletteHintWord::GoToHelp))),
            |target| self.go_to_text(target),
        );
        let row = self.layout.row(0);
        let left = row.origin().x().saturating_add(self.px(TEXT_INSET));
        self.text_at(from_left(row, left), text, self.colors.gutter_text());
    }

    /// 読めた飛ぶ先 `target` への案内（行だけか、行と列）。
    fn go_to_text(&self, target: GoToTarget) -> String {
        let row = group_digits(target.record().saturating_add(1));
        match target.column() {
            Some(column) => self.filled(
                PaletteWord::Hint(PaletteHintWord::GoToCell),
                &[&row, &format!("{}", column.saturating_add(1))],
            ),
            None => self.filled(PaletteWord::Hint(PaletteHintWord::GoToRow), &[&row]),
        }
    }

    /// 探す段と置換の段の案内。置換の段は 1 行目に置き換え方のキー（全部の置換の件数と確かめの間はその 1 行・ADR 0030 の
    /// 決定 6・7）。その下に条件の札（[`FIND_CHIPS`]・GitHub Issue #288）。正規表現の式が読めなければ、欄の右端に強調の色で
    /// そう出す（ADR 0031）。行の数は `palette_layout::least_rows` と同じ。
    fn find_line(&mut self) {
        let options = self.palette.find_options();
        if options.regex() && FindQuery::new(self.palette.query(), options).is_broken() {
            self.field_right(
                String::from(self.word(PaletteWord::Find(PaletteFindWord::BrokenRegex))),
                self.colors.cursor(),
            );
        }
        // 探す段の知らせ（見つからない・端から続けた）は欄の右端に、その場で（GitHub Issue #291）。列に限って探すなら、
        // 知らせが無い間は欄の右端に名札（GitHub Issue #411）。
        let scope = self.palette.scope().map(String::from);
        if self.palette.mode() == PaletteMode::Find {
            match (self.note, &scope) {
                (Some(note), _) => self.field_right(String::from(note), self.tone_color(self.tone)),
                (None, Some(scope)) => self.field_right(scope.clone(), self.colors.cursor()),
                (None, None) => {}
            }
        }
        if let PaletteMode::Replace { .. } = self.palette.mode() {
            let (text, color) = self.note.map_or_else(
                || match &scope {
                    // 列に限って置き換えるなら、案内の頭に名札を強調の色で（GitHub Issue #411）。
                    Some(scope) => (
                        self.filled(PaletteWord::Find(PaletteFindWord::ReplaceScoped), &[scope]),
                        self.colors.cursor(),
                    ),
                    None => (
                        String::from(self.word(PaletteWord::Find(PaletteFindWord::ReplaceKeys))),
                        self.colors.gutter_text(),
                    ),
                },
                |note| (String::from(note), self.tone_color(self.tone)),
            );
            let row = self.layout.row(0);
            let left = row.origin().x().saturating_add(self.px(TEXT_INSET));
            self.text_at(from_left(row, left), text, color);
        }
        // 全部の置換の件数を見せている間は、札の行に内訳を出す（札を替えれば確かめはやめる・GitHub Issue #289）。
        if !self.lines.is_empty() {
            self.breakdown();
            return;
        }
        let Some(chips) = self.layout.chips() else {
            return;
        };
        for (chip, (word, key, toggle)) in chips.into_iter().zip(FIND_CHIPS) {
            // 札の幅を決めた配置と同じ言語の名前を描く（ADR 0011）。
            let name = chip_name(self.palette.language(), word);
            self.chip(chip, (name, key), toggle_is_on(options, toggle));
        }
    }

    /// 欄の右端に、余白を空けて右に寄せた文言。
    fn field_right(&mut self, text: String, color: Color) {
        let area = self.right_area(self.layout.field(), &text, TEXT_INSET);
        self.text_at(area, text, color);
    }

    /// 全部の置換の内訳の行（2 行目から・注意は強調の色）。1 行目はキーの案内（件数と確かめ）。
    fn breakdown(&mut self) {
        let lines = self.lines;
        let room = self.layout.visible().saturating_sub(1);
        for (slot, (text, strong)) in lines.iter().enumerate().take(room) {
            let row = self.layout.row(slot.saturating_add(1));
            let left = row.origin().x().saturating_add(self.px(TEXT_INSET));
            let color = if *strong {
                self.colors.danger()
            } else {
                self.colors.text()
            };
            self.text_at(from_left(row, left), text.clone(), color);
        }
    }

    /// 条件の札 1 つ。オンは強調の色の縁と選択の色の塗りに ✓ と濃い字、オフは縁の色の枠と薄い字（色だけに頼らず印でも
    /// 見せる・GitHub Issue #288）。キーは札の右に寄せる。
    fn chip(&mut self, chip: PixelRect, (name, key): (&str, &str), on: bool) {
        let (edge, inside, ink) = if on {
            (
                self.colors.cursor(),
                self.colors.selection(),
                self.colors.text(),
            )
        } else {
            (
                self.colors.border(),
                self.colors.background(),
                self.colors.gutter_text(),
            )
        };
        self.fill(chip, edge);
        self.fill(grown_in(chip, self.px(1)), inside);
        let left = chip.origin().x().saturating_add(self.px(CHIP_PAD));
        if on {
            self.text_at(from_left(chip, left), String::from("✓"), ink);
        }
        let name_left =
            left.saturating_add(CHIP_MARK_COLUMNS.saturating_mul(self.metrics.half_width()));
        self.text_at(from_left(chip, name_left), String::from(name), ink);
        self.text_at(
            self.right_area(chip, key, CHIP_PAD),
            String::from(key),
            self.colors.gutter_text(),
        );
    }

    /// 保存先の段の 1 行。上書きを尋ねていればその問い、そうでなければ Enter で保存する（書き出す）案内（ADR 0028 の
    /// 決定 5・ADR 0036 の決定 2）。
    fn save_as_line(&mut self, overwrite: bool, export: Option<ExportFormat>) {
        let text = match (overwrite, export) {
            (true, _) => String::from(self.word(PaletteWord::Hint(PaletteHintWord::Overwrite))),
            (false, None) => String::from(self.word(PaletteWord::Hint(PaletteHintWord::SaveHere))),
            (false, Some(format)) => self.filled(
                PaletteWord::Hint(PaletteHintWord::ExportHere),
                &[&format.describe_in(self.palette.language())],
            ),
        };
        let row = self.layout.row(0);
        let left = row.origin().x().saturating_add(self.px(TEXT_INSET));
        let color = if overwrite {
            self.colors.cursor()
        } else {
            self.colors.gutter_text()
        };
        self.text_at(from_left(row, left), text, color);
    }

    /// 読み方の候補の右の字：今の読み方の印と、文字コードの注（事務の利用者が選べるように・GitHub Issue #312）。
    fn reading_aside(&self, choice: ReadingChoice) -> String {
        let current = self
            .is_current(choice)
            .then_some(self.word(PaletteWord::Reading(PaletteReadingWord::Current)));
        let note = match choice {
            ReadingChoice::Encoding(encoding) => {
                Some(encoding_note(self.palette.language(), encoding))
            }
            ReadingChoice::Delimiter(_)
            | ReadingChoice::Quoting { .. }
            | ReadingChoice::UnclosedQuote(_)
            | ReadingChoice::Header(_)
            | ReadingChoice::Dialect { .. } => None,
        };
        [current, note]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// 選んでいる行 `row` を選択の色で塗り、左に強調の色の帯を付ける（色だけに頼らない）。
    fn mark_selected(&mut self, row: PixelRect) {
        self.fill(row, self.colors.selection());
        self.fill(
            PixelRect::new(
                row.origin(),
                PixelSize::new(self.px(BAR), row.size().height()),
            ),
            self.colors.cursor(),
        );
    }

    /// 選択した候補の右に操作と全体での位置を添える。
    fn preview_aside(&self, index: usize) -> String {
        if let Some(label) = self.palette.column_aside(index) {
            return label;
        }
        let Some((position, total)) = self.palette.completion_position() else {
            return String::new();
        };
        if index != self.palette.selected() {
            return String::new();
        }
        wording::fill(
            self.palette.language(),
            Word::Palette(PaletteWord::Formula(
                nene_ledger_core::palette_formula_word::PaletteFormulaWord::Complete,
            )),
            &[&format!("{position} / {total}")],
        )
    }

    /// 列の分割の見本の `index` 番目の行。
    fn preview_text(&self, index: usize) -> String {
        self.palette
            .preview()
            .get(index)
            .cloned()
            .unwrap_or_default()
    }

    /// 候補の所の 1 行目に、補助の色で 1 行を書く。
    fn note_line(&mut self, text: &str) {
        let row = self.layout.row(0);
        let left = row.origin().x().saturating_add(self.px(TEXT_INSET));
        self.text_at(
            from_left(row, left),
            String::from(text),
            self.colors.gutter_text(),
        );
    }

    /// 問題一覧の補足は選択した1文字だけ。元の詳細ペインは覆わない。
    fn encoding_hint(&mut self, hint: PixelRect) {
        let mut lines = alloc::vec![self.columns_hint()];
        if let Some(&PaletteItem::EncodingIssue(issue)) =
            self.palette.items().get(self.palette.selected())
        {
            lines.extend(crate::encoding_wording::candidate_lines(
                self.palette.language(),
                issue,
            ));
        }
        let height = self.layout.row(0).size().height().max(1);
        let room = usize::try_from(hint.size().height() / height).unwrap_or(1);
        if lines.len() == 5 && room < 5 {
            lines.remove(3);
            if room < 4 {
                lines.remove(0);
            }
        }
        lines.truncate(room);
        let left = hint.origin().x().saturating_add(self.px(TEXT_INSET));
        for (index, text) in lines.into_iter().enumerate() {
            let top = hint.origin().y().saturating_add(
                u32::try_from(index)
                    .unwrap_or(u32::MAX)
                    .saturating_mul(height),
            );
            let area = PixelRect::new(
                PixelPoint::new(hint.origin().x(), top),
                PixelSize::new(hint.size().width(), height),
            );
            self.text_at(from_left(area, left), text, self.colors.gutter_text());
        }
    }

    /// 列の分割と結合の段の案内の行（ほかの段では空）。
    fn columns_hint(&self) -> String {
        match self.palette.mode() {
            PaletteMode::RoundtripWarning { cells, .. } => self.filled(
                PaletteWord::Hint(PaletteHintWord::RoundtripCells),
                &[&format!("{cells}")],
            ),
            PaletteMode::Columns { task } => self.palette.columns_hint(task),
            PaletteMode::Problems { check } => {
                crate::structure_wording::check_message(self.palette.language(), check)
            }
            PaletteMode::EncodingIssues => self.encoding_message(),
            PaletteMode::Commands
            | PaletteMode::GoTo
            | PaletteMode::Find
            | PaletteMode::Replace { .. }
            | PaletteMode::VimHelp
            | PaletteMode::Keys
            | PaletteMode::About
            | PaletteMode::Themes { .. }
            | PaletteMode::Languages { .. }
            | PaletteMode::Reading { .. }
            | PaletteMode::Candidates { .. }
            | PaletteMode::Export { .. }
            | PaletteMode::SaveAs { .. } => String::new(),
        }
    }

    /// 書き出しの段の右の字：選んでいる形式の面なら替え方、書き出す行なら決めるキー。選んでいない面には出さない
    /// （全部の行に並べると、値と競って読みにくい）。
    fn export_aside(line: ExportLine, selected: bool) -> String {
        match line {
            ExportLine::Aspect(_) if selected => String::from("← →"),
            ExportLine::Aspect(_) => String::new(),
            ExportLine::Write => String::from("Enter"),
        }
    }

    /// 書き出しの段の 1 行の名前と右の字。形式の面は、名前と値の 2 列で書く（値の頭をそろえる・ADR 0036 の決定 1）。
    fn export_row(
        &mut self,
        (row, left): (PixelRect, u32),
        slot: usize,
        line: ExportLine,
    ) -> (String, String) {
        if let ExportLine::Aspect(aspect) = line {
            self.export_value(row, left, aspect);
        }
        let selected = self.layout.item_index(slot) == self.palette.selected();
        let language = self.palette.language();
        let mut title = String::from(line.name(language));
        if line == ExportLine::Write
            && let PaletteMode::Export { format } = self.palette.mode()
            && let Some(rows) = format.rows_label(language)
        {
            title.push_str("  ·  ");
            title.push_str(&rows);
        }
        (title, Self::export_aside(line, selected))
    }

    /// 書き出しの段の、面 `aspect` の今の値を値の列に書く（名前の左 `left` から決まった幅だけ右）。
    fn export_value(&mut self, row: PixelRect, left: u32, aspect: ExportAspect) {
        let PaletteMode::Export { format } = self.palette.mode() else {
            return;
        };
        let at = left.saturating_add(self.px(EXPORT_VALUE));
        self.text_at(
            from_left(row, at),
            if aspect == ExportAspect::Rows {
                format
                    .rows_label(self.palette.language())
                    .unwrap_or_default()
            } else {
                String::from(format.value_name(self.palette.language(), aspect))
            },
            self.colors.cursor(),
        );
    }

    /// 表示言語の行：名前（言語はその言語の自分の名前、OS に従うは今の表示言語で）と、右に設定の語。開いたときの希望には
    /// 印を付ける。
    fn language_row(&self, position: usize) -> (String, String) {
        let Some(&choice) = LanguageChoice::ALL.get(position) else {
            return (String::new(), String::new());
        };
        let name = crate::status_line::language_choice_name(self.palette.language(), choice);
        let aside = match self.palette.mode() {
            PaletteMode::Languages { original } if original == position => {
                format!("✓ {}", choice.keyword())
            }
            PaletteMode::Languages { .. }
            | PaletteMode::Themes { .. }
            | PaletteMode::Commands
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
            | PaletteMode::Columns { .. }
            | PaletteMode::SaveAs { .. } => String::from(choice.keyword()),
        };
        (String::from(name), aside)
    }

    /// 配色の右の字：明暗と、開いたときの配色の印（GitHub Issue #312）。
    fn theme_aside(&self, position: usize) -> String {
        let appearance = match at(position).appearance() {
            nene_ledger_core::appearance::Appearance::Light => PaletteRowWord::Light,
            nene_ledger_core::appearance::Appearance::Dark => PaletteRowWord::Dark,
        };
        let appearance = self.word(PaletteWord::Row(appearance));
        match self.palette.mode() {
            PaletteMode::Themes { original } if original == position => self.filled(
                PaletteWord::Row(PaletteRowWord::CurrentTheme),
                &[appearance],
            ),
            PaletteMode::Themes { .. }
            | PaletteMode::Languages { .. }
            | PaletteMode::Commands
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
            | PaletteMode::Columns { .. }
            | PaletteMode::SaveAs { .. } => String::from(appearance),
        }
    }

    /// 見出しの行：選べないので塗らず、強調の色の字を左の余白をそろえて書く（GitHub Issue #420）。
    fn heading_row(&mut self, row: PixelRect, heading: PaletteHeading) {
        let left = row.origin().x().saturating_add(self.px(TEXT_INSET));
        self.text_at(
            from_left(row, left),
            String::from(heading.name(self.palette.language())),
            self.colors.cursor(),
        );
    }

    fn vim_row(&mut self, row: PixelRect, index: usize) {
        let practice = self.palette.practice_prompt().is_some();
        let selected = self.palette.guide_highlight(index);
        let mut left = row.origin().x().saturating_add(self.px(TEXT_INSET));
        if practice && index == crate::vim_help::ACTION {
            self.fill(row, self.colors.cursor());
            self.fill(grown_in(row, self.px(1)), self.colors.background());
        }
        if practice && crate::vim_help::is_city(index) {
            if selected {
                self.mark_selected(row);
                self.text_at(from_left(row, left), String::from("▶"), self.colors.text());
            } else {
                self.fill(row, self.colors.background());
            }
            left = left.saturating_add(self.px(24));
        } else if selected {
            self.mark_selected(row);
        }
        let (name, aside) = self.palette.guide_text(index);
        if practice && index == 7 {
            let color = if name.starts_with('✓') {
                self.colors.success()
            } else {
                self.colors.gutter_text()
            };
            self.text_at(from_left(row, left), name, color);
        } else {
            self.row_label(row, left, (name, aside));
        }
    }

    /// 候補の 1 行。選んでいれば選択の色で塗り、左に強調の色の帯（色だけに頼らない）。
    fn row(&mut self, slot: usize, item: PaletteItem, detail: DetailPane) {
        let row = self.layout.row(slot);
        if let PaletteItem::Preview(index) = item
            && self.palette.mode() == PaletteMode::VimHelp
        {
            self.vim_row(row, index);
            return;
        }
        if let PaletteItem::Heading(heading) = item {
            self.heading_row(row, heading);
            return;
        }
        // このアプリについてと、列の分割の見本は読むだけなので、選んだ色を付けない（GitHub Issue #312）。
        if self.layout.item_index(slot) == self.palette.selected()
            && (self.palette.completion_position().is_some()
                || self.palette.choosing_column_query()
                || self.palette.querying()
                || !matches!(item, PaletteItem::About(_) | PaletteItem::Preview(_)))
        {
            self.mark_selected(row);
        }
        let mut left = row.origin().x().saturating_add(self.px(TEXT_INSET));
        let (name, aside) = match item {
            PaletteItem::Export(line) => self.export_row((row, left), slot, line),
            PaletteItem::Theme(position) => {
                left = self.swatches(row, left, position);
                (
                    String::from(at(position).name()),
                    self.theme_aside(position),
                )
            }
            PaletteItem::Command(_)
            | PaletteItem::Reading(_)
            | PaletteItem::Candidate(_)
            | PaletteItem::Key(_)
            | PaletteItem::About(_)
            | PaletteItem::Problem(_, _)
            | PaletteItem::InspectEncoding
            | PaletteItem::EncodingIssue(_)
            | PaletteItem::EncodingPage(_)
            | PaletteItem::Preview(_)
            | PaletteItem::RoundtripDecision(_)
            | PaletteItem::Heading(_)
            | PaletteItem::Section(_)
            | PaletteItem::Back
            | PaletteItem::Language(_) => self.row_words(item, detail),
        };
        let left = self.choice_left(item, row, left);
        self.row_label(row, left, (name, aside));
    }

    /// 行 `item` の名前と右の字（行の中に別の物を描かない行）。
    fn row_words(&self, item: PaletteItem, detail: DetailPane) -> (String, String) {
        let language = self.palette.language();
        let row = |word| String::from(self.word(PaletteWord::Row(word)));
        match item {
            PaletteItem::Command(command) => (
                String::from(command.name_in(detail, language)),
                command_aside(command),
            ),
            PaletteItem::Reading(choice) => (choice.name(language), self.reading_aside(choice)),
            PaletteItem::Candidate(candidate) => {
                let choice = ReadingChoice::dialect(candidate.dialect());
                let aside = candidate_aside(language, candidate, self.is_current(choice));
                (choice.name(language), aside)
            }
            PaletteItem::Key(guide) => (
                String::from(guide.name(language)),
                String::from(guide.keys()),
            ),
            PaletteItem::About(line) => (line.text(language), String::new()),
            PaletteItem::Problem(kind, count) => (
                String::from(crate::structure_wording::problem_name(language, kind)),
                self.filled(
                    PaletteWord::Row(PaletteRowWord::Count),
                    &[&format!("{count}")],
                ),
            ),
            PaletteItem::InspectEncoding => (row(PaletteRowWord::InspectEncoding), String::new()),
            PaletteItem::EncodingIssue(issue) => (
                crate::encoding_wording::issue_name(language, issue),
                row(PaletteRowWord::EnterToGo),
            ),
            PaletteItem::EncodingPage(request) => (
                String::from(crate::encoding_wording::page_name(language, request)),
                String::new(),
            ),
            PaletteItem::Preview(index) => (self.preview_text(index), self.preview_aside(index)),
            PaletteItem::RoundtripDecision(proceed) => (
                String::from(roundtrip_decision_name(
                    language,
                    proceed,
                    self.palette.mode(),
                )),
                String::new(),
            ),
            PaletteItem::Heading(heading) => (String::from(heading.name(language)), String::new()),
            // 分類の行は右に件数と `›`、戻るの行は左に `‹`（色に頼らずに分かる・GitHub Issue #1448）。
            PaletteItem::Section(section) => (
                String::from(section.name(language)),
                format!("{}  ›", palette_search::section_size(section)),
            ),
            PaletteItem::Back => (format!("‹  {}", row(PaletteRowWord::Back)), String::new()),
            PaletteItem::Language(position) => self.language_row(position),
            // 見本や値の列を行の中に描く行は、`row` が先に受ける。
            PaletteItem::Export(_) | PaletteItem::Theme(_) => (String::new(), String::new()),
        }
    }

    /// 最多の区間を基準とし、0件なら背景だけを描く。
    fn histogram_bar(&mut self, row: PixelRect, left: u32, (count, max): (u64, u64)) -> u32 {
        let span = (row.size().width() / 4).min(self.px(110));
        let height = (row.size().height() / 3).max(1);
        let top = row
            .origin()
            .y()
            .saturating_add(row.size().height().saturating_sub(height) / 2);
        let origin = PixelPoint::new(left, top);
        self.fill(
            PixelRect::new(origin, PixelSize::new(span, height)),
            self.colors.border(),
        );
        if count > 0 && max > 0 {
            let part = u64::from(span).saturating_mul(count).div_ceil(max);
            let width = u32::try_from(part).unwrap_or(span).min(span);
            self.fill(
                PixelRect::new(origin, PixelSize::new(width, height)),
                self.colors.cursor(),
            );
        }
        left.saturating_add(span).saturating_add(self.px(9))
    }

    /// 値の選択欄を図形で描き、チェック記号がないフォントでも判別できるようにする。
    fn choice_left(&mut self, item: PaletteItem, row: PixelRect, left: u32) -> u32 {
        let PaletteItem::Preview(index) = item else {
            return left;
        };
        if let Some(bin) = self.palette.histogram_bin(index) {
            return self.histogram_bar(row, left, bin);
        }
        let Some(checked) = self.palette.column_checked(index) else {
            return left;
        };
        let edge = self.px(14).min(row.size().height());
        let top = row
            .origin()
            .y()
            .saturating_add(row.size().height().saturating_sub(edge) / 2);
        let square = PixelRect::new(PixelPoint::new(left, top), PixelSize::new(edge, edge));
        self.fill(square, self.colors.gutter_text());
        self.fill(grown_in(square, self.px(1)), self.colors.background());
        if checked {
            self.fill(grown_in(square, self.px(3)), self.colors.cursor());
        }
        left.saturating_add(edge).saturating_add(self.px(7))
    }

    fn row_label(&mut self, row: PixelRect, left: u32, (name, aside): (String, String)) {
        // 名前は右の字（キー・印・点数）に重ねない。長ければ手前で切る。
        let area = self.right_area(row, &aside, TEXT_INSET);
        let width = area
            .origin()
            .x()
            .saturating_sub(left)
            .saturating_sub(self.px(TEXT_INSET));
        self.text_at(
            PixelRect::new(
                PixelPoint::new(left, row.origin().y()),
                PixelSize::new(width, row.size().height()),
            ),
            name,
            self.colors.text(),
        );
        self.text_at(area, aside, self.colors.gutter_text());
    }

    /// 読み方の候補 `choice` が、今の読み方（読み方を選ぶ段・判別の候補を選ぶ段で印を付ける）か。
    fn is_current(&self, choice: ReadingChoice) -> bool {
        match self.palette.mode() {
            PaletteMode::Reading { current, .. } | PaletteMode::Candidates { current } => {
                current == choice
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
            | PaletteMode::RoundtripWarning { .. }
            | PaletteMode::Export { .. }
            | PaletteMode::Columns { .. }
            | PaletteMode::SaveAs { .. }
            | PaletteMode::Languages { .. }
            | PaletteMode::Themes { .. } => false,
        }
    }

    /// 配色の 3 色（背景・前景・強調）の見本を並べ、その右の位置を返す。行の中では色を変えない。
    fn swatches(&mut self, row: PixelRect, left: u32, position: usize) -> u32 {
        let seed = at(position);
        let (swatch, inner) = (self.px(SWATCH), self.px(1));
        let top = row
            .origin()
            .y()
            .saturating_add(row.size().height().saturating_sub(swatch) / 2);
        let mut x = left;
        for color in [seed.background(), seed.foreground(), seed.accent()] {
            self.fill(
                PixelRect::new(PixelPoint::new(x, top), PixelSize::new(swatch, swatch)),
                self.colors.border(),
            );
            self.fill(
                PixelRect::new(
                    PixelPoint::new(x.saturating_add(inner), top.saturating_add(inner)),
                    PixelSize::new(
                        swatch.saturating_sub(inner.saturating_mul(2)),
                        swatch.saturating_sub(inner.saturating_mul(2)),
                    ),
                ),
                color,
            );
            x = x.saturating_add(swatch).saturating_add(self.px(SWATCH_GAP));
        }
        x.saturating_add(self.px(TEXT_INSET) / 2)
    }

    /// 描画する文字列をまとめて測り、右の余白と左側の説明を切る位置を揃える。
    fn right_area(&self, row: PixelRect, text: &str, inset: u32) -> PixelRect {
        let offset = row
            .size()
            .width()
            .saturating_sub(self.px(inset))
            .saturating_sub(self.width_of(text));
        from_left(row, row.origin().x().saturating_add(offset))
    }

    /// 固定の画素 `pixels` に画面の倍率を掛ける（ADR 0020 の 5）。
    fn px(&self, pixels: u32) -> u32 {
        self.metrics.px(pixels)
    }

    /// 描画する末尾全体を測る。字間と端数を含め、選択とキャレットにも同じ幅を使う。
    fn tail_within(text: &str, room: u32, width: &dyn Fn(&str) -> u32) -> (String, u32) {
        if text.is_empty() {
            return (String::new(), 0);
        }
        // 巨大な貼り付けをそのまま字体の配置に渡さない。末尾から候補を絞る。
        let limit = usize::try_from(room)
            .unwrap_or(usize::MAX)
            .saturating_mul(4)
            .max(64);
        let mut starts: Vec<_> = text
            .char_indices()
            .rev()
            .take(limit)
            .map(|(at, _)| at)
            .collect();
        if starts.last() == Some(&0) {
            let full = width(text);
            if full <= room {
                return (String::from(text), full);
            }
            starts.pop();
        }
        let mut shown = String::from("…");
        let mut advance = width(&shown);
        if advance > room {
            return (String::new(), 0);
        }
        let mut low = 0;
        let mut high = starts.len();
        while low < high {
            let mid = low.midpoint(high);
            let Some(tail) = starts.get(mid).and_then(|&at| text.get(at..)) else {
                break;
            };
            let candidate = format!("…{tail}");
            let measured = width(&candidate);
            if measured <= room {
                shown = candidate;
                advance = measured;
                low = mid.saturating_add(1);
            } else {
                high = mid;
            }
        }
        (shown, advance)
    }

    fn width_of(&self, text: &str) -> u32 {
        if text.is_empty() {
            return 0;
        }
        (self.measure)(text)
            .unwrap_or_else(|| display_columns(text).saturating_mul(self.metrics.half_width()))
    }

    /// 矩形 `area` の左端から縦の真ん中で書く。矩形の外は切る。
    fn text_at(&mut self, area: PixelRect, text: String, color: Color) {
        let spare = area
            .size()
            .height()
            .saturating_sub(self.metrics.line_height());
        self.commands.push(DrawCommand::Text {
            baseline: PixelPoint::new(
                area.origin().x(),
                area.origin()
                    .y()
                    .saturating_add(spare / 2)
                    .saturating_add(self.metrics.ascent()),
            ),
            text,
            color,
            clip: area,
            role: TextRole::Chrome,
        });
    }

    fn fill(&mut self, rect: PixelRect, color: Color) {
        self.commands.push(DrawCommand::Fill { rect, color });
    }
}

/// 言語 `language` での、文字コードの注（どんなファイルで使われるか・GitHub Issue #312）。
const fn encoding_note(language: Language, encoding: TextEncoding) -> &'static str {
    let word = match encoding {
        TextEncoding::Utf8 => PaletteAspectWord::NoteUtf8,
        TextEncoding::Utf8WithBom => PaletteAspectWord::NoteUtf8Bom,
        TextEncoding::ShiftJis => PaletteAspectWord::NoteShiftJis,
        TextEncoding::JisShift => PaletteAspectWord::NoteJis,
        TextEncoding::EucJp => PaletteAspectWord::NoteEucJp,
        TextEncoding::Windows1252 => PaletteAspectWord::NoteWindows1252,
        TextEncoding::Utf16LeWithBom
        | TextEncoding::Utf16BeWithBom
        | TextEncoding::Utf16Le
        | TextEncoding::Utf16Be => PaletteAspectWord::NoteUtf16,
    };
    wording::text(language, Word::Palette(PaletteWord::Aspect(word)))
}

/// 判別の候補の右に添える字。今の読み方の印・点数（千分率を百分率に）・いちばん多い列の数（OPEN-02）。
fn candidate_aside(language: Language, candidate: DialectCandidate, current: bool) -> String {
    let score = wording::fill(
        language,
        Word::Palette(PaletteWord::Row(PaletteRowWord::Score)),
        &[
            &format!("{}", candidate.score() / 10),
            &format!("{}", candidate.columns()),
        ],
    );
    if current {
        let mark = wording::text(
            language,
            Word::Palette(PaletteWord::Reading(PaletteReadingWord::Current)),
        );
        format!("{mark} · {score}")
    } else {
        score
    }
}

/// 行 `row` のうち、左端 `left` から行の右端までの矩形。
fn from_left(row: PixelRect, left: u32) -> PixelRect {
    let right = row.origin().x().saturating_add(row.size().width());
    PixelRect::new(
        PixelPoint::new(left, row.origin().y()),
        PixelSize::new(right.saturating_sub(left), row.size().height()),
    )
}

/// `rect` を四方に `by` 広げた矩形。
/// 条件 `options` で、札 `toggle` がオンか（「区別する」「セル全体」「正規表現」の側がオン）。
fn toggle_is_on(options: FindOptions, toggle: FindToggle) -> bool {
    match toggle {
        FindToggle::Case => options.match_case(),
        FindToggle::WholeCell => options.whole_cell(),
        FindToggle::Regex => options.regex(),
        FindToggle::Width => options.match_width(),
        FindToggle::Kana => options.match_kana(),
    }
}

/// `rect` を四方から `by` 縮めた矩形。
fn grown_in(rect: PixelRect, by: u32) -> PixelRect {
    PixelRect::new(
        PixelPoint::new(
            rect.origin().x().saturating_add(by),
            rect.origin().y().saturating_add(by),
        ),
        PixelSize::new(
            rect.size().width().saturating_sub(by.saturating_mul(2)),
            rect.size().height().saturating_sub(by.saturating_mul(2)),
        ),
    )
}

fn grown(rect: PixelRect, by: u32) -> PixelRect {
    PixelRect::new(
        PixelPoint::new(
            rect.origin().x().saturating_sub(by),
            rect.origin().y().saturating_sub(by),
        ),
        PixelSize::new(
            rect.size().width().saturating_add(by.saturating_mul(2)),
            rect.size().height().saturating_add(by.saturating_mul(2)),
        ),
    )
}

fn bottom(rect: PixelRect) -> u32 {
    rect.origin().y().saturating_add(rect.size().height())
}

/// 言語 `language` での、往復文字の確認の答え。
const fn roundtrip_decision_name(
    language: Language,
    proceed: bool,
    mode: PaletteMode,
) -> &'static str {
    let saving = matches!(
        mode,
        PaletteMode::RoundtripWarning {
            kind: crate::write_kind::WriteKind::Save,
            ..
        }
    );
    let word = match (saving, proceed) {
        (true, true) => PaletteRowWord::RoundtripSave,
        (true, false) => PaletteRowWord::RoundtripSaveStop,
        (false, true) => PaletteRowWord::RoundtripExport,
        (false, false) => PaletteRowWord::RoundtripExportStop,
    };
    wording::text(language, Word::Palette(PaletteWord::Row(word)))
}

/// 言語 `language` での、段 `mode` の欄が空のときの案内。
const fn placeholder(language: Language, mode: PaletteMode) -> &'static str {
    let field = match mode {
        PaletteMode::Commands => PaletteFieldWord::Commands,
        PaletteMode::GoTo => PaletteFieldWord::GoTo,
        PaletteMode::Find => PaletteFieldWord::Find,
        PaletteMode::Replace { .. } => {
            return wording::text(
                language,
                Word::Palette(PaletteWord::Find(PaletteFindWord::FindText)),
            );
        }
        PaletteMode::SaveAs { export: None, .. } => PaletteFieldWord::SavePath,
        PaletteMode::SaveAs {
            export: Some(_), ..
        } => PaletteFieldWord::ExportPath,
        PaletteMode::RoundtripWarning { kind, .. } => match kind {
            crate::write_kind::WriteKind::Save => PaletteFieldWord::RoundtripSave,
            crate::write_kind::WriteKind::Export => PaletteFieldWord::RoundtripExport,
        },
        PaletteMode::Export { .. } => PaletteFieldWord::Export,
        PaletteMode::Columns { task } => return task.placeholder(language),
        PaletteMode::VimHelp => {
            return crate::vim_help::label(
                language,
                nene_ledger_core::vim_help_word::VimHelpWord::Search,
            );
        }
        PaletteMode::Keys => PaletteFieldWord::Keys,
        PaletteMode::About => PaletteFieldWord::About,
        PaletteMode::Problems { .. } => PaletteFieldWord::Problems,
        PaletteMode::EncodingIssues => PaletteFieldWord::EncodingIssues,
        PaletteMode::Themes { .. } => PaletteFieldWord::Themes,
        // どの表示言語でも読めるよう、言語の語だけを並べる（訳さない）。
        PaletteMode::Languages { .. } => {
            return "Language: ja · en · zh-hans · zh-hant · ko · es · system";
        }
        PaletteMode::Reading { aspect, .. } => return reading_placeholder(language, aspect),
        PaletteMode::Candidates { .. } => PaletteFieldWord::Candidates,
    };
    wording::text(language, Word::Palette(PaletteWord::Field(field)))
}

/// 言語 `language` での、読み方の面 `aspect` の段の欄が空のときの案内。
const fn reading_placeholder(language: Language, aspect: ReadingAspect) -> &'static str {
    let word = match aspect {
        ReadingAspect::Delimiter => PaletteAspectWord::FilterDelimiter,
        ReadingAspect::Encoding => PaletteAspectWord::FilterEncoding,
        ReadingAspect::Quoting => PaletteAspectWord::FilterQuoting,
        ReadingAspect::Header => PaletteAspectWord::FilterHeader,
        ReadingAspect::UnclosedQuote => PaletteAspectWord::FilterUnclosed,
    };
    wording::text(language, Word::Palette(PaletteWord::Aspect(word)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::about_line::AboutLine;
    use crate::cursor_step::CursorStep;
    use crate::intent::Intent;
    use crate::palette_outcome::PaletteOutcome;
    use crate::theme_state::ThemeState;
    use crate::window_view::WindowView;
    use alloc::vec;
    use nene_ledger_core::find_options::FindOptions;
    use nene_ledger_core::window_placement::WindowPlacement;

    fn view() -> WindowView {
        WindowView::new(
            PixelSize::new(1024, 640),
            GlyphMetrics::new(8, 20, 15),
            WindowPlacement::Normal,
            None,
        )
    }

    fn colors() -> Palette {
        ThemeState::at(1).palette()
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

    fn fills(commands: &[DrawCommand], wanted: Color) -> Vec<PixelRect> {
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
    fn encoding_candidate_hint_preserves_navigation_and_fits_before_the_issue_rows() {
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
            (0, 0),
            EncodingIssueKind::Unrepresentable('〜'),
        ));
        palette.complete_encoding_page(
            (1, 1),
            Ok(collector
                .finish()
                .with_candidates(|_issue| Some(EncodingCandidate::Mapping('～')))),
        );
        for size in [
            PixelSize::new(1024, 640),
            PixelSize::new(640, 480),
            PixelSize::new(640, 240),
        ] {
            let window = WindowView::new(size, view().metrics(), WindowPlacement::Normal, None);
            let layout = PaletteLayout::new(window, &palette);
            let hint = layout.hint().unwrap();
            assert!(hint.origin().y() + hint.size().height() <= layout.row(0).origin().y());
            assert!(layout.panel().origin().y() + layout.panel().size().height() <= size.height());
            let commands = palette.paint(window, colors(), DetailPane::Open);
            let shown = texts(&commands);
            assert!(shown.contains(&"置き換えの候補「～」U+FF5E · 受け取る側で変わりうる字"));
            assert!(shown.iter().any(|text| text.contains("同じ意味か")));
            if size.height() >= 480 {
                assert!(
                    shown
                        .iter()
                        .any(|text| text.contains("保存の前にもう一度検査"))
                );
            }
            assert!(
                shown
                    .iter()
                    .any(|text| text.contains("Ctrl+C で候補をコピー"))
            );
            assert!(shown.contains(&"Enter で移動"));
        }
    }

    #[test]
    fn an_empty_palette_shows_the_hint_every_command_and_the_count() {
        let palette = CommandPalette::open();
        let commands = palette.paint(view(), colors(), DetailPane::Open);
        let shown = texts(&commands);
        assert!(shown.contains(&"したいことを打って探す（例: 保存・置換・文字化け）"));
        // 何も打っていない最初の画面は全部の操作の数だけ（GitHub Issue #1448）。
        assert!(
            shown.contains(&"77") && !shown.contains(&"77 / 77"),
            "{shown:?}"
        );
        // 空の一覧は見出しから：よく使う（開く・保存・探す・置換・元に戻す）と、その下の分類の行（件数と `›`・
        // GitHub Issue #420・#1448）。
        assert!(shown.contains(&"よく使う") && shown.contains(&"ファイル"));
        assert!(
            shown.contains(&"分類から選ぶ") && shown.contains(&"6  ›"),
            "{shown:?}"
        );
        assert!(shown.contains(&"ファイルを開く…") && shown.contains(&"Ctrl+O"));
        assert!(shown.contains(&"変えた所を保存する") && shown.contains(&"Ctrl+S"));
        // 選んでいる最初の行（見出しの下）は選択の色で塗り、左に強調の色の 3px の帯。
        let first_row = PaletteLayout::new(view(), &palette).row(1);
        assert_eq!(fills(&commands, colors().selection()), vec![first_row]);
        assert!(
            fills(&commands, colors().cursor())
                .contains(&PixelRect::new(first_row.origin(), PixelSize::new(3, 28)))
        );
        // 文字はどれも窓の部品の大きさ。
        assert!(commands.iter().all(|command| match command {
            DrawCommand::Text { role, .. } => *role == TextRole::Chrome,
            DrawCommand::Fill { .. } | DrawCommand::Line { .. } | DrawCommand::TextSpan { .. } =>
                true,
        }));
    }

    /// 分類の段は「‹ 戻る」の行と分類の名前の見出しから始まり、欄の右はその分類の操作の数。打てば「該当 / 全部」
    /// （GitHub Issue #1448）。
    #[test]
    fn a_section_shows_back_its_name_and_its_count() {
        let mut palette = CommandPalette::open();
        let row = palette
            .items()
            .iter()
            .position(|item| *item == PaletteItem::Section(PaletteHeading::File))
            .unwrap();
        palette.click(row, 0);
        let commands = palette.paint(view(), colors(), DetailPane::Open);
        let shown = texts(&commands);
        assert!(
            shown.contains(&"‹  戻る") && shown.contains(&"ファイル"),
            "{shown:?}"
        );
        assert!(
            shown.contains(&"6") && shown.contains(&"ファイルを開く…"),
            "{shown:?}"
        );
        // 選んでいるのは「戻る」ではなく最初の操作。
        let first_command = PaletteLayout::new(view(), &palette).row(2);
        assert_eq!(fills(&commands, colors().selection()), vec![first_command]);
        palette.handle(Intent::Type('k'), 0);
        let typed = palette.paint(view(), colors(), DetailPane::Open);
        let total = CommandId::ALL.len();
        let count = format!("{} / {total}", palette.items().len());
        assert!(texts(&typed).contains(&count.as_str()));
    }

    /// 候補が見せている数より多ければ、行の右の余白にスクロールバー。下へ動けばつまみも下がる。絞って収まれば出さない
    /// （GitHub Issue #424）。
    #[test]
    fn a_long_list_has_a_scrollbar_beside_the_rows() {
        let thumb = |palette: &CommandPalette| -> Option<PixelRect> {
            let row = PaletteLayout::new(view(), palette).row(0);
            let right = row.origin().x() + row.size().width();
            fills(
                &palette.paint(view(), colors(), DetailPane::Open),
                colors().gutter_text(),
            )
            .into_iter()
            .find(|rect| rect.origin().x() > right)
        };
        // 最初の画面は 1 画面に収まる。17 行より長い「行と列」の分類の段で確かめる（GitHub Issue #1448）。
        let mut palette = CommandPalette::open();
        assert_eq!(thumb(&palette), None);
        let rows_columns = palette
            .items()
            .iter()
            .position(|item| *item == PaletteItem::Section(PaletteHeading::RowsColumns))
            .unwrap();
        palette.click(rows_columns, 0);
        let top = thumb(&palette).unwrap();
        palette.handle(
            Intent::Move {
                step: CursorStep::Bottom,
                mode: crate::selection_mode::SelectionMode::Collapse,
            },
            0,
        );
        let bottom = thumb(&palette).unwrap();
        assert!(bottom.origin().y() > top.origin().y());
        assert_eq!(bottom.size(), top.size());
        for character in "hozon".chars() {
            palette.handle(Intent::Type(character), 0);
        }
        assert_eq!(thumb(&palette), None);
    }

    #[test]
    fn the_key_list_shows_names_and_keys_of_both_kinds() {
        let mut palette = CommandPalette::open();
        for character in "keys".chars() {
            palette.handle(Intent::Type(character), 0);
        }
        palette.handle(Intent::Confirm, 0);
        let total = crate::palette_search::key_list(Language::Japanese, "").len();
        let everything = palette.paint(view(), colors(), DetailPane::Closed);
        let listed = texts(&everything);
        assert!(listed.contains(&format!("{total} / {total}").as_str()));
        assert!(listed.contains(&"表の先頭に移る") && listed.contains(&"Ctrl+Home"));
        for character in "esc".chars() {
            palette.handle(Intent::Type(character), 0);
        }
        let narrowed = palette.paint(view(), colors(), DetailPane::Closed);
        let found = texts(&narrowed);
        assert!(found.contains(&"やめる・元に戻す") && found.contains(&"Esc"));
        for character in "zz".chars() {
            palette.handle(Intent::Type(character), 0);
        }
        let nothing = palette.paint(view(), colors(), DetailPane::Closed);
        assert!(texts(&nothing).contains(&"「esczz」に合うキーはありません"));
    }

    #[test]
    fn a_query_without_matches_says_so() {
        let mut palette = CommandPalette::open();
        for character in "xyz".chars() {
            palette.handle(Intent::Type(character), 0);
        }
        let commands = palette.paint(view(), colors(), DetailPane::Closed);
        let shown = texts(&commands);
        assert!(shown.contains(&"「xyz」に合う操作はありません"));
        assert!(shown.contains(&"0 / 77") && shown.contains(&"xyz"));
        assert!(fills(&commands, colors().selection()).is_empty());
    }

    /// 置換の段は 2 つの欄を縦に並べて名札を付け、その下に置き換え方と条件のキーを出す（ADR 0030 の決定 6・GitHub Issue #287）。
    #[test]
    fn the_replace_step_shows_both_fields_and_its_keys() {
        let palette = CommandPalette::open_replace("tok", "東京", FindOptions::standard());
        let layout = PaletteLayout::new(view(), &palette);
        let (find, second) = (layout.field(), layout.second().unwrap());
        assert!(second.origin().y() > find.origin().y() + find.size().height() - 1);
        let commands = palette.paint(view(), colors(), DetailPane::Closed);
        let shown = texts(&commands);
        assert_eq!(
            &shown[..4],
            &["探す", "tok", "置き換え後", "東京"],
            "{shown:?}"
        );
        assert!(
            shown.contains(&"大小を区別") && shown.contains(&"Alt+C"),
            "{shown:?}"
        );
    }

    /// 欄の知らせは種類で色を分ける：確かめは強調、済んだは緑、注意は赤（GitHub Issue #305）。
    #[test]
    fn notes_are_colored_by_their_tone() {
        let replace = CommandPalette::open_replace("b", "x", FindOptions::standard());
        for (tone, wanted) in [
            (NoteTone::Prompt, colors().cursor()),
            (NoteTone::Done, colors().success()),
            (NoteTone::Problem, colors().danger()),
        ] {
            let commands = replace.paint_replacing(
                view(),
                (colors(), DetailPane::Closed),
                GuideNote {
                    text: Some("知らせ"),
                    tone,
                    lines: &[],
                },
            );
            assert!(commands.iter().any(|command| matches!(
                command,
                DrawCommand::Text { text, color, .. } if text == "知らせ" && *color == wanted
            )));
        }
    }

    /// 全部の置換の件数を見せている間は、条件の札の行に内訳を出し、注意は強調の色（GitHub Issue #289）。
    #[test]
    fn the_breakdown_takes_the_place_of_the_chips() {
        let palette = CommandPalette::open_replace("980", "990", FindOptions::standard());
        let lines = [
            (String::from("“980”→“990” 3 セル"), false),
            (String::from("一部だけ変わるセルあり"), true),
        ];
        let commands = palette.paint_replacing(
            view(),
            (colors(), DetailPane::Closed),
            GuideNote {
                text: Some("4 セルを置き換えます"),
                tone: NoteTone::Prompt,
                lines: &lines,
            },
        );
        let shown = texts(&commands);
        assert!(shown.contains(&"“980”→“990” 3 セル") && shown.contains(&"一部だけ変わるセルあり"));
        assert!(!shown.contains(&"大小を区別"), "{shown:?}");
        let colored = |wanted: &str| {
            commands.iter().find_map(|command| match command {
                DrawCommand::Text { text, color, .. } if text == wanted => Some(*color),
                DrawCommand::Text { .. }
                | DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
        };
        assert_eq!(colored("一部だけ変わるセルあり"), Some(colors().danger()));
        assert_eq!(colored("“980”→“990” 3 セル"), Some(colors().text()));
    }

    /// 打っている欄だけ下辺を強調の色にして入力の印を置き、全部選んだ字の後ろは選択の色。Tab と欄を押すことで替わる
    /// （GitHub Issue #287）。
    #[test]
    fn only_the_typed_field_is_accented() {
        let mut palette = CommandPalette::open_replace("tok", "東京", FindOptions::standard());
        let layout = PaletteLayout::new(view(), &palette);
        let (find, second) = (layout.field(), layout.second().unwrap());
        let accented = |commands: &[DrawCommand], area: PixelRect| {
            fills(commands, colors().cursor()).iter().any(|&rect| {
                rect.origin().y() >= area.origin().y()
                    && rect.origin().y() < area.origin().y() + area.size().height()
            })
        };
        let first = palette.paint(view(), colors(), DetailPane::Closed);
        assert!(accented(&first, find) && !accented(&first, second));
        let selected_in = |commands: &[DrawCommand], area: PixelRect| {
            fills(commands, colors().selection())
                .iter()
                .filter(|&&rect| contains_point(area, rect.origin()))
                .count()
        };
        assert_eq!(selected_in(&first, find), 1);
        palette.handle(Intent::Advance(CursorStep::Right), 0);
        let swapped = palette.paint(view(), colors(), DetailPane::Closed);
        assert!(accented(&swapped, second) && !accented(&swapped, find));
        assert_eq!(selected_in(&swapped, find), 0);
        assert_eq!(layout.field_at(find.origin()), Some(false));
        assert_eq!(layout.field_at(second.origin()), Some(true));
        palette.click_field(false);
        assert_eq!(palette.mode(), PaletteMode::Replace { with: false });
    }

    /// 正規表現の式が読めなければ、欄の右端にそう出す（ADR 0031）。置換の段はキーの行が増える。
    #[test]
    fn the_find_line_shows_the_regex_state() {
        let regex = FindOptions::standard().toggled_regex();
        let broken = CommandPalette::open_find("(b", regex);
        let shown = broken.paint(view(), colors(), DetailPane::Closed);
        assert!(texts(&shown).contains(&"読めない正規表現"));
        let fine = CommandPalette::open_find(r"b\d", regex);
        let ok = fine.paint(view(), colors(), DetailPane::Closed);
        assert!(!texts(&ok).contains(&"読めない正規表現"));
        let replacing = CommandPalette::open_replace("b", "x", FindOptions::standard());
        let both = replacing.paint(view(), colors(), DetailPane::Closed);
        assert!(texts(&both).contains(&"Enter 置き換えて次へ · Alt+A 全部 · Tab 欄を替える"));
    }

    /// パレットの案内の長さの上限（表示の桁・全角 = 2）。Xvfb の画面写し（Noto Sans CJK JP・倍率 100%・2026-11-06）で
    /// 1 桁 ≈ 6.6 px、パレットのいちばん狭い幅（480 px）で字を置ける幅 ≈ 444 px ≈ 67 桁。切れた案内は 74・78・83 桁、
    /// 収まった案内は 64・65 桁だった（GitHub Issue #175）。
    const GUIDE_COLUMNS: u32 = 64;

    /// 条件（大文字小文字・セル全体・正規表現）の全部の組み合わせ。
    fn every_find_option() -> Vec<FindOptions> {
        let mut options = vec![FindOptions::standard()];
        for toggle in [
            FindOptions::toggled_case,
            FindOptions::toggled_whole_cell,
            FindOptions::toggled_regex,
            FindOptions::toggled_width,
            FindOptions::toggled_kana,
        ] {
            let flipped: Vec<FindOptions> = options.iter().map(|&one| toggle(one)).collect();
            options.extend(flipped);
        }
        options
    }

    /// 探す段と置換の段は、5 つの条件の札を出し、オンの札だけに ✓ と選択の色の塗りを付ける。名前とキーは条件に依らず同じ
    /// （GitHub Issue #199・#288）。
    #[test]
    fn the_find_steps_mark_only_the_conditions_that_are_on() {
        for options in every_find_option() {
            for palette in [
                CommandPalette::open_find("b", options),
                CommandPalette::open_replace("b", "", options),
            ] {
                let commands = palette.paint(view(), colors(), DetailPane::Closed);
                assert_marks(&palette, &commands, options);
            }
        }
    }

    /// 札ごとに、名前とキーがあり、オンの札だけ ✓ と選択の色の塗りがある。
    fn assert_marks(palette: &CommandPalette, commands: &[DrawCommand], options: FindOptions) {
        let chips = PaletteLayout::new(view(), palette).chips().unwrap();
        for (chip, (word, key, toggle)) in chips.into_iter().zip(FIND_CHIPS) {
            let name = chip_name(palette.language(), word);
            let inside = texts_in(commands, chip);
            assert!(inside.contains(&name) && inside.contains(&key));
            let on = toggle_is_on(options, toggle);
            assert_eq!(inside.contains(&"✓"), on, "{name} {options:?}");
            let filled = fills(commands, colors().selection())
                .into_iter()
                .any(|rect| contains_point(chip, rect.origin()));
            assert_eq!(filled, on, "{name} {options:?}");
        }
    }

    /// 矩形 `area` の中に書いた字。
    fn texts_in(commands: &[DrawCommand], area: PixelRect) -> Vec<&str> {
        commands
            .iter()
            .filter_map(|command| match command {
                DrawCommand::Text { text, baseline, .. } if contains_point(area, *baseline) => {
                    Some(text.as_str())
                }
                DrawCommand::Text { .. }
                | DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .collect()
    }

    fn contains_point(area: PixelRect, at: PixelPoint) -> bool {
        (area.origin().x()..area.origin().x() + area.size().width()).contains(&at.x())
            && (area.origin().y()..area.origin().y() + area.size().height()).contains(&at.y())
    }

    /// 探す段と置換の段の案内は、条件のどの組み合わせでもパレットの幅に収まる長さ（打った文字は除く・Issue #175）。
    #[test]
    fn find_and_replace_guides_fit_the_narrowest_palette() {
        let palettes: Vec<CommandPalette> = every_find_option()
            .into_iter()
            .flat_map(|one| {
                ["", "b", "(b"].into_iter().flat_map(move |text| {
                    [
                        CommandPalette::open_find(text, one),
                        CommandPalette::open_replace(text, "", one),
                        CommandPalette::open_replace("", text, one),
                    ]
                })
            })
            .collect();
        assert_eq!(palettes.len(), 32 * 3 * 3);
        for palette in palettes {
            let commands = palette.paint(view(), colors(), DetailPane::Closed);
            let guides = texts(&commands).into_iter().filter(|&text| {
                text != palette.query()
                    && text != palette.replacement()
                    && !text.starts_with("探す: ")
                    && !text.starts_with("置き換える: ")
            });
            for text in guides {
                assert!(
                    display_columns(text) <= GUIDE_COLUMNS,
                    "{} 桁: {text:?}（{:?}）",
                    display_columns(text),
                    palette.mode()
                );
            }
        }
    }

    /// 全部の置換の件数と確かめは、置換の段の 1 行目のキーの案内の代わりに強調の色で出し、いちばん長い数でも幅に収まる。
    /// 探す段には出さない（GitHub Issue #189）。
    #[test]
    fn the_replace_step_shows_the_count_and_the_confirmation_in_place_of_its_keys() {
        let notes = [
            "1,000,000 セルを置き換えます · Enter 置き換える · Esc やめる",
            "置き換えるセルを数えています… 99% · Esc やめる",
            "1,000,000 セルを置き換えました · 表で Ctrl+Z で戻す",
        ];
        let replace = CommandPalette::open_replace("b", "", FindOptions::standard());
        for note in notes {
            let commands = replace.paint_noted(view(), (colors(), DetailPane::Closed), Some(note));
            let shown = texts(&commands);
            assert!(shown.contains(&note), "{shown:?}");
            assert!(
                !shown
                    .iter()
                    .any(|text| text.starts_with("Enter 置き換えて次へ"))
            );
            assert!(display_columns(note) <= GUIDE_COLUMNS, "{note:?}");
            assert!(commands.iter().any(|command| matches!(
                command,
                DrawCommand::Text { text, color, .. } if text == note && *color == colors().cursor()
            )));
        }
        // 探す段の知らせは、欄の右端に強調の色で（GitHub Issue #291）。
        let find = CommandPalette::open_find("b", FindOptions::standard());
        let note = "見つかりません（オン: セル全体）";
        let commands = find.paint_noted(view(), (colors(), DetailPane::Closed), Some(note));
        let field = PaletteLayout::new(view(), &find).field();
        assert!(texts_in(&commands, field).contains(&note));
        assert!(display_columns(note) <= GUIDE_COLUMNS);
    }

    /// 「このアプリについて…」で版・著作権・ライセンスの行を出す。どの行もパレットの幅に収まる（ADR 0032・Issue #179）。
    #[test]
    fn the_about_step_shows_the_version_and_the_license() {
        let mut palette = CommandPalette::open();
        for character in "about".chars() {
            palette.handle(Intent::Type(character), 0);
        }
        assert_eq!(palette.handle(Intent::Confirm, 0), PaletteOutcome::Stay);
        assert_eq!(palette.mode(), PaletteMode::About);
        let commands = palette.paint(view(), colors(), DetailPane::Closed);
        let shown = texts(&commands);
        for line in AboutLine::ALL {
            let text = line.text(Language::Japanese);
            assert!(shown.contains(&text.as_str()), "{text:?} が無い: {shown:?}");
            assert!(display_columns(&text) <= GUIDE_COLUMNS, "{text:?}");
        }
        assert!(shown.contains(&format!("NeNe Ledger {}", env!("CARGO_PKG_VERSION")).as_str()));
        assert_eq!(palette.handle(Intent::Cancel, 0), PaletteOutcome::Close);
    }

    /// 判別の候補の段（カンマ 87%・6 列が今の読み方、タブ・引用符なし 12%・1 列）。
    fn candidate_palette() -> CommandPalette {
        use nene_ledger_core::delimiter::Delimiter;
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::quoting::Quoting;
        let mut palette = CommandPalette::open();
        let comma = DialectCandidate::new(Dialect::rfc4180(), 874, 6);
        let tab = DialectCandidate::new(
            Dialect::new(Delimiter::TAB, Quoting::Plain, b'"').unwrap(),
            120,
            1,
        );
        palette.enter_candidates(vec![comma, tab], ReadingChoice::dialect(comma.dialect()));
        palette
    }

    #[test]
    fn the_candidate_list_shows_scores_columns_and_the_current_mark() {
        let mut palette = candidate_palette();
        let commands = palette.paint(view(), colors(), DetailPane::Open);
        let shown = texts(&commands);
        assert!(shown.contains(&"英字で絞る（例: tab, comma）。上から確からしい順"));
        assert!(shown.contains(&"2 / 2"));
        assert!(shown.contains(&"カンマ区切り・\"\" で引用符（RFC 4180）"));
        assert!(shown.contains(&"今の読み方 · 87% · 6 列"));
        assert!(shown.contains(&"タブ区切り・引用符なし"));
        assert!(shown.contains(&"12% · 1 列"));
        assert!(shown.contains(
            &"Enter で開き直す · Esc で戻す · 試し中: カンマ区切り・\"\" で引用符（RFC 4180）"
        ));
        for character in "zz".chars() {
            palette.handle(Intent::Type(character), 0);
        }
        let nothing = palette.paint(view(), colors(), DetailPane::Open);
        assert!(texts(&nothing).contains(&"「zz」に合う候補はありません"));
    }

    #[test]
    fn a_long_name_is_clipped_before_the_aside() {
        let palette = candidate_palette();
        let commands = palette.paint(view(), colors(), DetailPane::Open);
        // 名前の描く矩形は、右の字（今の読み方の印と点数）の手前で終わる（重ねない）。
        let first_row = PaletteLayout::new(view(), &palette).row(0);
        let name_clip = commands
            .iter()
            .find_map(|command| match command {
                DrawCommand::Text { text, clip, .. } if text.starts_with("カンマ区切り") => {
                    Some(*clip)
                }
                DrawCommand::Text { .. }
                | DrawCommand::Fill { .. }
                | DrawCommand::Line { .. }
                | DrawCommand::TextSpan { .. } => None,
            })
            .unwrap();
        let aside_width = display_columns("今の読み方 · 87% · 6 列") * 8;
        assert!(
            name_clip.origin().x() + name_clip.size().width() + aside_width
                < first_row.origin().x() + first_row.size().width()
        );
    }

    #[test]
    fn the_theme_list_shows_swatches_and_the_trial_hint_in_the_frozen_colors() {
        let mut palette = CommandPalette::open();
        for character in "theme".chars() {
            palette.handle(Intent::Type(character), 0);
        }
        palette.handle(Intent::Confirm, 0);
        let frozen = ThemeState::at(40).palette();
        let commands = palette.paint(view(), frozen, DetailPane::Open);
        let shown = texts(&commands);
        assert!(shown.contains(&"Enter で決める · Esc で戻す · 試し中: ubuntu-aubergine"));
        assert!(shown.contains(&"ubuntu-aubergine") && shown.contains(&"ダーク"));
        assert!(shown.contains(&"neutral-light") && shown.contains(&"ライト"));
        // 見本は配色ごとに 3 色。面はパレットを開いたときの色（渡した色）で塗る。
        let seed = at(0);
        assert!(!fills(&commands, seed.accent()).is_empty());
        let panel = PaletteLayout::new(view(), &palette).panel();
        assert!(fills(&commands, frozen.gutter()).contains(&panel));
    }

    #[test]
    fn vim_keys_align_by_measured_width_and_leave_space_for_names() {
        let mut palette = CommandPalette::open();
        palette.open_vim_help();
        let measure = |text: &str| match text {
            "h  j  k  l" => Some(46),
            "gg" => Some(19),
            "Ctrl+Shift+Space" => Some(161),
            _ => None,
        };
        let commands = palette.paint_measured(
            (view(), &measure),
            (colors(), DetailPane::Closed),
            GuideNote {
                text: None,
                tone: NoteTone::Prompt,
                lines: &[],
            },
        );
        let row = PaletteLayout::new(view(), &palette).row(0);
        let right = row.origin().x() + row.size().width() - TEXT_INSET;
        let mut checked = 0_usize;
        for pair in commands.windows(2) {
            if let [
                DrawCommand::Text { clip, .. },
                DrawCommand::Text { baseline, text, .. },
            ] = pair
                && let Some(width) = measure(text)
            {
                assert_eq!(baseline.x() + width, right);
                assert_eq!(
                    clip.origin().x() + clip.size().width() + TEXT_INSET,
                    baseline.x()
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 3);
    }

    #[test]
    fn input_caret_uses_the_measured_run_including_trailing_spaces() {
        let mut palette = CommandPalette::open();
        palette.insert_text("iii東京 ");
        let field = PaletteLayout::new(view(), &palette).field();
        let commands = palette.paint_measured(
            (view(), &|text| (text == "iii東京 ").then_some(51)),
            (colors(), DetailPane::Closed),
            GuideNote {
                text: None,
                tone: NoteTone::Prompt,
                lines: &[],
            },
        );
        let expected = field.origin().x() + TEXT_INSET + 51;
        assert!(
            fills(&commands, colors().cursor())
                .iter()
                .any(|rect| { rect.origin().x() == expected && rect.size().width() == 2 })
        );
    }

    #[test]
    fn ime_column_filter_uses_the_drawn_caret_without_filtering_preedit() {
        use nene_ledger_core::preedit::Preedit;
        let mut palette = CommandPalette::column_menu(2, Language::Japanese);
        palette.anchor_column(PixelPoint::new(56, 88));
        palette.click(2, 0);
        palette.insert_text("ii");
        let field = PaletteLayout::new(view(), &palette).field();
        let measure = |text: &str| {
            Some(
                text.chars()
                    .map(|ch| if ch == 'i' { 3_u32 } else { 16 })
                    .sum(),
            )
        };
        palette.compose(Some(Preedit::new("東京", 1)));
        let area = palette.input_area(view(), colors(), &measure).unwrap();
        assert_eq!(area.origin().x(), field.origin().x() + TEXT_INSET + 22);
        assert_eq!(bottom(area), bottom(field));
        let commands = palette.paint_measured(
            (view(), &measure),
            (colors(), DetailPane::Closed),
            GuideNote {
                text: None,
                tone: NoteTone::Prompt,
                lines: &[],
            },
        );
        assert!(texts(&commands).contains(&"ii東京"));
        assert!(
            fills(&commands, colors().cursor())
                .iter()
                .any(|rect| rect.origin().x() == area.origin().x() && rect.size().width() == 2)
        );
        assert_eq!(palette.query(), "ii");
        palette.compose(None);
        assert_eq!(
            palette
                .input_area(view(), colors(), &measure)
                .unwrap()
                .origin()
                .x(),
            area.origin().x() - 16
        );
    }

    #[test]
    fn ime_replace_uses_the_active_field_and_fits_long_text() {
        let mut palette = CommandPalette::open_replace("old", "", FindOptions::standard());
        let layout = PaletteLayout::new(view(), &palette);
        let measure = |_: &str| None;
        palette.click_field(false);
        assert_eq!(
            bottom(palette.input_area(view(), colors(), &measure).unwrap()),
            bottom(layout.field())
        );
        palette.click_field(true);
        palette.insert_text(&"東京".repeat(200));
        let second = layout.second().unwrap();
        let area = palette.input_area(view(), colors(), &measure).unwrap();
        assert_eq!(bottom(area), bottom(second));
        assert!(
            area.origin().x() > second.origin().x()
                && area.origin().x() < second.origin().x() + second.size().width()
        );
    }

    #[test]
    fn measured_tail_fits_with_ellipsis_and_retains_the_last_character() {
        let width = |text: &str| text.chars().map(|ch| if ch == 'i' { 3 } else { 12 }).sum();
        let (text, advance) = PalettePainter::tail_within("WW東京iii", 24, &width);
        assert_eq!(text, "…iii");
        assert_eq!(advance, 21);
    }

    /// 欄より長い道筋は、頭を … で略して後ろ（ファイルの名前）を見せる（ADR 0028 の決定 4・X11 の欄）。
    #[test]
    fn a_long_save_as_path_shows_its_tail() {
        let deep = format!("/srv/data/{}/表.csv", "folder/".repeat(30));
        let palette = CommandPalette::open_save_as(deep.clone());
        let commands = palette.paint(view(), colors(), DetailPane::Closed);
        let shown = texts(&commands);
        let field = shown
            .iter()
            .find(|text| text.ends_with("表.csv"))
            .expect("the file name is shown");
        assert!(field.starts_with('…'));
        assert!(field.chars().count() < deep.chars().count());
        assert!(
            shown.contains(&"Enter で、この場所と名前で保存する（区切りと文字コードは今のまま）")
        );
        let short = CommandPalette::open_save_as(String::from("/tmp/a.csv"));
        assert!(texts(&short.paint(view(), colors(), DetailPane::Closed)).contains(&"/tmp/a.csv"));
    }

    /// 列の分割の段は、分け方の種類を案内の行で言い、見本の行を選んだ色を付けずに並べる。見本が無ければ 1 行の案内
    /// （ADR 0037 の決定 2）。
    #[test]
    fn the_split_stage_shows_its_kind_and_the_preview_rows() {
        use crate::column_task::ColumnTask;
        use nene_ledger_core::split_kind::SplitKind;
        let mut palette = CommandPalette::open();
        palette.enter_columns(ColumnTask::Split(SplitKind::Widths));
        let empty = palette.paint(view(), colors(), DetailPane::Closed);
        let shown = texts(&empty);
        assert!(shown.contains(&"字の数をカンマで並べる（例: 3,5,2）"));
        assert!(shown.contains(&"Enter で右に列を足す（元の列は残る）· Tab で分け方: 固定幅"));
        assert!(shown.contains(&"打つと、見えている行の分け方をここに見せます"));
        palette.insert_text("2");
        palette.set_preview(vec![String::from("2026 → 20 ｜ 26")]);
        let commands = palette.paint(view(), colors(), DetailPane::Closed);
        assert!(texts(&commands).contains(&"2026 → 20 ｜ 26"));
        let row = PaletteLayout::new(view(), &palette).row(0);
        assert!(!fills(&commands, colors().selection()).contains(&row));
        let mut join = CommandPalette::open();
        join.enter_columns(ColumnTask::Join);
        assert!(
            texts(&join.paint(view(), colors(), DetailPane::Closed))
                .contains(&"区切りを打たなければ、そのままつなぎます")
        );
    }

    /// 書き出しの段は、面の名前と今の値を 2 列で見せ、案内の行で「今のファイルは変えない」と言う。書き出す先の欄は、
    /// 選んだ形式を言う（ADR 0036 の決定 1・2）。
    #[test]
    fn the_export_stage_shows_each_value_and_says_the_file_is_left_alone() {
        let format = ExportFormat::starting(
            nene_ledger_core::text_format::TextFormat::new(
                nene_ledger_core::text_encoding::TextEncoding::ShiftJis,
                nene_ledger_core::dialect::Dialect::rfc4180(),
            ),
            Some(nene_ledger_core::line_ending::LineEnding::Lf),
        );
        let mut palette = CommandPalette::open();
        palette.enter_export(format);
        let commands = palette.paint(view(), colors(), DetailPane::Closed);
        let shown = texts(&commands);
        for wanted in [
            "文字コード",
            "Shift_JIS（CP932）",
            "区切り",
            "カンマ",
            "改行",
            "LF",
            "引用符",
            "必要なときだけ",
            "この形式で書き出す…",
            "Enter か ← → で値を替える · 今のファイルは変えません",
        ] {
            assert!(shown.contains(&wanted), "{wanted} in {shown:?}");
        }
        let target = CommandPalette::open_export_to(String::from("/tmp/a.csv"), format);
        assert!(
            texts(&target.paint(view(), colors(), DetailPane::Closed)).contains(
                &"Enter で書き出す（Shift_JIS（CP932） · カンマ · LF · 引用符 必要なときだけ）"
            )
        );
    }

    /// 2 段目の文言と印：文字コードの日本語の注・今の配色の印・見出しの段の案内・このアプリについては選ぶ色を付けない
    /// （GitHub Issue #312）。
    #[test]
    fn second_steps_say_what_each_choice_is() {
        let current = ReadingChoice::Encoding(TextEncoding::Utf8);
        let mut encodings = CommandPalette::open();
        encodings.enter_reading(ReadingAspect::Encoding, current);
        let shown_encodings = encodings.paint(view(), colors(), DetailPane::Closed);
        let texts_now = texts(&shown_encodings);
        assert!(
            texts_now.contains(&"今の読み方 · 多くのソフトの標準"),
            "{texts_now:?}"
        );
        assert!(texts_now.contains(&"英字で絞る（例: sjis, utf8）"));
        let mut headers = CommandPalette::open();
        headers.enter_reading(ReadingAspect::Header, ReadingChoice::Header(None));
        let shown_headers = headers.paint(view(), colors(), DetailPane::Closed);
        assert!(texts(&shown_headers).contains(&"行の番号で絞る（例: 2・2-3）"));
        let mut themes = CommandPalette::open();
        typed_into(&mut themes, "haishoku");
        let _entered = themes.handle(Intent::Confirm, 1);
        let shown_themes = themes.paint(view(), colors(), DetailPane::Closed);
        assert!(
            texts(&shown_themes)
                .iter()
                .any(|text| text.starts_with("今の配色 · "))
        );
        let mut about = CommandPalette::open();
        typed_into(&mut about, "about");
        let _opened = about.handle(Intent::Confirm, 0);
        let shown_about = about.paint(view(), colors(), DetailPane::Closed);
        let first_row = PaletteLayout::new(view(), &about).row(0);
        assert!(!fills(&shown_about, colors().selection()).contains(&first_row));
    }

    fn typed_into(palette: &mut CommandPalette, text: &str) {
        for character in text.chars() {
            palette.handle(Intent::Type(character), 0);
        }
    }

    #[test]
    fn structure_list_distinguishes_waiting_failure_partial_and_empty_results() {
        use crate::structure_check::StructureCheck;
        use crate::structure_counts::StructureCounts;
        let mut partial = StructureCounts::empty();
        partial.skip();
        for check in [
            StructureCheck::Unasked,
            StructureCheck::Counting,
            StructureCheck::Failed,
            StructureCheck::Edited,
            StructureCheck::Stale,
            StructureCheck::Counted(StructureCounts::empty()),
            StructureCheck::Counted(partial),
        ] {
            let mut palette = CommandPalette::open();
            palette.enter_problems(check);
            let commands = palette.paint(view(), colors(), DetailPane::Closed);
            assert!(texts(&commands).contains(
                &crate::structure_wording::check_message(Language::Japanese, check).as_str()
            ));
            assert!(palette.items().is_empty());
        }
    }
    #[test]
    fn roundtrip_warning_shows_count_and_both_choices() {
        let palette = CommandPalette::open_roundtrip_warning(
            Language::Japanese,
            12,
            crate::write_kind::WriteKind::Export,
            nene_ledger_core::text_encoding::TextEncoding::ShiftJis,
        );
        let commands = palette.paint(view(), colors(), DetailPane::Closed);
        let labels = texts(&commands);
        assert!(labels.iter().any(|text| text.contains("12 セル")));
        assert!(labels.contains(&"書き出しをやめる"));
        assert!(labels.contains(&"字が変わる可能性を確認して書き出す"));
    }
    #[test]
    fn save_roundtrip_warning_names_saving_and_both_choices() {
        let palette = CommandPalette::open_roundtrip_warning(
            Language::Japanese,
            2,
            crate::write_kind::WriteKind::Save,
            nene_ledger_core::text_encoding::TextEncoding::EucJp,
        );
        let commands = palette.paint(view(), colors(), DetailPane::Closed);
        let labels = texts(&commands);
        assert!(labels.iter().any(|text| text.contains("2 セル")));
        assert!(labels.iter().any(|text| text.starts_with("EUC-JPの保存")));
        assert!(labels.contains(&"保存をやめる"));
        assert!(labels.contains(&"字が変わる可能性を確認して保存する"));
        assert!(!labels.iter().any(|text| text.contains("書き出し")));
    }

    /// 表示言語を替えると、欄の案内・見出し・候補が無いときの知らせ・右の字がその言語になる（ADR 0011・GitHub Issue #795）。
    #[test]
    fn the_palette_speaks_the_display_language() {
        let shows = |palette: &CommandPalette, wanted: &str| {
            texts(&palette.paint(view(), colors(), DetailPane::Open)).contains(&wanted)
        };
        let mut palette = CommandPalette::open();
        palette.set_language(Language::English);
        assert!(shows(
            &palette,
            "Type what you want to do (e.g. save, replace, encoding)"
        ));
        assert!(shows(&palette, "Frequently used") && shows(&palette, "File"));
        assert!(!shows(&palette, "よく使う"));
        typed_into(&mut palette, "zzzz");
        assert!(shows(&palette, "No command matches “zzzz”"));
        palette.set_language(Language::Korean);
        assert!(shows(&palette, "“zzzz”에 맞는 작업 없음"));
        // キーの一覧と「このアプリについて」も同じ言語で。
        let mut keys = CommandPalette::open();
        keys.set_language(Language::Spanish);
        typed_into(&mut keys, "keys");
        keys.handle(Intent::Confirm, 0);
        typed_into(&mut keys, "f6");
        assert!(shows(
            &keys,
            "Alternar la escritura entre la celda y el panel de detalles"
        ));
    }

    /// どの表示言語でも、条件の札は名前を配置と同じ言語で描き、探す段と置換の段の案内はいちばん狭いパレットに収まる
    /// 長さ（札の幅と当たり判定が文言で決まるので・ADR 0011）。
    #[test]
    fn the_find_steps_fit_and_mark_their_chips_in_every_language() {
        let options = FindOptions::standard();
        for language in Language::ALL {
            for mut palette in [
                CommandPalette::open_find("b", options),
                CommandPalette::open_replace("b", "", options),
            ] {
                palette.set_language(language);
                let commands = palette.paint(view(), colors(), DetailPane::Closed);
                assert_marks(&palette, &commands, options);
                let widest = texts(&commands)
                    .into_iter()
                    .map(display_columns)
                    .max()
                    .unwrap_or(0);
                assert!(widest <= GUIDE_COLUMNS, "{language:?} {widest} 桁");
            }
        }
        let mut replace = CommandPalette::open_replace("b", "", options);
        replace.set_language(Language::TraditionalChinese);
        let commands = replace.paint(view(), colors(), DetailPane::Closed);
        let shown = texts(&commands);
        assert!(shown.contains(&"尋找") && shown.contains(&"取代為"));
        assert!(shown.contains(&"Enter 取代並到下一個 · Alt+A 全部 · Tab 切換輸入欄"));
    }
}
