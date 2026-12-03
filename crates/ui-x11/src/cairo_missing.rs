//! 欠落文字の送り幅と枠。原本と編集値には触れない。

use cairo::{Context, Error};
use nene_ledger_core::display_width::char_columns;

/// CharAdvancesの未計測字と同じ基準。通常文字の実測と同じ字体・大きさを使用する。
pub(crate) fn advance(context: &Context, character: char) -> Result<f64, Error> {
    let columns = char_columns(character);
    let measured = match columns {
        2 => context.text_extents("国")?.x_advance(),
        _ => context.text_extents("0")?.x_advance() * f64::from(columns),
    };
    let subpixels = nene_ledger_core::char_advances::SUBPIXELS;
    let rounded =
        crate::pixels::to_pixels(measured * f64::from(subpixels)).min(u32::from(u16::MAX));
    Ok(f64::from(rounded) / f64::from(subpixels))
}

/// 文字APIへ渡さず欠落の枠を描く。字送りは枠の形状から独立して進める。
pub(crate) fn show(context: &Context, width: f64) -> Result<(), Error> {
    let (x, y) = context.current_point()?;
    let height = context.font_extents()?.ascent() * 0.8_f64;
    context.save()?;
    context.set_line_width(1.0_f64);
    context.rectangle(
        x + 1.0_f64,
        y - height,
        (width - 2.0_f64).max(0.0_f64),
        height,
    );
    context.stroke()?;
    context.restore()?;
    context.move_to(x + width, y);
    Ok(())
}

/// generic sans-serifに字があれば送り幅だけ合わせて描き、無ければ基本字体の寸法で枠を描く。
pub(crate) fn show_fallback(context: &Context, character: char, width: f64) -> Result<(), Error> {
    let (x, y) = context.current_point()?;
    context.save()?;
    context.select_font_face(
        "sans-serif",
        cairo::FontSlant::Normal,
        cairo::FontWeight::Normal,
    );
    let (glyphs, _clusters) = context.scaled_font().text_to_glyphs(
        0.0_f64,
        0.0_f64,
        character.encode_utf8(&mut [0_u8; 4]),
    )?;
    let natural = context.glyph_extents(&glyphs)?.x_advance();
    let supported = !glyphs.is_empty() && glyphs.iter().all(|glyph| glyph.index() != 0);
    if supported {
        context.translate(x, y);
        if width > 0.0_f64 && natural > 0.0_f64 {
            context.scale(width / natural, 1.0_f64);
        }
        context.show_glyphs(&glyphs)?;
    }
    context.restore()?;
    if supported {
        context.move_to(x + width, y);
    } else {
        show(context, width)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::{FontSlant, FontWeight, Format, ImageSurface};

    #[test]
    fn zero_natural_advance_keeps_ink_and_the_requested_cursor_width() {
        for width in [0.0_f64, 8.0_f64] {
            let surface = ImageSurface::create(Format::Rgb24, 100, 50).unwrap();
            let context = Context::new(&surface).unwrap();
            context.set_font_size(24.0_f64);
            context.set_source_rgb(1.0_f64, 1.0_f64, 1.0_f64);
            context.paint().unwrap();
            let mut before = Vec::new();
            surface
                .with_data(|bytes| before.extend_from_slice(bytes))
                .unwrap();
            context.set_source_rgb(0.0_f64, 0.0_f64, 0.0_f64);
            context.move_to(30.0_f64, 30.0_f64);
            show_fallback(&context, '\u{5b0}', width).unwrap();
            assert_eq!(
                context.current_point().unwrap(),
                (30.0_f64 + width, 30.0_f64)
            );
            let mut actual = Vec::new();
            surface
                .with_data(|bytes| actual.extend_from_slice(bytes))
                .unwrap();
            assert_ne!(actual, before);
            context.set_source_rgb(1.0_f64, 1.0_f64, 1.0_f64);
            context.paint().unwrap();
            context.set_source_rgb(0.0_f64, 0.0_f64, 0.0_f64);
            context.select_font_face("sans-serif", FontSlant::Normal, FontWeight::Normal);
            context.move_to(30.0_f64, 30.0_f64);
            context.show_text("\u{5b0}").unwrap();
            surface
                .with_data(|bytes| assert_eq!(bytes, actual))
                .unwrap();
        }
    }

    #[test]
    fn fallback_keeps_the_font_and_advance_for_supported_and_missing_characters() {
        let surface = ImageSurface::create(Format::Rgb24, 200, 50).unwrap();
        let context = Context::new(&surface).unwrap();
        context.select_font_face("Noto Sans CJK JP", FontSlant::Normal, FontWeight::Normal);
        context.set_font_size(14.0_f64);
        let original = context
            .scaled_font()
            .text_to_glyphs(0.0_f64, 0.0_f64, "国")
            .unwrap();
        for character in ['😀', '\u{378}', '\u{200d}', '\u{5b0}'] {
            context.move_to(5.0_f64, 30.0_f64);
            let width = advance(&context, character).unwrap();
            show_fallback(&context, character, width).unwrap();
            let (x, y) = context.current_point().unwrap();
            assert!((x - 5.0_f64 - width).abs() < 0.001_f64);
            assert!((y - 30.0_f64).abs() < 0.001_f64);
            let restored = context
                .scaled_font()
                .text_to_glyphs(0.0_f64, 0.0_f64, "国")
                .unwrap();
            assert_eq!(
                restored
                    .0
                    .iter()
                    .map(cairo::Glyph::index)
                    .collect::<Vec<_>>(),
                original
                    .0
                    .iter()
                    .map(cairo::Glyph::index)
                    .collect::<Vec<_>>()
            );
        }
    }
}
