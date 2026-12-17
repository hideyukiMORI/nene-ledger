//! 文言の表: 한국어の表・詳細ペイン・セルの編集（ADR 0011 の決定 2）。まとまりごとに 1 関数。

use crate::table_detail_word::TableDetailWord;
use crate::table_find_word::TableFindWord;
use crate::table_hint_word::TableHintWord;
use crate::table_mark_word::TableMarkWord;
use crate::table_record_word::TableRecordWord;
use crate::table_replace_word::TableReplaceWord;
use crate::table_start_word::TableStartWord;
use crate::table_word::TableWord;

/// 語 `word` の한국어の型紙。
pub(crate) const fn text(word: TableWord) -> &'static str {
    match word {
        TableWord::RowNumber => "{0}행",
        TableWord::ColumnNumber => "{0}열",
        TableWord::ListJoin => "{0}, {1}",
        TableWord::Hint(word) => hint(word),
        TableWord::Find(word) => find(word),
        TableWord::Replace(word) => replace(word),
        TableWord::Detail(word) => detail(word),
        TableWord::Mark(word) => mark(word),
        TableWord::Record(word) => record(word),
        TableWord::Start(word) => start(word),
    }
}

/// 状態の行の右側・窓の飾り・行へ飛ぶ段の案内。
const fn hint(word: TableHintWord) -> &'static str {
    match word {
        TableHintWord::PaletteHint => "F1 · Ctrl+Shift+P로 명령 목록",
        TableHintWord::Entering => "입력 중 · Enter 확인 · Esc 취소 · F2 편집 모드",
        TableHintWord::Editing => "편집 중 · Enter 확인 · Esc 취소 · F2 입력 모드",
        TableHintWord::MenuLabel => "≡ 메뉴",
        TableHintWord::ReadOnly => "{0} (읽기 전용)",
        TableHintWord::MoveColumns => "놓는 위치로 열을 옮깁니다(Esc로 취소)",
        TableHintWord::MoveRows => "놓는 위치로 행을 옮깁니다(Esc로 취소)",
        TableHintWord::DragSize => "{0}행 × {1}열",
        TableHintWord::SaveThenClose => "저장한 뒤 닫습니다…",
        TableHintWord::StructureProblems => "구조 문제 {0}건(문제 목록)",
        TableHintWord::StructureProblemsPartial => "구조 문제 {0}건 · 일부만 검사함(문제 목록)",
        TableHintWord::Saving => "저장하는 중… (Esc로 취소)",
        TableHintWord::SavingPercent => "저장하는 중… {0}%(Esc로 취소)",
        TableHintWord::Exporting => "내보내는 중… (Esc로 취소)",
        TableHintWord::ExportingPercent => "내보내는 중… {0}%(Esc로 취소)",
        TableHintWord::CountingRows => "행 수를 세는 중",
        TableHintWord::RowRange => "1~{0}행",
        TableHintWord::GoToRange => "{0} · 1~{1}열",
        TableHintWord::RowsUpTo => "{0}행까지 있습니다(Enter로 마지막 행으로 이동)",
        TableHintWord::ColumnsUpTo => "{0}열까지 있습니다(Enter로 맨 오른쪽 열로 이동)",
    }
}

/// 検索（範囲の名札・結果の知らせ・絞り込む条件）。
const fn find(word: TableFindWord) -> &'static str {
    match word {
        TableFindWord::ScopeColumns => "범위: {0}",
        TableFindWord::ScopeRow => "범위: {0}행 × {1}",
        TableFindWord::ScopeRows => "범위: {0}~{1}행 × {2}",
        TableFindWord::ColumnSpan => "{0}~{1}({2}열)",
        TableFindWord::NotFound => "찾는 내용이 없습니다",
        TableFindWord::Wrapped => "표의 끝을 지나 반대쪽에서 이어 찾았습니다",
        TableFindWord::Stopped => "찾기를 취소했습니다",
        TableFindWord::Failed => "파일을 읽지 못해 찾기를 중단했습니다",
        TableFindWord::NothingToRepeat => "이어서 찾을 내용이 없습니다",
        TableFindWord::BrokenPattern => "정규식이 올바르지 않습니다",
        TableFindWord::HeaderProblem => "머리글 {0}행에 문제가 있습니다",
        TableFindWord::EditedStructure => {
            "저장하지 않은 변경이 있습니다. 저장한 뒤 다시 검사합니다"
        }
        TableFindWord::NoRagged => "해당하는 행을 찾지 못했습니다",
        TableFindWord::NoShape => "머리글의 열 수를 알 수 없습니다",
        TableFindWord::NoUnclosedQuote => "닫히지 않은 따옴표가 없습니다",
        TableFindWord::OptionCase => "대소문자 구분",
        TableFindWord::OptionWholeCell => "셀 전체",
        TableFindWord::OptionRegex => "정규식",
        TableFindWord::OptionWidth => "전각/반각 구분",
        TableFindWord::OptionsOn => "{0}(켜짐: {1})",
        TableFindWord::Finding => "찾는 중… (Esc로 취소)",
        TableFindWord::FindingPercent => "찾는 중… {0}%(Esc로 취소)",
    }
}

