//! 元の行を直している間に、本文の下の端に見せる行の種類（GitHub Issue #1446）。

/// 本文の下の端に見せる行の種類。閉じた集合で、並びは上からの順（場所が足りなければ前の行・次の行の順に落とす）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContextLine {
    /// 原本の前の行の原文。
    Previous,
    /// 原本の次の行の原文。
    Next,
    /// 閉じない引用符のまま確定して保存したときの動き。
    Effect,
}
