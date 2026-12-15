//! 列の点検。値の種類・重複・長さは空欄と欠落を除き、元の文字列で調べる。
use crate::value_counts::ValueCounts;

/// データ行の確定した要約。頻度の上限を超えると種類と重複だけを未確定とする。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnSummary {
    /// 日付として見るときの読み取り件数と範囲。
    pub dates: Option<crate::date_summary::DateSummary>,
    /// 数として見ると選んだときだけ集計する。文字の長さ・頻度とは別の走査。
    pub numeric: Option<crate::selection_stats::SelectionStats>,
    /// 等幅4区間の件数。同値のみなら先頭に全件。保持上限超過・境界計算不可なら None。
    pub histogram: Option<[u64; 4]>,
    /// 下位・中央・上位の四分位点。外側の None は未計算または保持上限、各要素の None は桁あふれ。
    pub quartiles: Option<[Option<nene_ledger_core::decimal::Decimal>; 3]>,
    /// 数値の保持上限を超えたときの列の四分位点の概算。
    pub estimated_quartiles: Option<[nene_ledger_core::decimal::Decimal; 3]>,
    /// 並べ替えの比較だけで数える、空欄・欠落を除いて数・日付として読めた件数。
    pub readable: Option<(u64, u64)>,
    /// 見出しを除く対象行数。
    pub rows: u64,
    /// 存在する長さゼロの値。
    pub blank: u64,
    /// その列のセルがない行。
    pub missing: u64,
    /// 空でない値の最短・最長（比較方法 Length と同じ Unicode スカラー値の数）。
    pub lengths: Option<(usize, usize)>,
    /// 正確な頻度が得られない場合だけの非空の種類数の概算。
    pub estimated_kinds: Option<u64>,
    /// 異なる値の種類数、重複した種類数、それらに属する全行数（最初の出現も含む）。
    pub frequencies: Option<(usize, usize, u64)>,
}

impl ColumnSummary {
    /// 走査前の空の要約。頻度は走査が完了して初めて確定する。
    pub(crate) const fn empty() -> Self {
        Self {
            numeric: None,
            dates: None,
            quartiles: None,
            estimated_quartiles: None,
            histogram: None,
            readable: None,
            rows: 0,
            blank: 0,
            missing: 0,
            lengths: None,
            estimated_kinds: None,
            frequencies: None,
        }
    }

    pub(crate) fn visit(
        &mut self,
        cell: Option<&str>,
        ranks: &mut crate::quartile_values::QuartileValues,
    ) {
        self.rows = self.rows.saturating_add(1);
        if let Some(text) = cell.filter(|s| !s.is_empty())
            && let Some((number, date)) = &mut self.readable
        {
            use nene_ledger_core::{comparison::Comparison, date_order::DateOrder};
            let read = |method: Comparison| u64::from(!method.key(Some(text)).is_unreadable());
            *number = number.saturating_add(read(Comparison::Number));
            *date = date.saturating_add(read(Comparison::Date(DateOrder::YearFirst)));
            return;
        }
        if let Some(text) = cell.filter(|s| !s.is_empty())
            && let Some(dates) = &mut self.dates
        {
            dates.visit(text);
            return;
        }
        match (cell, &mut self.numeric) {
            (None, _) => self.missing = self.missing.saturating_add(1),
            (Some(""), _) => self.blank = self.blank.saturating_add(1),
            (Some(text), Some(stats)) => {
                if let Some(number) = stats.add_number(text) {
                    ranks.push_summary(number);
                }
            }
            (Some(text), None) => {
                let size = text.chars().count();
                let (low, high) = self.lengths.unwrap_or((size, size));
                self.lengths = Some((low.min(size), high.max(size)));
            }
        }
    }

    pub(crate) fn nonempty(&self) -> u64 {
        self.rows
            .saturating_sub(self.blank)
            .saturating_sub(self.missing)
    }

    pub(crate) fn needs_frequencies(&self) -> bool {
        self.numeric.is_none() && self.readable.is_none() && self.dates.is_none()
    }

    pub(crate) fn finish(&mut self, counts: &ValueCounts) {
        if !self.needs_frequencies() {
            return;
        }
        let mut kinds = 0_usize;
        let mut repeated = 0_usize;
        let mut rows = 0_u64;
        for (value, &count) in counts.values() {
            if value.is_empty() {
                continue;
            }
            kinds = kinds.saturating_add(1);
            if count > 1 {
                repeated = repeated.saturating_add(1);
                rows = rows.saturating_add(count);
            }
        }
        self.frequencies = Some((kinds, repeated, rows));
    }
}

#[cfg(test)]
mod tests {
    use crate::row_query::RowQuery;
    use alloc::string::String;

    #[test]
    fn column_summary_separates_absent_empty_and_repeated_text() {
        let mut scan = RowQuery::summary(2);
        for text in ["001", "001", "1", "", "", "東🦀", "東🦀", "東🦀"] {
            assert!(scan.push(0, &[None, Some(String::from(text))]));
        }
        assert!(scan.push(0, &[None, None]));
        assert!(scan.push(0, &[]));
        let result = scan.finish();
        let stats = result.column_summary().unwrap();
        assert_eq!((stats.rows, stats.blank, stats.missing), (10, 2, 2));
        assert_eq!(stats.lengths, Some((1, 3)));
        assert_eq!(stats.estimated_kinds, None);
        assert_eq!(stats.frequencies, Some((3, 2, 5)));
    }

    #[test]
    fn column_summary_absent_lengths_and_zero_frequencies_are_distinct() {
        let mut scan = RowQuery::summary(1);
        assert!(scan.push(0, &[Some(String::new())]));
        let result = scan.finish();
        let stats = result.column_summary().unwrap();
        assert_eq!(stats.lengths, None);
        assert_eq!(stats.frequencies, Some((0, 0, 0)));
        assert!(RowQuery::distinct(1).finish().column_summary().is_none());
    }

    #[test]
    fn column_summary_keeps_counting_after_discarding_frequencies() {
        let mut scan = RowQuery::summary(1);
        for n in 0..10_001 {
            assert!(scan.push(n, &[Some(alloc::format!("{n}"))]));
        }
        assert!(!scan.values_limited());
        assert!(scan.push(0, &[Some(String::from("日本語abcdef"))]));
        assert!(scan.push(0, &[]));
        let result = scan.finish();
        let stats = result.column_summary().unwrap();
        assert_eq!(
            (stats.rows, stats.missing, stats.frequencies),
            (10_003, 1, None)
        );
        assert_eq!(stats.lengths, Some((1, 9)));
        assert!((10_001..=10_002).contains(&stats.estimated_kinds.unwrap()));
        assert!(result.into_values().unwrap().ranked.is_empty());
    }
}
