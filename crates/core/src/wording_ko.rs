//! 文言の表: 한국어（ADR 0011 の決定 2）。

use crate::close_word::CloseWord;
use crate::split_kind::SplitKind;
use crate::word::Word;
use crate::wording_ko_commands;
use crate::wording_ko_failure;
use crate::wording_ko_notice;
use crate::wording_ko_palette;
use crate::wording_ko_status;
use crate::wording_ko_table;

/// 語 `word` の한국어の文字列。
pub(crate) const fn text(word: Word) -> &'static str {
    match word {
        Word::FollowSystem => "시스템 설정 따르기",
        Word::TryHint => "Enter로 적용 · Esc로 취소",
        Word::DisplayLanguage => "표시 언어",
        Word::Close(CloseWord::Unsaved) => {
            "변경한 내용이 저장되지 않았습니다. 닫기 전에 저장할까요?"
        }
        Word::Close(CloseWord::ChangedOutside) => {
            "파일이 다른 앱에서 변경되었습니다. 편집한 표를 다른 이름으로 저장할까요?"
        }
        Word::Close(CloseWord::UnreadableSource) => {
            "원본 파일을 읽을 수 없습니다. 편집 내용을 버리고 다시 읽을까요?"
        }
        Word::Close(CloseWord::Save) => "저장하고 닫기(S)",
        Word::Close(CloseWord::Discard) => "저장하지 않고 닫기(D)",
        Word::Close(CloseWord::Cancel) => "취소(Esc)",
        Word::Close(CloseWord::SaveAs) => "다른 이름으로 저장(S)",
        Word::Close(CloseWord::Reload) => "버리고 다시 읽기(D)",
        Word::Split(SplitKind::Literal) => "문자 그대로",
        Word::Split(SplitKind::Pattern) => "정규식",
        Word::Split(SplitKind::Widths) => "고정 너비",
        Word::Command(word) => wording_ko_commands::text(word),
        Word::Status(word) => wording_ko_status::text(word),
        Word::Notice(word) => wording_ko_notice::text(word),
        Word::Table(word) => wording_ko_table::text(word),
        Word::Palette(word) => wording_ko_palette::text(word),
        Word::Failure(word) => wording_ko_failure::text(word),
        Word::Desktop(word) => wording_ko_failure::desktop(word),
    }
}
