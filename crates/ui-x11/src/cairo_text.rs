//! cairoが受け取れないスカラー値は、値を変えず欠落glyphとして描く。

use cairo::{Context, Error};
use nene_ledger_core::display_width::char_columns;

/// 通常文字と欠落glyphを同じ送り幅の経路で描く。
pub(crate) fn show(context: &Context, text: &str) -> Result<(), Error> {
    for (valid, missing) in parts(text) {
        if !valid.is_empty() {
            context.show_text(valid)?;
        }
        if let Some(character) = missing {
            show_missing(context, missing_advance(context, character)?)?;
        }
    }
    Ok(())
}

/// 原文字列の部分範囲も、描画と同じ字送りで測る。
pub(crate) fn advance(context: &Context, text: &str) -> Result<f64, Error> {
    let mut width = 0.0_f64;
    for (valid, missing) in parts(text) {
        width += context.text_extents(valid)?.x_advance();
        if let Some(character) = missing {
            width += missing_advance(context, character)?;
        }
    }
    Ok(width)
}

/// 非文字66個と、cairo-rsのC文字列に入らないNUL。通常の未割当て文字はそのまま字体へ渡す。
fn unsupported(character: char) -> bool {
    let scalar = u32::from(character);
    character == '\0' || ('\u{fdd0}'..='\u{fdef}').contains(&character) || scalar & 0xfffe == 0xfffe
}

/// 元のバイト位置を保ったまま、有効な部分と直後の欠落1字へ分ける。通常文字だけなら割当てなしの1部分。
fn parts(text: &str) -> impl Iterator<Item = (&str, Option<char>)> {
    text.split_inclusive(unsupported).map(|part| {
        match part
            .chars()
            .next_back()
            .filter(|&character| unsupported(character))
        {
            Some(character) => (
                part.strip_suffix(character).unwrap_or(part),
                Some(character),
            ),
            None => (part, None),
        }
    })
}

/// CharAdvancesの未計測字と同じ基準。通常文字の実測と同じ字体・大きさを使用する。
fn missing_advance(context: &Context, character: char) -> Result<f64, Error> {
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
fn show_missing(context: &Context, width: f64) -> Result<(), Error> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::{FontSlant, FontWeight, Format, ImageSurface};

    fn context() -> Context {
        let surface = ImageSurface::create(Format::Rgb24, 800, 80).unwrap();
        let context = Context::new(&surface).unwrap();
        context.select_font_face("Noto Sans CJK JP", FontSlant::Normal, FontWeight::Normal);
        context.set_font_size(14.0_f64);
        context.move_to(0.0_f64, 30.0_f64);
        context
    }

    fn noncharacters() -> Vec<char> {
        ('\u{fdd0}'..='\u{fdef}')
            .chain((0..=16_u32).flat_map(|plane| {
                [0xfffe_u32, 0xffff_u32].map(|tail| char::from_u32(plane * 0x10000 + tail).unwrap())
            }))
            .collect()
    }

    #[test]
    fn every_noncharacter_and_nul_are_isolated_without_poisoning_cairo() {
        let mut characters = noncharacters();
        assert_eq!(characters.len(), 66);
        characters.push('\0');
        for character in characters {
            let context = context();
            let text = format!("{character}A{character}{character}日本B{character}");
            let original = text.clone();
            let width = advance(&context, &text).unwrap();
            show(&context, &text).unwrap();
            let (after, _) = context.current_point().unwrap();
            assert!((after - width).abs() < 0.001_f64);
            context.show_text("still alive").unwrap();
            assert_eq!(text, original);
            assert!(unsupported(character));
        }
    }

    #[test]
    fn ordinary_text_is_borrowed_as_one_run_and_keeps_its_measurement() {
        let context = context();
        for text in [
            "",
            "plain",
            "日本😀e\u{301}",
            "\u{fdcf}\u{fdf0}\u{fffd}\u{10000}\u{10fffd}",
        ] {
            assert!(!text.chars().any(unsupported));
            assert!(
                (advance(&context, text).unwrap()
                    - context.text_extents(text).unwrap().x_advance())
                .abs()
                    < 0.001_f64
            );
            assert!(parts(text).all(|(part, missing)| part == text && missing.is_none()));
        }
    }
}
