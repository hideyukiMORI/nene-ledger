//! 表を二つの領域に分ける配置と、各領域の座標への変換（GitHub #881）。

use crate::display_scale::DisplayScale;
use crate::pixel_point::PixelPoint;
use crate::pixel_rect::PixelRect;
use crate::pixel_size::PixelSize;

/// 窓の飾りを除いた領域の分割方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaneSplit {
    /// 左から右へ並べる。
    SideBySide,
    /// 上から下へ並べる。
    Stacked,
}

impl PaneSplit {
    /// 先の表、区切り、後の表の順。奇数の余りは後の表に渡す。
    #[must_use]
    pub fn regions(self, area: PixelRect, scale: DisplayScale) -> [PixelRect; 3] {
        let size = area.size();
        let length = match self {
            Self::SideBySide => size.width(),
            Self::Stacked => size.height(),
        };
        let gap = scale.px(3).min(length.saturating_sub(2));
        let first = length.saturating_sub(gap) / 2;
        let second = first.saturating_add(gap);
        let region = |start: u32, extent| {
            let x = area.origin().x();
            let y = area.origin().y();
            match self {
                Self::SideBySide => PixelRect::new(
                    PixelPoint::new(x.saturating_add(start), y),
                    PixelSize::new(extent, size.height()),
                ),
                Self::Stacked => PixelRect::new(
                    PixelPoint::new(x, y.saturating_add(start)),
                    PixelSize::new(size.width(), extent),
                ),
            }
        };
        [
            region(0, first),
            region(first, gap),
            region(second, length.saturating_sub(second)),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verify_regions(area: PixelRect, regions: [PixelRect; 3]) {
        for x in 0..18 {
            for y in 27..46 {
                let at = PixelPoint::new(x, y);
                let count = regions
                    .iter()
                    .filter(|r| r.local_point(at).is_some())
                    .count();
                assert_eq!(count, usize::from(area.local_point(at).is_some()));
            }
        }
    }

    #[test]
    fn a_click_belongs_to_exactly_one_region_even_in_a_tiny_window() {
        for split in [PaneSplit::SideBySide, PaneSplit::Stacked] {
            for n in 0..16 {
                let area = PixelRect::new(PixelPoint::new(1, 28), PixelSize::new(n, n));
                let regions = split.regions(area, DisplayScale::of_percent(150));
                verify_regions(area, regions);
            }
        }
    }

    #[test]
    fn split_coordinates_exclude_the_title_bar_and_divider() {
        let area = PixelRect::new(PixelPoint::new(1, 35), PixelSize::new(801, 600));
        let [left, gap, right] = PaneSplit::SideBySide.regions(area, DisplayScale::of_percent(125));
        assert_eq!(left.size().width(), 398);
        assert_eq!(gap.size().width(), 4);
        assert_eq!(right.size().width(), 399);
        assert_eq!(
            right.local_point(PixelPoint::new(403, 35)),
            Some(PixelPoint::new(0, 0))
        );
        assert_eq!(right.local_point(PixelPoint::new(402, 35)), None);
        let [top, _, bottom] = PaneSplit::Stacked.regions(area, DisplayScale::hundred());
        assert_eq!(top.size().height(), 298);
        assert_eq!(
            bottom.local_point(PixelPoint::new(21, 341)),
            Some(PixelPoint::new(20, 5))
        );
    }
}
