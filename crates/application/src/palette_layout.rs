//! コマンドパレットの配置（物理画素）。描画とクリックの当たり判定が同じ配置を使う。

use nene_ledger_core::display_width::display_columns;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_find_word::PaletteFindWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::pixel_size::PixelSize;
use nene_ledger_core::table_layout::TableLayout;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::command_palette::CommandPalette;
use crate::find_toggle::FindToggle;
use crate::palette_item::PaletteItem;
use crate::palette_mode::PaletteMode;
use crate::window_view::WindowView;

/// 幅の下限と上限（窓の幅の半分をこの間に収める）。
const MIN_WIDTH: u32 = 480;
const MAX_WIDTH: u32 = 640;
/// タイトルバーとの空き・窓の端との空き。
const MARGIN: u32 = 8;
/// 内側の余白。
const PADDING: u32 = 12;
/// 一度に見せる候補の数の上限。
const MAX_ROWS: u32 = 10;
/// 選んだ候補をその場で試す段（配色・読み方・判別の候補）で一度に見せる候補の数の上限。箱を低くして、試した表の上を
/// 見せる（GitHub Issue #311）。
const TRIAL_ROWS: u32 = 6;
/// 操作の一覧を何も打たずに見ている間（最初の画面と分類の段）に見せる行の数の上限（GitHub Issue #1448）。
const BROWSE_ROWS: u32 = 17;
/// 条件の札の内側の左右の余白と、札の間の空き。
pub const CHIP_PAD: u32 = 6;
const CHIP_GAP: u32 = 6;
/// 条件の札の上下の空き（行の高さから引く）。
const CHIP_INSET: u32 = 3;

/// 検索と置換の段の条件の札（名前の語・キー・切り替え）。名前は「区別する」側にそろえて固定し、オンとオフは札の塗りと印で
/// 見せる（GitHub Issue #288）。上の行に 3 つ、下の行に 2 つ。名前は [`chip_name`] で表示言語の文言にする。
pub const FIND_CHIPS: [(PaletteFindWord, &str, FindToggle); 5] = [
    (PaletteFindWord::MatchCase, "Alt+C", FindToggle::Case),
    (PaletteFindWord::WholeCell, "Alt+W", FindToggle::WholeCell),
    (PaletteFindWord::Regex, "Alt+R", FindToggle::Regex),
    (PaletteFindWord::MatchWidth, "Alt+Z", FindToggle::Width),
    (PaletteFindWord::MatchKana, "Alt+K", FindToggle::Kana),
];

/// 言語 `language` での、条件の札の名前。札の幅（当たり判定）と描く字が、同じこの文言から決まる（ADR 0011）。
#[must_use]
pub const fn chip_name(language: Language, word: PaletteFindWord) -> &'static str {
    wording::text(language, Word::Palette(PaletteWord::Find(word)))
}
/// 上の行に置く札の数。
const FIRST_ROW_CHIPS: usize = 3;
/// 札の名前の前に空ける、オンの印（✓）の桁。
pub const CHIP_MARK_COLUMNS: u32 = 2;

/// コマンドパレットの配置。窓の上の中央に重ね、上に検索欄、配色の段なら試しの案内、その下に候補の行。
/// 字は窓の部品の大きさで、表の拡大には従わない（ADR 0020）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteLayout {
    panel: PixelRect,
    field: PixelRect,
    second: Option<PixelRect>,
    hint: Option<PixelRect>,
    chips: Option<[PixelRect; 5]>,
    list_top: u32,
    row_height: u32,
    pinned: usize,
    first: usize,
    visible: usize,
}

