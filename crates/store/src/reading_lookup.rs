//! 場所と原本の印で読み方を探した結果。

use crate::reading_record::ReadingRecord;

/// 記憶が無い・原本が変わった・復元可能を区別する（ADR0042）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadingLookup {
    /// 場所の記憶が無い。
    Missing,
    /// 場所は同じだが原本の印が違う。
    Changed,
    /// 同じ原本に適用できる読み方。
    Found(ReadingRecord),
}
