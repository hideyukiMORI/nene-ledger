//! 文言の表: 简体中文（ADR 0011 の決定 2）。

use crate::close_word::CloseWord;
use crate::split_kind::SplitKind;
use crate::word::Word;
use crate::wording_zh_hans_commands;
use crate::wording_zh_hans_failure;
use crate::wording_zh_hans_notice;
use crate::wording_zh_hans_palette;
use crate::wording_zh_hans_status;
use crate::wording_zh_hans_table;

/// 語 `word` の简体中文の文字列。
pub(crate) const fn text(word: Word) -> &'static str {
    match word {
        Word::FollowSystem => "跟随系统",
        Word::TryHint => "Enter 确定 · Esc 还原",
        Word::DisplayLanguage => "显示语言",
        Word::Close(CloseWord::Unsaved) => "更改尚未保存。关闭前要保存吗？",
        Word::Close(CloseWord::ChangedOutside) => {
            "文件已被其他应用更改。要将编辑后的表格另存为新文件吗？"
        }
        Word::Close(CloseWord::UnreadableSource) => "无法读取原文件。要放弃编辑并重新读取吗？",
        Word::Close(CloseWord::Save) => "保存并关闭 (S)",
        Word::Close(CloseWord::Discard) => "不保存直接关闭 (D)",
        Word::Close(CloseWord::Cancel) => "取消 (Esc)",
        Word::Close(CloseWord::SaveAs) => "另存为 (S)",
        Word::Close(CloseWord::Reload) => "放弃并重新读取 (D)",
        Word::Split(SplitKind::Literal) => "按字面",
        Word::Split(SplitKind::Pattern) => "正则表达式",
        Word::Split(SplitKind::Widths) => "固定宽度",
        Word::Command(word) => wording_zh_hans_commands::text(word),
        Word::Status(word) => wording_zh_hans_status::text(word),
        Word::Notice(word) => wording_zh_hans_notice::text(word),
        Word::Table(word) => wording_zh_hans_table::text(word),
        Word::Palette(word) => wording_zh_hans_palette::text(word),
        Word::Failure(word) => wording_zh_hans_failure::text(word),
        Word::Desktop(word) => wording_zh_hans_failure::desktop(word),
    }
}
