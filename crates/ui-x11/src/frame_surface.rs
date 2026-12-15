//! フレームを cairo の画面外の面に描く。字の寸法を測る。

use cairo::{Context, FontSlant, FontWeight, Format, ImageSurface, LineCap};
use nene_ledger_application::zoom_level::ZoomLevel;
use nene_ledger_core::char_advances::{CharAdvances, SUBPIXELS};
use nene_ledger_core::color::Color;
use nene_ledger_core::draw_command::DrawCommand;
use nene_ledger_core::frame::Frame;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::text_role::TextRole;

use crate::pixels::to_pixels;
use crate::ui_failure::UiFailure;

use nene_ledger_core::language::Language;

/// 代表字を持つ字体を起動時と表示言語変更時だけ選ぶ。欠落字は従来の補完へ。
pub(crate) fn select_family(language: Language) -> Result<&'static str, UiFailure> {
    let preferred = match language {
        Language::SimplifiedChinese => "Noto Sans CJK SC",
        Language::TraditionalChinese => "Noto Sans CJK TC",
        Language::Korean => "Noto Sans CJK KR",
        Language::Japanese | Language::English | Language::Spanish => "Noto Sans CJK JP",
    };
    let surface = ImageSurface::create(Format::Rgb24, 1, 1)?;
    let context = Context::new(&surface)?;
    for family in [preferred, "Noto Sans CJK JP", "sans-serif"] {
        set_font(&context, FONT_SIZE, family);
        let (glyphs, _clusters) =
            context
                .scaled_font()
                .text_to_glyphs(0.0, 0.0, language.probe())?;
        if !glyphs.is_empty() && glyphs.iter().all(|glyph| glyph.index() != 0) {
            return Ok(family);
        }
    }
    Ok(preferred)
}

/// 字の大きさ（物理画素）。窓の部品の字と、100% の中身の字。X11 の画面の倍率は当面 100%（Xft.dpi などを読むのは別の Issue・Issue #58）。
const FONT_SIZE: f64 = 14.0;

/// 拡大 `zoom` の中身の字の大きさ（物理画素）。
fn content_size(zoom: ZoomLevel) -> f64 {
    FONT_SIZE * f64::from(zoom.percent()) / 100.0_f64
}

/// 画面外の面に、フレームの命令を順に描く。面は 24 ビットの色・32 ビットの画素（X の `ZPixmap` と同じ並び）。
/// 文字は種類ごとの大きさで書く（窓の部品は `FONT_SIZE`、中身は拡大 `zoom` に従う・ADR 0020）。
pub(crate) fn paint(
    frame: &Frame,
    zoom: ZoomLevel,
    family: &str,
) -> Result<ImageSurface, UiFailure> {
    let width = i32::try_from(frame.size().width())?;
    let height = i32::try_from(frame.size().height())?;
    let surface = ImageSurface::create(Format::Rgb24, width.max(1_i32), height.max(1_i32))?;
    {
        let context = Context::new(&surface)?;
        set_font(&context, FONT_SIZE, family);
        for command in frame.commands() {
            draw(&context, command, zoom)?;
        }
    }
    surface.flush();
    Ok(surface)
}

/// 窓の部品を描くときと同じ字体で文字列を測る。
pub(crate) fn chrome_width(text: &str, family: &str) -> Option<u32> {
    let surface = ImageSurface::create(Format::Rgb24, 1, 1).ok()?;
    let context = Context::new(&surface).ok()?;
    set_font(&context, FONT_SIZE, family);
    crate::cairo_text::advance(&context, text)
        .ok()
        .map(to_pixels)
}

