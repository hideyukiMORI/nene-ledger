//! 原本の検査結果と、利用者が選んだ問題の種類。

use crate::structure_check::StructureCheck;
use nene_ledger_core::structure_problem::StructureProblem;

/// 文書が持つ構造検査の状態。保存・読み直しで件数を破棄する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StructureState {
    check: StructureCheck,
    selected: StructureProblem,
}

impl StructureState {
    pub(crate) const fn unasked() -> Self {
        Self {
            check: StructureCheck::Unasked,
            selected: StructureProblem::Columns,
        }
    }

    pub(crate) const fn check(&self) -> StructureCheck {
        self.check
    }

    pub(crate) fn set_check(&mut self, check: StructureCheck) {
        self.check = check;
    }

    pub(crate) const fn selected(&self) -> StructureProblem {
        self.selected
    }

    pub(crate) fn select(&mut self, kind: StructureProblem) {
        self.selected = kind;
    }
}
