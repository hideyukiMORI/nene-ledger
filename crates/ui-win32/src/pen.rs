//! Direct2D / DirectWrite でフレームの描画命令を窓に描き、字の寸法を測る（ADR 0002・NeNeDocket の `pen.rs` の写し）。
//!
//! 1 DIP = 1 物理画素（レンダーターゲットの dpi を 96 に固定）。画面の倍率は字の大きさと core の `px` で掛ける（Issue #58）。
//! 命令の順と意味は X11 版の `frame_surface` と同じ。

use nene_ledger_application::zoom_level::ZoomLevel;
use nene_ledger_core::char_advances::{CharAdvances, SUBPIXELS};
use nene_ledger_core::color::Color;
use nene_ledger_core::display_scale::DisplayScale;
use nene_ledger_core::draw_command::DrawCommand;
use nene_ledger_core::frame::Frame;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::pixel_size::PixelSize;
use nene_ledger_core::text_role::TextRole;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_UNKNOWN, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_ALIASED, D2D1_DRAW_TEXT_OPTIONS_NONE, D2D1_FACTORY_TYPE_SINGLE_THREADED,
    D2D1_FEATURE_LEVEL_DEFAULT, D2D1_HWND_RENDER_TARGET_PROPERTIES, D2D1_PRESENT_OPTIONS_NONE,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE, D2D1CreateFactory, ID2D1Factory, ID2D1HwndRenderTarget,
    ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_LINE_METRICS, DWRITE_TEXT_METRICS,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat,
    IDWriteTextLayout,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_UNKNOWN;
use windows::core::w;
use windows_numerics::Vector2;

use crate::pixels::to_pixels;
use crate::win32_failure::Win32Failure;

/// 字の家族。日本語の字を持つ Windows の UI の字体（字の無い字は DirectWrite の代わりの字体に任せる）。
/// 🔴 表示言語と字体の設定（ADR 0011）を入れるまでの仮。
const FONT_FAMILY: windows::core::PCWSTR = w!("Yu Gothic UI");
use nene_ledger_core::language::Language;

/// DirectWrite が代替字体を探すときの地域名（ADR 0011 決定6）。
fn locale(language: Language) -> windows::core::PCWSTR {
    match language {
        Language::Japanese => w!("ja-jp"),
        Language::English => w!("en-us"),
        Language::SimplifiedChinese => w!("zh-cn"),
        Language::TraditionalChinese => w!("zh-tw"),
        Language::Korean => w!("ko-kr"),
        Language::Spanish => w!("es-es"),
    }
}
/// 字の大きさ（画素・倍率 100% のとき）。窓の部品の字と、拡大 100% の中身の字（X11 版と同じ）。
const FONT_SIZE: f32 = 14.0;
/// 字の配置の最大の幅と高さ（1 行）。
const LAYOUT_LIMIT: f32 = 100_000.0;

/// Direct2D の窓のレンダーターゲットと DirectWrite の工場。
#[derive(Debug)]
pub(crate) struct Pen {
    target: ID2D1HwndRenderTarget,
    words: IDWriteFactory,
    language: Language,
}

impl Pen {
    pub(crate) fn language(&self) -> Language {
        self.language
    }
    pub(crate) fn set_language(&mut self, language: Language) {
        self.language = language;
    }