impl PaletteLayout {
    /// 窓 `view` での、パレット `palette` の配置。選んでいる候補が見えるように、先頭の候補をずらす。
    #[must_use]
    pub fn new(view: WindowView, palette: &CommandPalette) -> Self {
        let metrics = view.metrics();
        let top = view
            .chrome()
            .title_bar()
            .size()
            .height()
            .saturating_add(metrics.px(MARGIN));
        if let Some(anchor) = palette.column_anchor() {
            return Self::at(
                view,
                palette,
                anchor
                    .y()
                    .min(view.size().height().saturating_sub(metrics.px(120))),
            );
        }
        let layout = Self::at(view, palette, top);
        // 選んだ候補をその場で試す段は、試した表の先頭の行が見えるように、いつも窓の下へ寄せる（GitHub Issue #311）。
        if !palette.is_low() && !palette.mode().tries_the_selection() {
            return layout;
        }
        // 窓の下へ寄せる（GitHub Issue #286）。状態の行（行目・列目・件数）は覆わず、その上に上と同じ空きを空ける
        // （#300）。窓より高ければ上のまま。
        let height = layout.panel.size().height();
        let status = TableLayout::row_height_for(metrics);
        let low = view
            .size()
            .height()
            .saturating_sub(status)
            .saturating_sub(metrics.px(MARGIN))
            .saturating_sub(height);
        if low > top {
            layout.shifted(low.saturating_sub(top))
        } else {
            layout
        }
    }

    /// 縦に `down` 画素ずらした配置（候補の数は上に置いたときと同じ）。
    fn shifted(self, down: u32) -> Self {
        let move_rect = |area: PixelRect| {
            PixelRect::new(
                PixelPoint::new(area.origin().x(), area.origin().y().saturating_add(down)),
                area.size(),
            )
        };
        Self {
            panel: move_rect(self.panel),
            field: move_rect(self.field),
            second: self.second.map(move_rect),
            hint: self.hint.map(move_rect),
            chips: self.chips.map(|chips| chips.map(move_rect)),
            list_top: self.list_top.saturating_add(down),
            ..self
        }
    }

    fn horizontal(view: WindowView, palette: &CommandPalette, margin: u32) -> (u32, u32) {
        let size = view.size();
        let metrics = view.metrics();
        let width = if palette.choosing_column_query() {
            let summary_width = palette.summary_visible().map_or(0, |_| {
                palette
                    .preview()
                    .iter()
                    .map(|text| display_columns(text))
                    .max()
                    .unwrap_or(0)
                    .saturating_mul(metrics.half_width())
                    .saturating_add(metrics.px(36))
            });
            metrics.px(310).max(summary_width)
        } else {
            (size.width() / 2).clamp(metrics.px(MIN_WIDTH), metrics.px(MAX_WIDTH))
        }
        .min(size.width().saturating_sub(margin.saturating_mul(2)));
        let spare = size.width().saturating_sub(width);
        let default_left = if matches!(
            palette.mode(),
            PaletteMode::Find | PaletteMode::Replace { .. }
        ) {
            spare.saturating_sub(margin)
        } else {
            spare / 2
        };
        let left = palette.column_anchor().map_or(default_left, |point| {
            point.x().min(spare.saturating_sub(margin))
        });
        (left, width)
    }

