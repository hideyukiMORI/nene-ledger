//! 行の結果が空になる理由（ADR 0046 の決定 5）。

/// 式を評価した行の結果を空にする理由。誤りの字（`#DIV/0!`）は書かず、理由ごとに行を数える。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FormulaBlank {
    /// 空のセル（「セルが無い」所・空白だけのセルを含む）を数として使った。
    Empty,
    /// 空でないが数として読めない値を数として使った。
    Unreadable,
    /// 0 で割った。
    DivideByZero,
    /// 桁あふれ。
    Overflow,
    /// 関数の引数が合わない（`LEFT` の字の数が負、など）。
    Argument,
}

impl FormulaBlank {
    /// 全部の理由（数える順）。
    pub const ALL: [Self; 5] = [
        Self::Empty,
        Self::Unreadable,
        Self::DivideByZero,
        Self::Overflow,
        Self::Argument,
    ];
}
