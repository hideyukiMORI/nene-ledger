//! 表の語のうち、引数なしの起動の入口（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 引数なしの起動の入口の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableStartWord {
    /// 問い。
    Heading,
    /// 新しい表を作る。
    NewTable,
    /// ファイルを開く。
    OpenFile,
    /// キーの案内。
    Keys,
    /// ファイルを選ぶ画面が無い環境での案内。
    ArgumentHint,
}

impl TableStartWord {
    /// 全部の語。
    pub const ALL: [Self; 5] = [
        Self::Heading,
        Self::NewTable,
        Self::OpenFile,
        Self::Keys,
        Self::ArgumentHint,
    ];
}
