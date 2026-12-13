//! 式が読めなかった理由（ADR 0046 の決定 2・3）。

/// 式を読む時点で断る理由。どれも、打った人に位置と一緒に伝える。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormulaFault {
    /// 式が空。
    Empty,
    /// 式が長すぎる。
    TooLong,
    /// 括弧と関数の入れ子が深すぎる。
    TooDeep,
    /// ここに置けない字か、式が途中で終わっている。
    Unexpected,
    /// 文字列の `"` が閉じていない。
    UnclosedText,
    /// 列の `]` が閉じていない。
    UnclosedColumn,
    /// その名前（か番号）の列が無い。
    UnknownColumn,
    /// 同じ名前の列が 2 つ以上ある（`[#3]` のように番号で指す）。
    AmbiguousColumn,
    /// 知らない関数。
    UnknownFunction,
    /// 関数の引数の数が合わない。
    Arguments,
    /// 数として読めない字句（小数点が 2 つ・桁が多すぎる）。
    BadNumber,
    /// `%` を数の字句でない値に付けた（`[率]%`・`(1+2)%`）。
    Percent,
    /// 累乗 `^` は使えない。
    Power,
    /// 比較を続けて書いた（`1<2<3`）。
    Chain,
    /// 真偽を数や文字列として使ったか、条件に真偽でない値を置いた。
    Truth,
    /// 比べられない組（文字列と数・文字列どうしの大小）。
    Compare,
}

impl FormulaFault {
    /// 全部の理由。
    pub const ALL: [Self; 16] = [
        Self::Empty,
        Self::TooLong,
        Self::TooDeep,
        Self::Unexpected,
        Self::UnclosedText,
        Self::UnclosedColumn,
        Self::UnknownColumn,
        Self::AmbiguousColumn,
        Self::UnknownFunction,
        Self::Arguments,
        Self::BadNumber,
        Self::Percent,
        Self::Power,
        Self::Chain,
        Self::Truth,
        Self::Compare,
    ];
}
