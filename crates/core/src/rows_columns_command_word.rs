//! 操作の名前の語：行と列（FR-034・ADR 0011 の決定 2）。

/// 「行と列」の区分の操作の名前。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RowsColumnsCommandWord {
    /// 「上に行を足す」。
    InsertRowsAbove,
    /// 「下に行を足す」。
    InsertRowsBelow,
    /// 「末尾に行を足す」。
    AppendRow,
    /// 「行を複製する（すぐ下に同じ値の行を足す）」。
    DuplicateRows,
    /// 「列を複製する（すぐ右に同じ値の列を足す）」。
    DuplicateColumns,
    /// 「列の名前を変える（見出しをその場で直す）」。
    RenameColumn,
    /// 「列を分割する…」。
    SplitColumn,
    /// 「列を結合する…」。
    JoinColumns,
    /// 「式で列を作る…」（ADR 0046）。
    FormulaColumn,
    /// 「式を書き出す…」（ADR 0046 の補足 3）。
    ExportFormulas,
    /// 「式を読み込む…」（ADR 0046 の補足 3）。
    ImportFormulas,
    /// 「行を消す」。
    RemoveRows,
    /// 「左に列を足す」。
    InsertColumnsLeft,
    /// 「右に列を足す」。
    InsertColumnsRight,
    /// 「列を消す」。
    RemoveColumns,
    /// 「この行を元の文字のまま直す」。
    EditRecord,
    /// 「この行の見出しより後ろのセルを消す」。
    TrimExtraCells,
    /// 「検査の結果を2つのファイルに書き出す…」（ADR 0053）。
    SplitCheckResult,
    /// 「前の実行の記録と比べる…」（ADR 0054 の決定 7）。
    CompareRunRecord,
    /// 「手順を読み込んで当てる…」（ADR 0052）。
    LoadRecipe,
    /// 「今の手順を保存する…」（ADR 0052）。
    SaveRecipe,
    /// 「複数の列でまとめて集計する…」（ADR 0055 の決定 2）。
    GroupRows,
    /// 「選んだ列を左へ移す」。
    MoveColumnsLeft,
    /// 「選んだ列を右へ移す」。
    MoveColumnsRight,
    /// 「列の並びを元に戻す」。
    ResetColumns,
    /// 「列の幅を元に戻す」。
    ResetWidths,
    /// 「カーソルの列まで左に固定する」。
    FreezeColumns,
    /// 「列の固定を外す」。
    UnfreezeColumns,
}

impl RowsColumnsCommandWord {
    /// 全部の語。
    pub const ALL: [Self; 28] = [
        Self::InsertRowsAbove,
        Self::InsertRowsBelow,
        Self::AppendRow,
        Self::DuplicateRows,
        Self::DuplicateColumns,
        Self::RenameColumn,
        Self::SplitColumn,
        Self::JoinColumns,
        Self::FormulaColumn,
        Self::ExportFormulas,
        Self::ImportFormulas,
        Self::RemoveRows,
        Self::InsertColumnsLeft,
        Self::InsertColumnsRight,
        Self::RemoveColumns,
        Self::EditRecord,
        Self::TrimExtraCells,
        Self::SplitCheckResult,
        Self::CompareRunRecord,
        Self::LoadRecipe,
        Self::SaveRecipe,
        Self::GroupRows,
        Self::MoveColumnsLeft,
        Self::MoveColumnsRight,
        Self::ResetColumns,
        Self::ResetWidths,
        Self::FreezeColumns,
        Self::UnfreezeColumns,
    ];
}
