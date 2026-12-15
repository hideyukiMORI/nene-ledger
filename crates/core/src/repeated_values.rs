//! 列の一意性を調べるため、空欄以外の値が2回以上現れたかを保持する。
use alloc::collections::BTreeMap;
use alloc::string::String;

/// 1 列分の値の出現状況。型や表記は推測しない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepeatedValues {
    seen: BTreeMap<String, bool>,
}

impl RepeatedValues {
    /// 調査を始める前の空の記録。
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            seen: BTreeMap::new(),
        }
    }

    /// 既出なら追加の領域は消費しない。予算を超えたら調査全体を中止する。
    #[must_use]
    pub fn observe(&mut self, value: Option<&str>, remaining: &mut usize) -> bool {
        let Some(text) = value.filter(|s| !s.is_empty()) else {
            return true;
        };
        if let Some(duplicate) = self.seen.get_mut(text) {
            *duplicate = true;
            return true;
        }
        let Some(left) = remaining.checked_sub(text.len().saturating_add(128)) else {
            return false;
        };
        *remaining = left;
        self.seen.insert(String::from(text), false);
        true
    }

    pub(crate) fn contains(&self, text: &str) -> bool {
        self.seen.get(text).copied().unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::RepeatedValues;
    #[test]
    fn repeated_values_charge_once_and_refuse_partial_insert() {
        let mut index = RepeatedValues::empty();
        let mut left = 131;
        for value in [None, Some(""), Some("001"), Some("001"), Some("001")] {
            assert!(index.observe(value, &mut left));
        }
        assert_eq!(left, 0);
        assert!(!index.observe(Some("1"), &mut left));
        assert_eq!(index.seen.len(), 1);
        assert!(index.contains("001"));
        assert!(!index.contains("1"));
    }
}
