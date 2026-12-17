//! OS の画面（ファイルを選ぶ画面）に渡す語と、まだファイルの無い表の名前。（ADR 0011 の決定 2）。

/// OS の画面（ファイルを選ぶ画面）に渡す語と、まだファイルの無い表の名前。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DesktopWord {
    /// 開くファイルを選ぶ画面の題。
    OpenTitle,
    /// 名前を付けて保存する画面の題。
    SaveAsTitle,
    /// 書き出す先を選ぶ画面の題。
    ExportTitle,
    /// ファイルの種類: CSV・TSV・テキスト。
    FilterTables,
    /// ファイルの種類: TSV・テキスト。
    FilterTsvText,
    /// ファイルの種類: すべてのファイル。
    FilterAll,
    /// まだファイルの無い表の名前（窓の題と、保存の初めの名前）。
    Untitled,
    /// 書き出す先の初めの名前の添え字（`元の名前-添え字.拡張子`）。
    ExportSuffix,
    /// 式を書き出す先を選ぶ画面の題（ADR 0046 の補足 3）。
    FormulaExportTitle,
    /// 読み込む式のファイルを選ぶ画面の題。
    FormulaImportTitle,
    /// ファイルの種類: 式のファイル（テキスト）。
    FilterFormulas,
    /// 規則を新しいファイルに保存。
    ChecksSaveTitle,
    /// 検査規則を読み込む。
    ChecksOpenTitle,
    /// 検査規則。
    FilterChecks,
    /// 比べる実行の記録を選ぶ画面の題（ADR 0054 の決定 7）。
    RunRecordOpenTitle,
    /// ファイルの種類: 実行の記録。
    FilterRunRecords,
    /// 当てる手順のファイルを選ぶ画面の題（ADR 0052 の決定 9）。
    RecipeOpenTitle,
    /// 手順を保存する新しいファイルを選ぶ画面の題。
    RecipeSaveTitle,
    /// ファイルの種類: 手順。
    FilterRecipes,
}

impl DesktopWord {
    /// 全部の語。
    pub const ALL: [Self; 19] = [
        Self::OpenTitle,
        Self::SaveAsTitle,
        Self::ExportTitle,
        Self::FilterTables,
        Self::FilterTsvText,
        Self::FilterAll,
        Self::Untitled,
        Self::ExportSuffix,
        Self::FormulaExportTitle,
        Self::FormulaImportTitle,
        Self::FilterFormulas,
        Self::ChecksSaveTitle,
        Self::ChecksOpenTitle,
        Self::FilterChecks,
        Self::RunRecordOpenTitle,
        Self::FilterRunRecords,
        Self::RecipeOpenTitle,
        Self::RecipeSaveTitle,
        Self::FilterRecipes,
    ];
}
