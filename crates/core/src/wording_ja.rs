//! 文言の表: 日本語（ADR 0011 の決定 2）。

use crate::close_word::CloseWord;
use crate::split_kind::SplitKind;
use crate::word::Word;
use crate::wording_ja_commands;
use crate::wording_ja_failure;
use crate::wording_ja_notice;
use crate::wording_ja_palette;
use crate::wording_ja_status;
use crate::wording_ja_table;

/// 語 `word` の日本語の文字列。
pub(crate) const fn text(word: Word) -> &'static str {
    match word {
        Word::FollowSystem => "OS に従う",
        Word::TryHint => "Enter で決める · Esc で戻す",
        Word::DisplayLanguage => "表示言語",
        Word::Close(CloseWord::Unsaved) => "変えた所が保存されていません。閉じる前に保存しますか？",
        Word::Close(CloseWord::ChangedOutside) => {
            "ファイルが外で変わりました。編集した表を、名前を付けて保存しますか？"
        }
        Word::Close(CloseWord::UnreadableSource) => {
            "ファイルが外で変わり、開いたときの内容を読めなくなりました。編集を捨てて読み直しますか？"
        }
        Word::Close(CloseWord::Save) => "保存して閉じる (S)",
        Word::Close(CloseWord::Discard) => "保存しないで閉じる (D)",
        Word::Close(CloseWord::Cancel) => "やめる (Esc)",
        Word::Close(CloseWord::SaveAs) => "名前を付けて保存 (S)",
        Word::Close(CloseWord::Reload) => "捨てて読み直す (D)",
        Word::Split(SplitKind::Literal) => "文字どおり",
        Word::Split(SplitKind::Pattern) => "正規表現",
        Word::Split(SplitKind::Widths) => "固定幅",
        Word::Command(word) => wording_ja_commands::text(word),
        Word::Status(word) => wording_ja_status::text(word),
        Word::Notice(word) => wording_ja_notice::text(word),
        Word::Table(word) => wording_ja_table::text(word),
        Word::Palette(word) => wording_ja_palette::text(word),
        Word::Failure(word) => wording_ja_failure::text(word),
        Word::Desktop(word) => wording_ja_failure::desktop(word),
    }
}
