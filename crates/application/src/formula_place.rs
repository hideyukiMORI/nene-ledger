//! 式の結果を書く先（ADR 0046 の補足）。

/// 式の結果を書く先。式で作った列にカーソルがあるときだけ、Tab で「その列を書き直す」と「右に新しい列」を替えられる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormulaPlace {
    /// カーソルの列のすぐ右の新しい列（ふつうの列にいるとき）。
    Right,
    /// カーソルの列（式で作った列）を書き直す。
    Rewrite,
    /// カーソルの列（式で作った列）のすぐ右の新しい列。
    Beside,
}

impl FormulaPlace {
    /// Tab で替えた先。ふつうの列にいるときは替わらない。
    #[must_use]
    pub const fn turned(self) -> Self {
        match self {
            Self::Right => Self::Right,
            Self::Rewrite => Self::Beside,
            Self::Beside => Self::Rewrite,
        }
    }
}
