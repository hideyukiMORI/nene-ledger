//! パレットの語：欄が空のときの案内（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 欄が空のときの案内。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteFieldWord {
    /// `したいことを打って探す（例: 保存・置換・文字化け）`。
    Commands,
    /// `行の番号（例: 1200、列も選ぶなら 1200,3）`。
    GoTo,
    /// `探す文字（Enter で次・Shift+Enter で前）`。
    Find,
    /// `保存先のファイルの場所と名前（例: /srv/data/表.csv）`。
    SavePath,
    /// `書き出す先のファイルの場所と名前（例: /srv/data/表-書き出し.csv）`。
    ExportPath,
    /// `保存を続けますか（↑ ↓ で選ぶ・Enter 確定）`。
    RoundtripSave,
    /// `書き出しを続けますか（↑ ↓ で選ぶ・Enter 確定）`。
    RoundtripExport,
    /// `書き出す形式を選ぶ（↑ ↓ で行 · ← → で値）`。
    Export,
    /// `キーか操作の名前で絞る（例: ctrl, shift, コピー）`。
    Keys,
    /// `このアプリについて（Esc で閉じる）`。
    About,
    /// `問題の一覧（Enter で最初の行へ）`。
    Problems,
    /// `文字コードの問題（Enter で移動・Esc でやめる）`。
    EncodingIssues,
    /// `配色の名前を英字で（例: solarized）`。
    Themes,
    /// `英字で絞る（例: tab, comma）。上から確からしい順`。
    Candidates,
}

impl PaletteFieldWord {
    /// 全部の語。
    pub const ALL: [Self; 14] = [
        Self::Commands,
        Self::GoTo,
        Self::Find,
        Self::SavePath,
        Self::ExportPath,
        Self::RoundtripSave,
        Self::RoundtripExport,
        Self::Export,
        Self::Keys,
        Self::About,
        Self::Problems,
        Self::EncodingIssues,
        Self::Themes,
        Self::Candidates,
    ];
}