    fn rows_that_fit(palette: &CommandPalette, room: u32, row_height: u32) -> usize {
        let most = if palette.mode().tries_the_selection() {
            TRIAL_ROWS
        } else if palette.choosing_column_query() && !palette.choosing_values() {
            // 見出しの操作は窓に収まるだけ並べ、最後の列要約まで最初から見せる。
            u32::MAX
        } else if palette.browsing() {
            BROWSE_ROWS
        } else {
            MAX_ROWS
        };
        let fit = (room / row_height.max(1)).clamp(1, most);
        let count = u32::try_from(palette.items().len())
            .unwrap_or(u32::MAX)
            .max(least_rows(palette.mode()));
        usize::try_from(count.min(fit)).unwrap_or(1)
    }
    /// 上の端を `top` に置いた配置。
    fn at(view: WindowView, palette: &CommandPalette, top: u32) -> Self {
        let size = view.size();
        let metrics = view.metrics();
        let line = metrics.line_height();
        let (field_height, row_height) = (
            line.saturating_add(metrics.px(
                if matches!(palette.mode(), PaletteMode::Replace { .. }) {
                    8
                } else {
                    16
                },
            )),
            line.saturating_add(metrics.px(8)),
        );
        let (margin, padding) = (metrics.px(MARGIN), metrics.px(PADDING));
        let (left, width) = Self::horizontal(view, palette, margin);
        let inner_left = left.saturating_add(padding);
        let inner_width = width.saturating_sub(padding.saturating_mul(2));
        let field = rect(
            inner_left,
            top.saturating_add(padding),
            inner_width,
            field_height,
        );
        let (second, hint) =
            below_field(palette.mode(), field, (row_height, padding), size.height());
        let list_top = second
            .or(hint)
            .map_or(bottom(field), bottom)
            .saturating_add(padding / 2);
        let room = size
            .height()
            .saturating_sub(list_top)
            .saturating_sub(margin.saturating_mul(6));
        let visible = Self::rows_that_fit(palette, room, row_height);
        let pinned = if palette.choosing_values() && visible > 3 {
            3
        } else {
            0
        };
        let first = first_shown(palette, visible, pinned);
        palette.remember_top(first);
        let list_height = row_height.saturating_mul(u32::try_from(visible).unwrap_or(1));
        let height = list_top
            .saturating_add(list_height)
            .saturating_add(padding)
            .saturating_sub(top);
        let mut layout = Self {
            panel: rect(left, top, width, height),
            field,
            second,
            hint,
            chips: None,
            list_top,
            row_height,
            pinned,
            first,
            visible,
        };
        layout.chips = layout.place_chips(palette, metrics);
        layout
    }

    /// 検索と置換の段の条件の札の矩形（[`FIND_CHIPS`] の順）。置換の段はキーの案内の行の下から。行が足りなければ `None`。
    /// 札の幅は、パレット `palette` の表示言語の名前で決める。
    fn place_chips(
        &self,
        palette: &CommandPalette,
        metrics: GlyphMetrics,
    ) -> Option<[PixelRect; 5]> {
        let first_row = match palette.mode() {
            PaletteMode::Find => 0,
            PaletteMode::Replace { .. } => 1,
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
            | PaletteMode::SaveAs { .. } => return None,
        };
        if self.visible < first_row + 2 {
            return None;
        }
        let half = metrics.half_width();
        let (pad, gap, inset) = (
            metrics.px(CHIP_PAD),
            metrics.px(CHIP_GAP),
            metrics.px(CHIP_INSET),
        );
        let mut chips = [PixelRect::new(PixelPoint::new(0, 0), PixelSize::new(0, 0)); 5];
        let mut left = self.field.origin().x();
        for (index, &(word, key, _)) in FIND_CHIPS.iter().enumerate() {
            let name = chip_name(palette.language(), word);
            let slot = if index < FIRST_ROW_CHIPS {
                first_row
            } else {
                first_row + 1
            };
            if index == FIRST_ROW_CHIPS {
                left = self.field.origin().x();
            }
            let row = self.row(slot);
            let columns = CHIP_MARK_COLUMNS
                .saturating_add(display_columns(name))
                .saturating_add(1)
                .saturating_add(display_columns(key));
            let width = columns
                .saturating_mul(half)
                .saturating_add(pad.saturating_mul(2));
            if let Some(chip) = chips.get_mut(index) {
                *chip = rect(
                    left,
                    row.origin().y().saturating_add(inset),
                    width,
                    row.size().height().saturating_sub(inset.saturating_mul(2)),
                );
            }
            left = left.saturating_add(width).saturating_add(gap);
        }
        Some(chips)
    }

    /// 検索と置換の段の条件の札（[`FIND_CHIPS`] の順）。ほかの段と、行が足りない低い窓は `None`。
    #[must_use]
    pub fn chips(&self) -> Option<[PixelRect; 5]> {
        self.chips
    }

