//! 手動で隠した行を保存順の区間で持つ。表の全行数に比例する配列を作らない。

use alloc::vec::Vec;
use core::ops::Range;
use nene_ledger_core::header_rows::HeaderRows;

/// 重ならず隣り合わない区間と、そこまでの非表示件数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HiddenRows {
    spans: Vec<(Range<u64>, u64)>,
}

impl HiddenRows {
    /// すべての行が見える。
    #[must_use]
    pub const fn empty() -> Self {
        Self { spans: Vec::new() }
    }

    /// 保存順で指定した区間を隠す。見出しは常に残す。
    pub fn hide<R: IntoIterator<Item = Range<u64>>>(
        &mut self,
        ranges: R,
        header: Option<HeaderRows>,
    ) {
        self.spans.extend(
            ranges
                .into_iter()
                .filter(|range| !range.is_empty())
                .map(|range| (range, 0)),
        );
        self.spans.sort_unstable_by_key(|(range, _)| range.start);
        let mut merged: Vec<(Range<u64>, u64)> = Vec::new();
        for (range, _) in self.spans.drain(..) {
            if let Some((last, _)) = merged.last_mut()
                && range.start <= last.end
            {
                last.end = last.end.max(range.end);
            } else {
                merged.push((range, 0));
            }
        }
        self.spans = merged;
        if let Some(header) = header {
            self.show(header.lines());
        } else {
            self.recount();
        }
    }

    /// 保存順の指定範囲を再表示する。範囲の両側に残る部分は独立に保持する。
    pub fn show(&mut self, range: Range<u64>) {
        if !range.is_empty() {
            self.show_sorted(core::iter::once(range));
        }
    }

    /// 複数の非連続な行を元の順でまとめて戻す。区間を行ごとに作り直さない。
    pub(crate) fn show_positions(&mut self, lines: &[u64]) {
        let mut ordered = lines.to_vec();
        ordered.sort_unstable();
        self.show_sorted(ordered.into_iter().map(|line| line..line.saturating_add(1)));
    }

    fn show_sorted(&mut self, ranges: impl Iterator<Item = Range<u64>>) {
        let mut remove = ranges.peekable();
        let mut kept = Vec::new();
        for (mut span, _) in self.spans.drain(..) {
            Self::subtract(&mut span, &mut remove, &mut kept);
            if !span.is_empty() {
                kept.push((span, 0));
            }
        }
        self.spans = kept;
        self.recount();
    }

    fn subtract(
        span: &mut Range<u64>,
        remove: &mut core::iter::Peekable<impl Iterator<Item = Range<u64>>>,
        kept: &mut Vec<(Range<u64>, u64)>,
    ) {
        while let Some(range) = remove.peek() {
            if range.start >= span.end {
                break;
            }
            if span.start < range.start {
                kept.push((span.start..range.start, 0));
            }
            span.start = span.start.max(range.end);
            if range.end > span.end {
                break;
            }
            remove.next();
        }
    }

    fn recount(&mut self) {
        let mut count = 0_u64;
        for (span, total) in &mut self.spans {
            count = count.saturating_add(span.end.saturating_sub(span.start));
            *total = count;
        }
    }

    /// 手動で隠した行の総数。
    #[must_use]
    pub fn count(&self) -> u64 {
        self.spans.last().map_or(0, |(_, count)| *count)
    }

    /// 非表示の区間。画面の件数と再表示の入口に使う。
    pub fn ranges(&self) -> impl Iterator<Item = Range<u64>> + '_ {
        self.spans.iter().map(|(span, _)| span.clone())
    }

    /// 指定位置の直前に終わる区間。最後の行の後ろには末尾の次の位置を渡す。
    pub(crate) fn before(&self, line: u64) -> Option<Range<u64>> {
        let index = self.spans.partition_point(|(range, _)| range.end < line);
        let (range, _) = self.spans.get(index)?;
        (range.end == line).then(|| range.clone())
    }

    /// 表示位置から隠す前の位置へ。表の終端は呼び側が判定する。
    #[must_use]
    pub fn original(&self, visible: u64) -> Option<u64> {
        let end = self
            .spans
            .partition_point(|(range, count)| range.end.saturating_sub(*count) <= visible);
        let skipped = end
            .checked_sub(1)
            .and_then(|i| self.spans.get(i))
            .map_or(0, |(_, count)| *count);
        visible.checked_add(skipped)
    }

    /// 保存位置から表示位置へ。隠れている行だけは対応しない。
    #[must_use]
    pub fn visible(&self, original: u64) -> Option<u64> {
        let end = self
            .spans
            .partition_point(|(range, _)| range.start <= original);
        let Some((span, count)) = end.checked_sub(1).and_then(|i| self.spans.get(i)) else {
            return Some(original);
        };
        if span.contains(&original) {
            None
        } else {
            original.checked_sub(*count)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn hidden_rows_reveal_only_the_requested_span() {
        let mut rows = HiddenRows::empty();
        rows.hide([7..8, 2..4, 1..3], None);
        assert_eq!(rows.count(), 4);
        assert_eq!(rows.original(1), Some(4));
        rows.show(1..4);
        assert_eq!(rows.visible(7), None);
        assert_eq!(rows.visible(8), Some(7));
        rows.show(7..8);
        assert_eq!(rows, HiddenRows::empty());
    }

    #[test]
    fn hidden_rows_protect_header_and_split_a_large_range() {
        let mut rows = HiddenRows::empty();
        rows.hide(core::iter::once(0..u64::MAX), HeaderRows::new(2, 2));
        assert_eq!(rows.count(), u64::MAX - 2);
        assert_eq!(rows.original(0), Some(2));
        assert_eq!(rows.original(1), Some(3));
        assert_eq!(rows.original(3), None);
        rows.show(6..9);
        assert_eq!(
            rows.ranges().collect::<Vec<_>>(),
            vec![0..2, 4..6, 9..u64::MAX]
        );
    }

    #[test]
    fn hidden_rows_match_a_dense_model_for_every_pair_of_small_ranges() {
        let ranges = || (0..8).flat_map(|start| (start..=8).map(move |end| (start, end)));
        for (start, end) in ranges() {
            for (left, right) in ranges() {
                check_ranges((start, end), (left, right));
            }
        }
    }

    fn check_ranges((start, end): (u64, u64), (left, right): (u64, u64)) {
        let mut rows = HiddenRows::empty();
        rows.hide([start..end, 2..4], Some(HeaderRows::single(3)));
        rows.show(left..right);
        let mut visible = 0;
        for line in 0..8 {
            let hidden = ((start..end).contains(&line) || (2..4).contains(&line))
                && line != 3
                && !(left..right).contains(&line);
            if hidden {
                assert_eq!(rows.visible(line), None);
            } else {
                assert_eq!(rows.visible(line), Some(visible));
                assert_eq!(rows.original(visible), Some(line));
                visible += 1;
            }
        }
        assert_eq!(rows.count(), 8 - visible);
    }
}
