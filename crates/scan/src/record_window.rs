//! 求められた範囲のレコード。

use crate::mark::Mark;
use crate::window_record::WindowRecord;

/// 求められた範囲のレコード。ファイルの終わりを越えた分は無い。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordWindow {
    records: Vec<WindowRecord>,
    last: Option<Mark>,
}

impl RecordWindow {
    /// 範囲を作る。
    #[must_use]
    /// 範囲を作る。`last` は、境目を探して見つけた最後のレコードの番号と始まり（無ければ `None`）。
    pub(crate) fn new(records: Vec<WindowRecord>, last: Option<Mark>) -> Self {
        Self { records, last }
    }

    /// 求められた範囲のレコード（番号の順）。
    #[must_use]
    pub fn records(&self) -> &[WindowRecord] {
        &self.records
    }

    /// 目印を読み終えた後、各行を番号順に引き渡す。
    #[must_use]
    pub fn into_records(self) -> Vec<WindowRecord> {
        self.records
    }

    /// 境目を探して見つけた最後のレコードの番号と始まり（次に読むときに目印の代わりに使える・
    /// `windowing::read_records_after`）。番号は境目を数えて決めたもので、読んだレコードの数からは数えない。無ければ `None`。
    #[must_use]
    pub fn last_mark(&self) -> Option<Mark> {
        self.last
    }
    /// 完全に読んだ最後の行の次の始まり。長行の境界を再走査せず順に読むための目印。
    /// 最後の行を途中までしか読めなかった場合は返さない。
    #[must_use]
    pub fn following_mark(&self) -> Option<Mark> {
        let last = self.records.last()?;
        if last.is_truncated() {
            return None;
        }
        let number = self.last?.record().checked_add(1)?;
        let offset = last
            .offset()
            .checked_add(u64::try_from(last.bytes().len()).ok()?)?;
        Some(Mark::new(number, offset))
    }
}
