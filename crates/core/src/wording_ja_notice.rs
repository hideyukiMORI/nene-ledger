//! 文言の表: 日本語の知らせ（操作の結果・状態の行の右側）（ADR 0011 の決定 2）。

use crate::notice_word::NoticeWord;

/// 語 `word` の日本語の型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => "設定を保存できませんでした（この起動の間だけ有効）",
    }
}
