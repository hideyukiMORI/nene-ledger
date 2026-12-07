//! 知らせの語：編集と読み取り専用の知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 編集と読み取り専用の知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeEditWord {
    /// 元に戻した（{0} はセルの数）。
    Undone,
    /// やり直した（{0} はセルの数）。
    Redone,
    /// 元に戻すものが無い。
    NothingToUndo,
    /// やり直すものが無い。
    NothingToRedo,
    /// 1 MiB で切り詰めた行のセルは直せない。
    CutRecord,
    /// この行には、この列のセルが無い。
    MissingCell,
    /// 見出しの行が無いので、列の名前を直せない。
    NoHeaderToRename,
    /// 見出しの列数が決まらないので、余計なセルを比べられない。
    TrimNoShape,
    /// この行に見出しより後ろのセルは無い。
    TrimNone,
    /// 見出しより後ろのセルを消した（{0} はセルの数）。
    Trimmed,
    /// 読み取り専用にした。
    ReadOnlyOn,
    /// 読み取り専用を外した。
    ReadOnlyOff,
    /// 読み取り専用なので直せない。外し方を言う。
    ReadOnlyRefused,
    /// ほかのアプリが開いているので、読み取り専用で開いた。
    OpenedLocked,
    /// 書き込みの権限が無いので、読み取り専用で開いた。
    OpenedDenied,
}

impl NoticeEditWord {
    /// 全部の語。
    pub const ALL: [Self; 15] = [
        Self::Undone,
        Self::Redone,
        Self::NothingToUndo,
        Self::NothingToRedo,
        Self::CutRecord,
        Self::MissingCell,
        Self::NoHeaderToRename,
        Self::TrimNoShape,
        Self::TrimNone,
        Self::Trimmed,
        Self::ReadOnlyOn,
        Self::ReadOnlyOff,
        Self::ReadOnlyRefused,
        Self::OpenedLocked,
        Self::OpenedDenied,
    ];
}
