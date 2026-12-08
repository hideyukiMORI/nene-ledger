//! 文言の表: 繁體中文（ADR 0011 の決定 2）。

use crate::close_word::CloseWord;
use crate::split_kind::SplitKind;
use crate::word::Word;
use crate::wording_zh_hant_commands;
use crate::wording_zh_hant_failure;
use crate::wording_zh_hant_notice;
use crate::wording_zh_hant_palette;
use crate::wording_zh_hant_status;
use crate::wording_zh_hant_table;

/// 語 `word` の繁體中文の文字列。
pub(crate) const fn text(word: Word) -> &'static str {
    match word {
        Word::FollowSystem => "依系統設定",
        Word::TryHint => "Enter 確定 · Esc 返回",
        Word::DisplayLanguage => "顯示語言",
        Word::Close(CloseWord::Unsaved) => "變更尚未儲存。關閉前要儲存嗎？",
        Word::Close(CloseWord::ChangedOutside) => {
            "檔案已被其他程式變更。要將編輯後的表格另存新檔嗎？"
        }
        Word::Close(CloseWord::UnreadableSource) => "無法讀取原始檔案。要捨棄編輯並重新載入嗎？",
        Word::Close(CloseWord::Save) => "儲存並關閉 (S)",
        Word::Close(CloseWord::Discard) => "不儲存直接關閉 (D)",
        Word::Close(CloseWord::Cancel) => "取消 (Esc)",
        Word::Close(CloseWord::SaveAs) => "另存新檔 (S)",
        Word::Close(CloseWord::Reload) => "捨棄並重新載入 (D)",
        Word::Split(SplitKind::Literal) => "依字面",
        Word::Split(SplitKind::Pattern) => "規則運算式",
        Word::Split(SplitKind::Widths) => "固定寬度",
        Word::Command(word) => wording_zh_hant_commands::text(word),
        Word::Status(word) => wording_zh_hant_status::text(word),
        Word::Notice(word) => wording_zh_hant_notice::text(word),
        Word::Table(word) => wording_zh_hant_table::text(word),
        Word::Palette(word) => wording_zh_hant_palette::text(word),
        Word::Failure(word) => wording_zh_hant_failure::text(word),
        Word::Desktop(word) => wording_zh_hant_failure::desktop(word),
    }
}
