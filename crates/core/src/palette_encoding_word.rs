//! パレットの語：文字コードの問題の一覧の文（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 文字コードの問題の一覧の文。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteEncodingWord {
    /// `保存する編集セル`。
    ScopeSave,
    /// `書き出す表全体`。
    ScopeExport,
    /// `検査しています · {0} セルを確認 · Esc でやめる`（{0} は確かめたセルの数）。
    Counting,
    /// `文字コードの問題は見つかりませんでした`。
    NoIssues,
    /// `{0}〜{1} / {2} セル · 書けない {3} · 字が変わる {4}`（{0}・{1} は見せている範囲・{2} は全部の数・{3} は書けない字の数・{4} は字が変わる数）。
    PageSummary,
    /// `{0} 行 · {1} 列 · 書けない「{2}」U+{3}`（{0} は行・{1} は列・{2} は字・{3} は符号位置）。
    IssueUnrepresentable,
    /// `{0} 行 · {1} 列 · 字が変わる「{2}」U+{3}`（{0} は行・{1} は列・{2} は字・{3} は符号位置）。
    IssueRoundtrip,
    /// `最初の 100 件へ`。
    FirstPage,
    /// `前の 100 件へ`。
    PreviousPage,
    /// `次の 100 件へ`。
    NextPage,
    /// `最後の 100 件へ`。
    LastPage,
    /// `{0}の保存を続けますか（↑ ↓ で選ぶ・Enter 確定）`（{0} は文字コードの名前）。
    ContinueSave,
    /// `{0}の書き出しを続けますか（↑ ↓ で選ぶ・Enter 確定）`（{0} は文字コードの名前）。
    ContinueExport,
    /// `{0} · 見出し {1} 行・{2} 列`（{0} は検査の範囲の名前・{1} は行・{2} は列）。
    InHeader,
    /// `{0} · 表 {1} 行・{2} 列`（{0} は検査の範囲の名前・{1} は行・{2} は列）。
    InTable,
    /// 表示中の行に含まれない問題の位置。引数は `InTable` と同じ。
    HiddenRow,
}

impl PaletteEncodingWord {
    /// 全部の語。
    pub const ALL: [Self; 16] = [
        Self::ScopeSave,
        Self::ScopeExport,
        Self::Counting,
        Self::NoIssues,
        Self::PageSummary,
        Self::IssueUnrepresentable,
        Self::IssueRoundtrip,
        Self::FirstPage,
        Self::PreviousPage,
        Self::NextPage,
        Self::LastPage,
        Self::ContinueSave,
        Self::ContinueExport,
        Self::InHeader,
        Self::InTable,
        Self::HiddenRow,
    ];
}