/// 字体から、拡大 `zoom` の中身の字の寸法を測る（100% なら窓の部品の字と同じ）。半角の幅は `0` の送り幅。
pub(crate) fn measure(zoom: ZoomLevel, family: &str) -> Result<GlyphMetrics, UiFailure> {
    let surface = ImageSurface::create(Format::Rgb24, 1_i32, 1_i32)?;
    let context = Context::new(&surface)?;
    set_font(&context, content_size(zoom), family);
    let font = context.font_extents()?;
    let zero = context.text_extents("0")?;
    Ok(GlyphMetrics::new(
        to_pixels(zero.x_advance()),
        to_pixels(font.height()),
        to_pixels(font.ascent()),
    ))
}

/// 字体から、拡大 `zoom` の中身の字の送り幅を測る（ASCII・かなと約物・全角と半角の形は 1 字ずつ、ほかの全角は「国」・詳細ペインの押した所と
/// カーソルの棒を実際の字に合わせる・GitHub Issue #462）。
pub(crate) fn measure_advances(zoom: ZoomLevel, family: &str) -> Result<CharAdvances, UiFailure> {
    let surface = ImageSurface::create(Format::Rgb24, 1_i32, 1_i32)?;
    let context = Context::new(&surface)?;
    set_font(&context, content_size(zoom), family);
    let mut advances = CharAdvances::uniform(to_pixels(context.text_extents("0")?.x_advance()));
    for character in CharAdvances::measured_characters() {
        let advance = crate::cairo_text::advance(&context, character.encode_utf8(&mut [0_u8; 4]))?;
        advances.set(character, subpixels(advance));
    }
    advances.set_wide(subpixels(context.text_extents("国")?.x_advance()));
    Ok(advances)
}

/// 画素を `SUBPIXELS` 分の 1 の細かさで。
fn subpixels(pixels: f64) -> u32 {
    to_pixels(pixels * f64::from(SUBPIXELS))
}

fn set_font(context: &Context, size: f64, family: &str) {
    context.select_font_face(family, FontSlant::Normal, FontWeight::Normal);
    context.set_font_size(size);
}

fn draw(context: &Context, command: &DrawCommand, zoom: ZoomLevel) -> Result<(), UiFailure> {
    match command {
        DrawCommand::Fill { rect, color } => {
            set_color(context, *color);
            add_rect(context, *rect);
            context.fill()?;
        }
        DrawCommand::Text {
            baseline,
            text,
            color,
            clip,
            role,
        } => {
            context.save()?;
            context.set_font_size(font_size(*role, zoom));
            add_rect(context, *clip);
            context.clip();
            set_color(context, *color);
            context.move_to(f64::from(baseline.x()), f64::from(baseline.y()));
            crate::cairo_text::show(context, text)?;
            context.restore()?;
        }
        DrawCommand::TextSpan {
            baseline,
            text,
            start,
            end,
            band,
            color,
            ink,
            role,
        } => span(
            context,
            (*baseline, text, *start..*end),
            (*band, *color, *ink),
            font_size(*role, zoom),
        )?,
        DrawCommand::Line {
            from,
            to,
            width,
            color,
        } => {
            // 画素の中心を通し、端を四角く伸ばして、端の画素まで塗る。
            let center = |value: u32| f64::from(value) + 0.5_f64;
            set_color(context, *color);
            context.set_line_width(f64::from(*width));
            context.set_line_cap(LineCap::Square);
            context.move_to(center(from.x()), center(from.y()));
            context.line_to(center(to.x()), center(to.y()));
            context.stroke()?;
        }
    }
    Ok(())
}

/// 字の種類 `role` の大きさ（窓の部品は `FONT_SIZE`、中身は拡大 `zoom` に従う・ADR 0020）。
fn font_size(role: TextRole, zoom: ZoomLevel) -> f64 {
    match role {
        TextRole::Chrome => FONT_SIZE,
        TextRole::Content => content_size(zoom),
    }
}