/// 全部の置換（欄の案内・状態の行・確かめの内訳）。
const fn replace(word: TableReplaceWord) -> &'static str {
    match word {
        TableReplaceWord::GuideReady => "셀 {0}개를 바꿉니다 · Enter 바꾸기 · Esc 취소",
        TableReplaceWord::GuideCountingPercent => "바꿀 셀을 세는 중… {0}% · Esc 취소",
        TableReplaceWord::GuideCounting => "바꿀 셀을 세는 중… · Esc 취소",
        TableReplaceWord::GuideReplaced => "셀 {0}개를 바꿨습니다 · 표에서 Ctrl+Z로 실행 취소",
        TableReplaceWord::NoMatchingCells => "일치하는 셀이 없습니다",
        TableReplaceWord::TooMany => {
            "셀이 100만 개를 넘어 바꾸지 않습니다(범위나 조건을 좁혀 주세요)"
        }
        TableReplaceWord::Changed => "세는 동안 표가 바뀌었습니다(Alt+A를 다시 누르세요)",
        TableReplaceWord::Stopped => "바꾸기를 취소했습니다",
        TableReplaceWord::Failed => "파일을 읽지 못해 바꾸기를 중단했습니다",
        TableReplaceWord::StatusReady => "셀 {0}개를 바꿉니다{1}(Enter로 바꾸기 · Esc로 취소)",
        TableReplaceWord::StatusCountingPercent => "바꿀 셀을 세는 중… {0}%(Esc로 취소)",
        TableReplaceWord::StatusCounting => "바꿀 셀을 세는 중… (Esc로 취소)",
        TableReplaceWord::Variant => "표기가 다른 “{0}” 등과도 일치하는 셀 {1}개",
        TableReplaceWord::Erase => "바꿀 내용이 비어 있어 일치한 부분을 지웁니다",
        TableReplaceWord::Whole => "“{0}”→“{1}” 셀 {2}개",
        TableReplaceWord::WholeOthers => "“{0}”→“{1}” 셀 {2}개 · 그 밖에 {3}가지",
        TableReplaceWord::Partial => "일부만 바뀌는 셀 {0}개: “{1}”→“{2}” 등",
    }
}

/// 詳細ペイン（案内・断り書き・見出しの行の補助の情報）。
const fn detail(word: TableDetailWord) -> &'static str {
    match word {
        TableDetailWord::CloseHint => "Ctrl+Shift+U로 닫기",
        TableDetailWord::EditingHint => "편집 중 · Enter 확인 · Alt+Enter 줄 바꿈 · Esc 취소",
        TableDetailWord::OriginalRow => "원본 행",
        TableDetailWord::OutOfView => "〈커서의 행이 보이는 범위 밖에 있습니다〉",
        TableDetailWord::Missing => "〈이 행에는 이 열의 셀이 없습니다〉",
        TableDetailWord::NoVisibleRows => "〈표시할 행이 없습니다〉",
        TableDetailWord::NoRows => "〈표에 행이 없습니다(머리글만 있음)〉",
        TableDetailWord::EmptyCell => "〈빈 셀〉",
        TableDetailWord::MoreLines => "〈{0}줄 더 있음〉",
        TableDetailWord::RowTooWide => {
            "{0}({1}열 · 머리글은 {2}열 · Ctrl+Shift+P ‘벗어난 셀’로 지울 수 있음)"
        }
        TableDetailWord::RowWidthDiffers => "{0}(열 수가 다름: {1}열 · 머리글은 {2}열)",
        TableDetailWord::Characters => "{0}자",
        TableDetailWord::BytesIn => "{0} 기준 {1}바이트",
        TableDetailWord::Unrepresentable => "{0} 인코딩으로 나타낼 수 없는 문자 ‘{1}’ U+{2} 있음",
        TableDetailWord::CheckWidth => "전각 2칸 기준 {0}칸",
        TableDetailWord::CompactCounts => "{0}자 {1}B {2}칸",
        TableDetailWord::JsonPretty => "JSON(보기 좋게 정리)",
    }
}

