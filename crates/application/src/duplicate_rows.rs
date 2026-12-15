//! 保存順の最初または最後を各組に一つ残し、それ以外の位置だけを抽出する。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug)]
pub(crate) struct DuplicateRows {
    columns: Vec<usize>,
    keep_last: bool,
    retained: BTreeMap<Vec<u8>, u64>,
}

impl DuplicateRows {
    pub(crate) fn parse(input: &str, width: usize) -> Option<Self> {
        let mut words = input.split_ascii_whitespace();
        (words.next()? == ":duplicates").then_some(())?;
        let keep_last = match words.next()? {
            "first" => false,
            "last" => true,
            _ => return None,
        };
        let mut columns = Vec::new();
        for word in words {
            let column = word.parse::<usize>().ok()?.checked_sub(1)?;
            if column >= width || columns.len() >= 32 || columns.contains(&column) {
                return None;
            }
            columns.push(column);
        }
        columns.sort_unstable();
        (!columns.is_empty()).then_some(Self {
            columns,
            keep_last,
            retained: BTreeMap::new(),
        })
    }

    pub(crate) fn columns(&self) -> &[usize] {
        &self.columns
    }

    /// 欠落は0、存在時はバイト数+1に続けて値。列境界・空欄・NULを区別する。
    fn key(&self, row: &[Option<String>], budget: usize) -> Option<Vec<u8>> {
        let values = || {
            self.columns
                .iter()
                .map(|&index| row.get(index).and_then(Option::as_deref))
        };
        let mut size = 0_usize;
        for value in values() {
            size = size
                .checked_add(8)?
                .checked_add(value.map_or(0, str::len))?;
        }
        (size <= budget).then_some(())?;
        let mut key = Vec::new();
        key.try_reserve_exact(size).ok()?;
        for value in values() {
            let length = match value {
                None => 0,
                Some(text) => u64::try_from(text.len()).ok()?.checked_add(1)?,
            };
            key.extend_from_slice(&length.to_le_bytes());
            key.extend_from_slice(value.unwrap_or_default().as_bytes());
        }
        Some(key)
    }

    /// Err は予算超過。None はその組の初出。
    pub(crate) fn visit(
        &mut self,
        position: u64,
        row: &[Option<String>],
        remaining: &mut usize,
    ) -> Result<Option<u64>, ()> {
        let key = self.key(row, *remaining).ok_or(())?;
        if let Some(saved) = self.retained.get_mut(&key) {
            let replace = if self.keep_last {
                position > *saved
            } else {
                position < *saved
            };
            let extra = if replace {
                core::mem::replace(saved, position)
            } else {
                position
            };
            return Ok(Some(extra));
        }
        *remaining = remaining
            .checked_sub(key.capacity().saturating_add(128))
            .ok_or(())?;
        self.retained.insert(key, position);
        Ok(None)
    }
}
