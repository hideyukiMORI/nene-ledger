//! 保存と書き出しができなかった理由の文（Windows はメッセージの窓・X11 は端末）。（ADR 0011 の決定 2）。

/// 保存と書き出しができなかった理由の文（Windows はメッセージの窓・X11 は端末）。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FailureSaveWord {
    /// 原本を読めなかった。`{0}` は開発者向けの中身。
    SourceUnreadable,
    /// 書き出せなかった。`{0}` は OS の理由。
    WriteFailed,
    /// 保存の中身を作れなかった。`{0}` は開発者向けの中身。
    PlanFailed,
    /// 新しい表にはまだファイルが無い。
    NoFileYet,
    /// ファイルの文字コードで表せない字がある。`{0}` はその字。
    Unrepresentable,
    /// 置き換えが途中で止まった。`{0}` は新しい内容の一時ファイルの道。
    ReplaceInterrupted,
    /// 置き換えられなかった。`{0}` は開発者向けの中身。
    ReplaceFailed,
    /// 開いた後にほかのアプリがファイルを変えた。
    ChangedOutside,
    /// ほかのアプリがファイルを開いている。
    Blocked,
    /// 保存をやめた。
    Cancelled,
    /// 保存先の空きが足りない。`{0}` は要るバイト数・`{1}` は空きのバイト数。
    NoSpace,
    /// 選んだ文字コードで表せない字のあるセルがある。`{0}` は個数・`{1}` は行・`{2}` は列。
    UnrepresentableCells,
    /// 書き出す先が今のファイルと同じ。
    SameAsSource,
    /// そのほかの保存の失敗。`{0}` は開発者向けの中身。
    Other,
}

impl FailureSaveWord {
    /// 全部の語。
    pub const ALL: [Self; 14] = [
        Self::SourceUnreadable,
        Self::WriteFailed,
        Self::PlanFailed,
        Self::NoFileYet,
        Self::Unrepresentable,
        Self::ReplaceInterrupted,
        Self::ReplaceFailed,
        Self::ChangedOutside,
        Self::Blocked,
        Self::Cancelled,
        Self::NoSpace,
        Self::UnrepresentableCells,
        Self::SameAsSource,
        Self::Other,
    ];
}
