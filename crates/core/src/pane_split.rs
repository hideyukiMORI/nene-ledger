//! 表を二つの領域に分ける配置と、各領域の座標への変換（GitHub #881・#1425）。

use crate::display_scale::DisplayScale;
use crate::pane_ratio::PaneRatio;
use crate::pixel_point::PixelPoint;
use crate::pixel_rect::PixelRect;
use crate::pixel_size::PixelSize;
use crate::pointer_point::PointerPoint;

/// 窓の飾りを除いた領域の分割方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaneSplit {
    /// 左から右へ並べる。
    SideBySide,
    /// 上から下へ並べる。
    Stacked,
}

/// 区切りの線の太さ（100% の画素）。窓の縁・詳細ペインの境の線と同じ（GitHub #1436）。
const GAP: u32 = 1;
/// 線の両側で、指が乗れば区切りとして扱う幅（100% の画素）。線は細くても、つかめる幅は合わせて 9 画素に保つ。
const REACH: u32 = 4;
/// 真ん中に吸い付く距離（100% の画素）。
const SNAP: u32 = 8;

impl PaneSplit {
    fn length(self, size: PixelSize) -> u32 {
        match self {
            Self::SideBySide => size.width(),
            Self::Stacked => size.height(),
        }
    }

    /// 区切りの幅と、先の表が取れる長さの範囲。
    fn bounds(self, area: PixelRect, scale: DisplayScale) -> (u32, u32, u32, u32) {
        let length = self.length(area.size());
        let gap = scale.px(GAP).min(length.saturating_sub(2));
        let available = length.saturating_sub(gap);
        // 左右は行番号と 1 列半、上下は見出し・2 行・横のスクロールバー・状態の行が残る長さ。
        let minimum = match self {
            Self::SideBySide => 200,
            Self::Stacked => 120,
        };
        let least = scale.px(minimum).min(available / 2);
        (gap, available, least, available.saturating_sub(least))
    }

    fn first_length(self, area: PixelRect, scale: DisplayScale, ratio: PaneRatio) -> u32 {
        let (_, available, least, most) = self.bounds(area, scale);
        let wanted = u64::from(available) * u64::from(ratio.permille()) / 1000;
        u32::try_from(wanted).unwrap_or(u32::MAX).clamp(least, most)
    }

    fn band(self, area: PixelRect, start: u32, extent: u32) -> PixelRect {
        let size = area.size();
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
    }

    /// 先の表、区切り、後の表の順。`ratio` が半分なら奇数の余りは後の表に渡す。
    #[must_use]
    pub fn regions(self, area: PixelRect, scale: DisplayScale, ratio: PaneRatio) -> [PixelRect; 3] {
        let length = self.length(area.size());
        let (gap, ..) = self.bounds(area, scale);
        let first = self.first_length(area, scale, ratio);
        let second = first.saturating_add(gap);
        [
            self.band(area, 0, first),
            self.band(area, first, gap),
            self.band(area, second, length.saturating_sub(second)),
        ]
    }

    /// 区切りをつかめる範囲。見える区切りより両側に少し広い（表の端の数画素を区切りに譲る）。
    #[must_use]
    pub fn grip(self, area: PixelRect, scale: DisplayScale, ratio: PaneRatio) -> PixelRect {
        let length = self.length(area.size());
        let (gap, ..) = self.bounds(area, scale);
        let first = self.first_length(area, scale, ratio);
        let reach = scale.px(REACH);
        let start = first.saturating_sub(reach);
        let end = first.saturating_add(gap).saturating_add(reach).min(length);
        self.band(area, start, end.saturating_sub(start))
    }

