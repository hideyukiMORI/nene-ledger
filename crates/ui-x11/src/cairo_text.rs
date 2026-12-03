//! 安全な文字列の区切りと、描画・字送りの共通入口。元の文字列は変えない。

use crate::cairo_glyph_run::GlyphRun;
use cairo::{Context, Error};

/// 通常文字と欠落glyphを同じ送り幅の経路で描く。
pub(crate) fn show(context: &Context, text: &str) -> Result<(), Error> {
    for (valid, missing) in parts(text) {
        if !valid.is_empty() {
            GlyphRun::new(context, valid)?.show(context)?;
        }
        if let Some(character) = missing {
            crate::cairo_missing::show(
                context,
                crate::cairo_missing::advance(context, character)?,
            )?;
        }
    }
    Ok(())
}

/// 原文字列の部分範囲も、描画と同じ字送りで測る。
pub(crate) fn advance(context: &Context, text: &str) -> Result<f64, Error> {
    let mut width = 0.0_f64;
    for (valid, missing) in parts(text) {
        width += GlyphRun::new(context, valid)?.width();
        if let Some(character) = missing {
            width += crate::cairo_missing::advance(context, character)?;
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
        for text in ["", "plain", "日本e\u{301}"] {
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
    #[test]
    fn noncharacter_neighbors_are_not_classified_as_noncharacters() {
        assert!(
            "\u{fdcf}\u{fdf0}\u{fffd}\u{10000}\u{10fffd}"
                .chars()
                .all(|ch| !unsupported(ch))
        );
    }
}
