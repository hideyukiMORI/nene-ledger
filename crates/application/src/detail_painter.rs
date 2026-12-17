//! 詳細ペイン（カーソルのセルの全文）を描画命令に変える（VIEW-07）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nene_ledger_core::char_advances::{CharAdvances, SUBPIXELS};
use nene_ledger_core::color::Color;
use nene_ledger_core::display_width::display_columns;
use nene_ledger_core::draw_command::DrawCommand;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::json_layout::pretty_json;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette::Palette;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::pixel_size::PixelSize;
use nene_ledger_core::table_detail_word::TableDetailWord;
use nene_ledger_core::table_layout::{GRID_LINE, TableLayout};
use nene_ledger_core::table_record_word::TableRecordWord;
use nene_ledger_core::table_word::TableWord;
use nene_ledger_core::text_caret::TextCaret;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::text_role::TextRole;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::cell_display::{fitted_measured, mark_legend};
use crate::client_bands::{ClientBands, DETAIL_PADDING, DETAIL_RULE};
use crate::detail_content::DetailContent;
use crate::detail_place::DetailPlace;
use crate::record_context_layout::RecordContextLayout;
use crate::record_preview::RecordPreview;
use crate::shown_body::ShownBody;
use crate::status_line::{byte_encoding_name, group_digits};
use crate::text_wrap::{caret_piece, caret_place, char_at, index_at, wrap};

/// 本文の左の帯の太さ（カーソルの枠と同じ青。このペインがカーソルのセルの拡大だと示す）。
const BAR: u32 = 3;
/// 文字の左端（帯 3 ＋ 空き 9）。
const TEXT_LEFT: u32 = 12;
/// 右の余白。字の幅は近似で測るので広めにとる。
const RIGHT_PADDING: u32 = 16;
/// ペインで直している間のカーソルの棒の幅（画素・100% のとき・GitHub Issue #458）。
const CARET: u32 = 2;
/// IME の確定前の字の下線の太さ（画素・100% のとき・表のセルと同じ・GitHub Issue #476）。
const UNDERLINE: u32 = 1;
/// 本文のスクロールバーの幅とつまみの最小の長さ（画素・100% のとき・GitHub Issue #454）。
const PANE_SCROLLBAR: u32 = 4;
const PANE_SCROLLBAR_MIN: u32 = 12;

/// 保存形式の先頭の表現不能文字を返す判定。
pub(crate) type CheckEncoding = fn(&str, TextEncoding) -> Option<char>;
type ByteCount = (TextEncoding, CheckEncoding);

/// 詳細ペインの描画命令を、描く順に積む。上から表との境の線・見出しの行（列の名前と補助の情報・開閉の案内）・本文。
#[derive(Debug)]
pub(crate) struct DetailPainter {
    pane: PixelRect,
    metrics: GlyphMetrics,
    palette: Palette,
    encoding: ByteCount,
    commands: Vec<DrawCommand>,
    /// 本文の見せる最初の行（折り返した行の番目・GitHub Issue #454）。
    scroll: usize,
    /// ペインで直している間のカーソル（棒の前の字の数と選択・本文の値の中・GitHub Issue #458・#460）。
    caret: Option<TextCaret>,
    /// 中身の字の送り幅（カーソルの棒と選択の位置・GitHub Issue #462）。
    advances: CharAdvances,
    /// 文言の言語（案内・断り書き・補助の情報）。
    language: Language,
    /// 左の端が 2 つの表の区切りに接している。
    beside_divider: bool,
    /// 元の行を直している間の、本文の下の端の割り振りと、そこに書く行（割り振りの行と同じ順・GitHub Issue #1446）。
    context: Option<(RecordContextLayout, Vec<String>)>,
}

impl DetailPainter {
    /// 矩形 `pane`（窓の中身の中の位置）に描く。値のバイト数はファイルの文字コード `encoding` で数える。
    pub(crate) fn new(
        pane: PixelRect,
        metrics: GlyphMetrics,
        palette: Palette,
        encoding: ByteCount,
    ) -> Self {
        Self {
            pane,
            metrics,
            palette,
            encoding,
            commands: Vec::new(),
            scroll: 0,
            caret: None,
            advances: CharAdvances::uniform(metrics.half_width()),
            language: Language::Japanese,
            beside_divider: false,
            context: None,
        }
    }

    /// 左の端が区切りに接していれば、本文の左の帯を、直している間だけ描く（区切りの線が太って見えないように・
    /// GitHub #1436）。
    pub(crate) fn beside_divider(self, beside_divider: bool) -> Self {
        Self {
            beside_divider,
            ..self
        }
    }

    /// 文言を言語 `language` で出す。
    pub(crate) fn in_language(self, language: Language) -> Self {
        Self { language, ..self }
    }

    /// ペインで直している：本文の `caret` の字の前にカーソルの棒を描き、選んだ字の下を選択の色で塗り、棒が見えるように
    /// 本文を動かし、見出しの行に直し方を出す（GitHub Issue #458・#460）。
    pub(crate) fn with_caret(self, caret: Option<TextCaret>) -> Self {
        Self { caret, ..self }
    }

    /// カーソルの棒と選択の位置を、UI が測った字の送り幅 `advances` で決める（GitHub Issue #462）。
    pub(crate) fn with_advances(self, advances: CharAdvances) -> Self {
        Self { advances, ..self }
    }

