//! 式の関数（ADR 0046 の決定 2・閉じた集まり・RS-002）。

/// 式で使える関数。名前は Excel と同じ綴り（`NZ` だけは Access の `Nz`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormulaFunction {
    /// `IF(条件, 真のとき, 偽のとき)`。
    If,
    /// `AND(条件, …)`。左から見て、偽が出た所で止める。
    And,
    /// `OR(条件, …)`。左から見て、真が出た所で止める。
    Or,
    /// `NOT(条件)`。
    Not,
    /// `ROUND(数, 桁)`。
    Round,
    /// `ROUNDDOWN(数, 桁)`。
    RoundDown,
    /// `ROUNDUP(数, 桁)`。
    RoundUp,
    /// `NZ(値)`・`NZ(値, 代わり)`。空のセルだけを置き換える。
    Nz,
    /// `LEFT(文字列)`・`LEFT(文字列, 字の数)`。
    Left,
}

impl FormulaFunction {
    /// 全部の関数。
    pub const ALL: [Self; 9] = [
        Self::If,
        Self::And,
        Self::Or,
        Self::Not,
        Self::Round,
        Self::RoundDown,
        Self::RoundUp,
        Self::Nz,
        Self::Left,
    ];

    /// 式に書く名前（大文字）。
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::If => "IF",
            Self::And => "AND",
            Self::Or => "OR",
            Self::Not => "NOT",
            Self::Round => "ROUND",
            Self::RoundDown => "ROUNDDOWN",
            Self::RoundUp => "ROUNDUP",
            Self::Nz => "NZ",
            Self::Left => "LEFT",
        }
    }

    /// 大文字の名前 `name` の関数。
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|function| function.name() == name)
    }

    /// 引数の数の下限と上限。
    #[must_use]
    pub fn arity(self) -> (usize, usize) {
        match self {
            Self::If => (3, 3),
            Self::And | Self::Or => (1, usize::MAX),
            Self::Not => (1, 1),
            Self::Round | Self::RoundDown | Self::RoundUp => (2, 2),
            Self::Nz | Self::Left => (1, 2),
        }
    }
}
