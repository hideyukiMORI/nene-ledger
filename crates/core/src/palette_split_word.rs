//! パレットの語：検査の結果を 2 つのファイルに書き出す段の文（ADR 0053・ADR 0011 の決定 2）。`{0}`・`{1}` は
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
}

impl PaletteSplitWord {
    /// 全部の語。
    pub const ALL: [Self; 16] = [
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
    ];
}
