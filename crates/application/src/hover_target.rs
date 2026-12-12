//! 指が乗っている、見た目の変わる所（GitHub Issue #448）。

use crate::scroll_orientation::ScrollOrientation;

/// 指が乗っている、見た目の変わる所。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoverTarget {
    /// スクロールバーのつまみ。
    Thumb(ScrollOrientation),
    /// タイトルバーの「≡ 操作」。
    Menu,
    /// 列メニューのボタン（1 始まり）。
    ColumnMenu(usize),
    /// 表と詳細ペインの境の線（掴めば高さを変える・GitHub Issue #452）。
    PaneGrip,
    /// 詳細ペインの上の、本文でない所（見出しの帯・ホイールでペインの本文を動かす・GitHub Issue #454）。
    Pane,
    /// 詳細ペインの本文の上（ホイールは `Pane` と同じ・カーソルは I 字・GitHub Issue #472）。
    PaneText,
    /// 選んだ範囲の枠（掴めば範囲の値を動かす・カーソルは四方の矢印・EDIT-17・GitHub Issue #498）。
    Frame,
}
