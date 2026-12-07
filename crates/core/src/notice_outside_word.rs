//! 知らせの語：外からの変更と読み直しの知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 外からの変更と読み直しの知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeOutsideWord {
    /// ファイルが外で変わった。
    Changed,
    /// ファイルが外で変わり、直した値がある。
    ChangedEdited,
    /// ファイルが見つからない。
    Missing,
    /// ファイルが見つからず、直した値がある。
    MissingEdited,
    /// 直した値を捨てて読み直すなら、もう一度 F5。
    DiscardToReload,
    /// 読み直した。
    Reloaded,
    /// 読み直せなかった。
    ReloadFailed,
    /// 新しい表には、読み直すファイルが無い。
    NothingToReload,
}

impl NoticeOutsideWord {
    /// 全部の語。
    pub const ALL: [Self; 8] = [
        Self::Changed,
        Self::ChangedEdited,
        Self::Missing,
        Self::MissingEdited,
        Self::DiscardToReload,
        Self::Reloaded,
        Self::ReloadFailed,
        Self::NothingToReload,
    ];
}
