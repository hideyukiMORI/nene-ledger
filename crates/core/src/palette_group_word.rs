//! パレットの語：複数の列でまとめて集計する段（`:group`・ADR 0055 の決定 2・ADR 0011 の決定 2）の文。`{0}`・`{1}`… は
//! `wording::fill` が引数で埋める穴。

/// グループ集計の段の文（範囲・組の行・集計・書き出し・断る理由）。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteGroupWord {
    /// 書き方（`{0}` は列の数）。
    Syntax,
    /// 無い列（`{0}` 列目・`{1}` は列の数）。
    NoColumn,
    /// `範囲: {0}・対象 {1} 行／全体 {2} 行・{3} 組`。
    Scope,
    /// 範囲が全行。
    ScopeAll,
    /// 範囲が表示中の行（絞り込み中）。
    ScopeShown,
    /// 書き出しの行（`{0}` は書き出す先の名前）。
    Export,
    /// 書き出しの確認（`{0}` 名前・`{1}` 組の数・`{2}` 行の数）。
    Confirm,
    /// 書き出す先が既にある（`{0}`）。
    Exists,
    /// 書いた（`{0}` 名前・`{1}` 行の数）。
    Written,
    /// 書けなかった（`{0}`）。
    Failed,
    /// 組の行（`{0}` 組の値・`{1}` 行の数）。
    Entry,
    /// 空のセルの組。
    Blank,
    /// セルが無い組。
    Missing,
    /// 日付と読めない値の組。
    Unreadable,
    /// 集計の行の本体（合計・平均・使った件数・ゼロ・空欄・測定不能・数と読めない）。
    Sum,
    /// `blank zero` の集計の行の本体（空欄の代わりに 0 とみなした件数）。
    SumZeroed,
    /// 平均が無い（使った件数が 0）。
    NoAverage,
    /// 組が多すぎる。
    TooManyGroups,
    /// 1 つの組で単位が多すぎる（`{0}` は列の名前）。
    TooManyUnits,
    /// 明細を出している間に表が変わった。
    Stale,
    /// 対象の行が無い。
    NoRows,
}

impl PaletteGroupWord {
    /// 全部の語。
    pub const ALL: [Self; 21] = [
        Self::Syntax,
        Self::NoColumn,
        Self::Scope,
        Self::ScopeAll,
        Self::ScopeShown,
        Self::Export,
        Self::Confirm,
        Self::Exists,
        Self::Written,
        Self::Failed,
        Self::Entry,
        Self::Blank,
        Self::Missing,
        Self::Unreadable,
        Self::Sum,
        Self::SumZeroed,
        Self::NoAverage,
        Self::TooManyGroups,
        Self::TooManyUnits,
        Self::Stale,
        Self::NoRows,
    ];
}