    /// 窓 `window`（大きさ `size`）に結んだレンダーターゲットを作る。
    #[expect(
        unsafe_code,
        reason = "RS-010: Direct2D / DirectWrite の工場と窓のレンダーターゲットを作る（ADR 0002 の 4）"
    )]
    pub(crate) fn new(
        window: HWND,
        size: PixelSize,
        language: Language,
    ) -> Result<Self, Win32Failure> {
        // SAFETY: 単一スレッドの工場。既定の生成の引数だけを渡す。
        let factory: ID2D1Factory =
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None) }?;
        let properties = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_UNKNOWN,
                alphaMode: D2D1_ALPHA_MODE_UNKNOWN,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            usage: D2D1_RENDER_TARGET_USAGE_NONE,
            minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
        };
        let window_properties = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd: window,
            pixelSize: size_u(size),
            presentOptions: D2D1_PRESENT_OPTIONS_NONE,
        };
        // SAFETY: 2 つの properties はこの関数の局所で、呼び出しの間だけ読まれる。窓はこのアプリのもの。
        let target = unsafe {
            factory.CreateHwndRenderTarget(&raw const properties, &raw const window_properties)
        }?;
        // SAFETY: 共有の DirectWrite の工場。
        let words: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }?;
        Ok(Self {
            target,
            words,
            language,
        })
    }

    /// 窓の大きさが変わった。
    #[expect(
        unsafe_code,
        reason = "RS-010: Direct2D の Resize を呼ぶ（ADR 0002 の 4）"
    )]
    pub(crate) fn resize(&self, size: PixelSize) -> Result<(), Win32Failure> {
        let size = size_u(size);
        // SAFETY: size はこの関数の局所で、呼び出しの間だけ読まれる。
        unsafe { self.target.Resize(&raw const size) }?;
        Ok(())
    }

    /// 画面の倍率 `scale` での、拡大 `zoom` の中身の字の寸法（拡大 100% なら窓の部品の字と同じ）。
    /// 半角の幅は `0` の送り幅（X11 版と同じ）。
    pub(crate) fn measure(
        &self,
        zoom: ZoomLevel,
        scale: DisplayScale,
    ) -> Result<GlyphMetrics, Win32Failure> {
        let format = Self::format(&self.words, self.language, content_size(zoom, scale))?;
        let (width, height, baseline) = self.line_metrics(&format, "0")?;
        Ok(GlyphMetrics::new(
            to_pixels(f64::from(width)),
            to_pixels(f64::from(height)),
            to_pixels(f64::from(baseline)),
        )
        .with_scale(scale))
    }

    /// 画面の倍率 `scale` での、拡大 `zoom` の中身の字の送り幅（ASCII・かなと約物・全角と半角の形は 1 字ずつ、ほかの全角は「国」・
    /// 詳細ペインの押した所とカーソルの棒を実際の字に合わせる・GitHub Issue #462）。
    pub(crate) fn measure_advances(
        &self,
        zoom: ZoomLevel,
        scale: DisplayScale,
    ) -> Result<CharAdvances, Win32Failure> {
        let format = Self::format(&self.words, self.language, content_size(zoom, scale))?;
        let (zero, _, _) = self.line_metrics(&format, "0")?;
        let mut advances = CharAdvances::uniform(to_pixels(f64::from(zero)));
        for character in CharAdvances::measured_characters() {
            let (width, _, _) =
                self.line_metrics(&format, character.encode_utf8(&mut [0_u8; 4]))?;
            advances.set(character, subpixels(width));
        }
        let (wide, _, _) = self.line_metrics(&format, "国")?;
        advances.set_wide(subpixels(wide));
        Ok(advances)
    }

    /// 入力欄と同じ DirectWrite の配置で、末尾の空白も測る。
    pub(crate) fn chrome_width(&self, text: &str, scale: DisplayScale) -> Option<u32> {
        let format = Self::format(
            &self.words,
            self.language,
            content_size(ZoomLevel::hundred(), scale),
        )
        .ok()?;
        let (width, _, _) = self.line_metrics(&format, text).ok()?;
        Some(to_pixels(f64::from(width)))
    }

    /// フレームを描き切って窓に出す。字は画面の倍率 `scale` を掛け、中身の字はさらに拡大 `zoom` の大きさ（ADR 0020）。
    #[expect(
        unsafe_code,
        reason = "RS-010: Direct2D の BeginDraw / EndDraw を呼ぶ（ADR 0002 の 4）"
    )]
    pub(crate) fn paint(
        &self,
        frame: &Frame,
        zoom: ZoomLevel,
        scale: DisplayScale,
    ) -> Result<(), Win32Failure> {
        let chrome = Self::format(
            &self.words,
            self.language,
            content_size(ZoomLevel::hundred(), scale),
        )?;
        let content = Self::format(&self.words, self.language, content_size(zoom, scale))?;
        // SAFETY: 描画は BeginDraw と EndDraw の間だけ。矩形は画素に揃え、字は灰色の AA。
        unsafe {
            self.target.BeginDraw();
            self.target.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
            self.target
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }
        let mut drawn = Ok(());
        for command in frame.commands() {
            drawn = self.draw(command, (&chrome, &content));
            if drawn.is_err() {
                break;
            }
        }
        // SAFETY: 上の BeginDraw と対になる。
        unsafe { self.target.EndDraw(None, None) }?;
        drawn
    }

    /// 1 つの命令を描く。
    fn draw(
        &self,
        command: &DrawCommand,
        (chrome, content): (&IDWriteTextFormat, &IDWriteTextFormat),
    ) -> Result<(), Win32Failure> {
        match command {
            DrawCommand::Fill { rect, color } => self.fill(*rect, *color),
            DrawCommand::Text {
                baseline,
                text,
                color,
                clip,
                role,
            } => {
                let format = match role {
                    TextRole::Chrome => chrome,
                    TextRole::Content => content,
                };
                self.text(format, (*baseline, text), (*color, *clip))
            }
            DrawCommand::Line {
                from,
                to,
                width,
                color,
            } => self.line((*from, *to), *width, *color),
            DrawCommand::TextSpan {
                baseline,
                text,
                start,
                end,
                band,
                color,
                ink,
                role,
            } => {
                let format = match role {
                    TextRole::Chrome => chrome,
                    TextRole::Content => content,
                };
                self.text_span(
                    format,
                    (*baseline, text, *start..*end),
                    (*color, *ink, *band),
                )
            }
        }
    }

    /// 基準線の左端 `baseline` から書く `text` の、`span` のバイトの字の背景を、`band` の縦の範囲で `color` で塗り、その中
    /// だけ字を `ink` で書き直す（`band` の外は描かない・GitHub Issue #189）。字の幅は DirectWrite の配置で測る。範囲が字の
    /// 境目に無ければ何もしない。
    fn text_span(
        &self,
        format: &IDWriteTextFormat,
        (baseline, text, span): (PixelPoint, &str, core::ops::Range<usize>),
        (color, ink, band): (Color, Color, PixelRect),
    ) -> Result<(), Win32Failure> {
        let (Some(head), Some(through)) = (text.get(..span.start), text.get(..span.end)) else {
            return Ok(());
        };
        let width = |part: &str| -> Result<u32, Win32Failure> {
            if part.is_empty() {
                return Ok(0);
            }
            Ok(to_pixels(f64::from(self.line_metrics(format, part)?.0)))
        };
        let band_right = band.origin().x().saturating_add(band.size().width());
        let left = baseline
            .x()
            .saturating_add(width(head)?)
            .max(band.origin().x());
        let right = baseline.x().saturating_add(width(through)?).min(band_right);
        if right <= left {
            return Ok(());
        }
        let area = PixelRect::new(
            PixelPoint::new(left, band.origin().y()),
            PixelSize::new(right.saturating_sub(left), band.size().height()),
        );
        self.fill(area, color)?;
        self.text(format, (baseline, text), (ink, area))
    }

    /// 1 色の筆。
    #[expect(
        unsafe_code,
        reason = "RS-010: Direct2D の CreateSolidColorBrush を呼ぶ（ADR 0002 の 4）"
    )]
    fn brush(&self, color: Color) -> Result<ID2D1SolidColorBrush, Win32Failure> {
        let color = D2D1_COLOR_F {
            r: f32::from(color.red()) / 255.0,
            g: f32::from(color.green()) / 255.0,
            b: f32::from(color.blue()) / 255.0,
            a: 1.0,
        };
        // SAFETY: color はこの関数の局所で、呼び出しの間だけ読まれる。
        let solid = unsafe { self.target.CreateSolidColorBrush(&raw const color, None) }?;
        Ok(solid)
    }

    /// 矩形を塗る。
    #[expect(
        unsafe_code,
        reason = "RS-010: Direct2D の FillRectangle を呼ぶ（ADR 0002 の 4）"
    )]
    fn fill(&self, rect: PixelRect, color: Color) -> Result<(), Win32Failure> {
        let brush = self.brush(color)?;
        let area = rect_f(rect);
        // SAFETY: 描画は paint の中で呼ばれる。area はこの関数の局所。
        unsafe {
            self.target.FillRectangle(&raw const area, &brush);
        }
        Ok(())
    }

    /// 線を引く。端の画素の中心を通す（縦と横の線がにじまない・X11 版と同じ）。
    #[expect(
        unsafe_code,
        reason = "RS-010: Direct2D の DrawLine を呼ぶ（ADR 0002 の 4）"
    )]
    fn line(
        &self,
        (from, to): (PixelPoint, PixelPoint),
        width: u32,
        color: Color,
    ) -> Result<(), Win32Failure> {
        let brush = self.brush(color)?;
        let center = |point: PixelPoint| Vector2 {
            X: to_float(point.x()) + 0.5,
            Y: to_float(point.y()) + 0.5,
        };
        // SAFETY: 描画は paint の中で呼ばれる。点はこの関数の局所。
        unsafe {
            self.target
                .DrawLine(center(from), center(to), &brush, to_float(width), None);
        }
        Ok(())
    }

    /// 1 行の字を、基準線の左端 `baseline` から書く。`clip` の外は描かない。
    #[expect(
        unsafe_code,
        reason = "RS-010: Direct2D の PushAxisAlignedClip / DrawTextLayout / PopAxisAlignedClip を呼ぶ（ADR 0002 の 4）"
    )]
    fn text(
        &self,
        format: &IDWriteTextFormat,
        (baseline, text): (PixelPoint, &str),
        (color, clip): (Color, PixelRect),
    ) -> Result<(), Win32Failure> {
        if text.is_empty() {
            return Ok(());
        }
        let brush = self.brush(color)?;
        let layout = Self::layout(&self.words, format, text)?;
        let (_, _, ascent) = metrics_of(&layout)?;
        let origin = Vector2 {
            X: to_float(baseline.x()),
            Y: to_float(baseline.y()) - ascent,
        };
        let area = rect_f(clip);
        // SAFETY: 描画は paint の中で呼ばれる。切り抜きは Push と Pop が対になる。配置はこの関数の間生きている。
        unsafe {
            self.target
                .PushAxisAlignedClip(&raw const area, D2D1_ANTIALIAS_MODE_ALIASED);
            self.target
                .DrawTextLayout(origin, &layout, &brush, D2D1_DRAW_TEXT_OPTIONS_NONE);
            self.target.PopAxisAlignedClip();
        }
        Ok(())
    }

    /// 字の形式（家族と大きさ）。
    #[expect(
        unsafe_code,
        reason = "RS-010: DirectWrite の CreateTextFormat / SetWordWrapping を呼ぶ（ADR 0002 の 4）"
    )]
    fn format(
        words: &IDWriteFactory,
        language: Language,
        size: f32,
    ) -> Result<IDWriteTextFormat, Win32Failure> {
        // SAFETY: 家族名と地域名は静的な文字列。
        let format = unsafe {
            words.CreateTextFormat(
                FONT_FAMILY,
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                locale(language),
            )
        }?;
        // SAFETY: formatは直前に作った有効な書式。改行の配置はapplicationが担い、描画命令は1行。
        unsafe { format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP) }?;
        Ok(format)
    }

    /// 1 行の字の配置。
    #[expect(
        unsafe_code,
        reason = "RS-010: DirectWrite の CreateTextLayout を呼ぶ（ADR 0002 の 4）"
    )]
    fn layout(
        words: &IDWriteFactory,
        format: &IDWriteTextFormat,
        text: &str,
    ) -> Result<IDWriteTextLayout, Win32Failure> {
        let wide: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: wide はこの関数の局所で、呼び出しの間だけ読まれる。
        let layout = unsafe { words.CreateTextLayout(&wide, format, LAYOUT_LIMIT, LAYOUT_LIMIT) }?;
        Ok(layout)
    }

    /// 1 行の字の幅・行の高さ・基準線までの高さ。
    fn line_metrics(
        &self,
        format: &IDWriteTextFormat,
        text: &str,
    ) -> Result<(f32, f32, f32), Win32Failure> {
        metrics_of(&Self::layout(&self.words, format, text)?)
    }
}

