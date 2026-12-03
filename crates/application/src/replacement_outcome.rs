//! 全体を調べ終えた置換の結果。

use crate::replace_completion::{ReplacementCells, ReplacementLines};

/// 全体を調べ終えた置換の結果。部分的な変更をUIへ渡さない。
#[derive(Debug)]
pub enum ReplacementOutcome {
    /// 上限を超えたので適用できない。
    TooMany,
    /// 当たりが無い。切り詰めて飛ばした行数は知らせる。
    Nothing(u64),
    /// 確認を待つ完成値と表示文字列。
    Ready {
        /// 確認後に適用する書き換え。
        changes: ReplacementCells,
        /// 切り詰めて飛ばした原本行数。
        skipped: u64,
        /// 背景で作った短い案内。
        lines: ReplacementLines,
    },
}
