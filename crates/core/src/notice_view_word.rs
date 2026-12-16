//! 知らせの語：表示と窓の知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 表示と窓の知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeViewWord {
    /// 文字の大きさ（{0} は百分率）。
    Zoom,
    /// カーソルの枠の動きを見せる（ADR 0045）。
    FocusMotionOn,
    /// カーソルの枠の動きを見せない。
    FocusMotionOff,
    /// 配色（{0} は名前・{1} は位置・{2} は全部の数）。
    Theme,
    /// 列の固定を外した。
    FrozenOff,
    /// 左の列を固定した（{0} は列の数）。
    Frozen,
    /// 新しい表の窓を開けなかった。
    NewWindowFailed,
    /// ファイルを選ぶ画面が無い。
    NoFileChooser,
    /// ファイルを窓に落として隣のペインで開く。
    DropInPane,
}

impl NoticeViewWord {
    /// 全部の語。
    pub const ALL: [Self; 9] = [
        Self::Zoom,
        Self::FocusMotionOn,
        Self::FocusMotionOff,
        Self::Theme,
        Self::FrozenOff,
        Self::Frozen,
        Self::NewWindowFailed,
        Self::NoFileChooser,
        Self::DropInPane,
    ];
}
