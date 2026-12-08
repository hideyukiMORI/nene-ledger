//! 表の語のうち、全部の置換（欄の案内・状態の行・確かめの内訳）（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 全部の置換（欄の案内・状態の行・確かめの内訳）の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableReplaceWord {
    /// 欄の案内: 置き換えるセルの数（{0}）と決め方。
    GuideReady,
    /// 欄の案内: 数えている（{0} は百分率）。
    GuideCountingPercent,
    /// 欄の案内: 数えている。
    GuideCounting,
    /// 欄の案内: 置き換えたセルの数（{0}）と戻し方。
    GuideReplaced,
    /// 当たるセルが無い。
    NoMatchingCells,
    /// 多すぎるので置き換えない。
    TooMany,
    /// 数えている間に表が変わった。
    Changed,
    /// 置き換えをやめた。
    Stopped,
    /// 読めずにやめた。
    Failed,
    /// 状態の行: 置き換えるセルの数（{0}）・飛ばした行の断り（{1}・無ければ空）・決め方。
    StatusReady,
    /// 状態の行: 数えている（{0} は百分率）。
    StatusCountingPercent,
    /// 状態の行: 数えている。
    StatusCounting,
    /// 内訳: 表記の違う所（{0}）でも当たったセルの数（{1}）。
    Variant,
    /// 内訳: 置き換え後が空なので消す。
    Erase,
    /// 内訳: セル全体が変わる組（{0} が {1} に）とセルの数（{2}）。
    Whole,
    /// 内訳: セル全体が変わる組と、残りの組の数（{3}）。
    WholeOthers,
    /// 内訳: 一部だけ変わるセルの数（{0}）と、いちばん多い組（{1} が {2} に）。
    Partial,
}

impl TableReplaceWord {
    /// 全部の語。
    pub const ALL: [Self; 17] = [
        Self::GuideReady,
        Self::GuideCountingPercent,
        Self::GuideCounting,
        Self::GuideReplaced,
        Self::NoMatchingCells,
        Self::TooMany,
        Self::Changed,
        Self::Stopped,
        Self::Failed,
        Self::StatusReady,
        Self::StatusCountingPercent,
        Self::StatusCounting,
        Self::Variant,
        Self::Erase,
        Self::Whole,
        Self::WholeOthers,
        Self::Partial,
    ];
}
