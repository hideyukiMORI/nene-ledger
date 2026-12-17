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
    /// `{0} の計算の規則: {1}`（列の名前・規則の語）。規則のある列だけに出す（ADR 0055 の決定 1）。
    Rule,
    /// `正常`（規則のある列の区分の名前）。
    OkClass,
    /// `要確認`（規則のある列の区分の名前）。
    ReviewClass,
    /// `{0} {1}（使った {2} 件・うちゼロ {3}・除外: 空欄 {4}・測定不能 {5}・数と読めない {6}）`（区分・合計・件数）。
    Ruled,
    /// `{0} {1}（使った {2} 件・うちゼロ {3}・うち空欄を 0 とみなした {4}・除外: 測定不能 {5}・数と読めない {6}）`。
    RuledZeroed,
    /// 丸めの 3 つの語のどれかが欠けたか、読めない。
    Round,
    /// `{0} は 1 つの sum の節に 1 度だけ書けます`（2 度書いた語）。
    Repeated,
    /// 換算の率か、`rate`・`to`・`by` の組が読めない。
    Rate,
    /// 同じ単位を 2 度書いた（`to` の単位を `rate` に書いたときも）。
    RepeatedUnit,
    /// 名前（単位・測定不能の語）に `;` か制御文字がある、空、引用符が閉じていない。
    Name,
    /// `列 {0} の規則の無い集計を 2 度書いています。1 度だけ書きます`（列の番号・実行の記録の項目が重なる・#1491）。
    SameSum,
}

impl PaletteSumWord {
    /// 全部の語。
    pub const ALL: [Self; 24] = [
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
        Self::Rule,
        Self::OkClass,
        Self::ReviewClass,
        Self::Ruled,
        Self::RuledZeroed,
        Self::Round,
        Self::Repeated,
        Self::Rate,
        Self::RepeatedUnit,
        Self::Name,
        Self::SameSum,
    ];
}
