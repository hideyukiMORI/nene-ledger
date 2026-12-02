//! 検索の知らせ（ADR 0030 の決定 1）。

/// 検索の知らせ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindNotice {
    /// 表の終わり（前へ探すときは頭）まで行って、反対の端から続けて見つけた。
    Wrapped,
    /// 見つからなかった（表を一周した）。
    NotFound,
    /// 探すのをやめた（Esc）。
    Stopped,
    /// 原本を読めなかった。
    Failed,
    /// F3 で続けて探すものが無い（まだ探していない）。
    NothingToRepeat,
    /// 正規表現の式が読めないので探さない（ADR 0031）。
    BrokenPattern,
    /// 列の数が見出しと違う行が無かった（表を一周した・GitHub Issue #338）。
    NoRagged,
    /// 未保存の変更があるため原本の構造検査を使えない。
    EditedStructure,
    /// 固定表示された見出し内の問題。0 始まりのレコード番号。
    HeaderProblem(u64),
    /// 見出しが無いか列を足し消ししているので、列の数を比べられない（GitHub Issue #338）。
    NoShape,
    /// 閉じていない引用符は見つかっていない（そこへ飛ぶ操作・索引を作っている途中も、まだ分からないのでこれ・GitHub
    /// Issue #519）。
    NoUnclosedQuote,
}
