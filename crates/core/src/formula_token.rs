//! 式の字句（ADR 0046 の決定 2）。

use alloc::string::String;

/// 式の字句。全角の記号は、読む時点で半角と同じ字句になっている。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormulaToken {
    /// 数の字句（半角にした数字と小数点）と、後ろに `%` が付いていたか。
    Number(String, bool),
    /// `"…"` の中身（`""` は `"` に戻してある）。
    Text(String),
    /// `[…]` の中身（`]]` は `]` に戻してある）。
    Column(String),
    /// 関数の名前か `TRUE` / `FALSE`（大文字にしてある）。
    Name(String),
    /// `(`。
    Open,
    /// `)`。
    Close,
    /// `,`。
    Comma,
    /// `+`。
    Plus,
    /// `-`。
    Minus,
    /// `*`。
    Star,
    /// `/`。
    Slash,
    /// `&`。
    Ampersand,
    /// `=`。
    Equal,
    /// `<>`。
    NotEqual,
    /// `<`。
    Less,
    /// `>`。
    Greater,
    /// `<=`。
    LessOrEqual,
    /// `>=`。
    GreaterOrEqual,
    /// `^`（読むが、使えない）。
    Caret,
    /// 数の字句に続かない `%`（読むが、使えない）。
    Percent,
}
