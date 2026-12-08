//! 開く・窓を出すことができなかった理由の文と、開く前の問い（Windows はメッセージの窓・X11 は端末）。（ADR 0011 の決定 2）。

/// 開く・窓を出すことができなかった理由の文と、開く前の問い（Windows はメッセージの窓・X11 は端末）。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FailureStartWord {
    /// ファイルを読めなかった。`{0}` は開発者向けの中身。
    FileUnreadable,
    /// `--theme` の名前の配色が無い。`{0}` は打たれた名前。
    NoSuchTheme,
    /// 窓を出せなかった。`{0}` は開発者向けの中身。
    WindowFailed,
    /// 索引の仕事を始められなかった。`{0}` は開発者向けの中身。
    IndexFailed,
    /// 時計（押し続けとドラッグの刻み）を始められなかった。`{0}` は開発者向けの中身。
    TickerFailed,
    /// 窓が止まった。`{0}` は開発者向けの中身。
    WindowStopped,
    /// 文字のファイルでないようなファイルを開くかの問い。`{0}` はファイルの道。
    LooksBinary,
    /// 設定を読めなかった。`{0}` は開発者向けの中身。
    SettingsUnreadable,
    /// 設定の置き場が無い。`{0}` は開発者向けの中身。
    NoSettingsPlace,
    /// 新しい表の窓を開けなかった（端末だけ）。`{0}` は開発者向けの中身。
    NewWindowFailed,
    /// 名前を付けて保存した後に開けなかった（端末だけ）。`{0}` は開発者向けの中身。
    ReopenAfterSaveAsFailed,
    /// 保存した後に開き直せなかった（端末だけ）。`{0}` は開発者向けの中身。
    ReopenAfterSaveFailed,
    /// 落としたファイルの窓を開けなかった（端末だけ）。`{0}` はファイルの道・`{1}` は開発者向けの中身。
    DroppedWindowFailed,
}

impl FailureStartWord {
    /// 全部の語。
    pub const ALL: [Self; 13] = [
        Self::FileUnreadable,
        Self::NoSuchTheme,
        Self::WindowFailed,
        Self::IndexFailed,
        Self::TickerFailed,
        Self::WindowStopped,
        Self::LooksBinary,
        Self::SettingsUnreadable,
        Self::NoSettingsPlace,
        Self::NewWindowFailed,
        Self::ReopenAfterSaveAsFailed,
        Self::ReopenAfterSaveFailed,
        Self::DroppedWindowFailed,
    ];
}
