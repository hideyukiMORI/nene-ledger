//! パレットの語：候補の行の名前・右の字・候補の呼び名（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 候補の行の名前・右の字・候補の呼び名。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteRowWord {
    /// `操作`（候補の呼び名）。
    Command,
    /// `キー`（候補の呼び名）。
    Key,
    /// `行`（候補の呼び名）。
    Line,
    /// `種類`（候補の呼び名）。
    Kind,
    /// `問題`（候補の呼び名）。
    Problem,
    /// `言語`（候補の呼び名）。
    Language,
    /// `候補`（候補の呼び名）。
    Candidate,
    /// `ライト`。
    Light,
    /// `ダーク`。
    Dark,
    /// `今の配色 · {0}`（{0} は明暗）。
    CurrentTheme,
    /// `{0} 件`（{0} は件数）。
    Count,
    /// `やめて問題の一覧を開く`。
    InspectEncoding,
    /// `Enter で移動`。
    EnterToGo,
    /// `{0}% · {1} 列`（{0} は点数の百分率・{1} は列の数）。
    Score,
    /// `字が変わる可能性を確認して保存する`。
    RoundtripSave,
    /// `保存をやめる`。
    RoundtripSaveStop,
    /// `字が変わる可能性を確認して書き出す`。
    RoundtripExport,
    /// `書き出しをやめる`。
    RoundtripExportStop,
    /// `戻る`（分類の段の最初の行・GitHub Issue #1448）。
    Back,
}

impl PaletteRowWord {
    /// 全部の語。
    pub const ALL: [Self; 19] = [
        Self::Command,
        Self::Key,
        Self::Line,
        Self::Kind,
        Self::Problem,
        Self::Language,
        Self::Candidate,
        Self::Light,
        Self::Dark,
        Self::CurrentTheme,
        Self::Count,
        Self::InspectEncoding,
        Self::EnterToGo,
        Self::Score,
        Self::RoundtripSave,
        Self::RoundtripSaveStop,
        Self::RoundtripExport,
        Self::RoundtripExportStop,
        Self::Back,
    ];
}
