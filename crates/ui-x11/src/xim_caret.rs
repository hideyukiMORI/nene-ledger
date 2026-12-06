//! XIM サーバが求める、確定前の文字列のカーソルの動き（ADR 0026・GitHub Issue #749）。

/// カーソルの動き。閉じた集合。行や語の動きは、1 行の欄では意味が決まらないので「動かさない」に寄せる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum XimCaret {
    /// 1 字先へ。
    Forward,
    /// 1 字前へ。
    Backward,
    /// 頭へ。
    Start,
    /// 末尾へ。
    End,
    /// 指した字の位置へ（負の数は頭）。
    Absolute(i32),
    /// 動かさない。
    Keep,
}

impl XimCaret {
    /// 伝言の向きの番号 `direction` と位置 `position` から（`XIMCaretDirection`）。
    pub(crate) const fn of(direction: u32, position: i32) -> Self {
        match direction {
            0 => Self::Forward,
            1 => Self::Backward,
            8 => Self::Start,
            9 => Self::End,
            10 => Self::Absolute(position),
            _ => Self::Keep,
        }
    }
}
