//! クリップボードに置く文字列。

use alloc::string::String;

/// クリップボードの文字列（表はTSV・CRLF）と任意のHTML。UIは形式を載せて渡すだけ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardText {
    text: String,
    html: Option<String>,
}

impl ClipboardText {
    /// 文字列から作る。
    #[must_use]
    pub fn new(text: String) -> Self {
        Self { text, html: None }
    }

    /// 同じ表から作ったTSVとHTML。
    #[must_use]
    pub(crate) fn table(text: String, html: String) -> Self {
        Self {
            text,
            html: Some(html),
        }
    }

    /// 表のHTML。欄のコピーでは無し。
    #[must_use]
    pub fn html(&self) -> Option<&str> {
        self.html.as_deref()
    }

    /// 中身。
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}