    /// 本文の下の端に、割り振り `layout` の行 `lines` を薄い字で書く（読むだけ・GitHub Issue #1446）。
    pub(crate) fn with_context(self, context: Option<(RecordContextLayout, Vec<String>)>) -> Self {
        Self { context, ..self }
    }

    /// 本文を、折り返した `scroll` 行目から見せる（ペインの中のスクロール・GitHub Issue #454）。
    pub(crate) fn with_scroll(self, scroll: usize) -> Self {
        Self { scroll, ..self }
    }

    /// カーソルのセルの場所 `place` と中身 `content` の命令。
    pub(crate) fn paint(
        mut self,
        place: DetailPlace<'_>,
        content: DetailContent<'_>,
    ) -> Vec<DrawCommand> {
        let (left, top) = (self.pane.origin().x(), self.pane.origin().y());
        let width = self.pane.size().width();
        self.fill(self.pane, self.palette.background());
        self.fill(
            PixelRect::new(
                PixelPoint::new(left, top),
                PixelSize::new(width, self.metrics.px(DETAIL_RULE)),
            ),
            self.palette.border(),
        );
        let header_top = top.saturating_add(self.metrics.px(DETAIL_RULE));
        self.header(header_top, place, content);
        let body_top = header_top.saturating_add(TableLayout::row_height_for(self.metrics));
        let bottom = top.saturating_add(self.pane.size().height());
        self.fill(
            PixelRect::new(
                PixelPoint::new(left, body_top),
                PixelSize::new(self.metrics.px(BAR), bottom.saturating_sub(body_top)),
            ),
            if self.caret.is_some() {
                self.palette.cursor()
            } else if self.beside_divider {
                self.palette.background()
            } else {
                self.palette.chrome_rule()
            },
        );
        self.body(
            body_top.saturating_add(self.metrics.px(DETAIL_PADDING)),
            content,
        );
        self.context_block();
        self.commands
    }

    /// 本文の下の端：細い罫線と、前後の原本の行・保存したときの動きを 1 行ずつ、幅で切って薄い字で（GitHub Issue #1446）。
    fn context_block(&mut self) {
        let Some((layout, lines)) = self.context.take() else {
            return;
        };
        let Some(mut row_top) = layout.block_top() else {
            return;
        };
        let (left, _) = body_origin(self.pane, self.metrics);
        let width = text_width(self.pane, self.metrics);
        self.fill(
            area(left, row_top, width, self.metrics.px(GRID_LINE)),
            self.palette.grid(),
        );
        let line = ClientBands::body_line(self.metrics);
        for text in lines {
            let shown = fitted_measured(&text, width, &self.advances);
            self.text_in(
                area(left, row_top, width, line),
                shown,
                self.palette.gutter_text(),
            );
            row_top = row_top.saturating_add(line);
        }
    }

    /// 本文（直している字）の矩形。下の端に行を見せていれば、その分だけ低い。
    fn text_pane(&self) -> PixelRect {
        self.context
            .as_ref()
            .map_or(self.pane, |(layout, _)| layout.text_pane())
    }

    /// 見出しの行。背景は表の見出しの行と同じ色、下に罫線。列の名前（幅の半分まで）・補助の情報・右端に開閉の案内。
    fn header(&mut self, top: u32, place: DetailPlace<'_>, content: DetailContent<'_>) {
        let left = self.pane.origin().x();
        let width = self.pane.size().width();
        let height = TableLayout::row_height_for(self.metrics);
        let band = PixelRect::new(PixelPoint::new(left, top), PixelSize::new(width, height));
        self.fill(band, self.palette.gutter());
        self.fill(
            PixelRect::new(
                PixelPoint::new(
                    left,
                    top.saturating_add(height)
                        .saturating_sub(self.metrics.px(GRID_LINE)),
                ),
                PixelSize::new(width, self.metrics.px(GRID_LINE)),
            ),
            self.palette.grid(),
        );
        let column = wording::fill(
            self.language,
            Word::Table(TableWord::ColumnNumber),
            &[&format!("{}", place.column().saturating_add(1))],
        );
        let name = place.name().map_or_else(|| column.clone(), String::from);
        let name_left = left.saturating_add(self.metrics.px(TEXT_LEFT));
        // 字の幅は近似（半角 1・全角 2 × 数字の幅）なので、英大文字などは近似より長い。名前は幅の半分までを見せ、
        // 補助の情報は近似の 1.5 倍の所から書く（重ならないよう広めにとる）。
        let half = width / 2;
        let estimate = self.columns_width(&name);
        let name_width = estimate.saturating_add(estimate / 2).min(half);
        let line = height.saturating_sub(self.metrics.px(GRID_LINE));
        self.text_in(area(name_left, top, half, line), name, self.palette.text());
        let hint_left = self.header_hint(top, line);
        // 列の名前の後ろは全角 2 つ分空ける。
        let aux_left = name_left
            .saturating_add(name_width)
            .saturating_add(self.metrics.half_width().saturating_mul(4));

        let aux_color = if place.record_preview().is_some_and(RecordPreview::warns) {
            self.palette.danger()
        } else {
            self.palette.gutter_text()
        };
        let aux_width = hint_left
            .saturating_sub(aux_left)
            .saturating_sub(self.metrics.half_width());
        let aux = aux_text(
            self.language,
            place,
            content,
            (&column, self.encoding, &|text| {
                self.advances.width(text) <= aux_width
            }),
        );
        self.text_in(area(aux_left, top, aux_width, line), aux, aux_color);
    }

