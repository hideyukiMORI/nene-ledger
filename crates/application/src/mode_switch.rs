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
    line: u32,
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
            line: metrics.px(1),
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

    /// 角を落とした札 `area` を `color` で塗る。
    fn plate(&self, commands: &mut Vec<DrawCommand>, area: PixelRect, color: Color) {
        let (x, y) = (area.origin().x(), area.origin().y());
        let (w, h) = (area.size().width(), area.size().height());
        let radius = (self.pad / 5).min(h / 2);
        let both = radius.saturating_mul(2);
        for part in [
            rect(x.saturating_add(radius), y, w.saturating_sub(both), h),
            rect(x, y.saturating_add(radius), w, h.saturating_sub(both)),
        ] {
            commands.push(DrawCommand::Fill { rect: part, color });
        }
    }

    pub(crate) fn paint(
        &self,
        commands: &mut Vec<DrawCommand>,
        palette: Palette,
        (enabled, baseline, resting): (bool, u32, bool),
    ) {
        for (clip, name, active) in [(self.basic, "Basic", !enabled), (self.vim, "Vim", enabled)] {
            let (bg, color) = if active && !resting {
                (palette.cursor(), ink(palette.cursor()))
            } else {
                (palette.title_bar(), palette.gutter_text())
            };
            if active && resting {
                // 操作していない表では、塗らずに枠だけで今のモードを示す（GitHub #1438）。
                self.plate(commands, clip, palette.gutter_text());
                self.plate(commands, inset(clip, self.line), bg);
            } else {
                self.plate(commands, clip, bg);
            }
            commands.push(DrawCommand::Text {
                baseline: PixelPoint::new(clip.origin().x().saturating_add(self.pad), baseline),
                text: String::from(name),
                color,
                clip,
                role: TextRole::Chrome,
            });
        }
    }
}

/// 矩形 `area` の四辺を `line` だけ内側へ寄せたもの。
fn inset(area: PixelRect, line: u32) -> PixelRect {
    let both = line.saturating_mul(2);
    rect(
        area.origin().x().saturating_add(line),
        area.origin().y().saturating_add(line),
        area.size().width().saturating_sub(both),
        area.size().height().saturating_sub(both),
    )
}

fn ink(background: Color) -> Color {
    let black = Color::new(0, 0, 0);
    if meets(black, background, TEXT_RATIO) {
        black
    } else {
        Color::new(255, 255, 255)
    }
}
