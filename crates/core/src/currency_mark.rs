//! セルの値に書かれた通貨の印（集計で単位を分ける・ADR 0053 の追記 3）。

/// 数の値に書かれた通貨の印。印なしを円とみなさない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CurrencyMark {
    /// 印が無い。
    Unmarked,
    /// `¥`・`￥`・終わりの `円`。
    Yen,
    /// `$`。
    Dollar,
}

impl CurrencyMark {
    /// 画面に添える印（印なしは空）。
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Unmarked => "",
            Self::Yen => "¥",
            Self::Dollar => "$",
        }
    }

    /// 実行の記録（ADR 0054）に書く、印の固定の名前（画面の言語で変えない）。
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Unmarked => "none",
            Self::Yen => "yen",
            Self::Dollar => "dollar",
        }
    }
}