    fn header_hint(&mut self, top: u32, line: u32) -> u32 {
        let left = self.pane.origin().x();
        let width = self.pane.size().width();
        // ペインで直している間は、閉じ方の代わりに直し方を強調の色で（見ているときと見分ける・GitHub Issue #458）。
        // 閉じ方（開閉の案内）か、直している間の直し方（GitHub Issue #458）。
        let (hint, hint_color) = if self.caret.is_some() {
            (TableDetailWord::EditingHint, self.palette.cursor())
        } else {
            (TableDetailWord::CloseHint, self.palette.gutter_text())
        };
        let hint = detail(self.language, hint, &[]);
        let hint = if self.caret.is_some() && self.columns_width(&hint) > width / 2 {
            "Enter · Esc"
        } else {
            hint.as_str()
        };
        let hint_width = self.columns_width(hint);
        let hint_left = (left.saturating_add(width))
            .saturating_sub(self.metrics.px(RIGHT_PADDING))
            .saturating_sub(hint_width);
        self.text_in(
            area(hint_left, top, hint_width, line),
            String::from(hint),
            hint_color,
        );
        hint_left
    }

    /// 本文。値を折り返して、`scroll` 行目からペインの高さに入る行の数まで（`ClientBands::body_lines`）。下に続きが
    /// あれば最後の行で残りの行の数を言い、右にスクロールバーを出す（GitHub Issue #454）。値が無いときは断り書き。
    fn body(&mut self, top: u32, content: DetailContent<'_>) {
        let text_width = text_width(self.pane, self.metrics);
        let columns = text_columns(self.pane, self.metrics);
        let room = ClientBands::body_lines(self.text_pane().size().height(), self.metrics);
        let limit = usize::try_from(room).unwrap_or(usize::MAX);
        // 直している間は、カーソルの棒の行が見えるように本文を動かす。
        let editing = self.caret.zip(match content {
            DetailContent::Value(value) => Some(value),
            DetailContent::Cut { .. }
            | DetailContent::OutOfView
            | DetailContent::Missing
            | DetailContent::NoRows
            | DetailContent::NoVisibleRows => None,
        });
        let shown = match editing {
            Some((caret, value)) => {
                let first =
                    editing_first(value, columns, limit, (self.scroll, Some(caret.cursor())));
                body_lines_for_editing(self.language, content, (columns, limit, first))
            }
            None => body_lines(self.language, content, (columns, limit, self.scroll)),
        };
        let (total, first) = (shown.total(), shown.first());
        let (lines, note) = shown.into_lines();
        let (left, _) = body_origin(self.pane, self.metrics);
        let line = ClientBands::body_line(self.metrics);
        if let Some((caret, value)) = editing {
            self.marks(
                (caret, (value, columns)),
                (left, top, line),
                (&lines, first),
            );
        }
        let mut row_top = top;
        for text in lines {
            self.text_in(
                area(left, row_top, text_width, line),
                text,
                self.palette.text(),
            );
            row_top = row_top.saturating_add(line);
        }
        if let Some(text) = note {
            self.text_in(
                area(left, row_top, text_width, line),
                text,
                self.palette.gutter_text(),
            );
        }
        if let Some((caret, value)) = editing {
            let cursor_rect = caret_rect(
                (self.pane, self.metrics, &self.advances),
                value,
                caret.cursor(),
                first,
            );
            self.fill(cursor_rect, self.palette.cursor());
        }
        if total > limit {
            self.scrollbar(top, line.saturating_mul(room), (first, limit, total));
        }
    }

    /// 直している値 `value`（`columns` 字で折り返す）の、選んだ字の下の塗り（GitHub Issue #460）と、IME の確定前の
    /// 字の下線（表のセルと同じ太さ・GitHub Issue #476）。
    fn marks(
        &mut self,
        (caret, (value, columns)): (TextCaret, (&str, u32)),
        geometry: (u32, u32, u32),
        shown: (&[String], usize),
    ) {
        let advances = &self.advances;
        let span = |(start, end): (usize, usize)| {
            (
                place_in_pixels(advances, (value, columns), start),
                place_in_pixels(advances, (value, columns), end),
            )
        };
        let selection = caret
            .has_selection()
            .then(|| span((caret.start(), caret.end())));
        let preedit = caret.underline().map(span);
        if let Some(selection) = selection {
            self.span_fills((geometry, false), shown, selection);
        }
        if let Some(preedit) = preedit {
            self.span_fills((geometry, true), shown, preedit);
        }
    }

