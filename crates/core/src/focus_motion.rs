//! カーソルの枠が、前のセルから今のセルへ動く間の途中の枠（ADR 0045）。
//!
//! 時刻は読まない（ARC-007）。経った時間は UI が時計の口で測って渡す。同じ入力には同じ枠を返す。

use crate::pixel_point::PixelPoint;
use crate::pixel_rect::PixelRect;
use crate::pixel_size::PixelSize;

/// 進む向きの辺が着くまでの時間の、全体に対する割合（百分率）。後ろの辺は全部の時間を掛けて追う。
const LEAD_PERCENT: u64 = 60;
/// 進み具合の分母（千分率）。
const WHOLE: u64 = 1000;

/// 枠 `from` から枠 `to` へ `duration` ミリ秒で動くときの、`elapsed` ミリ秒での枠。
///
/// 進む向きの辺が先に着き、後ろの辺が遅れて追う（枠が伸びてから縮む）。どの辺も、始めは速く終わりは遅い（3 次の
/// ease-out）。枠は `from` と `to` を囲む矩形の外に出ない。`elapsed` が `duration` 以上なら `to`。
#[must_use]
pub fn frame(from: PixelRect, to: PixelRect, elapsed: u32, duration: u32) -> PixelRect {
    if elapsed >= duration {
        return to;
    }
    let time = (elapsed, duration);
    let (left, right) = span(across(from), across(to), time);
    let (top, bottom) = span(down(from), down(to), time);
    PixelRect::new(
        PixelPoint::new(left, top),
        PixelSize::new(right.saturating_sub(left), bottom.saturating_sub(top)),
    )
}

/// 矩形の横の範囲（左端と右端）。
fn across(rect: PixelRect) -> (u32, u32) {
    let left = rect.origin().x();
    (left, left.saturating_add(rect.size().width()))
}

/// 矩形の縦の範囲（上端と下端）。
fn down(rect: PixelRect) -> (u32, u32) {
    let top = rect.origin().y();
    (top, top.saturating_add(rect.size().height()))
}

/// 1 つの軸の範囲（始まりと終わり）。進む向きの端は早く、後ろの端は遅く着く。
fn span(from: (u32, u32), to: (u32, u32), (elapsed, duration): (u32, u32)) -> (u32, u32) {
    let short = u64::from(duration).saturating_mul(LEAD_PERCENT) / 100;
    let lead = eased(u64::from(elapsed), short);
    let trail = eased(u64::from(elapsed), u64::from(duration));
    let (start, end) = if to.0 >= from.0 {
        (trail, lead)
    } else {
        (lead, trail)
    };
    (between(from.0, to.0, start), between(from.1, to.1, end))
}

/// `duration` のうち `elapsed` が経ったときの進み具合（千分率・3 次の ease-out）。
fn eased(elapsed: u64, duration: u64) -> u64 {
    if duration == 0 || elapsed >= duration {
        return WHOLE;
    }
    let rest = WHOLE.saturating_sub(elapsed.saturating_mul(WHOLE) / duration);
    let cube = rest.saturating_mul(rest).saturating_mul(rest) / WHOLE.saturating_mul(WHOLE);
    WHOLE.saturating_sub(cube)
}

/// `from` から `to` へ、千分率 `progress` だけ進んだ位置。
fn between(from: u32, to: u32, progress: u64) -> u32 {
    let distance = from.abs_diff(to);
    let step = u64::from(distance).saturating_mul(progress.min(WHOLE)) / WHOLE;
    let step = u32::try_from(step).unwrap_or(distance);
    if to >= from {
        from.saturating_add(step)
    } else {
        from.saturating_sub(step)
    }
}

#[cfg(test)]
mod tests {
    use super::frame;
    use crate::pixel_point::PixelPoint;
    use crate::pixel_rect::PixelRect;
    use crate::pixel_size::PixelSize;

    fn rect(x: u32, y: u32, width: u32, height: u32) -> PixelRect {
        PixelRect::new(PixelPoint::new(x, y), PixelSize::new(width, height))
    }

    fn edges(rect: PixelRect) -> (u32, u32, u32, u32) {
        let (left, top) = (rect.origin().x(), rect.origin().y());
        (
            left,
            top,
            left + rect.size().width(),
            top + rect.size().height(),
        )
    }

    #[test]
    fn it_starts_at_the_old_cell_and_ends_at_the_new_cell() {
        let (from, to) = (rect(100, 50, 80, 25), rect(300, 150, 120, 25));
        assert_eq!(frame(from, to, 0, 120), from);
        assert_eq!(frame(from, to, 120, 120), to);
        assert_eq!(frame(from, to, 500, 120), to);
        // 時間が 0 なら動かない（すぐ着く）。
        assert_eq!(frame(from, to, 0, 0), to);
    }

    #[test]
    fn the_leading_edge_arrives_first_and_the_frame_stretches() {
        // 右へ: 右の辺が先に着き、左の辺が追う。
        let (from, to) = (rect(100, 50, 80, 25), rect(300, 50, 80, 25));
        let (left, top, right, bottom) = edges(frame(from, to, 72, 120));
        assert_eq!((right, top, bottom), (380, 50, 75));
        assert!(left > 100 && left < 300);
        // 左へ: 左の辺が先に着く。
        let back = edges(frame(to, from, 72, 120));
        assert_eq!(back.0, 100);
        assert!(back.2 > 180 && back.2 < 380);
        // 下へ: 下の辺が先に着く。
        let down = rect(100, 150, 80, 25);
        let below = edges(frame(from, down, 72, 120));
        assert_eq!(below.3, 175);
        assert!(below.1 > 50 && below.1 < 150);
    }

    #[test]
    fn every_edge_only_moves_forward_and_stays_between_the_two_cells() {
        let (from, to) = (rect(400, 300, 60, 25), rect(90, 50, 200, 25));
        let mut before = edges(from);
        for elapsed in 0..=130 {
            let now = edges(frame(from, to, elapsed, 120));
            // 左上へ動くので、どの辺も増えない。
            assert!(now.0 <= before.0 && now.1 <= before.1);
            assert!(now.2 <= before.2 && now.3 <= before.3);
            assert!(now.0 >= 90 && now.1 >= 50 && now.2 <= 460 && now.3 <= 325);
            assert!(now.0 < now.2 && now.1 < now.3);
            before = now;
        }
        assert_eq!(before, edges(to));
    }

    #[test]
    fn it_eases_out() {
        // 始めの 3 分の 1 の時間で、半分より先へ進む。
        let (from, to) = (rect(0, 0, 10, 10), rect(0, 900, 10, 10));
        let (_, top, _, _) = edges(frame(from, to, 40, 120));
        assert!(top > 450);
    }
}
