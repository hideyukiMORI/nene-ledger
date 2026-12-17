//! グループ集計で組の値を作る見方（ADR 0055 の決定 2）。

/// 組の値の取り方。閉じた集合。文字列はそのまま、日付の 3 つは日付の比較と同じ読み方（[`crate::date_reading::read_date`]
/// の年が頭の形）で読んで、年・年月・年月日に丸める。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GroupPart {
    /// セルの文字列そのもの（前後の空白も先頭のゼロも変えない）。
    Text,
    /// 日付の年（`2026`）。
    Year,
    /// 日付の年と月（`2026-01`）。
    Month,
    /// 日付の年月日（`2026-01-05`・時刻は捨てる）。
    Day,
}

impl GroupPart {
    /// 命令に書く語（`year`・`month`・`day`）から読む。文字列の見方には語が無い。
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "year" => Some(Self::Year),
            "month" => Some(Self::Month),
            "day" => Some(Self::Day),
            _ => None,
        }
    }

    /// 命令に書く語。文字列の見方は空。
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Text => "",
            Self::Year => "year",
            Self::Month => "month",
            Self::Day => "day",
        }
    }
}
