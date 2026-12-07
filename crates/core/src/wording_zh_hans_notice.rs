//! 文言の表: 简体中文の知らせ（操作の結果・状態の行の右側）（ADR 0011 の決定 2）。

use crate::notice_word::NoticeWord;

/// 語 `word` の简体中文の型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => "无法保存设置（仅在本次运行中有效）",
    }
}
