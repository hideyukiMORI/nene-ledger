//! 2 つの表の区切りを描く（GitHub #1425・#1436）。窓の縁や詳細ペインの境と同じ線 1 本で、強調の色は使わない。

use alloc::vec::Vec;
use nene_ledger_core::{
    draw_command::DrawCommand, palette::Palette, pixel_point::PixelPoint, pixel_rect::PixelRect,
    pixel_size::PixelSize,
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

/// 線 `line` の両側に線 1 本ずつ重ねた、3 倍の太さの矩形。
fn thickened(line: PixelRect) -> PixelRect {
    let (origin, size) = (line.origin(), line.size());
    if size.height() >= size.width() {
        let width = size.width();
        PixelRect::new(
            PixelPoint::new(origin.x().saturating_sub(width), origin.y()),
            PixelSize::new(width.saturating_mul(3), size.height()),
        )
    } else {
        let height = size.height();
        PixelRect::new(
            PixelPoint::new(origin.x(), origin.y().saturating_sub(height)),
            PixelSize::new(size.width(), height.saturating_mul(3)),
        )
    }
}

/// 区切りの線 `line`。普段は `border`、指が乗れば太さを変えずに `gutter_text`。ドラッグ中は表を動かさずに
/// 両側へ重ねて 3 倍の太さにする（強調の色は、今のセルと操作中の表のために残す）。
#[must_use]
pub fn commands(line: PixelRect, state: DividerState, palette: Palette) -> Vec<DrawCommand> {
    let (rect, color) = match state {
        DividerState::Rest => (line, palette.border()),
        DividerState::Hover => (line, palette.gutter_text()),
        DividerState::Drag => (thickened(line), palette.gutter_text()),
    };
    alloc::vec![DrawCommand::Fill { rect, color }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_core::color::Color;

    #[test]
    fn divider_is_one_neutral_line_that_thickens_in_place_while_dragging() {
        let palette = Palette::from_roles(|role| {
            let n = u8::try_from(role.index()).unwrap_or(u8::MAX);
            Color::new(n, n, n)
        });
        let side = PixelRect::new(PixelPoint::new(500, 35), PixelSize::new(1, 600));
        let stacked = PixelRect::new(PixelPoint::new(1, 300), PixelSize::new(800, 2));
        let wide_side = PixelRect::new(PixelPoint::new(499, 35), PixelSize::new(3, 600));
        let wide_stacked = PixelRect::new(PixelPoint::new(1, 298), PixelSize::new(800, 6));
        for (line, wide) in [(side, wide_side), (stacked, wide_stacked)] {
            for (state, rect, color) in [
                (DividerState::Rest, line, palette.border()),
                (DividerState::Hover, line, palette.gutter_text()),
                (DividerState::Drag, wide, palette.gutter_text()),
            ] {
                assert_eq!(
                    commands(line, state, palette),
                    [DrawCommand::Fill { rect, color }]
                );
            }
        }
    }
}
