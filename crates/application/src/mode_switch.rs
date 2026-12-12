//! 状態の行の Basic / Vim。描画と押せる範囲を同じ矩形から決める。
use alloc::{string::String, vec::Vec};
use nene_ledger_core::{
    color::Color, contrast::meets, draw_command::DrawCommand, glyph_metrics::GlyphMetrics,
    palette::Palette, pixel_point::PixelPoint, pixel_rect::PixelRect, pixel_size::PixelSize,
    text_role::TextRole, theme_derivation::TEXT_RATIO,
};

pub(crate) struct ModeSwitch {
    basic: PixelRect,
    vim: PixelRect,
    pad: u32,
}

fn rect(x: u32, y: u32, w: u32, h: u32) -> PixelRect {
    PixelRect::new(PixelPoint::new(x, y), PixelSize::new(w, h))
}

impl ModeSwitch {
    pub(crate) fn new(band: PixelRect, metrics: GlyphMetrics) -> Self {
        let pad = metrics.half_width();
        let inset = metrics.px(3);
        let y = band.origin().y().saturating_add(inset);
        let height = band.size().height().saturating_sub(inset.saturating_mul(2));
        let x = band.origin().x().saturating_add(pad);
        let unit = pad.min(band.size().width().saturating_sub(pad) / 12);
        let basic = rect(x, y, unit.saturating_mul(7), height);
        let vim = rect(
            x.saturating_add(basic.size().width()),
            y,
            unit.saturating_mul(5),
            height,
        );
        Self {
            basic,
            vim,
            pad: unit,
        }
    }

    pub(crate) fn end(&self) -> u32 {
        self.vim
            .origin()
            .x()
            .saturating_add(self.vim.size().width())
    }

    pub(crate) fn target(&self, at: PixelPoint) -> Option<bool> {
        if at.y().checked_sub(self.basic.origin().y())? >= self.basic.size().height()
            || at.x() < self.basic.origin().x()
            || at.x() >= self.end()
        {
            return None;
        }
        Some(at.x() >= self.vim.origin().x())
    }

    pub(crate) fn paint(
        &self,
        commands: &mut Vec<DrawCommand>,
        palette: Palette,
        (enabled, baseline): (bool, u32),
    ) {
        for (clip, name, active) in [(self.basic, "Basic", !enabled), (self.vim, "Vim", enabled)] {
            let (bg, color) = if active {
                (palette.cursor(), ink(palette.cursor()))
            } else {
                (palette.title_bar(), palette.gutter_text())
            };
            let (x, y) = (clip.origin().x(), clip.origin().y());
            let (w, h) = (clip.size().width(), clip.size().height());
            let radius = (self.pad / 5).min(h / 2);
            for area in [
                rect(
                    x.saturating_add(radius),
                    y,
                    w.saturating_sub(radius.saturating_mul(2)),
                    h,
                ),
                rect(
                    x,
                    y.saturating_add(radius),
                    w,
                    h.saturating_sub(radius.saturating_mul(2)),
                ),
            ] {
                commands.push(DrawCommand::Fill {
                    rect: area,
                    color: bg,
                });
            }
            commands.push(DrawCommand::Text {
                baseline: PixelPoint::new(x.saturating_add(self.pad), baseline),
                text: String::from(name),
                color,
                clip,
                role: TextRole::Chrome,
            });
        }
    }
}

fn ink(background: Color) -> Color {
    let black = Color::new(0, 0, 0);
    if meets(black, background, TEXT_RATIO) {
        black
    } else {
        Color::new(255, 255, 255)
    }
}
