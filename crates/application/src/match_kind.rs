//! キー照合の分類。原本行を自動的に統合しない（DIFF-01）。

/// 一つのキーの全候補は同じ分類になる。欠損は個別の行として扱う。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchKind {
    /// 比較対象が同じ、または存在だけを調べて両側に一つずつある。
    Equal,
    /// 一意の対応があり、比較列に違いがある。
    Changed,
    /// 左だけに一つある。
    LeftOnly,
    /// 右だけに一つある。
    RightOnly,
    /// 少なくとも一方に複数ある。
    Duplicate,
    /// キーの一部が空か存在しない。
    Missing,
}

impl MatchKind {
    /// パレットと出力で共用する分類名。
    #[must_use]
    pub const fn label(self) -> nene_ledger_core::palette_export_word::PaletteExportWord {
        use nene_ledger_core::palette_export_word::PaletteExportWord as Label;
        match self {
            Self::Equal => Label::MatchEqual,
            Self::Changed => Label::MatchChanged,
            Self::LeftOnly => Label::MatchLeft,
            Self::RightOnly => Label::MatchRight,
            Self::Duplicate => Label::MatchDuplicate,
            Self::Missing => Label::MatchMissing,
        }
    }
}