/// 基準線の左端 `baseline` から大きさ `size` で書く `text` の、`range` のバイトの字の背景を、`band` の縦の範囲で `color`
/// で塗り、その中だけ字を `ink` で書き直す（`band` の外は描かない・GitHub Issue #189）。範囲が字の境目に無ければ何もしない。
fn span(
    context: &Context,
    (baseline, text, range): (PixelPoint, &str, core::ops::Range<usize>),
    (band, color, ink): (PixelRect, Color, Color),
    size: f64,
) -> Result<(), UiFailure> {
    let (Some(head), Some(through)) = (text.get(..range.start), text.get(..range.end)) else {
        return Ok(());
    };
    context.save()?;
    context.set_font_size(size);
    // 端は画素に丸める（にじまない）。
    let origin = f64::from(baseline.x());
    let left = (origin + crate::cairo_text::advance(context, head)?).round();
    let right = (origin + crate::cairo_text::advance(context, through)?).round();
    add_rect(context, band);
    context.clip();
    context.rectangle(
        left,
        f64::from(band.origin().y()),
        (right - left).max(0.0_f64),
        f64::from(band.size().height()),
    );
    context.clip();
    set_color(context, color);
    context.paint()?;
    set_color(context, ink);
    context.move_to(origin, f64::from(baseline.y()));
    crate::cairo_text::show(context, text)?;
    context.restore()?;
    Ok(())
}

fn set_color(context: &Context, color: Color) {
    let channel = |value: u8| f64::from(value) / 255.0_f64;
    context.set_source_rgb(
        channel(color.red()),
        channel(color.green()),
        channel(color.blue()),
    );
}

