//! 列の頻度。値の選択と要約で、表示用の省略前の同じ文字列を数える（ADR 0040・0041）。

use alloc::{collections::BTreeMap, string::String};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct ValueCounts {
    counts: BTreeMap<String, u64>,
    bytes: usize,
}

impl ValueCounts {
    /// 値を増やす前に種類数と文字列の総バイト数を検査する。上限ちょうどでも既存の値は数える。
    pub(crate) fn add(&mut self, value: &str, kinds: usize, bytes: usize) -> bool {
        if let Some(count) = self.counts.get_mut(value) {
            *count = count.saturating_add(1);
            return true;
        }
        let total = self.bytes.saturating_add(value.len());
        if self.counts.len() >= kinds || total > bytes {
            return false;
        }
        self.counts.insert(String::from(value), 1);
        self.bytes = total;
        true
    }

    pub(crate) fn values(&self) -> &BTreeMap<String, u64> {
        &self.counts
    }
}