    /// 折り返した行と左からの画素で `start` から `end` の前までの字の下を塗る。見せている行 `lines`（`first` 行目から）の
    /// 中だけ。`underline` でなければ行の高さを選択の色で塗り、次の行へ続く行は右に半角 1 つ分も塗る（改行も選んでいる
    /// 印・GitHub Issue #460）。`underline` なら字の下に字の色の細い線（GitHub Issue #476）。
    fn span_fills(
        &mut self,
        ((left, top, line), underline): ((u32, u32, u32), bool),
        (lines, first): (&[String], usize),
        ((start_row, start_column), (end_row, end_column)): ((usize, u32), (usize, u32)),
    ) {
        let half = if underline {
            0
        } else {
            self.metrics.half_width()
        };
        // 下線は字の箱（行の高さの中で上下に中寄せ・`text_in`）の下の端。
        let thickness = self.metrics.px(UNDERLINE);
        let (raise, height, color) = if underline {
            let spare = line.saturating_sub(self.metrics.line_height());
            let bottom = (spare / 2).saturating_add(self.metrics.line_height());
            (
                bottom.saturating_sub(thickness),
                thickness,
                self.palette.text(),
            )
        } else {
            (0, line, self.palette.selection())
        };
        for (offset, text) in lines.iter().enumerate() {
            let row = first.saturating_add(offset);
            if !(start_row..=end_row).contains(&row) {
                continue;
            }
            let from = if row == start_row { start_column } else { 0 };
            let to = if row == end_row {
                end_column
            } else {
                self.advances.width(text).saturating_add(half)
            };
            let visible = u32::try_from(offset).unwrap_or(u32::MAX);
            self.fill(
                area(
                    left.saturating_add(from),
                    top.saturating_add(line.saturating_mul(visible))
                        .saturating_add(raise),
                    to.saturating_sub(from),
                    height,
                ),
                color,
            );
        }
    }

    /// 本文の右の細いスクロールバー（高さ `height` の所に、全部 `total` 行のうち `first` 行目から `shown` 行を見せている）。
    fn scrollbar(&mut self, top: u32, height: u32, (first, shown, total): (usize, usize, usize)) {
        let part = |count: usize| {
            u32::try_from(
                u64::from(height)
                    .saturating_mul(u64::try_from(count).unwrap_or(u64::MAX))
                    .checked_div(u64::try_from(total).unwrap_or(u64::MAX))
                    .unwrap_or(0),
            )
            .unwrap_or(height)
        };
        let thickness = self.metrics.px(PANE_SCROLLBAR);
        let left = self
            .pane
            .origin()
            .x()
            .saturating_add(self.pane.size().width())
            .saturating_sub(self.metrics.px(RIGHT_PADDING) / 2)
            .saturating_sub(thickness / 2);
        self.fill(area(left, top, thickness, height), self.palette.grid());
        let thumb = part(shown)
            .max(self.metrics.px(PANE_SCROLLBAR_MIN))
            .min(height);
        let thumb_top = top
            .saturating_add(part(first))
            .min(top.saturating_add(height).saturating_sub(thumb));
        self.fill(
            area(left, thumb_top, thickness, thumb),
            self.palette.gutter_text(),
        );
    }

    /// `text` の幅の近似（半角 1・全角 2 の字数 × 半角の幅）。
    fn columns_width(&self, text: &str) -> u32 {
        display_columns(text).saturating_mul(self.metrics.half_width())
    }

    /// 矩形 `rect` の左端から、縦の真ん中で `text` を書く。矩形の外は切り取る。
    fn text_in(&mut self, rect: PixelRect, text: String, color: Color) {
        let (left, top) = (rect.origin().x(), rect.origin().y());
        let spare = rect
            .size()
            .height()
            .saturating_sub(self.metrics.line_height());
        self.commands.push(DrawCommand::Text {
            baseline: PixelPoint::new(
                left,
                top.saturating_add(spare / 2)
                    .saturating_add(self.metrics.ascent()),
            ),
            text,
            color,
            clip: rect,
            role: TextRole::Content,
        });
    }

    fn fill(&mut self, rect: PixelRect, color: Color) {
        self.commands.push(DrawCommand::Fill { rect, color });
    }
}

/// 詳細ペインの語 `word` を、言語 `language` の型紙に引数 `arguments` を埋めて文にする。
fn detail(language: Language, word: TableDetailWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Table(TableWord::Detail(word)), arguments)
}

/// 本文の行（幅 `columns` で折り返し、`scroll` 行目から `limit` 行まで）。`scroll` は最後の画面に収める。断り書きは
/// 言語 `language` で。
fn body_lines(
    language: Language,
    content: DetailContent<'_>,
    (columns, limit, scroll): (u32, usize, usize),
) -> ShownBody {
    let note_only = |word| ShownBody::note_only(&detail(language, word, &[]));
    let value = match content {
        DetailContent::OutOfView => return note_only(TableDetailWord::OutOfView),
        DetailContent::Missing => return note_only(TableDetailWord::Missing),
        DetailContent::NoVisibleRows => return note_only(TableDetailWord::NoVisibleRows),
        DetailContent::NoRows => return note_only(TableDetailWord::NoRows),
        DetailContent::Value("") | DetailContent::Cut { value: "", .. } => {
            return note_only(TableDetailWord::EmptyCell);
        }
        DetailContent::Value(value) | DetailContent::Cut { value, .. } => value,
    };
    // JSON のオブジェクトか配列のセルは整形して見せる（値は変えない・切り詰めた値は整形しない・VIEW-07）。
    let pretty = match content {
        DetailContent::Value(_) => pretty_json(value),
        DetailContent::Cut { .. }
        | DetailContent::OutOfView
        | DetailContent::Missing
        | DetailContent::NoRows
        | DetailContent::NoVisibleRows => None,
    };
    let all = wrap(pretty.as_deref().unwrap_or(value), columns, usize::MAX);
    let total = all.lines().len();
    let first = scroll.min(total.saturating_sub(limit));
    let rest = total.saturating_sub(first);
    if rest <= limit {
        return ShownBody::new(
            all.lines().get(first..).unwrap_or_default().to_vec(),
            None,
            total,
            first,
        );
    }
    // 下に続きがあれば、最後の 1 行で残りの行の数を言う。
    let shown = limit.saturating_sub(1);
    ShownBody::new(
        all.lines()
            .get(first..first.saturating_add(shown))
            .unwrap_or_default()
            .to_vec(),
        Some(detail(
            language,
            TableDetailWord::MoreLines,
            &[&group_digits(
                u64::try_from(rest.saturating_sub(shown)).unwrap_or(u64::MAX),
            )],
        )),
        total,
        first,
    )
}

