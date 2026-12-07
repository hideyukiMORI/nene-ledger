//! 文言の表: 繁體中文の知らせ（操作の結果・状態の行の右側）（ADR 0011 の決定 2）。

use crate::notice_word::NoticeWord;

/// 語 `word` の繁體中文の型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => "無法儲存設定（僅在本次執行中有效）",
    }
}
