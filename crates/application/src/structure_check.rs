//! 原本の構造検査の状態（ADR 0038）。

use crate::structure_counts::StructureCounts;

/// 未検査・検査中・失敗は、問題0件とは区別する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureCheck {
    /// 索引の完了を待っている。
    Unasked,
    /// 背景で検査中。
    Counting,
    /// 中止または読み取り失敗。
    Failed,
    /// 原本が外から変わった。読み直すまで件数を使わない。
    Stale,
    /// 検査の結果（読み取り上限で除外した件数も含む）。
    Counted(StructureCounts),
    /// 表に未保存の編集があり、原本の結果は現在の表を表さない。
    Edited,
}
