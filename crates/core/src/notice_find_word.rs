//! 知らせの語：探した結果の知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 探した結果の知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeFindWord {
    /// 見出しの行に問題がある（{0} は見出しの中の行）。
    HeaderProblemAt,
    /// 端まで探して、反対の端から続けて見つけた。
    Wrapped,
    /// 見つからなかった。
    NotFound,
    /// 探すのをやめた。
    Stopped,
    /// ファイルを読めなくて探すのをやめた。
    Failed,
    /// 続けて探すものが無い。
    NothingToRepeat,
    /// 正規表現の式が読めない。
    BrokenPattern,
    /// 未保存の変更があるので、保存の後に検査し直す。
    EditedStructure,
    /// 該当する行が無い。
    NoRagged,
    /// 見出しの列数が決まらないので、列の数を比べられない。
    NoShape,
    /// 閉じていない引用符は見つかっていない。
    NoUnclosedQuote,
}

impl NoticeFindWord {
    /// 全部の語。
    pub const ALL: [Self; 11] = [
        Self::HeaderProblemAt,
        Self::Wrapped,
        Self::NotFound,
        Self::Stopped,
        Self::Failed,
        Self::NothingToRepeat,
        Self::BrokenPattern,
        Self::EditedStructure,
        Self::NoRagged,
        Self::NoShape,
        Self::NoUnclosedQuote,
    ];
}
