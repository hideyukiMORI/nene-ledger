//! 操作の名前の語：ヘルプ（FR-034・ADR 0011 の決定 2）。

/// 「ヘルプ」の区分の操作の名前。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HelpCommandWord {
    /// 「キーの一覧を見る…」。
    ShowKeys,
    /// Vim の操作ガイドと練習。
    VimHelp,
    /// 「このアプリについて…」。
    ShowAbout,
}

impl HelpCommandWord {
    /// 全部の語。
    pub const ALL: [Self; 3] = [Self::ShowKeys, Self::VimHelp, Self::ShowAbout];
}
