//! 入力欄からOSへ渡す文字列と、成功を待つ切り取り。

use alloc::string::String;

use crate::clipboard_text::ClipboardText;

/// コピー用の文字列と、OS成功後だけ削除する欄の選択。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FieldClipboard {
    text: Option<ClipboardText>,
    cutting: bool,
}

impl FieldClipboard {
    /// コピー要求が無い状態。
    pub(crate) const fn empty() -> Self {
        Self {
            text: None,
            cutting: false,
        }
    }

    /// 選択文字列をCRLFで渡す準備をする。`cutting`なら成功まで削除を待つ。
    pub(crate) fn prepare(&mut self, selected: Option<String>, cutting: bool) {
        self.cutting = cutting && selected.is_some();
        self.text = selected.map(|text| ClipboardText::new(text.replace('\n', "\r\n")));
    }

    /// OSへ渡す文字列があるか。
    pub(crate) const fn has_text(&self) -> bool {
        self.text.is_some()
    }

    /// OSへ渡す文字列を一度取り出す。
    pub(crate) fn take(&mut self) -> Option<ClipboardText> {
        self.text.take()
    }

    /// OSの結果を一度だけ受け、欄の選択を削除してよいかを返す。
    pub(crate) fn written(&mut self, succeeded: bool) -> bool {
        let cutting = core::mem::replace(&mut self.cutting, false);
        cutting && succeeded
    }
}