    /// 窓の中の位置 `at` の条件の札の切り替え。札の外なら `None`。
    #[must_use]
    pub fn toggle_at(&self, at: PixelPoint) -> Option<FindToggle> {
        let chips = self.chips?;
        chips
            .iter()
            .zip(FIND_CHIPS)
            .find(|&(&chip, _)| contains(chip, at))
            .map(|(_, (_, _, toggle))| toggle)
    }

    /// パレットの面。
    #[must_use]
    pub fn panel(&self) -> PixelRect {
        self.panel
    }

    /// 検索欄。
    #[must_use]
    pub fn field(&self) -> PixelRect {
        self.field
    }

    /// 置換の段の 2 つ目の欄（置き換える文字）。ほかの段は `None`。
    #[must_use]
    pub fn second(&self) -> Option<PixelRect> {
        self.second
    }

    /// 窓の中の位置 `at` が、置換の段のどちらの欄か（`Some(true)` は置き換える欄）。欄の外なら `None`。
    #[must_use]
    pub fn field_at(&self, at: PixelPoint) -> Option<bool> {
        if contains(self.field, at) {
            Some(false)
        } else {
            self.second
                .filter(|&second| contains(second, at))
                .map(|_| true)
        }
    }

    /// 配色の段の、試しの案内の行。
    #[must_use]
    pub fn hint(&self) -> Option<PixelRect> {
        self.hint
    }

    /// 見せている最初の候補の番目。
    #[must_use]
    pub fn first(&self) -> usize {
        self.first
    }

    /// 見せている候補の数（候補が無ければ、その知らせの 1 行）。
    #[must_use]
    pub fn visible(&self) -> usize {
        self.visible
    }

    /// 見せている `slot` 行目（0 から）の矩形。
    #[must_use]
    pub fn row(&self, slot: usize) -> PixelRect {
        let offset = self
            .row_height
            .saturating_mul(u32::try_from(slot).unwrap_or(u32::MAX));
        rect(
            self.field.origin().x(),
            self.list_top.saturating_add(offset),
            self.field.size().width(),
            self.row_height,
        )
    }

    /// 値の選択では適用・キャンセル・すべて選択を上端に固定する。
    pub(crate) fn item_index(&self, slot: usize) -> usize {
        if slot < self.pinned {
            slot
        } else {
            self.first.saturating_add(slot)
        }
    }

    /// 窓の中の位置 `at` の候補の番目。候補の行の外なら `None`。
    #[must_use]
    pub fn item_at(&self, at: PixelPoint) -> Option<usize> {
        (0..self.visible)
            .find(|&slot| contains(self.row(slot), at))
            .map(|slot| self.item_index(slot))
    }

    /// 位置 `at` がパレットの面の中か。
    #[must_use]
    pub fn contains(&self, at: PixelPoint) -> bool {
        contains(self.panel, at)
    }
}

/// 見せる最初の候補の番目。前に描いたときの先頭（`CommandPalette::top`）のまま、選びが見せている所の外へ出たときだけ
/// 送る：上へ出れば選びが最初の行に（すぐ上が見出しなら見出しも見せる）、下へ出れば選びが最後の行に来るように。選びが
/// 下に張り付いたまま上へ戻るとき、表示まで一緒に動かさない（施主・GitHub Issue #434）。
fn first_shown(palette: &CommandPalette, visible: usize, pinned: usize) -> usize {
    let items = palette.items();
    let selected = palette.selected();
    let most = items.len().saturating_sub(visible);
    let mut first = palette.top().min(most);
    let heading_above = selected
        .checked_sub(1)
        .filter(|&above| matches!(items.get(above), Some(PaletteItem::Heading(_))));
    let wanted_top = heading_above.unwrap_or(selected).saturating_sub(pinned);
    if wanted_top < first {
        first = wanted_top;
    }
    if selected >= first.saturating_add(visible) {
        first = selected.saturating_add(1).saturating_sub(visible);
    }
    first
}

