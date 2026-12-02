//! レコードの境界探索と受け渡しの通知。

use crate::window_record::WindowRecord;

pub(crate) enum RecordVisit {
    /// 境界を探す次の塊を読む前。長い行の途中でも中止を確認できる。
    Check,
    /// 表示上限まで読んだレコード。
    Record(WindowRecord),
}
