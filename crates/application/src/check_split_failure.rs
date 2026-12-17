//! 検査の結果を分けて書けない理由（ADR 0053）。

use crate::save_plan_failure::SavePlanFailure;

/// 検査の結果を分けて書けない理由。どれも、行を推し量って正常に数えることはしない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckSplitFailure<F> {
    /// 表を読めない・長すぎて全体を読めない行がある・書き先が書けない・中止した（書き出しと同じ理由）。
    Plan(SavePlanFailure<F>),
    /// 表の行（1 始まり・見出しも数える）に、文字コードで読めないバイトがある。
    Undecodable(u64),
    /// 一意の先行調査を終えていないなど、規則で判定できない。
    Unevaluable,
    /// 集計の列（名前）の単位の種類が上限を超えた（列の指定の誤りとみなす・ADR 0053 の追記 4）。
    TooManyUnits(alloc::string::String),
}
