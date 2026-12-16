//! 操作の名前の語：表示（FR-034・ADR 0011 の決定 2）。

/// 「表示」の区分の操作の名前。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ViewCommandWord {
    /// 「詳細ペインを閉じる」。
    CloseDetail,
    /// 「詳細ペインを開く」。
    OpenDetail,
    /// 「文字を大きくする」。
    ZoomIn,
    /// 「文字を小さくする」。
    ZoomOut,
    /// 「文字の大きさを戻す」。
    ZoomReset,
    /// 「カーソルの枠の動きを切り替える」（ADR 0045）。
    ToggleFocusMotion,
    /// 全画面を切り替える（F11・WIN-10）。
    ToggleFullscreen,
    /// 表の分割とペインの操作（ADR 0050）。
    Pane(crate::pane_command::PaneCommand),
    /// 「配色を選ぶ…」。
    ChooseTheme,
    /// 「表示言語を選ぶ (Language)…」。
    ChooseLanguage,
}

impl ViewCommandWord {
    /// 全部の語。
    pub const ALL: [Self; 18] = [
        Self::CloseDetail,
        Self::OpenDetail,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::ZoomReset,
        Self::ToggleFocusMotion,
        Self::ToggleFullscreen,
        Self::Pane(crate::pane_command::PaneCommand::SideBySide),
        Self::Pane(crate::pane_command::PaneCommand::Stacked),
        Self::Pane(crate::pane_command::PaneCommand::OpenOther),
        Self::Pane(crate::pane_command::PaneCommand::Switch),
        Self::Pane(crate::pane_command::PaneCommand::ToggleSync),
        Self::Pane(crate::pane_command::PaneCommand::Close),
        Self::Pane(crate::pane_command::PaneCommand::Enlarge),
        Self::Pane(crate::pane_command::PaneCommand::Shrink),
        Self::Pane(crate::pane_command::PaneCommand::Equalize),
        Self::ChooseTheme,
        Self::ChooseLanguage,
    ];
}