/// 直している間の本文の行：「〈あと N 行〉」の断り書きを出さず、`scroll` 行目から `limit` 行を見せる（カーソルの棒の
/// 行が隠れないように・GitHub Issue #458）。空の値も断り書きにせず、空の 1 行にする。
fn body_lines_for_editing(
    language: Language,
    content: DetailContent<'_>,
    (columns, limit, scroll): (u32, usize, usize),
) -> ShownBody {
    let DetailContent::Value(value) = content else {
        return body_lines(language, content, (columns, limit, scroll));
    };
    let all = wrap(value, columns, usize::MAX);
    let total = all.lines().len();
    let first = scroll.min(total.saturating_sub(limit));
    ShownBody::new(
        all.lines()
            .get(first..first.saturating_add(limit).min(total))
            .unwrap_or_default()
            .to_vec(),
        None,
        total,
        first,
    )
}

/// 本文を幅 `pane`・字の寸法 `metrics` で折り返したときの、全部の行の数と、見せられる行の数（ホイールで動かせる範囲を
/// 決める・GitHub Issue #454）。
pub(crate) fn body_extent(
    pane: PixelRect,
    metrics: GlyphMetrics,
    content: DetailContent<'_>,
) -> (usize, usize) {
    let columns = text_columns(pane, metrics);
    let room = usize::try_from(ClientBands::body_lines(pane.size().height(), metrics))
        .unwrap_or(usize::MAX);
    // 行の数は言語に依らない（断り書きは数えない）。
    (
        body_lines(Language::Japanese, content, (columns, room, 0)).total(),
        room,
    )
}

/// 直している値 `value` を詳細ペイン（矩形 `pane`）に見せているとき、窓の中の `at`（左・上）に近い字の境目が何字目か
/// と、見せている最初の行。本文は `scroll` 行目から、カーソルの棒 `caret`（直していなければ `None`）が見えるように
/// 動かしてある（描くのと同じ規則）。本文より上・下は、見せている行の前・後の行（ドラッグで動かす・GitHub Issue #460）。
pub(crate) fn pane_index_at(
    (pane, metrics, advances): (PixelRect, GlyphMetrics, &CharAdvances),
    value: &str,
    shown: (usize, Option<usize>),
    (x, y): (i64, i64),
) -> (usize, usize) {
    pane_hit((pane, metrics, advances), value, shown, ((x, y), true))
}

/// [`pane_index_at`] と同じ所の、字の境目ではなく指の下の字が何字目か（ダブルクリックで語を選ぶ・GitHub Issue
/// #466）と、見せている最初の行。
pub(crate) fn pane_char_at(
    (pane, metrics, advances): (PixelRect, GlyphMetrics, &CharAdvances),
    value: &str,
    shown: (usize, Option<usize>),
    (x, y): (i64, i64),
) -> (usize, usize) {
    pane_hit((pane, metrics, advances), value, shown, ((x, y), false))
}

/// `nearest` なら近い字の境目、そうでなければ指の下の字。
fn pane_hit(
    (pane, metrics, advances): (PixelRect, GlyphMetrics, &CharAdvances),
    value: &str,
    shown: (usize, Option<usize>),
    ((x, y), nearest): ((i64, i64), bool),
) -> (usize, usize) {
    let columns = text_columns(pane, metrics);
    let limit = usize::try_from(ClientBands::body_lines(pane.size().height(), metrics))
        .unwrap_or(usize::MAX);
    let first = editing_first(value, columns, limit, shown);
    let (left, top) = body_origin(pane, metrics);
    let line = i64::from(ClientBands::body_line(metrics).max(1));
    let rows = y.saturating_sub(i64::from(top)).div_euclid(line);
    let row = i64::try_from(first)
        .unwrap_or(i64::MAX)
        .saturating_add(rows)
        .max(0);
    // 本文の左からの画素を、送り幅と同じ細かさで（UI が測った字の幅で近い境目を探す・GitHub Issue #462）。
    let along = x
        .saturating_sub(i64::from(left))
        .max(0)
        .saturating_mul(i64::from(SUBPIXELS));
    let place = (
        usize::try_from(row).unwrap_or(0),
        u32::try_from(along).unwrap_or(u32::MAX),
    );
    let advance = |character| advances.of(character);
    let index = if nearest {
        index_at(value, columns, place, advance)
    } else {
        char_at(value, columns, place, advance)
    };
    (index, first)
}

/// 変換候補と描画で同じ折り返し・スクロール・送り幅を使う。
pub(crate) fn pane_ime_rect(
    geometry: (PixelRect, GlyphMetrics, &CharAdvances),
    value: &str,
    cursor: usize,
    scroll: usize,
) -> Option<PixelRect> {
    let (pane, metrics, _) = geometry;
    let limit = usize::try_from(ClientBands::body_lines(pane.size().height(), metrics)).ok()?;
    if limit == 0 {
        return None;
    }
    let first = editing_first(
        value,
        text_columns(pane, metrics),
        limit,
        (scroll, Some(cursor)),
    );
    Some(caret_rect(geometry, value, cursor, first))
}