/// 画素を `SUBPIXELS` 分の 1 の細かさで。
fn subpixels(pixels: f32) -> u32 {
    to_pixels(f64::from(pixels) * f64::from(SUBPIXELS))
}

/// 配置の 1 行目の幅・高さ・基準線までの高さ。
#[expect(
    unsafe_code,
    reason = "RS-010: DirectWrite の GetMetrics / GetLineMetrics を呼ぶ（ADR 0002 の 4）"
)]
fn metrics_of(layout: &IDWriteTextLayout) -> Result<(f32, f32, f32), Win32Failure> {
    let mut metrics = DWRITE_TEXT_METRICS::default();
    let mut line = [DWRITE_LINE_METRICS::default()];
    let mut lines = 0_u32;
    // SAFETY: 出力はこの関数の局所。1 行分の受け皿を渡す。
    unsafe {
        layout.GetMetrics(&raw mut metrics)?;
        layout.GetLineMetrics(Some(&mut line), &raw mut lines)?;
    }
    let first = line.first().copied().unwrap_or_default();
    Ok((
        metrics.widthIncludingTrailingWhitespace,
        first.height,
        first.baseline,
    ))
}

/// 画面の倍率 `scale` での、拡大 `zoom` の中身の字の大きさ（窓の部品の字は拡大 100%）。
fn content_size(zoom: ZoomLevel, scale: DisplayScale) -> f32 {
    FONT_SIZE * to_float(zoom.percent()) / 100.0 * to_float(scale.percent()) / 100.0
}