    /// 先の表を `grow` なら広げ、でなければ狭める。区切りを除いた長さの 5% ずつ、各表の最小の長さで止まる。
    /// ドラッグの代わりの操作（WCAG 2.5.7）。
    #[must_use]
    pub fn step(
        self,
        (area, scale): (PixelRect, DisplayScale),
        ratio: PaneRatio,
        grow: bool,
    ) -> PaneRatio {
        let (_, available, least, most) = self.bounds(area, scale);
        if available == 0 {
            return ratio;
        }
        let first = self.first_length(area, scale, ratio);
        let delta = available.div_ceil(20);
        let next = if grow {
            first.saturating_add(delta)
        } else {
            first.saturating_sub(delta)
        }
        .clamp(least, most);
        let permille = (u64::from(next) * 1000).div_ceil(u64::from(available));
        PaneRatio::of_permille(u16::try_from(permille).unwrap_or(1000))
    }

    /// 区切りを `at` までドラッグしたときの割合。区切りの中心が指に付いてゆき、各表の最小の長さで止まる。
    /// 真ん中の近くでは半分に吸い付く。
    #[must_use]
    pub fn ratio_at(self, area: PixelRect, scale: DisplayScale, at: PointerPoint) -> PaneRatio {
        let (gap, available, least, most) = self.bounds(area, scale);
        if available == 0 {
            return PaneRatio::HALF;
        }
        let (pointer, origin) = match self {
            Self::SideBySide => (at.x(), area.origin().x()),
            Self::Stacked => (at.y(), area.origin().y()),
        };
        let offset = i64::from(pointer) - i64::from(origin) - i64::from(gap / 2);
        let first = u32::try_from(offset.max(0))
            .unwrap_or(u32::MAX)
            .clamp(least, most);
        if first.abs_diff(available / 2) <= scale.px(SNAP) {
            return PaneRatio::HALF;
        }
        // 割合から戻した長さが `first` と同じになるよう切り上げる。
        let permille = (u64::from(first) * 1000).div_ceil(u64::from(available));
        PaneRatio::of_permille(u16::try_from(permille).unwrap_or(1000))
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
            for (n, permille) in (0..16).flat_map(|n| [(n, 0), (n, 500), (n, 1000)]) {
                let area = PixelRect::new(PixelPoint::new(1, 28), PixelSize::new(n, n));
                let ratio = PaneRatio::of_permille(permille);
                verify_regions(
                    area,
                    split.regions(area, DisplayScale::of_percent(150), ratio),
                );
            }
        }
    }

    #[test]
    fn split_coordinates_exclude_the_title_bar_and_divider() {
        let area = PixelRect::new(PixelPoint::new(1, 35), PixelSize::new(801, 600));
        let scale = DisplayScale::of_percent(125);
        let [left, gap, right] = PaneSplit::SideBySide.regions(area, scale, PaneRatio::HALF);
        assert_eq!(left.size().width(), 400);
        assert_eq!(gap.size().width(), 1);
        assert_eq!(right.size().width(), 400);
        assert_eq!(
            right.local_point(PixelPoint::new(402, 35)),
            Some(PixelPoint::new(0, 0))
        );
        assert_eq!(right.local_point(PixelPoint::new(401, 35)), None);
        let [top, _, bottom] =
            PaneSplit::Stacked.regions(area, DisplayScale::hundred(), PaneRatio::HALF);
        assert_eq!(top.size().height(), 299);
        assert_eq!(
            bottom.local_point(PixelPoint::new(21, 335)),
            Some(PixelPoint::new(20, 0))
        );
    }

    #[test]
    fn the_ratio_survives_window_resizes_and_keeps_each_pane_usable() {
        let scale = DisplayScale::hundred();
        let ratio = PaneRatio::of_permille(250);
        for width in [1001, 2001] {
            let area = PixelRect::new(PixelPoint::new(0, 0), PixelSize::new(width, 400));
            let [left, gap, right] = PaneSplit::SideBySide.regions(area, scale, ratio);
            assert_eq!(left.size().width(), (width - 1) / 4);
            assert_eq!(
                left.size().width() + gap.size().width() + right.size().width(),
                width
            );
        }
        // 狭い窓では最小の長さで止まり、さらに狭ければ半分ずつ。
        let narrow = PixelRect::new(PixelPoint::new(0, 0), PixelSize::new(501, 300));
        let [left, ..] = PaneSplit::SideBySide.regions(narrow, scale, PaneRatio::of_permille(0));
        assert_eq!(left.size().width(), 200);
        let [_, _, right] =
            PaneSplit::SideBySide.regions(narrow, scale, PaneRatio::of_permille(1000));
        assert_eq!(right.size().width(), 200);
        let tiny = PixelRect::new(PixelPoint::new(0, 0), PixelSize::new(201, 300));
        let [small_left, _, small_right] =
            PaneSplit::SideBySide.regions(tiny, scale, PaneRatio::of_permille(0));
        assert_eq!(
            (small_left.size().width(), small_right.size().width()),
            (100, 100)
        );
        let [top, ..] = PaneSplit::Stacked.regions(narrow, scale, PaneRatio::of_permille(0));
        assert_eq!(top.size().height(), 120);
    }

    #[test]
    fn dragging_places_the_divider_under_the_pointer_and_snaps_to_half() {
        let scale = DisplayScale::hundred();
        let area = PixelRect::new(PixelPoint::new(10, 40), PixelSize::new(1001, 600));
        let split = PaneSplit::SideBySide;
        for x in [-50_i32, 0_i32, 250_i32, 300_i32, 700_i32, 2_000_i32] {
            let ratio = split.ratio_at(area, scale, PointerPoint::new(x, 0));
            let [left, gap, _] = split.regions(area, scale, ratio);
            let wanted = u32::try_from(x - 10_i32).unwrap_or(0).clamp(200, 800);
            assert_eq!(left.size().width(), wanted, "{x}");
            assert!(
                split
                    .grip(area, scale, ratio)
                    .local_point(PixelPoint::new(gap.origin().x(), 50))
                    .is_some()
            );
        }
        for x in [502_i32, 510_i32, 518_i32] {
            assert_eq!(
                split.ratio_at(area, scale, PointerPoint::new(x, 0)),
                PaneRatio::HALF
            );
        }
        let stacked = PaneSplit::Stacked.ratio_at(area, scale, PointerPoint::new(0, 200));
        let [top, ..] = PaneSplit::Stacked.regions(area, scale, stacked);
        assert_eq!(top.size().height(), 160);
    }

    #[test]
    fn keyboard_steps_move_by_five_percent_and_stop_at_the_minimum() {
        let scale = DisplayScale::hundred();
        let area = PixelRect::new(PixelPoint::new(0, 0), PixelSize::new(1001, 600));
        let split = PaneSplit::SideBySide;
        let mut ratio = PaneRatio::HALF;
        let mut widths = alloc::vec::Vec::new();
        for _ in 0_u8..8 {
            ratio = split.step((area, scale), ratio, true);
            widths.push(split.regions(area, scale, ratio)[0].size().width());
        }
        assert_eq!(widths, [550, 600, 650, 700, 750, 800, 800, 800]);
        ratio = split.step((area, scale), ratio, false);
        assert_eq!(split.regions(area, scale, ratio)[0].size().width(), 750);
    }

    #[test]
    fn the_grip_is_wider_than_the_band_but_stays_inside_the_area() {
        let scale = DisplayScale::hundred();
        let area = PixelRect::new(PixelPoint::new(10, 40), PixelSize::new(1001, 600));
        let grip = PaneSplit::SideBySide.grip(area, scale, PaneRatio::HALF);
        assert_eq!((grip.origin().x(), grip.size().width()), (506, 9));
        let tiny = PixelRect::new(PixelPoint::new(0, 0), PixelSize::new(3, 3));
        let small = PaneSplit::Stacked.grip(tiny, scale, PaneRatio::HALF);
        assert!(small.size().height() <= 3);
    }
}
