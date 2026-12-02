//! 構造検査の表示文言（ADR 0038）。

use crate::status_line::group_digits;
use crate::structure_check::StructureCheck;
use alloc::format;
use alloc::string::String;
use nene_ledger_core::structure_problem::StructureProblem;

/// 問題の種類の名前。
#[must_use]
pub const fn problem_name(kind: StructureProblem) -> &'static str {
    match kind {
        StructureProblem::Columns => "列の数が見出しと違う",
        StructureProblem::UnclosedQuote => "引用符が閉じていない",
        StructureProblem::InvalidEncoding => "文字コードで読めないバイト",
        StructureProblem::TrailingQuote => "閉じた引用符の後ろに文字がある",
    }
}

/// 一覧の案内。問題0件は全体を検査した場合だけ言う。
#[must_use]
pub fn check_message(check: StructureCheck) -> String {
    match check {
        StructureCheck::Unasked => String::from("索引ができたら構造を検査します"),
        StructureCheck::Counting => String::from("構造を検査しています…"),
        StructureCheck::Stale => {
            String::from("ファイルが外から変わりました。F5 で読み直してください")
        }
        StructureCheck::Failed => {
            String::from("構造を検査できませんでした。読み直して再試行してください")
        }
        StructureCheck::Edited => {
            String::from("未保存の変更があります。保存後に構造を検査し直します")
        }
        StructureCheck::Counted(counts) if counts.skipped() > 0 => format!(
            "検査は一部のみ · 長い行 {} 件は全体を読み取れていません",
            group_digits(counts.skipped())
        ),
        StructureCheck::Counted(counts) if counts.total() == 0 => {
            String::from("構造の問題は見つかりませんでした")
        }
        StructureCheck::Counted(_) => {
            String::from("Enter で最初の行へ · F8 / Shift+F8 で同じ種類の次 / 前へ")
        }
    }
}

/// 一覧に並べる、件数がゼロでない問題の種類。
#[must_use]
pub fn problem_items(check: StructureCheck) -> alloc::vec::Vec<crate::palette_item::PaletteItem> {
    let StructureCheck::Counted(counts) = check else {
        return alloc::vec::Vec::new();
    };
    StructureProblem::ALL
        .into_iter()
        .filter_map(|kind| {
            let count = counts.count(kind);
            (count > 0).then_some(crate::palette_item::PaletteItem::Problem(kind, count))
        })
        .collect()
}
