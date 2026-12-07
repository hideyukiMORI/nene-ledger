//! 文言の表: 한국어の知らせ（操作の結果・状態の行の右側）（ADR 0011 の決定 2）。

use crate::notice_word::NoticeWord;

/// 語 `word` の한국어の型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => "설정을 저장하지 못했습니다 (이번 실행 동안만 적용됩니다)",
    }
}
