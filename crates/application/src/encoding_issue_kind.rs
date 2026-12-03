//! 文字コードの問題。セルごとに表せない文字を優先する（SAVE-04・JP-02/03）。

/// 最初に見つかった問題文字。値の自動置換はしない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingIssueKind {
    /// 選んだ文字コードで表せない文字。
    Unrepresentable(char),
    /// 読み戻す環境によって別の文字になりうる文字。
    Roundtrip(char),
}
