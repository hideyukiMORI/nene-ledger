//! パレットの語：探す段と置換の段の文（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 探す段と置換の段の文。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteFindWord {
    /// `大小を区別`。
    MatchCase,
    /// `セル全体`。
    WholeCell,
    /// `正規表現`。
    Regex,
    /// `全角半角を区別`。
    MatchWidth,
    /// `ひら/カタを区別`。
    MatchKana,
    /// `探す`。
    FindLabel,
    /// `置き換え後`。
    ReplaceLabel,
    /// `探す文字`。
    FindText,
    /// `置き換える文字（空なら当たった所を消す）`。
    ReplaceText,
    /// `読めない正規表現`。
    BrokenRegex,
    /// `{0} · Enter 置き換えて次へ · Alt+A 全部`（{0} は探す範囲の名札）。
    ReplaceScoped,
    /// `Enter 置き換えて次へ · Alt+A 全部 · Tab 欄を替える`。
    ReplaceKeys,
}

impl PaletteFindWord {
    /// 全部の語。
    pub const ALL: [Self; 12] = [
        Self::MatchCase,
        Self::WholeCell,
        Self::Regex,
        Self::MatchWidth,
        Self::MatchKana,
        Self::FindLabel,
        Self::ReplaceLabel,
        Self::FindText,
        Self::ReplaceText,
        Self::BrokenRegex,
        Self::ReplaceScoped,
        Self::ReplaceKeys,
    ];
}
