//! 元の行を直している間の、詳細ペインの本文と下の端の行の割り振り（GitHub Issue #1446・ARC-011）。

use alloc::vec::Vec;
use nene_ledger_core::glyph_metrics::GlyphMetrics;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::pixel_size::PixelSize;
use nene_ledger_core::table_layout::TableLayout;

use crate::client_bands::{ClientBands, DETAIL_PADDING, DETAIL_RULE};
use crate::context_line::ContextLine;

/// 前後の行を残すのに、本文に残したい行の数。
const TEXT_WITH_NEIGHBOURS: u32 = 3;
/// 保存したときの動きの行を残すのに、本文に残したい行の数。
const TEXT_WITH_EFFECT: u32 = 2;

/// 詳細ペインの本文と、その下の端に見せる行の割り振り。描くのと押した所を探すのとで同じ値を使う（ARC-011）。
/// 直すことを先にし、本文に `TEXT_WITH_NEIGHBOURS` 行が残らなければ前の行・次の行の順に落とし、`TEXT_WITH_EFFECT`
/// 行が残らなければ保存の動きも落とす。何も見せなければ、本文の矩形はペインのまま。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RecordContextLayout {
    text_pane: PixelRect,
    block_top: u32,
    kept: Vec<ContextLine>,
}

impl RecordContextLayout {
    /// 矩形 `pane`・字の寸法 `metrics` で、見せたい行 `wanted`（上からの順）を割り振る。
    pub(crate) fn new(pane: PixelRect, metrics: GlyphMetrics, wanted: &[ContextLine]) -> Self {
        let room = ClientBands::body_lines(pane.size().height(), metrics);
        let mut kept = wanted.to_vec();
        while drop_one(&mut kept, room) {}
        let line = ClientBands::body_line(metrics);
        let lines = u32::try_from(kept.len()).unwrap_or(u32::MAX);
        let text_lines = room.saturating_sub(lines);
        let head = metrics
            .px(DETAIL_RULE)
            .saturating_add(TableLayout::row_height_for(metrics));
        let block_top = pane
            .origin()
            .y()
            .saturating_add(head)
            .saturating_add(metrics.px(DETAIL_PADDING))
            .saturating_add(line.saturating_mul(text_lines));
        let text_pane = if kept.is_empty() {
            pane
        } else {
            // 本文の行の数が `text_lines` になる高さ（`ClientBands::body_lines` の逆）。
            let height = head
                .saturating_add(metrics.px(DETAIL_PADDING).saturating_mul(2))
                .saturating_add(line.saturating_mul(text_lines));
            PixelRect::new(pane.origin(), PixelSize::new(pane.size().width(), height))
        };
        Self {
            text_pane,
            block_top,
            kept,
        }
    }

    /// 本文（直している字）を描き、押した所を探す矩形。本文の行の数は `ClientBands::body_lines` でこの高さから。
    pub(crate) fn text_pane(&self) -> PixelRect {
        self.text_pane
    }

    /// 下の端に見せる行（上からの順）。
    pub(crate) fn kept(&self) -> &[ContextLine] {
        &self.kept
    }

    /// 下の端の行の始まる上端（窓の中）。何も見せなければ `None`。
    pub(crate) fn block_top(&self) -> Option<u32> {
        (!self.kept.is_empty()).then_some(self.block_top)
    }

    /// `at` が下の端の行の上か（そこを押しても字のカーソルを動かさない）。
    pub(crate) fn in_block(&self, pane: PixelRect, at: PixelPoint) -> bool {
        self.block_top().is_some_and(|top| {
            let x = at.x().checked_sub(pane.origin().x());
            let bottom = pane.origin().y().saturating_add(pane.size().height());
            x.is_some_and(|x| x < pane.size().width()) && (top..bottom).contains(&at.y())
        })
    }
}

/// 本文に `room` 行あるとき、残す行 `kept` が多すぎれば 1 つ落として `true`。前後の行は本文に
/// `TEXT_WITH_NEIGHBOURS` 行、保存の動きは `TEXT_WITH_EFFECT` 行が残るときだけ残す（前の行・次の行の順に落とす）。
fn drop_one(kept: &mut Vec<ContextLine>, room: u32) -> bool {
    if kept.is_empty() {
        return false;
    }
    let text = room.saturating_sub(u32::try_from(kept.len()).unwrap_or(u32::MAX));
    let neighbour = kept
        .iter()
        .position(|&line| line == ContextLine::Previous)
        .or_else(|| kept.iter().position(|&line| line == ContextLine::Next));
    match neighbour {
        Some(index) if text < TEXT_WITH_NEIGHBOURS => {
            kept.remove(index);
            true
        }
        Some(_) | None if text < TEXT_WITH_EFFECT => {
            kept.clear();
            true
        }
        Some(_) | None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metrics() -> GlyphMetrics {
        GlyphMetrics::new(8, 16, 12)
    }

    fn pane(lines: u32) -> PixelRect {
        let metrics = metrics();
        let height = metrics
            .px(DETAIL_RULE)
            .saturating_add(TableLayout::row_height_for(metrics))
            .saturating_add(metrics.px(DETAIL_PADDING).saturating_mul(2))
            .saturating_add(ClientBands::body_line(metrics).saturating_mul(lines));
        PixelRect::new(PixelPoint::new(0, 100), PixelSize::new(600, height))
    }

    const ALL: [ContextLine; 3] = [
        ContextLine::Previous,
        ContextLine::Next,
        ContextLine::Effect,
    ];

    fn kept(lines: u32, wanted: &[ContextLine]) -> Vec<ContextLine> {
        RecordContextLayout::new(pane(lines), metrics(), wanted)
            .kept()
            .to_vec()
    }

    #[test]
    fn raw_record_context_layout_keeps_editing_first() {
        assert_eq!(kept(10, &ALL), ALL.to_vec());
        assert_eq!(kept(6, &ALL), ALL.to_vec());
        assert_eq!(kept(5, &ALL), [ContextLine::Next, ContextLine::Effect]);
        assert_eq!(kept(4, &ALL), [ContextLine::Effect]);
        assert_eq!(kept(3, &ALL), [ContextLine::Effect]);
        assert_eq!(kept(2, &ALL), []);
        assert_eq!(
            kept(5, &[ContextLine::Previous, ContextLine::Next]),
            [ContextLine::Previous, ContextLine::Next]
        );
        assert_eq!(
            kept(4, &[ContextLine::Previous, ContextLine::Next]),
            [ContextLine::Next]
        );
        assert_eq!(kept(3, &[ContextLine::Previous, ContextLine::Next]), []);
    }

    #[test]
    fn raw_record_context_layout_shrinks_the_text_by_the_block() {
        let metrics = metrics();
        let tall = pane(10);
        let layout = RecordContextLayout::new(tall, metrics, &ALL);
        assert_eq!(
            ClientBands::body_lines(layout.text_pane().size().height(), metrics),
            7
        );
        let top = layout.block_top().unwrap();
        assert!(layout.in_block(tall, PixelPoint::new(10, top)));
        assert!(!layout.in_block(tall, PixelPoint::new(10, top - 1)));
        let none = RecordContextLayout::new(tall, metrics, &[]);
        assert_eq!(none.text_pane(), tall);
        assert_eq!(none.block_top(), None);
        assert!(!none.in_block(tall, PixelPoint::new(10, top)));
    }
}