/// 画素の数を浮動小数へ（大きな数は丸める）。
fn to_float(value: u32) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

/// 整数座標の矩形を Direct2D の矩形へ。
fn rect_f(rect: PixelRect) -> D2D_RECT_F {
    let (x, y) = (to_float(rect.origin().x()), to_float(rect.origin().y()));
    D2D_RECT_F {
        left: x,
        top: y,
        right: x + to_float(rect.size().width()),
        bottom: y + to_float(rect.size().height()),
    }
}

/// 大きさを Direct2D の大きさへ。
fn size_u(size: PixelSize) -> D2D_SIZE_U {
    D2D_SIZE_U {
        width: size.width(),
        height: size.height(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[expect(
        unsafe_code,
        reason = "RS-010: 回帰テストでも実際のDirectWrite工場から文字配置を作る"
    )]
    fn factory() -> IDWriteFactory {
        // SAFETY: 共有工場を作り、COMの所有は返された型が管理する。
        unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }.unwrap()
    }

    #[test]
    fn language_formats_measure_each_probe() {
        let words = factory();
        for language in Language::ALL {
            let format = Pen::format(&words, language, FONT_SIZE).unwrap();
            let layout = Pen::layout(&words, &format, language.probe()).unwrap();
            let (width, height, baseline) = metrics_of(&layout).unwrap();
            assert!(
                width > 0.0 && height > 0.0 && baseline > 0.0,
                "{language:?}"
            );
        }
    }

    fn assert_one_line(text: &str) {
        let words = factory();
        let format = Pen::format(&words, Language::Japanese, FONT_SIZE).unwrap();
        let reference = Pen::layout(&words, &format, "x").unwrap();
        let (_, height, baseline) = metrics_of(&reference).unwrap();
        let layout = Pen::layout(&words, &format, text).unwrap();
        let (width, actual_height, actual_baseline) = metrics_of(&layout).unwrap();
        assert!(width > LAYOUT_LIMIT);
        assert!((actual_height - height).abs() < f32::EPSILON);
        assert!((actual_baseline - baseline).abs() < f32::EPSILON);
    }

    #[test]
    fn long_column_name_stays_on_one_line_beyond_the_layout_width() {
        assert_one_line(&"x".repeat(1_048_576));
    }

    #[test]
    fn long_label_with_spaces_does_not_wrap_behind_the_clip() {
        assert_one_line(&"word ".repeat(25_000));
    }
}
