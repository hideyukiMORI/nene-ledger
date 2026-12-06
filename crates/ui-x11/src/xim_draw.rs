//! XIM サーバが寄こす「確定前の文字列をこう書き換えよ」の中身（ADR 0026・GitHub Issue #749）。

/// 確定前の文字列の書き換え。`first` 字目から `length` 字を `text` で置き換え、カーソルを `caret` 字目に置く。
/// `text` が `None` なら、その範囲を消すだけ。文字列はまだ交渉した符号化のバイト列のまま。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct XimDraw {
    caret: i32,
    first: i32,
    length: i32,
    text: Option<Vec<u8>>,
}

impl XimDraw {
    /// 書き換えを作る。
    pub(crate) const fn new(caret: i32, first: i32, length: i32, text: Option<Vec<u8>>) -> Self {
        Self {
            caret,
            first,
            length,
            text,
        }
    }

    /// カーソルの位置（字）。
    pub(crate) const fn caret(&self) -> i32 {
        self.caret
    }

    /// 置き換える範囲の始まり（字）。
    pub(crate) const fn first(&self) -> i32 {
        self.first
    }

    /// 置き換える範囲の長さ（字）。
    pub(crate) const fn length(&self) -> i32 {
        self.length
    }

    /// 置き換える文字列（交渉した符号化のバイト列）。
    pub(crate) fn text(&self) -> Option<&[u8]> {
        self.text.as_deref()
    }
}
