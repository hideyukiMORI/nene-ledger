//! 1レコード全体の構造検査の要約。文字列やセルの列は保持しない。

use crate::structure_problem::StructureProblem;

/// 参照実装またはそれと一致する走査から得た、1レコード全体の様子。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureSummary {
    columns: usize,
    unclosed: bool,
    malformed: bool,
    trailing: bool,
}

impl StructureSummary {
    /// 全体の列数・閉じない引用符・不正バイト・引用符の後ろの文字。
    #[must_use]
    pub const fn new(columns: usize, unclosed: bool, malformed: bool, trailing: bool) -> Self {
        Self {
            columns,
            unclosed,
            malformed,
            trailing,
        }
    }

    /// 構造上の問題があるか。見出しの列数が無ければ列数差は判定しない。
    #[must_use]
    pub fn has_problem(self, kind: StructureProblem, expected: Option<usize>) -> bool {
        match kind {
            StructureProblem::Columns => expected.is_some_and(|count| self.columns != count),
            StructureProblem::UnclosedQuote => self.unclosed,
            StructureProblem::InvalidEncoding => self.malformed,
            StructureProblem::TrailingQuote => self.trailing,
        }
    }
}