fn caret_rect(
    (pane, metrics, advances): (PixelRect, GlyphMetrics, &CharAdvances),
    value: &str,
    cursor: usize,
    first: usize,
) -> PixelRect {
    let (left, top) = body_origin(pane, metrics);
    let (row, x) = place_in_pixels(advances, (value, text_columns(pane, metrics)), cursor);
    let visible_row = u32::try_from(row.saturating_sub(first)).unwrap_or(u32::MAX);
    let line = ClientBands::body_line(metrics);
    area(
        left.saturating_add(x),
        top.saturating_add(line.saturating_mul(visible_row)),
        metrics.px(CARET),
        line,
    )
}

/// `value` を幅 `columns` で折り返したときの、`index` 字目の前の位置：折り返した何行目かと、その行の左からの画素
/// （UI が測った字の送り幅で・GitHub Issue #462）。
fn place_in_pixels(
    advances: &CharAdvances,
    (value, columns): (&str, u32),
    index: usize,
) -> (usize, u32) {
    let (row, head) = caret_piece(value, columns, index);
    (row, advances.width(&head))
}

/// 直している間に見せる最初の行：`scroll` 行目から、カーソルの棒 `caret` の行が `limit` 行の中に入るよう動かし、
/// 最後の画面に収める（描くのと押した所を探すのとで同じ・GitHub Issue #458・#460）。
fn editing_first(
    value: &str,
    columns: u32,
    limit: usize,
    (scroll, caret): (usize, Option<usize>),
) -> usize {
    let total = wrap(value, columns, usize::MAX).lines().len();
    let scroll = caret.map_or(scroll, |caret| {
        let (row, _) = caret_place(value, columns, caret);
        scroll
            .min(row)
            .max(row.saturating_add(1).saturating_sub(limit))
    });
    scroll.min(total.saturating_sub(limit))
}

/// 本文の字の左端と、最初の行の上端（窓の中）。
fn body_origin(pane: PixelRect, metrics: GlyphMetrics) -> (u32, u32) {
    (
        pane.origin().x().saturating_add(metrics.px(TEXT_LEFT)),
        pane.origin()
            .y()
            .saturating_add(metrics.px(DETAIL_RULE))
            .saturating_add(TableLayout::row_height_for(metrics))
            .saturating_add(metrics.px(DETAIL_PADDING)),
    )
}

/// 本文の字を書く幅（画素）。
fn text_width(pane: PixelRect, metrics: GlyphMetrics) -> u32 {
    pane.size()
        .width()
        .saturating_sub(metrics.px(TEXT_LEFT))
        .saturating_sub(metrics.px(RIGHT_PADDING))
}

/// 本文を折り返す幅（半角の字数）。
fn text_columns(pane: PixelRect, metrics: GlyphMetrics) -> u32 {
    text_width(pane, metrics) / metrics.half_width().max(1)
}

type HeaderSpace<'a> = (&'a str, ByteCount, &'a dyn Fn(&str) -> bool);

/// 見出しの行の補助の情報。行（と見出しがあれば列）の番号、値があれば文字数とファイルの文字コード `encoding` での
/// バイト数（Issue #59）。全角の空きで区切る。文は言語 `language` で。`column` は列の番号の文（「3 列目」）。
fn aux_text(
    language: Language,
    place: DetailPlace<'_>,
    content: DetailContent<'_>,
    (column, encoding, fits): HeaderSpace<'_>,
) -> String {
    let number = wording::fill(
        language,
        Word::Table(TableWord::RowNumber),
        &[&group_digits(place.record().saturating_add(1))],
    );
    if let Some(preview) = place.record_preview() {
        let file = place.file_lines().map(|(start, end)| {
            let (first, last) = (group_digits(start), group_digits(end));
            let fill = |word, arguments: &[&str]| {
                wording::fill(language, Word::Table(TableWord::Record(word)), arguments)
            };
            if start == end {
                fill(TableRecordWord::FileLine, &[&number, &first])
            } else {
                fill(TableRecordWord::FileLines, &[&number, &first, &last])
            }
        });
        return preview_text(language, (&number, file.as_deref(), preview), fits);
    }
    // 列の数が見出しと違う行は、そう言う（GitHub Issue #317・専門家ペルソナの 4 巡目）。
    let row = match place.shape() {
        Some((cells, expected)) => {
            // 見出しより多ければ、消し方を添える（GitHub Issue #413）。
            let word = if cells > expected {
                TableDetailWord::RowTooWide
            } else {
                TableDetailWord::RowWidthDiffers
            };
            let (cells, expected) = (format!("{cells}"), format!("{expected}"));
            detail(language, word, &[&number, &cells, &expected])
        }
        None => number,
    };
    let position = match place.name() {
        Some(_) => format!("{row}　{column}"),
        None => row,
    };
    match content {
        DetailContent::Value(value) => value_text(
            language,
            value,
            encoding,
            (&format!("{position}　"), &|text| {
                place.shape().is_some() || fits(text)
            }),
        ),
        // 切り詰めた行の値は先頭の部分だけなので、文字数とバイト数の代わりに切り詰めたことと全体の大きさを出す（GitHub Issue #36）。
        DetailContent::Cut { cut, .. } => format!("{position}　{}", cut.describe(language)),
        DetailContent::OutOfView | DetailContent::Missing => position,
        // 本体の行が無いので、行の番号は言わない（列の名前だけ・GitHub Issue #256）。
        DetailContent::NoRows | DetailContent::NoVisibleRows => match place.name() {
            Some(_) => String::from(column),
            None => String::new(),
        },
    }
}

