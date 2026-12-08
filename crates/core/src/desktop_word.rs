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
}

impl DesktopWord {
    /// 全部の語。
    pub const ALL: [Self; 8] = [
        Self::OpenTitle,
        Self::SaveAsTitle,
        Self::ExportTitle,
        Self::FilterTables,
        Self::FilterTsvText,
        Self::FilterAll,
        Self::Untitled,
        Self::ExportSuffix,
    ];
}