/// 表の印（見えない字）の名前。
const fn mark(word: TableMarkWord) -> &'static str {
    match word {
        TableMarkWord::LineBreak => "줄 바꿈",
        TableMarkWord::Tab => "탭",
        TableMarkWord::IdeographicSpace => "전각 공백",
        TableMarkWord::NoBreakSpace => "줄 바꿈 없는 공백",
        TableMarkWord::ZeroWidth => "폭 없는 문자",
        TableMarkWord::Control => "제어 문자",
    }
}

/// 元の行の編集（分け直しの見え・知らせ）と切り詰めた行。
const fn record(word: TableRecordWord) -> &'static str {
    match word {
        TableRecordWord::PreviewOne => "이 행은 셀 {0}개",
        TableRecordWord::PreviewSplit => "{0}행으로 나뉨 · 셀 {1}개",
        TableRecordWord::PreviewExpected => "{0}(머리글 셀 {1}개)",
        TableRecordWord::CellRange => "{0}~{1}",
        TableRecordWord::ClosedOnSave => "저장할 때 끝에서 닫힘 · 다음 행은 그대로",
        TableRecordWord::KeptAsText => "따옴표는 문자로 저장 · 다음 행은 그대로",
        TableRecordWord::ClosedOnSaveLast => "저장할 때 끝에서 닫힘",
        TableRecordWord::KeptAsTextLast => "따옴표는 문자로 저장",
        TableRecordWord::PreviousRow => "이전 행({0}행)",
        TableRecordWord::NextRow => "다음 행({0}행)",
        TableRecordWord::FileLine => "{0}(파일 {1}번째 줄)",
        TableRecordWord::FileLines => "{0}(파일 {1}~{2}번째 줄)",
        TableRecordWord::CutWithTotal => "1 MiB에서 잘림(행 전체 {0})",
        TableRecordWord::CutUnknown => "1 MiB에서 잘림(행이 1 MiB를 넘음)",
        TableRecordWord::NoSource => {
            "추가한 행에는 원본 텍스트가 없습니다. 저장한 뒤 편집해 주세요"
        }
        TableRecordWord::NeedsSave => {
            "이 행 또는 열 순서가 변경되었습니다. 저장한 뒤 원본 행을 편집해 주세요"
        }
        TableRecordWord::Unread => "원본 행을 읽지 못했습니다",
        TableRecordWord::TooLong => {
            "긴 행은 전체를 편집할 수 없습니다. 따옴표가 닫히지 않았다면 ‘일반 문자로 읽기’로 다시 열어 주세요"
        }
        TableRecordWord::Malformed => {
            "읽을 수 없는 바이트가 있습니다. 인코딩을 다시 선택한 뒤 편집해 주세요"
        }
        TableRecordWord::Applied => "원본 행을 다시 읽었습니다({0}행) · Ctrl+Z로 실행 취소",
    }
}

/// 引数なしの起動の入口。
const fn start(word: TableStartWord) -> &'static str {
    match word {
        TableStartWord::Heading => "어떻게 시작할까요?",
        TableStartWord::NewTable => "새 표 만들기",
        TableStartWord::OpenFile => "파일 열기…",
        TableStartWord::Keys => "Tab 선택 · Enter 확인 · Esc 새 표",
        TableStartWord::ArgumentHint => "실행할 때 파일을 인수로 지정해 열 수도 있습니다",
    }
}
