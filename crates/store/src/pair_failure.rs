//! 2 つ（実行の記録を付けるときは 3 つ）のファイルを新しく作る書き出しの失敗（ADR 0053 の決定 5〜8・ADR 0054）。

use std::path::PathBuf;

use crate::save_failure::SaveFailure;

/// 2 つ（か 3 つ）のファイルを新しく作る書き出しの失敗。どれも、既にあるファイルには書いていない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairFailure {
    /// 書き出す先が既にある（その道筋）。何も書いていない。
    Exists(PathBuf),
    /// 名前を付ける前に失敗した（容量不足・取り消し・原本の変化・書けない）。一時ファイルは消し、何も残していない。
    Before(SaveFailure),
    /// 1 つ目に名前を付けた後に失敗した。できたファイルは消さない（その間に別のアプリが置いたファイルを消さないため）。
    Incomplete {
        /// できたファイル（名前を付けた順）。
        created: Vec<PathBuf>,
        /// できなかったファイル（名前を付ける順）。
        missing: Vec<PathBuf>,
    },
}
