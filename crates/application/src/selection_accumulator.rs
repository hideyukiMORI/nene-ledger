//! 通常の範囲集計に、明示されたときだけ順位と原文の種類を加える（STAT-09）。
use crate::{column_values::ColumnValues, selection_stats::SelectionStats};
use alloc::boxed::Box;

/// 集計中だけ値を保持し、画面には最終値だけを渡す。
#[derive(Debug)]
pub struct SelectionAccumulator {
    stats: SelectionStats,
    extra: Option<Box<ColumnValues>>,
}

impl SelectionAccumulator {
    /// 通常の選択では追加のメモリを取らない。
    #[must_use]
    pub fn new(detailed: bool) -> Self {
        Self {
            stats: SelectionStats::empty(),
            extra: detailed.then(|| Box::new(ColumnValues::new())),
        }
    }

    /// 見出しと列数が異なる行を数える。
    pub fn add_shape(&mut self, cells: usize, expected: usize) {
        self.stats.add_shape(cells, expected);
    }

    /// 数値の読み取りは1回だけ。異なる値の数は空欄を除く元の文字列で調べる。
    pub fn add(&mut self, value: &str) {
        let number = self.stats.add_number(value);
        if let Some(extra) = &mut self.extra {
            if let Some(number) = number {
                extra.ranks.push(number);
            }
            if !value.is_empty() {
                extra.add(value);
            }
        }
    }

    /// 順位の確定と一時領域の解放は走査と同じ仕事の中で済ませる。
    pub fn finish(&mut self) {
        if let Some(mut extra) = self.extra.take() {
            let median = extra.ranks.take_median();
            let distinct = (!extra.overflow).then(|| extra.counts.values().len());
            self.stats.set_details(median, distinct);
        }
    }

    /// 確定前の追加集計を公開しない。
    #[must_use]
    pub fn stats(&self) -> Option<SelectionStats> {
        self.extra.is_none().then_some(self.stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_accumulator_median_and_distinct_have_independent_limits() {
        let mut many = SelectionAccumulator::new(true);
        for n in 0..=10_000_usize {
            many.add(&alloc::format!("{n}"));
        }
        assert_eq!(many.stats(), None);
        many.finish();
        let (middle, kinds) = many.stats().unwrap().details().unwrap();
        assert_eq!(middle.unwrap().to_plain(), "5000");
        assert_eq!(kinds, None);
        let mut repeats = SelectionAccumulator::new(true);
        for _i in 0..=crate::quartile_values::LIMIT {
            repeats.add("1");
        }
        repeats.finish();
        assert_eq!(repeats.stats().unwrap().details(), Some((None, Some(1))));
    }

    #[test]
    fn selection_accumulator_keeps_raw_distinct_and_ignores_blanks() {
        let mut values = SelectionAccumulator::new(true);
        for text in ["1", "001", "1", "4", "x", ""] {
            values.add(text);
        }
        values.finish();
        let stats = values.stats().unwrap();
        let (median, kinds) = stats.details().unwrap();
        assert_eq!(median.unwrap().to_plain(), "1");
        assert_eq!(kinds, Some(4));
        assert_eq!(stats.not_numbers(), 1);
        assert_eq!(stats.empties(), 1);
    }
}
