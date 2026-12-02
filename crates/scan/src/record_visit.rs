//! レコードの境界探索と受け渡しの通知。

use crate::record_span::RecordSpan;
use crate::window_record::WindowRecord;

pub(crate) enum RecordVisit<'a> {
    /// 境界を探す次の塊を読む前。長い行の途中でも中止を確認できる。
    Check,
    /// 全体を読めた短い行。`skip` を立てれば分割・所有コピーをせず、次に `Skipped` を知らせる。
    Candidate { bytes: &'a [u8], skip: &'a mut bool },
    /// 除外した行も原本の位置・長さ・件数を引き継ぐ。
    Skipped(RecordSpan),
    /// 表示上限まで読んだレコード。
    Record(WindowRecord),
}