/// 元の行を直している間の補助の情報。行の番号 `number`（ファイルの行番号を添えた `file` があればそれ）・引用符の誤り・
/// 切り直した形の順に全角の空きで並べ、幅に入らなければ切り直した形、ファイルの行番号の順に落とす。行の番号と誤りは
/// 残す（誤りが無ければ切り直した形を残す）。保存したときの動きは本文の下の端に出す（GitHub Issue #1443・#1446）。
fn preview_text(
    language: Language,
    (number, file, preview): (&str, Option<&str>, RecordPreview),
    fits: &dyn Fn(&str) -> bool,
) -> String {
    let shape = preview.text(language);
    let problem = preview.quote_text(language, true).map(|(name, _)| name);
    let full = file.unwrap_or(number);
    let join = |parts: &[Option<&str>]| {
        parts
            .iter()
            .flatten()
            .copied()
            .collect::<Vec<_>>()
            .join("　")
    };
    [
        join(&[Some(full), problem, Some(shape.as_str())]),
        join(&[Some(full), problem]),
        join(&[Some(number), problem]),
    ]
    .into_iter()
    .take(if problem.is_some() { 3 } else { 1 })
    .find(|text| fits(text))
    .unwrap_or_else(|| {
        if problem.is_some() {
            join(&[Some(number), problem])
        } else {
            shape.clone()
        }
    })
}

/// 左端 `left`・上端 `top`・幅 `width`・高さ `height` の矩形。
/// 値 `value` の補助の情報（文字数・文字コード `encoding` でのバイト数か表せない字・JSON の印・表の印の凡例）。
fn value_text(
    language: Language,
    value: &str,
    (encoding, check_encoding): ByteCount,
    (prefix, fits): (&str, &dyn Fn(&str) -> bool),
) -> String {
    let characters = group_digits(u64::try_from(value.chars().count()).unwrap_or(u64::MAX));
    let character_label = detail(language, TableDetailWord::Characters, &[&characters]);
    // 整形して見せている JSON には印を添える（数は元の値のもの・VIEW-07）。
    let json = if pretty_json(value).is_some() {
        format!("　{}", detail(language, TableDetailWord::JsonPretty, &[]))
    } else {
        String::new()
    };
    // 表の印（□ など）を言葉にする（豆腐に見えて驚かない・GitHub Issue #387）。
    let legend = mark_legend(language, value);
    let marks = if legend.is_empty() {
        legend
    } else {
        format!("　{legend}")
    };
    let name = byte_encoding_name(encoding);
    // 必ず表せない字があれば、バイト数の代わりにそう言う（保存で止まる・GitHub Issue #395）。
    let issue = check_encoding(value, encoding);
    let mut length = String::new();
    let bytes = issue.map_or_else(
        || {
            length = group_digits(encoding.encoded_length(value));
            detail(language, TableDetailWord::BytesIn, &[name, &length])
        },
        |character| {
            // 字体に無い字（絵文字）は豆腐になるので、符号の位置も添える。
            let (shown, code) = (
                format!("{character}"),
                format!("{:04X}", u32::from(character)),
            );
            detail(
                language,
                TableDetailWord::Unrepresentable,
                &[name, &shown, &code],
            )
        },
    );
    // JP-04。検査と同じ桁数を最後に置き、窓が狭くても文字コードの警告を優先する。
    let width = group_digits(TextEncoding::check_width(value));
    let check = detail(language, TableDetailWord::CheckWidth, &[&width]);
    let full = format!("{prefix}{character_label}　{bytes}{json}{marks}　{check}");
    if fits(&full) {
        return full;
    }
    if issue.is_some() {
        return bytes;
    }
    let short = detail(
        language,
        TableDetailWord::CompactCounts,
        &[&characters, &length, &width],
    );
    let named = format!("{prefix}{short}{json}{marks}");
    if fits(&named) {
        named
    } else {
        format!("{short}{json}{marks}")
    }
}

