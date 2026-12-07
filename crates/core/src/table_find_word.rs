//! 表の語のうち、検索（範囲の名札・結果の知らせ・絞り込む条件）（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 検索（範囲の名札・結果の知らせ・絞り込む条件）の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableFindWord {
    /// 範囲の名札: 列だけ（{0}）。
    ScopeColumns,
    /// 範囲の名札: 1 行（{0}）と列（{1}）。
    ScopeRow,
    /// 範囲の名札: 行（{0} から {1}）と列（{2}）。
    ScopeRows,
    /// 続いた列（{0} から {1}・{2} は列の数）。
    ColumnSpan,
    /// 見つからなかった。
    NotFound,
    /// 端から続けて見つけた。
    Wrapped,
    /// 探すのをやめた。
    Stopped,
    /// 読めずにやめた。
    Failed,
    /// 続けて探すものが無い。
    NothingToRepeat,
    /// 正規表現が読めない。
    BrokenPattern,
    /// 見出しの行（{0}）に問題がある。
    HeaderProblem,
    /// 未保存なので検査は保存の後。
    EditedStructure,
    /// 当たる行が無かった。
    NoRagged,
    /// 見出しの列の数が分からない。
    NoShape,
    /// 閉じていない引用符は無い。
    NoUnclosedQuote,
    /// 絞り込む条件: 大文字と小文字を区別。
    OptionCase,
    /// 絞り込む条件: セルの全体。
    OptionWholeCell,
    /// 絞り込む条件: 正規表現。
    OptionRegex,
    /// 絞り込む条件: 全角と半角を区別。
    OptionWidth,
    /// 知らせ（{0}）に、オンの条件（{1}）を添える。
    OptionsOn,
    /// 探している。
    Finding,
    /// 探している（{0} は百分率）。
    FindingPercent,
}

impl TableFindWord {
    /// 全部の語。
    pub const ALL: [Self; 22] = [
        Self::ScopeColumns,
        Self::ScopeRow,
        Self::ScopeRows,
        Self::ColumnSpan,
        Self::NotFound,
        Self::Wrapped,
        Self::Stopped,
        Self::Failed,
        Self::NothingToRepeat,
        Self::BrokenPattern,
        Self::HeaderProblem,
        Self::EditedStructure,
        Self::NoRagged,
        Self::NoShape,
        Self::NoUnclosedQuote,
        Self::OptionCase,
        Self::OptionWholeCell,
        Self::OptionRegex,
        Self::OptionWidth,
        Self::OptionsOn,
        Self::Finding,
        Self::FindingPercent,
    ];
}
