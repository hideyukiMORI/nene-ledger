//! 窓の置かれ方。

/// 窓の置かれ方。最大化している間は縁でリサイズせず、縁の線も引かない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowPlacement {
    /// 通常。
    Normal,
    /// 最大化。
    Maximized,
    /// 全画面。上端にポインターを移すまでタイトルバーを隠す。
    Fullscreen,
    /// 全画面の表にタイトルバーを重ねている。
    FullscreenOverlay,
    /// 指が帯の外にあり、操作の一覧を閉じるまで帯を保つ。
    FullscreenMenu,
}

impl WindowPlacement {
    /// キーで操作の一覧を閉じた場合も、指が離れていた帯をその場で隠す。
    #[must_use]
    pub fn with_palette(self, open: bool) -> Self {
        if self == Self::FullscreenMenu && !open {
            Self::Fullscreen
        } else {
            self
        }
    }

    /// 表を窓の上端まで広げる全画面表示か（一時的に帯を重ねた状態を含む）。
    #[must_use]
    pub fn is_fullscreen(self) -> bool {
        matches!(
            self,
            Self::Fullscreen | Self::FullscreenOverlay | Self::FullscreenMenu
        )
    }
}
