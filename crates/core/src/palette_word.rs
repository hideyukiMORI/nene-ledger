//! パレット（見出し・欄の案内・段の文）の語（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。
//!
//! 1 つの `match` が関数の行数の上限に収まるよう、まとまりごとの子の `enum`（`palette_…_word.rs`）に分けて持つ。
//! まとまりを足したら [`PaletteWord::all`] にも足す。

use alloc::vec::Vec;

use crate::column_menu_word::ColumnMenuWord;
use crate::formula_blank::FormulaBlank;
use crate::formula_fault::FormulaFault;
use crate::palette_about_word::PaletteAboutWord;
use crate::palette_aspect_word::PaletteAspectWord;
use crate::palette_columns_word::PaletteColumnsWord;
use crate::palette_compare_word::PaletteCompareWord;
use crate::palette_encoding_word::PaletteEncodingWord;
use crate::palette_export_word::PaletteExportWord;
use crate::palette_field_word::PaletteFieldWord;
use crate::palette_find_word::PaletteFindWord;
use crate::palette_formula_word::PaletteFormulaWord;
use crate::palette_group_word::PaletteGroupWord;
use crate::palette_heading_word::PaletteHeadingWord;
use crate::palette_hint_word::PaletteHintWord;
use crate::palette_key_word::PaletteKeyWord;
use crate::palette_procedure_fault_word::PaletteProcedureFaultWord;
use crate::palette_procedure_word::PaletteProcedureWord;
use crate::palette_reading_word::PaletteReadingWord;
use crate::palette_repair_word::PaletteRepairWord;
use crate::palette_row_word::PaletteRowWord;
use crate::palette_run_item_word::PaletteRunItemWord;
use crate::palette_split_word::PaletteSplitWord;
use crate::palette_structure_word::PaletteStructureWord;
use crate::palette_sum_word::PaletteSumWord;
use crate::validation_word::ValidationWord;
use crate::vim_help_word::VimHelpWord;

/// パレット（見出し・欄の案内・段の文）の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteWord {
    /// 配色の段の候補の呼び名。
    Theme,
    /// 何も打っていない操作の一覧の見出し。
    Heading(PaletteHeadingWord),
    /// 欄が空のときの案内。
    Field(PaletteFieldWord),
    /// 列の分割と結合の段の文。
    Columns(PaletteColumnsWord),
    /// 列の見出しの操作と要約。
    ColumnMenu(ColumnMenuWord),
    /// 列検査の語。
    Validation(ValidationWord),
    /// 式で列を作る段の文（ADR 0046）。
    Formula(PaletteFormulaWord),
    /// 式が読めなかった理由。
    Fault(FormulaFault),
    /// 式の結果が空になる理由の呼び名。
    Blank(FormulaBlank),
    /// 探す段と置換の段の文。
    Find(PaletteFindWord),
    /// 欄の下の案内と、候補の所に出す 1 行。
    Hint(PaletteHintWord),
    /// Vim 操作ガイド。
    Vim(VimHelpWord),
    /// 候補の行の名前・右の字・候補の呼び名。
    Row(PaletteRowWord),
    /// 読み方の候補の名前。
    Reading(PaletteReadingWord),
    /// 読み方の面ごとの欄の案内・呼び名と、文字コードの注。
    Aspect(PaletteAspectWord),
    /// 書き出しの段の文。
    Export(PaletteExportWord),
    /// キーの一覧に出す、パレットに無い操作の名前。
    Key(PaletteKeyWord),
    /// 「このアプリについて」の行。
    About(PaletteAboutWord),
    /// 文字コードの問題の一覧の文。
    Encoding(PaletteEncodingWord),
    /// 文字コードの問題の字の、置き換えの候補の案内。
    Repair(PaletteRepairWord),
    /// 構造の問題の一覧の文。
    Structure(PaletteStructureWord),
    /// 検査の結果を 2 つのファイルに書き出す段の文（ADR 0053）。
    Split(PaletteSplitWord),
    /// 書き出しの段の金額・数量の集計の文（ADR 0053 の追記）。
    Sum(PaletteSumWord),
    /// 前の実行の記録と比べる段の文（ADR 0054 の決定 7）。
    Compare(PaletteCompareWord),
    /// 前の実行の記録と比べる段に出す、記録の項目の呼び名と値。
    RunItem(PaletteRunItemWord),
    /// 版付きの手順を確かめ・当て・保存する段の文（ADR 0052）。
    Procedure(PaletteProcedureWord),
    /// 版付きの手順を読まない・当てない理由（ADR 0052）。
    ProcedureFault(PaletteProcedureFaultWord),
    /// 複数の列でまとめて集計する段の文（ADR 0055 の決定 2）。
    Group(PaletteGroupWord),
}

impl PaletteWord {
    /// 全部の語（文言の表の試験が、全部の言語で確かめる）。
    #[must_use]
    pub fn all() -> Vec<Self> {
        let mut all = Vec::from([Self::Theme]);
        all.extend(PaletteHeadingWord::ALL.map(Self::Heading));
        all.extend(PaletteFieldWord::ALL.map(Self::Field));
        all.extend(ValidationWord::ALL.map(Self::Validation));
        all.extend(ColumnMenuWord::ALL.map(Self::ColumnMenu));
        all.extend(PaletteColumnsWord::ALL.map(Self::Columns));
        all.extend(PaletteFormulaWord::ALL.map(Self::Formula));
        all.extend(FormulaFault::ALL.map(Self::Fault));
        all.extend(FormulaBlank::ALL.map(Self::Blank));
        all.extend(PaletteFindWord::ALL.map(Self::Find));
        all.extend(VimHelpWord::ALL.map(Self::Vim));
        all.extend(PaletteHintWord::ALL.map(Self::Hint));
        all.extend(PaletteRowWord::ALL.map(Self::Row));
        all.extend(PaletteReadingWord::ALL.map(Self::Reading));
        all.extend(PaletteAspectWord::ALL.map(Self::Aspect));
        all.extend(PaletteExportWord::ALL.map(Self::Export));
        all.extend(PaletteKeyWord::ALL.map(Self::Key));
        all.extend(PaletteAboutWord::ALL.map(Self::About));
        all.extend(PaletteEncodingWord::ALL.map(Self::Encoding));
        all.extend(PaletteRepairWord::ALL.map(Self::Repair));
        all.extend(PaletteStructureWord::ALL.map(Self::Structure));
        all.extend(PaletteSplitWord::ALL.map(Self::Split));
        all.extend(PaletteSumWord::ALL.map(Self::Sum));
        all.extend(PaletteCompareWord::ALL.map(Self::Compare));
        all.extend(PaletteRunItemWord::ALL.map(Self::RunItem));
        all.extend(PaletteProcedureWord::ALL.map(Self::Procedure));
        all.extend(PaletteProcedureFaultWord::ALL.map(Self::ProcedureFault));
        all.extend(PaletteGroupWord::ALL.map(Self::Group));
        all
    }
}
