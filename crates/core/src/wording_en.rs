//! 文言の表: English（ADR 0011 の決定 2）。

use crate::close_word::CloseWord;
use crate::split_kind::SplitKind;
use crate::word::Word;
use crate::wording_en_commands;
use crate::wording_en_failure;
use crate::wording_en_notice;
use crate::wording_en_palette;
use crate::wording_en_status;
use crate::wording_en_table;

/// 語 `word` のEnglishの文字列。
pub(crate) const fn text(word: Word) -> &'static str {
    match word {
        Word::FollowSystem => "Use system setting",
        Word::TryHint => "Enter to apply · Esc to go back",
        Word::DisplayLanguage => "Display language",
        Word::Close(CloseWord::Unsaved) => "You have unsaved changes. Save before closing?",
        Word::Close(CloseWord::ChangedOutside) => {
            "Another app changed the file. Save your edited table under a new name?"
        }
        Word::Close(CloseWord::UnreadableSource) => {
            "The original file can no longer be read. Discard your edits and reload?"
        }
        Word::Close(CloseWord::Save) => "Save and close (S)",
        Word::Close(CloseWord::Discard) => "Close without saving (D)",
        Word::Close(CloseWord::Cancel) => "Cancel (Esc)",
        Word::Close(CloseWord::SaveAs) => "Save as… (S)",
        Word::Close(CloseWord::Reload) => "Discard and reload (D)",
        Word::Split(SplitKind::Literal) => "Literal text",
        Word::Split(SplitKind::Pattern) => "Regular expression",
        Word::Split(SplitKind::Widths) => "Fixed width",
        Word::Command(word) => wording_en_commands::text(word),
        Word::Status(word) => wording_en_status::text(word),
        Word::Notice(word) => wording_en_notice::text(word),
        Word::Table(word) => wording_en_table::text(word),
        Word::Palette(word) => wording_en_palette::text(word),
        Word::Failure(word) => wording_en_failure::text(word),
        Word::Desktop(word) => wording_en_failure::desktop(word),
    }
}
