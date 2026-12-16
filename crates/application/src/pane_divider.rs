//! 2 つの表の区切りの帯を描く（GitHub #1425）。普段は窓の飾りと同じ控えめな帯で、強調の色はドラッグ中だけ使う。

use alloc::vec::Vec;
use nene_ledger_core::{
    display_scale::DisplayScale, draw_command::DrawCommand, palette::Palette,
    pixel_point::PixelPoint, pixel_rect::PixelRect, pixel_size::PixelSize,
};

/// 区切りの見え方。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DividerState {
    /// 何も触れていない。
    Rest,
    /// 指が乗っている。
    Hover,
    /// ドラッグしている。
    Drag,
}

/// 帯の両の長辺に沿う太さ `line` の線。
fn edges(band: PixelRect, line: u32, vertical: bool) -> [PixelRect; 2] {
    let size = band.size();
    let (x, y) = (band.origin().x(), band.origin().y());
    if vertical {
        let far = x.saturating_add(size.width().saturating_sub(line));
        [
            PixelRect::new(band.origin(), PixelSize::new(line, size.height())),
            PixelRect::new(PixelPoint::new(far, y), PixelSize::new(line, size.height())),
        ]
    } else {
        let far = y.saturating_add(size.height().saturating_sub(line));
        [
            PixelRect::new(band.origin(), PixelSize::new(size.width(), line)),
            PixelRect::new(PixelPoint::new(x, far), PixelSize::new(size.width(), line)),
        ]
    }
}

/// 帯 `band` の塗り、両の長辺の 1 画素の線、中央のつまみ（2 画素の点を 2 画素空けて 3 つ）。
/// 帯は窓の飾りの色（`title_bar`）で、線は `border`。つまみは普段 `gutter_text`、指が乗れば `text`。
/// ドラッグ中だけ帯を強調の色（`cursor`）にし、つまみを背景の色で抜く。
#[must_use]
pub fn commands(
    band: PixelRect,
    state: DividerState,
    palette: Palette,
    scale: DisplayScale,
) -> Vec<DrawCommand> {
    let size = band.size();
    let (x, y) = (band.origin().x(), band.origin().y());
    let vertical = size.height() >= size.width();
    let (fill, grip) = match state {
        DividerState::Rest => (palette.title_bar(), palette.gutter_text()),
        DividerState::Hover => (palette.button_hover(), palette.text()),
        DividerState::Drag => (palette.cursor(), palette.background()),
    };
    let mut commands = alloc::vec![DrawCommand::Fill {
        rect: band,
        color: fill
    }];
    let line = scale.px(1).max(1);
    let thickness = if vertical {
        size.width()
    } else {
        size.height()
    };
    if state != DividerState::Drag && thickness > line.saturating_mul(2) {
        commands.extend(edges(band, line, vertical).map(|rect| DrawCommand::Fill {
            rect,
            color: palette.border(),
        }));
    }
    let dot = scale.px(2).max(1);
    let step = dot.saturating_mul(2);
    let run = dot.saturating_mul(5);
    let length = if vertical {
        size.height()
    } else {
        size.width()
    };
    if thickness < dot || length < run.saturating_mul(2) {
        return commands;
    }
    let across = (thickness - dot) / 2;
    let along = (length - run) / 2;
    for i in 0..3_u32 {
        let offset = along.saturating_add(step.saturating_mul(i));
        let origin = if vertical {
            PixelPoint::new(x.saturating_add(across), y.saturating_add(offset))
        } else {
            PixelPoint::new(x.saturating_add(offset), y.saturating_add(across))
        };
        commands.push(DrawCommand::Fill {
            rect: PixelRect::new(origin, PixelSize::new(dot, dot)),
            color: grip,
        });
    }
    commands
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_core::color::Color;

    fn palette() -> Palette {
        Palette::from_roles(|role| {
            let n = u8::try_from(role.index()).unwrap_or(u8::MAX);
            Color::new(n, n, n)
        })
    }

    fn inside(outer: PixelRect, inner: PixelRect) -> bool {
        inner.origin().x() >= outer.origin().x()
            && inner.origin().y() >= outer.origin().y()
            && inner.origin().x() + inner.size().width()
                <= outer.origin().x() + outer.size().width()
            && inner.origin().y() + inner.size().height()
                <= outer.origin().y() + outer.size().height()
    }

    fn verify(band: PixelRect, state: DividerState, scale: u32) {
        let palette = palette();
        let commands = commands(band, state, palette, DisplayScale::of_percent(scale));
        let accent = commands.iter().any(
            |command| matches!(command, DrawCommand::Fill { color, .. } if *color == palette.cursor()),
        );
        assert_eq!(accent, state == DividerState::Drag);
        for command in &commands {
            let DrawCommand::Fill { rect, .. } = command else {
                panic!("{command:?}");
            };
            assert!(inside(band, *rect), "{rect:?} {band:?}");
        }
    }

    #[test]
    fn divider_stays_inside_its_band_and_uses_the_accent_only_while_dragging() {
        for (band, scale) in [
            (
                PixelRect::new(PixelPoint::new(500, 35), PixelSize::new(5, 600)),
                100,
            ),
            (
                PixelRect::new(PixelPoint::new(1, 300), PixelSize::new(800, 10)),
                200,
            ),
            (
                PixelRect::new(PixelPoint::new(0, 0), PixelSize::new(1, 3)),
                100,
            ),
        ] {
            for state in [DividerState::Rest, DividerState::Hover, DividerState::Drag] {
                verify(band, state, scale);
            }
        }
    }

    #[test]
    fn divider_grip_is_three_dots_centred_along_the_band() {
        let band = PixelRect::new(PixelPoint::new(500, 35), PixelSize::new(5, 600));
        let commands = commands(band, DividerState::Rest, palette(), DisplayScale::hundred());
        let dots: Vec<_> = commands
            .iter()
            .filter_map(|command| {
                if let DrawCommand::Fill { rect, color } = command
                    && *color == palette().gutter_text()
                {
                    Some(*rect)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(dots.len(), 3);
        assert_eq!(dots[0].origin(), PixelPoint::new(501, 35 + 295));
        assert_eq!(dots[2].origin(), PixelPoint::new(501, 35 + 303));
    }
}
