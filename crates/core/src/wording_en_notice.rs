//! 文言の表: Englishの知らせ（操作の結果・状態の行の右側）（ADR 0011 の決定 2）。

use crate::notice_word::NoticeWord;

/// 語 `word` のEnglishの型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => {
            "Could not save the settings (they apply to this session only)"
        }
    }
}
