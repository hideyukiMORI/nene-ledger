//! 操作の名前の語：ファイル（FR-034・ADR 0011 の決定 2）。

/// 「ファイル」の区分の操作の名前。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileCommandWord {
    /// 「ファイルを開く…」。
    OpenFile,
    /// 「変えた所を保存する」。
    Save,
    /// 「ファイルを読み直す」。
    Reload,
    /// 「名前を付けて保存する」。
    SaveAs,
    /// 「形式を変えて書き出す…」。
    ExportAs,
    /// 「新しい表を作る」。
    NewTable,
}

impl FileCommandWord {
    /// 全部の語。
    pub const ALL: [Self; 6] = [
        Self::OpenFile,
        Self::Save,
        Self::Reload,
        Self::SaveAs,
        Self::ExportAs,
        Self::NewTable,
    ];
}
