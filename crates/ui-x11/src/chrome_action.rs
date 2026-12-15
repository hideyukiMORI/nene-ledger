//! 窓の飾りの操作が求めること。

use nene_ledger_core::resize_edge::ResizeEdge;

use crate::cursor_shape::CursorShape;

/// 窓の飾りの操作が求めること。移動・リサイズ・最大化・最小化はウィンドウマネージャーに頼む（ADR 0013 の決定 2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChromeAction {
    /// 何もしない。
    Nothing,
    /// 描き直す（指の乗ったボタンが変わった）。
    Redraw,
    /// 窓を動かす（`_NET_WM_MOVERESIZE` の移動）。
    Move,
    /// その向きにリサイズする（`_NET_WM_MOVERESIZE`）。
    Resize(ResizeEdge),
    /// 最大化と元に戻すを切り替える（`_NET_WM_STATE`）。
    ToggleMaximize,
    /// 最小化する（`WM_CHANGE_STATE`）。
    Minimize,
    /// WM の窓メニューをキーボードから開く。
    Menu,
    /// 閉じる。
    Close,
}

/// WM が先に処理しなかった窓のキー。`CapsLock` と `NumLock` は無視する。
pub(crate) fn window_key(
    keysym: u32,
    state: x11rb::protocol::xproto::KeyButMask,
) -> Option<ChromeAction> {
    use x11rb::protocol::xproto::KeyButMask as Mask;
    if u16::from(state) & !u16::from(Mask::LOCK | Mask::MOD2) != u16::from(Mask::MOD1) {
        return None;
    }
    match keysym {
        0x20 => Some(ChromeAction::Menu),             // Space
        0xffc1 => Some(ChromeAction::Close),          // F4
        0xffc6 => Some(ChromeAction::Minimize),       // F9
        0xffc7 => Some(ChromeAction::ToggleMaximize), // F10
        _ => None,
    }
}

/// `_NET_WM_MOVERESIZE` の向きの番号（EWMH）。
pub(crate) fn moveresize_direction(edge: ResizeEdge) -> u32 {
    match edge {
        ResizeEdge::TopLeft => 0,
        ResizeEdge::Top => 1,
        ResizeEdge::TopRight => 2,
        ResizeEdge::Right => 3,
        ResizeEdge::BottomRight => 4,
        ResizeEdge::Bottom => 5,
        ResizeEdge::BottomLeft => 6,
        ResizeEdge::Left => 7,
    }
}

/// `_NET_WM_MOVERESIZE` の移動の番号（EWMH）。
pub(crate) const MOVERESIZE_MOVE: u32 = 8;

/// カーソルの字（X の `cursorfont.h`）。矢印・縁の 8 方向・列の幅（`sb_h_double_arrow`）・ペインの高さ・I 字。
pub(crate) fn cursor_glyph(shape: CursorShape) -> u16 {
    match shape {
        CursorShape::Arrow => 68,
        CursorShape::Edge(ResizeEdge::TopLeft) => 134,
        CursorShape::Edge(ResizeEdge::Top) => 138,
        CursorShape::Edge(ResizeEdge::TopRight) => 136,
        CursorShape::Edge(ResizeEdge::Right) => 96,
        CursorShape::Edge(ResizeEdge::BottomRight) => 14,
        CursorShape::Edge(ResizeEdge::Bottom) => 16,
        CursorShape::Edge(ResizeEdge::BottomLeft) => 12,
        CursorShape::Edge(ResizeEdge::Left) => 70,
        CursorShape::ColumnResize => 108,
        // sb_v_double_arrow（GitHub Issue #452）。
        CursorShape::RowResize => 116,
        // xterm（I 字・GitHub Issue #472）。
        CursorShape::Text => 152,
        // `XC_fleur`（四方の矢印・範囲を動かす・GitHub Issue #498）。
        CursorShape::Move => 52,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_map_to_ewmh_directions_and_cursor_glyphs() {
        assert_eq!(moveresize_direction(ResizeEdge::TopLeft), 0);
        assert_eq!(moveresize_direction(ResizeEdge::Bottom), 5);
        assert_eq!(moveresize_direction(ResizeEdge::Left), 7);
        assert_eq!(cursor_glyph(CursorShape::Arrow), 68);
        assert_eq!(cursor_glyph(CursorShape::Edge(ResizeEdge::BottomRight)), 14);
        assert_eq!(cursor_glyph(CursorShape::Edge(ResizeEdge::Right)), 96);
        assert_eq!(cursor_glyph(CursorShape::ColumnResize), 108);
        assert_eq!(cursor_glyph(CursorShape::RowResize), 116);
        assert_eq!(cursor_glyph(CursorShape::Text), 152);
    }

    #[test]
    fn window_keys_require_only_alt() {
        use x11rb::protocol::xproto::KeyButMask as Mask;
        let alt = Mask::MOD1;
        assert_eq!(window_key(0x20, alt), Some(ChromeAction::Menu));
        assert_eq!(window_key(0x20, alt | Mask::CONTROL), None);
        assert_eq!(window_key(0xffc1, alt), Some(ChromeAction::Close));
        assert_eq!(
            window_key(0xffc6, alt | Mask::LOCK),
            Some(ChromeAction::Minimize)
        );
        assert_eq!(
            window_key(0xffc7, alt | Mask::MOD2),
            Some(ChromeAction::ToggleMaximize)
        );
        for other in [Mask::SHIFT, Mask::CONTROL, Mask::MOD4, Mask::BUTTON1] {
            assert_eq!(window_key(0xffc1, alt | other), None);
        }
        assert_eq!(window_key(0xffc1, Mask::default()), None);
    }

    #[test]
    fn the_range_frame_shows_the_four_way_arrow() {
        assert_eq!(cursor_glyph(CursorShape::Move), 52);
    }
}
