//! 表示範囲を原本順に走査するための行集合。並べ替えた後も同じ行だけを数える。

use alloc::vec;
use alloc::vec::Vec;

/// 選んだ本文の原本位置。見出しは含まない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedRows {
    first: u64,
    count: u64,
    members: Members,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Members {
    Bits(Vec<u64>),
    Sparse(Vec<u64>),
    Except(crate::hidden_rows::HiddenRows),
}

impl ProjectedRows {
    /// 非空の原本位置の集合から作る。走査幅が表せない場合は集計しない。
    #[must_use]
    pub fn new(lines: &[u64]) -> Option<Self> {
        let first = *lines.iter().min()?;
        let count = lines.iter().max()?.checked_sub(first)?.checked_add(1)?;
        let words = usize::try_from(count.div_ceil(64)).ok()?;
        // 原本が疎なときも、行番号をそのまま持つ場合より多く確保しない。
        let members = if words <= lines.len() {
            let mut bits = vec![0_u64; words];
            for &line in lines {
                let offset = line.checked_sub(first)?;
                let word = bits.get_mut(usize::try_from(offset / 64).ok()?)?;
                *word |= 1_u64 << (offset % 64);
            }
            Members::Bits(bits)
        } else {
            let mut sorted = lines.to_vec();
            sorted.sort_unstable();
            Members::Sparse(sorted)
        };
        Some(Self {
            first,
            count,
            members,
        })
    }

    pub(crate) fn excluding(
        first: u64,
        last: u64,
        skipped: crate::hidden_rows::HiddenRows,
    ) -> Option<Self> {
        let count = last.checked_sub(first)?.checked_add(1)?;
        Some(Self {
            first,
            count,
            members: Members::Except(skipped),
        })
    }

    pub(crate) fn span(&self) -> (u64, u64) {
        (self.first, self.count)
    }

    /// 原本のレコード番号が選択された本文に含まれるか。
    #[must_use]
    pub fn contains(&self, line: u64) -> bool {
        match &self.members {
            Members::Except(skipped) => {
                line.checked_sub(self.first)
                    .is_some_and(|offset| offset < self.count)
                    && skipped.visible(line).is_some()
            }
            Members::Sparse(lines) => lines.binary_search(&line).is_ok(),
            Members::Bits(bits) => {
                let Some(offset) = line.checked_sub(self.first) else {
                    return false;
                };
                usize::try_from(offset / 64)
                    .ok()
                    .and_then(|index| bits.get(index))
                    .is_some_and(|word| word & (1_u64 << (offset % 64)) != 0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projected_totals_membership_at_word_and_sparse_boundaries() {
        assert_eq!(ProjectedRows::new(&[]), None);
        for lines in [vec![70, 6, 69, 72], vec![u64::MAX, 1]] {
            let rows = ProjectedRows::new(&lines).unwrap();
            for line in [0, 1, 5, 6, 7, 68, 69, 70, 71, 72, 73, 134, u64::MAX] {
                assert_eq!(rows.contains(line), lines.contains(&line));
            }
        }
    }
}
