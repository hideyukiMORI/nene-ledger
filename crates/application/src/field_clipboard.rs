//! 入力欄からOSへ渡す文字列と、成功を待つ切り取り。

use alloc::string::String;

use crate::clipboard_text::ClipboardText;
use nene_ledger_core::cell_writing::normalized_line_breaks;
use nene_ledger_core::line_ending::LineEnding;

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
        self.text = selected
            .map(|text| ClipboardText::new(normalized_line_breaks(&text, LineEnding::CrLf)));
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

#[cfg(test)]
mod tests {
    use super::FieldClipboard;
    use alloc::string::String;

    /// 原値のCRLFをコピーしても余計なCRを増やさない。
    #[test]
    fn existing_crlf_is_one_line_break_in_field_clipboard() {
        let mut clipboard = FieldClipboard::empty();
        clipboard.prepare(Some(String::from("a\r\nb")), false);
        assert_eq!(clipboard.take().unwrap().as_str(), "a\r\nb");
    }

    /// 混在・連続改行を揃え、タブや制御文字をコピー時に捨てない。
    #[test]
    fn field_clipboard_normalizes_breaks_without_dropping_other_characters() {
        let mut clipboard = FieldClipboard::empty();
        for (source, expected) in [
            ("a\rb\nc\r\nd", "a\r\nb\r\nc\r\nd"),
            ("\r\r\n\n", "\r\n\r\n\r\n"),
            ("\t\0\u{1}漢😀", "\t\0\u{1}漢😀"),
            ("", ""),
        ] {
            clipboard.prepare(Some(String::from(source)), false);
            assert_eq!(clipboard.take().unwrap().as_str(), expected);
        }
    }
}