fn area(left: u32, top: u32, width: u32, height: u32) -> PixelRect {
    PixelRect::new(PixelPoint::new(left, top), PixelSize::new(width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(encoding: TextEncoding) -> ByteCount {
        (encoding, |text, format| format.surely_unrepresentable(text))
    }

    #[test]
    fn the_notes_and_the_aux_text_change_with_the_language() {
        let note = |language, content| {
            body_lines(language, content, (40, 3, 0))
                .into_lines()
                .1
                .unwrap_or_default()
        };
        assert_eq!(
            note(Language::Japanese, DetailContent::Value("")),
            "〈空のセル〉"
        );
        assert_eq!(
            note(Language::English, DetailContent::Value("")),
            "〈Empty cell〉"
        );
        assert_eq!(
            note(Language::Japanese, DetailContent::Value("a\nb\nc\nd\ne")),
            "〈あと 3 行〉"
        );
        assert_eq!(
            note(Language::Spanish, DetailContent::Value("a\nb\nc\nd\ne")),
            "〈Más líneas: 3〉"
        );
        let place = DetailPlace::new(1_199, 2, Some("name")).with_shape(Some((4, 3)));
        let aux = |language, column: &str| {
            aux_text(
                language,
                place,
                DetailContent::Value("あ\tb"),
                (column, count(TextEncoding::Utf8), &|_| true),
            )
        };
        assert_eq!(
            aux(Language::Japanese, "3 列目"),
            "1,200 行目（4 列・見出しは 3 列 · Ctrl+Shift+P「余計なセル」で消せます）　3 列目　3 文字　UTF-8 で 5 バイト　→ タブ 1　全角2換算 4 桁"
        );
        assert_eq!(
            aux(Language::English, "Column 3"),
            "Row 1,200 (columns: 4 · header: 3 · delete them with Ctrl+Shift+P “extra cell”)　Column 3　Characters: 3　Bytes in UTF-8: 5　→ tab 1　Width 4"
        );
    }

    #[test]
    fn raw_record_preview_keeps_the_row_number_at_wide_and_narrow_widths() {
        use nene_ledger_core::dialect::Dialect;
        let preview = RecordPreview::new("a,\"b", Dialect::rfc4180(), Some(2));
        let place = DetailPlace::new(1_199, 0, Some("元の行")).with_record_preview(Some(preview));
        let aux = |language, limit: usize| {
            aux_text(
                language,
                place,
                DetailContent::Value("a,\"b"),
                ("1 列目", count(TextEncoding::Utf8), &|text: &str| {
                    text.chars().count() <= limit
                }),
            )
        };
        assert_eq!(
            aux(Language::Japanese, usize::MAX),
            "1,200 行目　引用符が閉じていない　この行は 2 セル（見出し 2 セル）"
        );
        assert_eq!(
            aux(Language::Japanese, 40),
            "1,200 行目　引用符が閉じていない　この行は 2 セル（見出し 2 セル）"
        );
        assert_eq!(
            aux(Language::Japanese, 10),
            "1,200 行目　引用符が閉じていない"
        );
        assert_eq!(
            aux(Language::English, 60),
            "Row 1,200　Unclosed quote　Cells in this row: 2 (header: 2)"
        );
        let clean =
            place.with_record_preview(Some(RecordPreview::new("a,b", Dialect::rfc4180(), Some(2))));
        assert_eq!(
            aux_text(
                Language::Japanese,
                clean,
                DetailContent::Value("a,b"),
                ("1 列目", count(TextEncoding::Utf8), &|_| false),
            ),
            "この行は 2 セル（見出し 2 セル）"
        );
    }

    #[test]
    fn raw_record_context_file_lines_suffix_in_the_header() {
        use nene_ledger_core::dialect::Dialect;
        let preview = RecordPreview::new("a,\"b", Dialect::rfc4180(), Some(2));
        let place = DetailPlace::new(1_199, 0, Some("元の行")).with_record_preview(Some(preview));
        let spanning = |language, limit: usize| {
            aux_text(
                language,
                place.with_file_lines(Some((1_201, 1_203))),
                DetailContent::Value("a,\"b"),
                ("1 列目", count(TextEncoding::Utf8), &|text: &str| {
                    text.chars().count() <= limit
                }),
            )
        };
        assert_eq!(
            spanning(Language::Japanese, usize::MAX),
            "1,200 行目（ファイルの 1,201〜1,203 行目）　引用符が閉じていない　この行は 2 セル（見出し 2 セル）"
        );
        assert_eq!(
            spanning(Language::English, usize::MAX),
            "Row 1,200 (file lines 1,201–1,203)　Unclosed quote　Cells in this row: 2 (header: 2)"
        );
        assert_eq!(
            spanning(Language::Japanese, 45),
            "1,200 行目（ファイルの 1,201〜1,203 行目）　引用符が閉じていない"
        );
        assert_eq!(
            spanning(Language::Japanese, 20),
            "1,200 行目　引用符が閉じていない"
        );
    }

    #[test]
    fn compact_pane_keeps_the_warning_or_all_three_counts() {
        let brief = |value, encoding| {
            value_text(
                Language::Japanese,
                value,
                count(encoding),
                ("行　", &|_| false),
            )
        };
        assert_eq!(brief("Aｱ山", TextEncoding::Utf8), "3字 7B 4桁");
        assert_eq!(brief("", TextEncoding::Utf8), "0字 0B 0桁");
        assert_eq!(
            brief("😀", TextEncoding::ShiftJis),
            "Shift_JIS で表せない字「😀」U+1F600 あり"
        );
    }

    #[test]
    fn detail_painter_full_counts_keep_json_and_encoding_warnings() {
        assert_eq!(
            value_text(
                Language::Japanese,
                "{\"a\":1}",
                count(TextEncoding::Utf8),
                ("", &|_| true)
            ),
            "7 文字　UTF-8 で 7 バイト　JSON（整形して表示）　全角2換算 7 桁"
        );
        assert_eq!(
            value_text(
                Language::Japanese,
                "😀",
                count(TextEncoding::ShiftJis),
                ("", &|_| true)
            ),
            "1 文字　Shift_JIS で表せない字「😀」U+1F600 あり　全角2換算 2 桁"
        );
        assert_eq!(
            value_text(
                Language::Korean,
                "😀",
                count(TextEncoding::ShiftJis),
                ("", &|_| true)
            ),
            "1자　Shift_JIS 인코딩으로 나타낼 수 없는 문자 ‘😀’ U+1F600 있음　전각 2칸 기준 2칸"
        );
    }
}
