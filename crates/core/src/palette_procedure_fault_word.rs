//! パレットの語：版付きの手順（レシピ）を読まない・当てない理由（ADR 0052・ADR 0011 の決定 2）。`{0}`・`{1}` は
//! `wording::fill` が引数で埋める穴。

/// 手順を断る理由。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteProcedureFaultWord {
    /// `{0} は手順のファイルではありません`（1 行目が識別の行でない）。
    NotProcedure,
    /// `{0} は手順の版 {1} で、このアプリでは読めません`。
    Version,
    /// `読めない行です: {0}`。
    Unknown,
    /// `列は見出しの名前で書きます。番号では書けません: {0}`。
    Number,
    /// `見出し「{0}」の列がありません`。
    Missing,
    /// `見出し「{0}」の列が 2 つ以上あります`。
    Ambiguous,
    /// この種類の段階は 1 つしか書けない。
    Repeated,
    /// `式の列の名前「{0}」は既にある見出しと同じです`。
    NameTaken,
    /// `式を読めません: {0}`。
    Formula,
    /// 見出しの行が 1 行の表にだけ当てられる。
    NoHeader,
    /// 照合する隣の表が開いていない。
    NoOther,
    /// 2 つのファイルへの書き出しには検査の段階が要る。
    NeedsChecks,
    /// 読み取り専用の表には式の列を足せない。
    ReadOnly,
    /// 表が準備中か編集中。
    Busy,
    /// `{0} に段階がありません`。
    Empty,
    /// 保存する手順が無い（検査・絞り込み・並べ替え・列の並べ方・式の列・照合・書き出しのどれもしていない）。
    NothingToSave,
    /// 手順のファイルの拡張子は `.nlrecipe`。
    Extension,
    /// `{0} は 1 MiB を超えるので読みません`。
    TooLarge,
    /// `{0} を読めませんでした`。
    Unreadable,
    /// `{0} は既にあります。置き換えません`。
    Exists,
    /// `{0} に書けませんでした`。
    Unwritable,
    /// `画面の {0} は手順に書けません。保存していません`。
    Unsupported,
    /// `式の列を足せません。{0}`（`{0}` は式の列の行の上限の知らせ・#1476）。
    FormulaRows,
    /// 行の条件の後に表示する行が 0 行で、列の並べ方を当てられない（#1480）。
    NoRowsLeft,
    /// `書き出す行の範囲 {0} には、手順に {0} の元になる段階が要ります`（`visible` は行の条件、`selection` は列の並べ方・#1485）。
    OutputScope,
}

impl PaletteProcedureFaultWord {
    /// 全部の語。
    pub const ALL: [Self; 25] = [
        Self::NotProcedure,
        Self::Version,
        Self::Unknown,
        Self::Number,
        Self::Missing,
        Self::Ambiguous,
        Self::Repeated,
        Self::NameTaken,
        Self::Formula,
        Self::NoHeader,
        Self::NoOther,
        Self::NeedsChecks,
        Self::ReadOnly,
        Self::Busy,
        Self::Empty,
        Self::NothingToSave,
        Self::Extension,
        Self::TooLarge,
        Self::Unreadable,
        Self::Exists,
        Self::Unwritable,
        Self::Unsupported,
        Self::FormulaRows,
        Self::NoRowsLeft,
        Self::OutputScope,
    ];
}
