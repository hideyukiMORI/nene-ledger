//! パレットの語：検査の結果を 2 つのファイルに書き出すときの金額・数量の集計の文（ADR 0053 の追記・ADR 0011 の決定 2）。
//! `{0}`・`{1}`・`{2}` は `wording::fill` が引数で埋める穴。

/// 書き出しの段の集計の文。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteSumWord {
    /// `{0} [{1}]  {2}`（列の名前・単位・区分ごとの合計）。
    Line,
    /// `{0}  {1}`（単位の無い列の名前・区分ごとの合計）。
    LineBare,
    /// `{0} {1}`（単位の値・通貨の印）。
    UnitMarked,
    /// `単位なし`。
    NoUnit,
    /// `正常 {0}（{1} 件）`。
    Passed,
    /// `正常 {0}（{1} 件・除外 {2}）`。
    PassedExcluded,
    /// `要確認 {0}（{1} 件）`。
    Flagged,
    /// `要確認 {0}（{1} 件・除外 {2}）`。
    FlaggedExcluded,
    /// `{0} · {1}`（正常と要確認を 1 行に）。
    Both,
    /// `計算できない`（合計が桁あふれ）。
    Uncountable,
    /// `書き方: :check-split sum 4; sum 6 by 5; record（列は 1…{0}）`。
    Syntax,
    /// `{0} 列目はありません。列は 1…{1}（:check-split sum 4; sum 6 by 5; record）`。
    NoColumn,
    /// `{0} の単位が 20 種類を超えました。by の列を確かめてください。何も書いていません`。
    TooManyUnits,
}

impl PaletteSumWord {
    /// 全部の語。
    pub const ALL: [Self; 13] = [
        Self::Line,
        Self::LineBare,
        Self::UnitMarked,
        Self::NoUnit,
        Self::Passed,
        Self::PassedExcluded,
        Self::Flagged,
        Self::FlaggedExcluded,
        Self::Both,
        Self::Uncountable,
        Self::Syntax,
        Self::NoColumn,
        Self::TooManyUnits,
    ];
}
