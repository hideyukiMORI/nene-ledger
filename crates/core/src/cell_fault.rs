//! 利用者が指定した列の規則に合わない理由（FR-027）。

/// 値を変えずに見つけた、最初に直す箇所。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellFault {
    /// 必須の列までセルが無い。
    Missing,
    /// 必須のセルが空文字。
    Blank,
    /// 先頭または末尾に空白がある。
    OuterSpace,
    /// 半角数字以外を含む。
    NotDigits,
    /// 指定した文字数（半角数字の桁数）に合わない。
    Digits(usize),
    /// 文字数の上限を超える。
    Characters(usize),
    /// 全角を2と数える長さの上限を超える。
    Width(usize),
    /// 半角カタカナを含む。
    HalfKana,
    /// 絵文字表示の文字または列を含む。
    Emoji,
    /// JIS X 0201 の図形文字と空白に含まれない先頭の字。
    OutsideJis0201(char),
    /// CP932 で書けない先頭の字。
    OutsideCp932(char),
    /// 正規表現に一致しない。
    Pattern,
    /// 数値として読めない。
    UnreadableNumber,
    /// 日付として読めない。
    UnreadableDate,
    /// 選択肢にない値。
    NotListed,
    /// 同じ列に同じ値が複数ある。
    Duplicate,
}
