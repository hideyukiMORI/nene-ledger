//! 原本の構造検査で種類ごとに数えたレコード数。

use nene_ledger_core::structure_problem::StructureProblem;

/// 同じ種類は1行につき1件。同じ行の異なる種類は、それぞれに数える（ADR 0038）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureCounts {
    counts: [u64; 4],
    skipped: u64,
}

impl StructureCounts {
    /// 検査を始めるときの空の集計。
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            counts: [0; 4],
            skipped: 0,
        }
    }

    /// 種類 `kind` に当たるレコードを1件足す。
    pub fn add(&mut self, kind: StructureProblem) {
        if let Some(count) = self.counts.get_mut(kind.index()) {
            *count = count.saturating_add(1);
        }
    }

    /// 切り詰めのため全体を検査できなかったレコードを1件足す。
    pub fn skip(&mut self) {
        self.skipped = self.skipped.saturating_add(1);
    }

    /// 種類ごとの件数。
    #[must_use]
    pub fn count(self, kind: StructureProblem) -> u64 {
        self.counts.get(kind.index()).copied().unwrap_or(0)
    }

    /// 全種類の件数の合計（重複のない行数ではない）。
    #[must_use]
    pub fn total(self) -> u64 {
        self.counts.into_iter().fold(0_u64, u64::saturating_add)
    }

    /// 全体を検査できなかったレコード数。
    #[must_use]
    pub const fn skipped(self) -> u64 {
        self.skipped
    }
}