fn add_rect(context: &Context, rect: PixelRect) {
    context.rectangle(
        f64::from(rect.origin().x()),
        f64::from(rect.origin().y()),
        f64::from(rect.size().width()),
        f64::from(rect.size().height()),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    const FAMILY: &str = "Noto Sans CJK JP";
    use nene_ledger_core::pixel_size::PixelSize;

    #[test]
    fn language_fonts_measure_content_and_chrome() {
        let zoom = ZoomLevel::from_percent(100).unwrap();
        for language in Language::ALL {
            let family = select_family(language).unwrap();
            let metrics = measure(zoom, family).unwrap();
            assert!(metrics.half_width() > 0 && metrics.line_height() > 0);
            assert!(chrome_width(language.probe(), family).unwrap() > 0);
            assert!(
                measure_advances(zoom, family)
                    .unwrap()
                    .width(language.probe())
                    > 0
            );
        }
    }

    #[test]
    fn a_filled_rect_lands_on_its_pixels_in_the_x_byte_order() {
        let frame = Frame::new(
            PixelSize::new(4, 2),
            vec![DrawCommand::Fill {
                rect: PixelRect::new(PixelPoint::new(1, 0), PixelSize::new(2, 1)),
                color: Color::new(0x12, 0x34, 0x56),
            }],
        );
        let surface = paint(&frame, ZoomLevel::hundred(), FAMILY).unwrap();
        assert_eq!(surface.stride(), 16_i32);
        surface
            .with_data(|bytes| {
                // RGB24 はリトルエンディアンで B・G・R・未使用の順。塗っていない所は 0。
                assert_eq!(&bytes[0..4], &[0_u8; 4]);
                assert_eq!(&bytes[4..7], &[0x56, 0x34, 0x12]);
                assert_eq!(&bytes[8..11], &[0x56, 0x34, 0x12]);
                assert_eq!(&bytes[12..15], &[0_u8; 3]);
                assert_eq!(&bytes[16..19], &[0_u8; 3]);
            })
            .unwrap();
    }

    #[test]
    fn a_line_covers_its_end_pixels_without_bleeding() {
        let frame = Frame::new(
            PixelSize::new(4, 3),
            vec![DrawCommand::Line {
                from: PixelPoint::new(1, 1),
                to: PixelPoint::new(2, 1),
                width: 1,
                color: Color::new(0xFF, 0xFF, 0xFF),
            }],
        );
        let surface = paint(&frame, ZoomLevel::hundred(), FAMILY).unwrap();
        surface
            .with_data(|bytes| {
                let pixel = |x: usize, y: usize| bytes[y * 16 + x * 4];
                assert_eq!(
                    (pixel(0, 1), pixel(1, 1), pixel(2, 1), pixel(3, 1)),
                    (0, 0xFF, 0xFF, 0)
                );
                assert_eq!((pixel(1, 0), pixel(1, 2)), (0, 0));
            })
            .unwrap();
    }

    /// 字の一部の背景は、字体で測った頭の字の幅から塗り、帯の縦の範囲の外と、字の境目に無い範囲は塗らない（GitHub Issue #189）。
    #[test]
    fn a_text_span_fills_behind_the_measured_characters_inside_its_band() {
        let half = measure(ZoomLevel::hundred(), FAMILY).unwrap().half_width();
        let width = half * 4;
        let span = |text: &str, start: usize, end: usize| DrawCommand::TextSpan {
            baseline: PixelPoint::new(0, 3),
            text: String::from(text),
            start,
            end,
            band: PixelRect::new(PixelPoint::new(0, 1), PixelSize::new(width, 2)),
            color: Color::new(0xFF, 0xFF, 0xFF),
            ink: Color::new(0xFF, 0xFF, 0xFF),
            role: TextRole::Content,
        };
        let stride = usize::try_from(width).unwrap() * 4;
        let pixel = |frame: &Frame, x: u32, y: usize| {
            let surface = paint(frame, ZoomLevel::hundred(), FAMILY).unwrap();
            let x = usize::try_from(x).unwrap();
            let mut value = 0_u8;
            surface
                .with_data(|bytes| value = bytes[y * stride + x * 4])
                .unwrap();
            value
        };
        let frame = Frame::new(PixelSize::new(width, 4), vec![span("0000", 1, 2)]);
        assert_eq!(pixel(&frame, half - 1, 1), 0);
        assert_eq!(pixel(&frame, half, 1), 0xFF);
        assert_eq!(pixel(&frame, half * 2 - 1, 2), 0xFF);
        assert_eq!(pixel(&frame, half * 2, 1), 0);
        assert_eq!((pixel(&frame, half, 0), pixel(&frame, half, 3)), (0, 0));
        // 「日」の途中のバイトは字の境目に無い。
        let broken = Frame::new(PixelSize::new(width, 4), vec![span("日本", 1, 3)]);
        assert_eq!(pixel(&broken, 0, 1), 0);
    }

    #[test]
    fn metrics_are_positive_and_consistent() {
        let metrics = measure(ZoomLevel::hundred(), FAMILY).unwrap();
        let larger = measure(
            ZoomLevel::hundred().stepped(nene_ledger_application::zoom_step::ZoomStep::In),
            FAMILY,
        )
        .unwrap();
        assert!(larger.line_height() > metrics.line_height());
        assert!(metrics.half_width() > 0);
        assert!(metrics.line_height() >= metrics.ascent());
        assert!(metrics.ascent() > 0);
    }
    #[test]
    fn noncharacter_advances_match_cursor_metrics_at_every_zoom() {
        for percent in [50, 67, 80, 90, 100, 110, 125, 150, 175, 200, 250, 300] {
            let zoom = ZoomLevel::from_percent(percent).unwrap();
            let expected = measure_advances(zoom, FAMILY).unwrap();
            let surface = ImageSurface::create(Format::Rgb24, 1, 1).unwrap();
            let context = Context::new(&surface).unwrap();
            set_font(&context, content_size(zoom), FAMILY);
            for character in ['\0', '\u{fdd0}', '\u{fffe}', '\u{1fffe}', '\u{10ffff}'] {
                let text = character.to_string();
                let actual = subpixels(crate::cairo_text::advance(&context, &text).unwrap());
                assert_eq!(actual, expected.of(character), "{percent}% {character:?}");
            }
        }
    }

    #[test]
    fn a_noncharacter_span_uses_original_byte_ranges_and_stays_inside_the_band() {
        let text = "A\u{10ffff}日本語\0B";
        let surface = ImageSurface::create(Format::Rgb24, 1, 1).unwrap();
        let context = Context::new(&surface).unwrap();
        set_font(&context, FONT_SIZE, FAMILY);
        let start = 1;
        let end = text.len() - 1;
        let left = to_pixels(crate::cairo_text::advance(&context, &text[..start]).unwrap());
        let right = to_pixels(crate::cairo_text::advance(&context, &text[..end]).unwrap());
        let frame = Frame::new(
            PixelSize::new(200, 8),
            vec![DrawCommand::TextSpan {
                baseline: PixelPoint::new(0, 3),
                text: String::from(text),
                start,
                end,
                band: PixelRect::new(PixelPoint::new(0, 1), PixelSize::new(200, 2)),
                color: Color::new(255, 255, 255),
                ink: Color::new(255, 255, 255),
                role: TextRole::Content,
            }],
        );
        let painted = paint(&frame, ZoomLevel::hundred(), FAMILY).unwrap();
        painted
            .with_data(|bytes| {
                let pixel = |x: u32, y: usize| bytes[y * 800 + usize::try_from(x).unwrap() * 4];
                assert_eq!(pixel(left - 1, 1), 0);
                assert_eq!(pixel(left, 1), 255);
                assert_eq!(pixel(right - 1, 2), 255);
                assert_eq!(pixel(right, 1), 0);
                assert_eq!((pixel(left, 0), pixel(left, 3)), (0, 0));
            })
            .unwrap();
    }
    #[test]
    fn missing_glyph_runs_match_cursor_advance_at_every_zoom() {
        for percent in [50, 67, 80, 90, 100, 110, 125, 150, 175, 200, 250, 300] {
            let zoom = ZoomLevel::from_percent(percent).unwrap();
            let expected = measure_advances(zoom, FAMILY).unwrap();
            let surface = ImageSurface::create(Format::Rgb24, 1, 1).unwrap();
            let context = Context::new(&surface).unwrap();
            set_font(&context, content_size(zoom), FAMILY);
            for text in ["A😀B", "A\u{378}B", "A𝄞B", "A\u{ffef}B", "A\u{ffbe}B"] {
                let actual = subpixels(crate::cairo_text::advance(&context, text).unwrap());
                let expected_width = text.chars().map(|ch| expected.of(ch)).sum::<u32>();
                assert_eq!(actual, expected_width, "{percent}% {text:?}");
            }
        }
    }
    #[test]
    fn fallback_span_uses_the_same_edges_as_the_cursor_metrics() {
        let zoom = ZoomLevel::from_percent(125).unwrap();
        let metrics = measure_advances(zoom, FAMILY).unwrap();
        for (text, end) in [("A😀B", 5), ("A\u{378}B", 3)] {
            let left = metrics.width("A");
            let right = metrics.width(&text[..end]);
            let frame = Frame::new(
                PixelSize::new(120, 8),
                vec![DrawCommand::TextSpan {
                    baseline: PixelPoint::new(0, 3),
                    text: String::from(text),
                    start: 1,
                    end,
                    band: PixelRect::new(PixelPoint::new(0, 1), PixelSize::new(120, 2)),
                    color: Color::new(255, 255, 255),
                    ink: Color::new(255, 255, 255),
                    role: TextRole::Content,
                }],
            );
            let painted = paint(&frame, zoom, FAMILY).unwrap();
            painted
                .with_data(|bytes| {
                    let pixel = |x: u32| bytes[480 + usize::try_from(x).unwrap() * 4];
                    assert_eq!(pixel(left - 1), 0);
                    assert_eq!(pixel(left), 255);
                    assert_eq!(pixel(right - 1), 255);
                    assert_eq!(pixel(right), 0);
                })
                .unwrap();
        }
    }
}
