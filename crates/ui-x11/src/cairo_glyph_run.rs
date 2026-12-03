//! 描画と測定が共有するglyph配置。確認できた単純配置の欠落字だけを代替する。

use cairo::{Context, Error, Glyph};

use crate::{cairo_mapping, cairo_missing};

/// 元のglyphと、送り幅を合わせて代替する欠落字の位置。
pub(crate) struct GlyphRun {
    glyphs: Vec<Glyph>,
    missing: Vec<(usize, char, f64)>,
    width: f64,
}

impl GlyphRun {
    pub(crate) fn new(context: &Context, text: &str) -> Result<Self, Error> {
        let font = context.scaled_font();
        let (glyphs, _clusters) = font.text_to_glyphs(0.0_f64, 0.0_f64, text)?;
        let width = font.glyph_extents(&glyphs).x_advance();
        let mut run = Self {
            glyphs,
            missing: Vec::new(),
            width,
        };
        if run.glyphs.iter().any(|glyph| glyph.index() == 0)
            && cairo_mapping::is_simple(&font, text, &run.glyphs, width)?
        {
            run.adjust_missing(context, text)?;
        }
        Ok(run)
    }

    pub(crate) fn width(&self) -> f64 {
        self.width
    }

    fn adjust_missing(&mut self, context: &Context, text: &str) -> Result<(), Error> {
        let natural = context
            .glyph_extents(&[Glyph::new(0, 0.0_f64, 0.0_f64)])?
            .x_advance();
        let mut shift = 0.0_f64;
        for (index, (glyph, character)) in self.glyphs.iter_mut().zip(text.chars()).enumerate() {
            glyph.set_x(glyph.x() + shift);
            if glyph.index() == 0 {
                let width = cairo_missing::advance(context, character)?;
                self.missing.push((index, character, width));
                shift += width - natural;
            }
        }
        self.width += shift;
        Ok(())
    }

    pub(crate) fn show(&self, context: &Context) -> Result<(), Error> {
        let (x, y) = context.current_point()?;
        context.save()?;
        context.translate(x, y);
        let mut start = 0;
        for &(index, character, width) in &self.missing {
            context.show_glyphs(self.glyphs.get(start..index).unwrap_or_default())?;
            if let Some(glyph) = self.glyphs.get(index) {
                context.move_to(glyph.x(), glyph.y());
                cairo_missing::show_fallback(context, character, width)?;
            }
            start = index.saturating_add(1);
        }
        context.show_glyphs(self.glyphs.get(start..).unwrap_or_default())?;
        context.restore()?;
        context.move_to(x + self.width, y);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairo::{FontSlant, FontWeight, Format, ImageSurface};

    fn rendered(text: &str, glyph_run: bool) -> (Vec<u8>, f64) {
        let surface = ImageSurface::create(Format::Rgb24, 400, 50).unwrap();
        let context = Context::new(&surface).unwrap();
        context.select_font_face("Noto Sans CJK JP", FontSlant::Normal, FontWeight::Normal);
        context.set_font_size(14.0_f64);
        context.set_source_rgb(1.0_f64, 1.0_f64, 1.0_f64);
        context.paint().unwrap();
        context.set_source_rgb(0.0_f64, 0.0_f64, 0.0_f64);
        context.move_to(9.0_f64, 30.0_f64);
        let width = if glyph_run {
            let run = GlyphRun::new(&context, text).unwrap();
            run.show(&context).unwrap();
            run.width()
        } else {
            context.show_text(text).unwrap();
            context.text_extents(text).unwrap().x_advance()
        };
        let (after, _) = context.current_point().unwrap();
        assert!((after - 9.0_f64 - width).abs() < 0.001_f64);
        let mut bytes = Vec::new();
        surface
            .with_data(|data| bytes.extend_from_slice(data))
            .unwrap();
        (bytes, width)
    }

    #[test]
    fn supported_glyph_runs_keep_pixels_and_advance_of_the_existing_renderer() {
        for text in [
            "",
            "00123 alpha value",
            "日本語ひらがなカタカナ",
            "e\u{301} fi ffi",
        ] {
            let (old, old_width) = rendered(text, false);
            let (new, new_width) = rendered(text, true);
            assert_eq!(old, new, "{text:?}");
            assert!((old_width - new_width).abs() < 0.001_f64);
        }
    }
}
