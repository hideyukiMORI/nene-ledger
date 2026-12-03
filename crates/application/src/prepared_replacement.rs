//! 要求と結び付けた置換の完成結果。

use crate::{replacement_outcome::ReplacementOutcome, search_stamp::SearchStamp};

/// 要求と結び付けた完成結果。
#[derive(Debug)]
pub struct PreparedReplacement {
    stamp: SearchStamp,
    outcome: ReplacementOutcome,
}

impl PreparedReplacement {
    /// 同じ要求で完成した結果をまとめる。
    pub(crate) const fn new(stamp: SearchStamp, outcome: ReplacementOutcome) -> Self {
        Self { stamp, outcome }
    }

    /// 要求と表の版。
    #[must_use]
    pub const fn stamp(&self) -> SearchStamp {
        self.stamp
    }

    /// 確認状態へ所有権を渡す。
    #[must_use]
    pub fn into_outcome(self) -> ReplacementOutcome {
        self.outcome
    }
}
