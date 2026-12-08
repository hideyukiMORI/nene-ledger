//! 失敗の文の語の根（ADR 0011 の決定 2）。窓の外（メッセージの窓・端末）と、検査の一覧に出す。

use alloc::vec::Vec;

use crate::failure_check_word::FailureCheckWord;
use crate::failure_save_word::FailureSaveWord;
use crate::failure_start_word::FailureStartWord;

/// 失敗の文の語。閉じた集合。まとまりごとの語は、それぞれの `enum` に分けて持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FailureWord {
    /// 保存と書き出しができなかった理由。
    Save(FailureSaveWord),
    /// 開く・窓を出すことができなかった理由と、開く前の問い。
    Start(FailureStartWord),
    /// 文字コードの問題の一覧の検査ができなかった理由。
    Check(FailureCheckWord),
}

impl FailureWord {
    /// 全部の語。
    #[must_use]
    pub fn all() -> Vec<Self> {
        let mut all = Vec::new();
        all.extend(FailureSaveWord::ALL.map(Self::Save));
        all.extend(FailureStartWord::ALL.map(Self::Start));
        all.extend(FailureCheckWord::ALL.map(Self::Check));
        all
    }
}
