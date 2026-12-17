//! 知らせの語：選んだ範囲の集計の文（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 選んだ範囲の集計の文。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeTotalsWord {
    /// 合計を計算している（{0} は百分率）。
    Counting,
    /// 合計を止めた。
    Stopped,
    /// 合計を出せなかった。
    Failed,
    /// 長い行の全体を読めないので、合計を出せない。
    Truncated,
    /// 列の数が違う行がある集計の頭の言葉（状態の行は、これで始まる集計を注意の色にする）。
    RaggedHead,
    /// 列の数が違う行を含む（{0} は行の数）。どの言語でも頭の言葉で始まる。
    RaggedRows,
    /// 件数（{0}）。
    Count,
    /// 列名（{0}）と全行の指定。
    AllRows,
    /// 列名（{0}）と表示行の指定。
    VisibleRows,
    /// 数値の件数（{0}）。
    Numbers,
    /// 数値がない（合計 0 と区別する）。
    NoNumbers,
    /// 円の印の付いた数とドルの印の付いた数が、同じ合計に入っている。
    MixedCurrencies,
    /// 合計（{0}）。
    Sum,
    /// 合計が桁あふれした。
    Overflow,
    /// 平均（{0}）。
    Average,
    /// 中央値（{0}）。
    Median,
    /// 第1・第3四分位点（{0} は順位、{1} は値）。
    Quartile,
    /// 四分位点の保持上限（{0} 件）を超えた。
    QuartileLimit,
    /// 最小から最大の等幅区間。
    Histogram,
    /// 最小（{0}）から最大（{1}）。
    Range,
    /// 表記を読み替えて数にしたセルの数（{0}）。
    Rewritten,
    /// 数でないセルの数（{0}）。
    NotNumbers,
    /// 空のセルの数（{0}）。
    Empties,
    /// 選択範囲。
    Selection,
    /// 範囲または列を選んでください。
    ChooseCells,
    /// 集計上限を超えました。
    DetailLimit,
    /// 概算。
    Estimate,
}

impl NoticeTotalsWord {
    /// 全部の語。
    pub const ALL: [Self; 27] = [
        Self::Counting,
        Self::Stopped,
        Self::Failed,
        Self::Truncated,
        Self::RaggedHead,
        Self::RaggedRows,
        Self::Count,
        Self::AllRows,
        Self::VisibleRows,
        Self::Numbers,
        Self::NoNumbers,
        Self::MixedCurrencies,
        Self::Sum,
        Self::Overflow,
        Self::Average,
        Self::Median,
        Self::Quartile,
        Self::QuartileLimit,
        Self::Histogram,
        Self::Range,
        Self::Rewritten,
        Self::NotNumbers,
        Self::Empties,
        Self::Selection,
        Self::ChooseCells,
        Self::DetailLimit,
        Self::Estimate,
    ];
}
