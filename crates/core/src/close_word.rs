//! 未保存のまま閉じるときに尋ねる画面の語（ADR 0026 の決定 7）。

/// 閉じるときの確認の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CloseWord {
    /// 問い: 変えた所が保存されていない。
    Unsaved,
    /// 問い: ファイルが外から変わった（別名で保存できる）。
    ChangedOutside,
    /// 問い: 古い原本を読めない（編集を捨てて読み直すか）。
    UnreadableSource,
    /// ボタン: 保存して閉じる。
    Save,
    /// ボタン: 保存しないで閉じる。
    Discard,
    /// ボタン: やめる。
    Cancel,
    /// ボタン: 別名で保存（ファイルが外から変わったとき）。
    SaveAs,
    /// ボタン: 捨てて読み直す（ファイルが外から変わったとき）。
    Reload,
}

impl CloseWord {
    /// 全部の語。
    pub const ALL: [Self; 8] = [
        Self::Unsaved,
        Self::ChangedOutside,
        Self::UnreadableSource,
        Self::Save,
        Self::Discard,
        Self::Cancel,
        Self::SaveAs,
        Self::Reload,
    ];
}