/// 欄の下に置く物：置換の段の 2 つ目の欄（置き換える文字・探す欄の下に同じ大きさで・GitHub Issue #287）と、試しの
/// 案内の行（配色・読み方・判別の候補）。
fn below_field(
    mode: PaletteMode,
    field: PixelRect,
    (row_height, padding): (u32, u32),
    window_height: u32,
) -> (Option<PixelRect>, Option<PixelRect>) {
    let (left, width) = (field.origin().x(), field.size().width());
    let second = matches!(mode, PaletteMode::Replace { .. }).then(|| {
        rect(
            left,
            bottom(field).saturating_add(padding / 2),
            width,
            field.size().height(),
        )
    });
    let hint = mode.has_hint().then(|| {
        let rows = if mode == PaletteMode::EncodingIssues {
            (window_height
                .saturating_sub(bottom(field))
                .saturating_sub(row_height)
                .saturating_sub(padding.saturating_mul(2))
                / row_height.max(1))
            .clamp(1, 5)
        } else {
            1
        };
        rect(left, bottom(field), width, row_height.saturating_mul(rows))
    });
    (second, hint)
}

fn rect(left: u32, top: u32, width: u32, height: u32) -> PixelRect {
    PixelRect::new(PixelPoint::new(left, top), PixelSize::new(width, height))
}

/// 候補が無くても取る行の数。知らせの 1 行、探す段は条件の 2 行、置換の段は置き換え方のキーと条件の 3 行（ADR 0030 の
/// 決定 3・6・GitHub Issue #199）。
fn least_rows(mode: PaletteMode) -> u32 {
    match mode {
        PaletteMode::Replace { .. } => 3,
        PaletteMode::Find => 2,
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
        | PaletteMode::SaveAs { .. } => 1,
    }
}

fn bottom(rect: PixelRect) -> u32 {
    rect.origin().y().saturating_add(rect.size().height())
}

