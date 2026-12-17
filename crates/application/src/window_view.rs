//! 今の窓の見え。

use nene_ledger_core::chrome_button::ChromeButton;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::pixel_size::PixelSize;
use nene_ledger_core::pointer_point::PointerPoint;
use nene_ledger_core::window_chrome::WindowChrome;
use nene_ledger_core::window_placement::WindowPlacement;
use nene_ledger_core::{pane_ratio::PaneRatio, pane_split::PaneSplit};

/// 今の窓の見え。大きさ・窓の部品と中身の字の寸法・置かれ方・指の乗ったボタン。UI が OS から受け取って毎回渡す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowView {
    size: PixelSize,
    metrics: GlyphMetrics,
    content: GlyphMetrics,
    pane: Option<PixelRect>,
    pane_state: (bool, bool),
    placement: WindowPlacement,
    hovered: Option<ChromeButton>,
}

impl WindowView {
    /// 見えを作る。
    #[must_use]
    pub fn new(
        size: PixelSize,
        metrics: GlyphMetrics,
        placement: WindowPlacement,
        hovered: Option<ChromeButton>,
    ) -> Self {
        Self {
            size,
            metrics,
            content: metrics,
            pane: None,
            pane_state: (false, false),
            placement,
            hovered,
        }
    }

    /// 中身（表・詳細ペイン）の字の寸法を替えた見え（利用者の拡大・ADR 0020）。作った直後は窓の部品と同じ。
    #[must_use]
    pub fn with_content_metrics(self, content: GlyphMetrics) -> Self {
        Self { content, ..self }
    }

    /// 中身（表・詳細ペイン）の字の寸法。
    #[must_use]
    pub fn content_metrics(self) -> GlyphMetrics {
        self.content
    }

    /// 窓の大きさ。
    #[must_use]
    pub fn size(self) -> PixelSize {
        self.size
    }

    /// 窓の部品（タイトルバー・状態の行）の字の寸法（UI が字体から測った値）。
    #[must_use]
    pub fn metrics(self) -> GlyphMetrics {
        self.metrics
    }

    /// 指の乗ったボタン。
    #[must_use]
    pub fn hovered(self) -> Option<ChromeButton> {
        self.hovered
    }

    /// 表と状態の行を置く領域。座標は分割後も窓の左上から数える。
    #[must_use]
    pub fn client(self) -> PixelRect {
        self.pane.unwrap_or_else(|| self.chrome().client())
    }

    /// 窓の飾りを共有する二つの表と区切り。分割方向の変更でも窓全体を基準にする。
    #[must_use]
    pub fn split(self, split: PaneSplit, ratio: PaneRatio) -> (Self, PixelRect, Self) {
        let [first, divider, second] =
            split.regions(self.chrome().client(), self.metrics.scale(), ratio);
        let pane = |area| Self {
            pane: Some(area),
            ..self
        };
        (pane(first), divider, pane(second))
    }

    /// 区切りをつかめる範囲（帯より少し広い・GitHub #1425）。
    #[must_use]
    pub fn split_grip(self, split: PaneSplit, ratio: PaneRatio) -> PixelRect {
        split.grip(self.chrome().client(), self.metrics.scale(), ratio)
    }

    /// 先の表を 5% 広げる（`grow`）か狭めた割合。
    #[must_use]
    pub fn split_step(self, split: PaneSplit, ratio: PaneRatio, grow: bool) -> PaneRatio {
        split.step((self.chrome().client(), self.metrics.scale()), ratio, grow)
    }

    /// 区切りを `at` までドラッグしたときの割合。
    #[must_use]
    pub fn split_ratio_at(self, split: PaneSplit, at: PointerPoint) -> PaneRatio {
        split.ratio_at(self.chrome().client(), self.metrics.scale(), at)
    }

    /// 分割中の操作対象とスクロール同期の有無。
    #[must_use]
    pub fn with_pane_state(self, active: bool, synchronized: bool) -> Self {
        Self {
            pane_state: (active, synchronized),
            ..self
        }
    }

    pub(crate) fn pane_state(self) -> (bool, bool) {
        self.pane_state
    }

    /// 分割した表のうち、操作していない側か（GitHub #1438）。
    #[must_use]
    pub fn is_resting(self) -> bool {
        self.is_pane() && !self.pane_state.0
    }

    /// 分割した表か。
    #[must_use]
    pub fn is_pane(self) -> bool {
        self.pane.is_some()
    }

    /// 分割した表の（左, 右）の端が、もう一方の表との区切りに接しているか。
    pub(crate) fn beside_divider(self) -> (bool, bool) {
        let ends = |area: PixelRect| {
            let left = area.origin().x();
            (left, left.saturating_add(area.size().width()))
        };
        let (left, right) = ends(self.client());
        let (first, last) = ends(self.chrome().client());
        (left > first, right < last)
    }

    /// 窓の飾りの配置と当たり判定（core）。
    #[must_use]
    pub fn chrome(self) -> WindowChrome {
        WindowChrome::new(self.size, self.metrics, self.placement)
    }
}
