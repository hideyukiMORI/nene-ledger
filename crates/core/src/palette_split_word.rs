//! パレットの語：検査の結果を 2 つのファイルに書き出す段の文（ADR 0053・実行の記録は ADR 0054・ADR 0011 の決定 2）。`{0}`・`{1}` は
//! `wording::fill` が引数で埋める穴。

/// 検査の結果を 2 つのファイルに書き出す段の文。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteSplitWord {
    /// `元のファイルと同じフォルダに2つ書き出す   Enter 書く / Esc やめる`。
    Confirm,
    /// `全体 {0} 行 = 対象外 {1} + 正常 {2} + 要確認 {3}`。
    Counts,
    /// `正常な行 → {0}`（{0} は書き出す先）。
    OkFile,
    /// `要確認の行 → {0}`（{0} は書き出す先）。
    ReviewFile,
    /// `2つのファイルを書き出しました`。
    Done,
    /// `先に検査を実行してください（:check …）`。
    NoCheck,
    /// `ファイルに保存していない表は書き出せません。先に名前を付けて保存してください`。
    NoFile,
    /// `{0} が既にあります。何も書いていません`。
    Exists,
    /// `保存先の空きが足りません。何も書いていません`。
    NoSpace,
    /// `やめました。何も書いていません`。
    Cancelled,
    /// `原本が外で変わりました。何も書いていません`。
    Changed,
    /// `書けませんでした。何も書いていません`。
    Unwritable,
    /// `元の文字コードで表せない値があります。何も書いていません`。
    Unrepresentable,
    /// `未完了: {0} はできましたが、{1} はできていません`。
    Incomplete,
    /// `件数が変わりました。何も書いていません。新しい件数を確かめて Enter で書きます`。
    Recounted,
    /// `{0} 行目に文字コードで読めないバイトがあるため、何も書いていません`。
    Undecodable,
    /// `元のファイルと同じフォルダに3つ書き出す   Enter 書く / Esc やめる`（実行の記録を付けるとき・ADR 0054）。
    ConfirmRecord,
    /// `実行の記録 → {0}`（{0} は記録のファイルの名前）。
    RecordFile,
    /// `記録する条件: {0}`（{0} は記録にそのまま書く検査の条件の文）。
    RecordConditions,
    /// `記録する手順: {0}`（{0} は当てた手順のファイルの名前・ADR 0054 の追記 #1410）。
    RecordRecipe,
    /// `記録する式: 「{0}」= {1}`（式の列の名前と式）。
    RecordFormula,
    /// `元のファイルの SHA-256 は保存した中身のもので、保存していない編集を含みません`。
    RecordUnsaved,
    /// `3つのファイルを書き出しました`。
    DoneRecord,
    /// `{0}、{1}`（未完了の知らせで、ファイルの名前を 2 つずつ並べる）。
    ListJoin,
}

impl PaletteSplitWord {
    /// 全部の語。
    pub const ALL: [Self; 24] = [
        Self::Confirm,
        Self::Counts,
        Self::OkFile,
        Self::ReviewFile,
        Self::Done,
        Self::NoCheck,
        Self::NoFile,
        Self::Exists,
        Self::NoSpace,
        Self::Cancelled,
        Self::Changed,
        Self::Unwritable,
        Self::Unrepresentable,
        Self::Incomplete,
        Self::Recounted,
        Self::Undecodable,
        Self::ConfirmRecord,
        Self::RecordFile,
        Self::RecordConditions,
        Self::RecordRecipe,
        Self::RecordFormula,
        Self::RecordUnsaved,
        Self::DoneRecord,
        Self::ListJoin,
    ];
}
