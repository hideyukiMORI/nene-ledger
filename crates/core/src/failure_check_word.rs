//! 文字コードの問題の一覧の検査ができなかった理由の文（一覧の段に出す）。（ADR 0011 の決定 2）。

/// 文字コードの問題の一覧の検査ができなかった理由の文（一覧の段に出す）。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FailureCheckWord {
    /// 検査要求の番号が上限に達した。
    NumberExhausted,
    /// 検査を中止した。
    Cancelled,
    /// 検査の間に原本が変わった。
    SourceChanged,
    /// 検査の仕事を始められなかった。`{0}` は開発者向けの中身。
    NotStarted,
    /// 検査を完了できなかった。
    Incomplete,
    /// 原本を読み取れなかった（一覧を開き直す）。
    SourceUnreadableReopen,
    /// 原本の行が読み取りの上限を超えた。`{0}` は行の番号。
    RowTooLong,
    /// 原本を読み取れなかった（読み直す）。
    SourceUnreadableReload,
    /// 表の値を検査できなかった。
    ValuesFailed,
    /// 検査の間に表が変わった。
    TableChanged,
    /// 行を読めなかった。`{0}` は開発者向けの中身。
    RowUnreadable,
}

impl FailureCheckWord {
    /// 全部の語。
    pub const ALL: [Self; 11] = [
        Self::NumberExhausted,
        Self::Cancelled,
        Self::SourceChanged,
        Self::NotStarted,
        Self::Incomplete,
        Self::SourceUnreadableReopen,
        Self::RowTooLong,
        Self::SourceUnreadableReload,
        Self::ValuesFailed,
        Self::TableChanged,
        Self::RowUnreadable,
    ];
}
