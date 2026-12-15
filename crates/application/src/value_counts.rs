//! 列の頻度。値の選択と要約で、表示用の省略前の同じ文字列を数える（ADR 0040・0041）。

use alloc::{collections::BTreeMap, string::String};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValueCounts {
    counts: BTreeMap<String, u64>,
    bytes: usize,
}

impl ValueCounts {
    pub(crate) const fn empty() -> Self {
        Self {
            counts: BTreeMap::new(),
            bytes: 0,
        }
    }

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

    /// 生の UTF-8 を鍵にする。同数のときは元の文字列の順で選ぶ。
    pub(crate) fn top(&self, limit: usize) -> alloc::vec::Vec<(String, u64)> {
        use nene_ledger_core::{run_group::RunGroup, top_groups::TopGroups};
        let mut top = TopGroups::new(limit);
        // 同一値をまとめた文字列順の列での開始位置。原本の行番号には使わない。
        let mut first = 0_u64;
        for (value, &count) in &self.counts {
            if !value.is_empty() {
                top.add(RunGroup {
                    key: value.as_bytes().to_vec(),
                    count,
                    first,
                });
                first = first.saturating_add(count);
            }
        }
        top.into_sorted()
            .into_iter()
            .filter_map(|group| {
                let key = core::str::from_utf8(&group.key).ok()?;
                let (text, &count) = self.counts.get_key_value(key)?;
                Some((text.clone(), count))
            })
            .collect()
    }

    pub(crate) fn values(&self) -> &BTreeMap<String, u64> {
        &self.counts
    }
}
