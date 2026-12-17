//! 検査した件数の内訳（GitHub #1449）。

/// 検査したときの行の数。対象外・正常・要確認を足せば、渡された行の全部になる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CheckTally {
    input: u64,
    examined: u64,
    flagged: u64,
    narrowed: bool,
}

impl CheckTally {
    /// 渡された `input` 行のうち `examined` 行を検査し、`flagged` 行に違反があった（複数の違反も 1 行）。
    /// `narrowed` は、検査のほかの条件で絞っていたか。
    pub(crate) const fn new((input, examined, flagged): (u64, u64, u64), narrowed: bool) -> Self {
        Self {
            input,
            examined,
            flagged,
            narrowed,
        }
    }

    /// 渡された行の数。
    pub(crate) const fn input(self) -> u64 {
        self.input
    }

    /// 検査した行の数。
    pub(crate) const fn examined(self) -> u64 {
        self.examined
    }

    /// 違反の無かった行の数。
    pub(crate) const fn passed(self) -> u64 {
        self.examined.saturating_sub(self.flagged)
    }

    /// 検査のほかの条件で絞っていたか。
    pub(crate) const fn narrowed(self) -> bool {
        self.narrowed
    }
}
