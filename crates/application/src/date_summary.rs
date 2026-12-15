//! 年から始まる日時として読めた件数と範囲。文字列は保持しない（KEEP-08・ADR 0040）。
use nene_ledger_core::{date_order::DateOrder, date_reading::read_date, date_time::DateTime};

/// 列の要約で日付の見方を選んだ場合の集計。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateSummary {
    /// 年月日と時刻として読めた件数。
    pub count: u64,
    /// 最も早い日時と最も遅い日時。読めた値がなければ None。
    pub range: Option<(DateTime, DateTime)>,
}

impl DateSummary {
    pub(crate) const fn empty() -> Self {
        Self {
            count: 0,
            range: None,
        }
    }

    pub(crate) fn visit(&mut self, text: &str) {
        if let Some(date) = read_date(text, DateOrder::YearFirst) {
            self.count = self.count.saturating_add(1);
            let (first, last) = self.range.unwrap_or((date, date));
            self.range = Some((first.min(date), last.max(date)));
        }
    }
}