fn contains(rect: PixelRect, at: PixelPoint) -> bool {
    let (left, top) = (rect.origin().x(), rect.origin().y());
    (left..left.saturating_add(rect.size().width())).contains(&at.x())
        && (top..top.saturating_add(rect.size().height())).contains(&at.y())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Intent;
    use nene_ledger_core::find_options::FindOptions;
    use nene_ledger_core::glyph_metrics::GlyphMetrics;
    use nene_ledger_core::window_placement::WindowPlacement;

    fn view(width: u32, height: u32) -> WindowView {
        WindowView::new(
            PixelSize::new(width, height),
            GlyphMetrics::new(8, 20, 15),
            WindowPlacement::Normal,
            None,
        )
    }

    #[test]
    fn the_panel_sits_at_the_top_center_below_the_title_bar() {
        let layout = PaletteLayout::new(view(1024, 640), &CommandPalette::open());
        // 幅は窓の半分 512（480〜640）。タイトルバー 35 の下 8。検索欄 36・行 28。
        assert_eq!(layout.panel().origin(), PixelPoint::new(256, 43));
        assert_eq!(layout.panel().size().width(), 512);
        assert_eq!(layout.field(), rect(268, 55, 488, 36));
        assert_eq!(layout.hint(), None);
        // 何も打っていない最初の画面は 17 行まで（GitHub Issue #1448）。
        assert_eq!(layout.visible(), 17);
        assert_eq!(layout.row(0), rect(268, 97, 488, 28));
    }

    #[test]
    fn column_summary_fits_in_the_menu_and_scrolls_in_a_short_window() {
        let menu = CommandPalette::column_menu(1, nene_ledger_core::language::Language::English);
        let count = menu.items().len();
        assert_eq!(PaletteLayout::new(view(1024, 640), &menu).visible(), count);
        assert!(PaletteLayout::new(view(1024, 260), &menu).visible() < count);
    }

    #[test]
    fn search_panels_leave_the_left_columns_visible() {
        let options = nene_ledger_core::find_options::FindOptions::standard();
        for state in [
            CommandPalette::open_find("a", options),
            CommandPalette::open_replace("a", "b", options),
        ] {
            let panel = PaletteLayout::new(view(1024, 640), &state).panel();
            assert_eq!(panel.origin().x() + panel.size().width(), 1016);
            assert_eq!(panel.origin().x(), 504);
        }
    }

    #[test]
    fn clicks_find_the_row_or_the_panel() {
        let layout = PaletteLayout::new(view(1024, 640), &CommandPalette::open());
        assert_eq!(layout.item_at(PixelPoint::new(300, 97 + 28 + 3)), Some(1));
        assert_eq!(layout.item_at(PixelPoint::new(300, 60)), None);
        assert!(layout.contains(PixelPoint::new(300, 60)));
        assert!(!layout.contains(PixelPoint::new(10, 60)));
    }

    #[test]
    fn the_width_stays_between_its_bounds_and_inside_the_window() {
        // 狭い窓・広い窓では 480〜640 に収め、窓より広くしない。
        assert_eq!(
            PaletteLayout::new(view(1600, 640), &CommandPalette::open())
                .panel()
                .size()
                .width(),
            640
        );
        assert_eq!(
            PaletteLayout::new(view(400, 640), &CommandPalette::open())
                .panel()
                .size()
                .width(),
            384
        );
    }

    #[test]
    fn the_theme_list_scrolls_to_keep_the_selection_visible() {
        let mut palette = CommandPalette::open();
        for character in "theme".chars() {
            palette.handle(Intent::Type(character), 0);
        }
        palette.handle(Intent::Confirm, 50);
        let layout = PaletteLayout::new(view(1024, 640), &palette);
        assert!(layout.hint().is_some());
        // 試す段は候補を 6 行に詰め、窓の下（状態の行の上）に置いて、試した表の上を見せる（GitHub Issue #311）。
        assert_eq!(layout.visible(), 6);
        let status = TableLayout::row_height_for(view(1024, 640).metrics());
        assert_eq!(bottom(layout.panel()), 640 - status - 8);
        // 50 番目が最後の行に見える。
        assert_eq!(layout.first(), 45);
        assert_eq!(layout.item_at(layout.row(5).origin()), Some(50));
        // 低い窓では候補の数を減らす（少なくとも 1）。
        assert_eq!(PaletteLayout::new(view(1024, 200), &palette).visible(), 1);
    }

    #[test]
    fn a_lowered_panel_sits_at_the_bottom_with_the_same_rows() {
        let mut palette = CommandPalette::open_find("x", FindOptions::standard());
        let high = PaletteLayout::new(view(1024, 640), &palette);
        palette.set_low(true);
        let low = PaletteLayout::new(view(1024, 640), &palette);
        // 状態の行（行の高さ）の上に、上と同じ空き 8。大きさと候補の数は変えない。
        let status = TableLayout::row_height_for(view(1024, 640).metrics());
        assert_eq!(bottom(low.panel()), 640 - status - 8);
        assert_eq!(low.panel().size(), high.panel().size());
        assert_eq!(low.visible(), high.visible());
        let down = low.panel().origin().y() - high.panel().origin().y();
        assert_eq!(low.field().origin().y(), high.field().origin().y() + down);
        assert_eq!(low.row(0).origin().y(), high.row(0).origin().y() + down);
        // 窓より高い箱は上のまま。
        let short = PaletteLayout::new(view(1024, 120), &palette);
        assert_eq!(short.panel().origin().y(), 43);
    }

    /// 条件の札は、いちばん狭いパレットでも欄の幅に収まり、押した札の切り替えが分かる。低い窓とほかの段には無い
    /// （GitHub Issue #288）。
    #[test]
    fn the_condition_chips_fit_and_answer_clicks() {
        for palette in [
            CommandPalette::open_find("x", FindOptions::standard()),
            CommandPalette::open_replace("x", "", FindOptions::standard()),
        ] {
            // 窓が狭いとパレットはいちばん狭い 480。
            let layout = PaletteLayout::new(view(600, 640), &palette);
            assert_eq!(layout.panel().size().width(), 480);
            let chips = layout.chips().unwrap();
            assert_chips_inside(&layout, chips);
            // 上の行に 3 つ、下の行に 2 つ。
            assert_eq!(chips[0].origin().y(), chips[2].origin().y());
            assert!(chips[3].origin().y() > chips[2].origin().y());
            assert_eq!(PaletteLayout::new(view(1024, 120), &palette).chips(), None);
        }
        assert_eq!(
            PaletteLayout::new(view(1024, 640), &CommandPalette::open()).chips(),
            None
        );
    }

    /// 札が欄の幅とパレットの面に収まり、押した札の切り替えが分かる。欄の上は札ではない。
    fn assert_chips_inside(layout: &PaletteLayout, chips: [PixelRect; 5]) {
        let field = layout.field();
        let right = field.origin().x() + field.size().width();
        for (chip, (_, _, toggle)) in chips.into_iter().zip(FIND_CHIPS) {
            assert!(chip.origin().x() + chip.size().width() <= right);
            assert!(layout.contains(chip.origin()));
            assert_eq!(layout.toggle_at(chip.origin()), Some(toggle));
        }
        assert_eq!(layout.toggle_at(field.origin()), None);
    }

    /// 2 つのファイルへの書き出しの確認は、集計の行が見せる行より多ければ、ほかの段と同じく ↓ で送れる（GitHub Issue #1454）。
    #[test]
    fn a_long_check_split_page_scrolls_like_other_pages() {
        use crate::cursor_step::CursorStep;
        use crate::intent::Intent;
        use crate::selection_mode::SelectionMode;
        let mut palette = CommandPalette::open();
        palette.edit_checks(alloc::string::String::from(":check-split sum 2 by 3"));
        palette.set_preview((0..30_u32).map(|line| alloc::format!("{line}")).collect());
        let first = |open: &CommandPalette| PaletteLayout::new(view(1024, 640), open).first();
        assert_eq!(first(&palette), 0);
        let visible = PaletteLayout::new(view(1024, 640), &palette).visible();
        assert!(visible < 30, "{visible}");
        for _ in 0..29_u32 {
            palette.handle(
                Intent::Move {
                    step: CursorStep::Down,
                    mode: SelectionMode::Collapse,
                },
                0,
            );
        }
        assert_eq!(palette.selected(), 29);
        assert_eq!(first(&palette), 30 - visible);
    }

    /// 選びが見せている所の中にある間は、表示を動かさない。下に張り付いた後に ↑ で戻っても、選びだけが上へ動く。上へ
    /// 出れば、すぐ上の見出しも見えるように送る（施主・GitHub Issue #434）。
    #[test]
    fn the_view_stays_while_the_selection_moves_inside_it() {
        use crate::cursor_step::CursorStep;
        use crate::intent::Intent;
        use crate::selection_mode::SelectionMode;
        let moving = |step| Intent::Move {
            step,
            mode: SelectionMode::Collapse,
        };
        // 最初の画面は 1 画面に収まるので、17 行より長い「行と列」の分類の段で確かめる（GitHub Issue #1448）。
        let mut palette = CommandPalette::open();
        let rows_columns = palette
            .items()
            .iter()
            .position(|item| {
                *item == PaletteItem::Section(crate::palette_heading::PaletteHeading::RowsColumns)
            })
            .unwrap();
        palette.click(rows_columns, 0);
        let first = |open: &CommandPalette| PaletteLayout::new(view(1024, 640), open).first();
        assert_eq!(first(&palette), 0);
        for _ in 0..20_u32 {
            palette.handle(moving(CursorStep::Down), 0);
        }
        let scrolled = first(&palette);
        assert!(scrolled > 0);
        let selected = palette.selected();
        palette.handle(moving(CursorStep::Up), 0);
        assert_eq!(first(&palette), scrolled);
        assert!(palette.selected() < selected);
        // 上へ出るまで戻ると、そこで送る。いちばん上の候補なら見出し（0 番目）まで見せる。
        palette.handle(moving(CursorStep::Top), 0);
        assert_eq!(first(&palette), 0);
    }

    /// どの表示言語の名前でも、条件の札はいちばん狭いパレットの欄の幅に収まり、押した札の切り替えが分かる
    /// （札の幅は文言で決まる・ADR 0011・GitHub Issue #795）。
    #[test]
    fn the_condition_chips_fit_in_every_language() {
        use nene_ledger_core::find_options::FindOptions;
        for language in Language::ALL {
            let mut palette = CommandPalette::open_replace("x", "", FindOptions::standard());
            palette.set_language(language);
            let layout = PaletteLayout::new(view(600, 640), &palette);
            assert_eq!(layout.panel().size().width(), 480, "{language:?}");
            assert_chips_inside(&layout, layout.chips().unwrap());
        }
        // 名前の長さが違えば、札の幅も違う。
        let width_in = |language| {
            let mut palette = CommandPalette::open_find("x", FindOptions::standard());
            palette.set_language(language);
            let chips = PaletteLayout::new(view(600, 640), &palette)
                .chips()
                .unwrap();
            chips[2].size().width()
        };
        assert!(width_in(Language::English) < width_in(Language::Japanese));
    }

    /// 何も打っていない最初の画面と分類の段は 17 行まで、打って探した結果は今までどおり 10 行まで、その場で試す段は 6 行。
    /// 低い窓では入るだけに減らし、押した位置の候補も見せている行に従う（GitHub Issue #1448）。
    #[test]
    fn browsing_shows_up_to_seventeen_rows() {
        use crate::palette_heading::PaletteHeading;
        let mut rows_columns = CommandPalette::open();
        let row = rows_columns
            .items()
            .iter()
            .position(|item| *item == PaletteItem::Section(PaletteHeading::RowsColumns))
            .unwrap();
        rows_columns.click(row, 0);
        let mut searching = CommandPalette::open();
        searching.handle(Intent::Type('e'), 0);
        let mut trying = CommandPalette::open();
        for character in "theme".chars() {
            trying.handle(Intent::Type(character), 0);
        }
        trying.handle(Intent::Confirm, 0);
        let first_screen = CommandPalette::open();
        let visible = |height: u32, palette: &CommandPalette| {
            PaletteLayout::new(view(1024, height), palette).visible()
        };
        assert_eq!(visible(1200, &first_screen), 17);
        assert_eq!(visible(1200, &rows_columns), 17);
        assert_eq!(visible(1200, &searching), 10);
        assert_eq!(visible(1200, &trying), 6);
        assert_eq!(visible(400, &first_screen), 9);
        assert_eq!(visible(400, &rows_columns), 9);
        // 低い窓で分類の段を下まで送ると、押した位置の候補も送った先の行。
        rows_columns.handle(
            Intent::Move {
                step: crate::cursor_step::CursorStep::Bottom,
                mode: crate::selection_mode::SelectionMode::Collapse,
            },
            0,
        );
        let layout = PaletteLayout::new(view(1024, 400), &rows_columns);
        let last = layout.row(layout.visible() - 1);
        let center = PixelPoint::new(
            last.origin().x() + 4,
            last.origin().y() + last.size().height() / 2,
        );
        assert_eq!(layout.item_at(center), Some(rows_columns.items().len() - 1));
    }
}
