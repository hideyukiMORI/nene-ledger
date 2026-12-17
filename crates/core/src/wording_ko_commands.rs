//! 文言の表: 한국어の操作の名前（ADR 0011 の決定 2）。

use crate::command_word::CommandWord;
use crate::edit_command_word::EditCommandWord;
use crate::file_command_word::FileCommandWord;
use crate::find_command_word::FindCommandWord;
use crate::help_command_word::HelpCommandWord;
use crate::move_command_word::MoveCommandWord;
use crate::reading_command_word::ReadingCommandWord;
use crate::rows_columns_command_word::RowsColumnsCommandWord;
use crate::view_command_word::ViewCommandWord;

/// 操作の語 `word` の한국어の名前。
pub(crate) const fn text(word: CommandWord) -> &'static str {
    match word {
        CommandWord::File(word) => file(word),
        CommandWord::Find(word) => find(word),
        CommandWord::Edit(word) => edit(word),
        CommandWord::RowsColumns(word) => rows_columns(word),
        CommandWord::MoveSelect(word) => moving(word),
        CommandWord::Reading(word) => reading(word),
        CommandWord::View(word) => view(word),
        CommandWord::Help(word) => help(word),
    }
}

/// 「ファイル」の区分の操作の名前。
const fn file(word: FileCommandWord) -> &'static str {
    match word {
        FileCommandWord::OpenFile => "파일 열기…",
        FileCommandWord::Save => "변경 내용 저장",
        FileCommandWord::Reload => "파일 다시 읽기",
        FileCommandWord::SaveAs => "다른 이름으로 저장",
        FileCommandWord::ExportAs => "다른 형식으로 내보내기…",
        FileCommandWord::NewTable => "새 표 만들기",
    }
}

/// 「探す・置き換える」の区分の操作の名前。
const fn find(word: FindCommandWord) -> &'static str {
    match word {
        FindCommandWord::Find => "찾기(표시된 값 기준)",
        FindCommandWord::FindNext => "다음 찾기",
        FindCommandWord::FindPrevious => "이전 찾기",
        FindCommandWord::Replace => "찾아 바꾸기",
        FindCommandWord::NextRaggedRow => "다음 문제 행으로 이동",
        FindCommandWord::PreviousRaggedRow => "이전 문제 행으로 이동",
        FindCommandWord::EncodingIssues => "인코딩 문제 목록…",
        FindCommandWord::Problems => "문제 목록…",
        FindCommandWord::GoToUnclosedQuote => "닫히지 않은 따옴표가 있는 행으로 이동",
    }
}

/// 「編集」の区分の操作の名前。
const fn edit(word: EditCommandWord) -> &'static str {
    match word {
        EditCommandWord::Undo => "실행 취소",
        EditCommandWord::Redo => "다시 실행",
        EditCommandWord::Copy => "선택 범위 복사",
        EditCommandWord::Cut => "선택 범위 잘라내기(붙여넣기 전까지 원본 유지)",
        EditCommandWord::ToggleReadOnly => "읽기 전용 전환",
    }
}

/// 「行と列」の区分の操作の名前。
const fn rows_columns(word: RowsColumnsCommandWord) -> &'static str {
    match word {
        RowsColumnsCommandWord::InsertRowsAbove => "위에 행 삽입",
        RowsColumnsCommandWord::InsertRowsBelow => "아래에 행 삽입",
        RowsColumnsCommandWord::AppendRow => "끝에 행 추가",
        RowsColumnsCommandWord::DuplicateRows => "행 복제(바로 아래에 같은 행 추가)",
        RowsColumnsCommandWord::DuplicateColumns => "열 복제(바로 오른쪽에 같은 열 추가)",
        RowsColumnsCommandWord::RenameColumn => "열 이름 바꾸기(머리글을 바로 편집)",
        RowsColumnsCommandWord::SplitColumn => "열 나누기…",
        RowsColumnsCommandWord::JoinColumns => "열 합치기…",
        RowsColumnsCommandWord::FormulaColumn => "수식으로 열 만들기…",
        RowsColumnsCommandWord::ExportFormulas => "수식 내보내기…",
        RowsColumnsCommandWord::ImportFormulas => "수식 가져오기…",
        RowsColumnsCommandWord::RemoveRows => "행 삭제",
        RowsColumnsCommandWord::InsertColumnsLeft => "왼쪽에 열 삽입",
        RowsColumnsCommandWord::InsertColumnsRight => "오른쪽에 열 삽입",
        RowsColumnsCommandWord::RemoveColumns => "열 삭제",
        RowsColumnsCommandWord::EditRecord => "이 행을 원본 텍스트로 편집",
        RowsColumnsCommandWord::SplitCheckResult => "검사 결과를 두 파일로 내보내기…",
        RowsColumnsCommandWord::LoadRecipe => "절차를 불러와 적용…",
        RowsColumnsCommandWord::SaveRecipe => "지금 절차를 저장…",
        RowsColumnsCommandWord::GroupRows => "여러 열로 묶어 집계…",
        RowsColumnsCommandWord::CompareRunRecord => "이전 실행 기록과 비교…",
        RowsColumnsCommandWord::TrimExtraCells => "이 행에서 머리글 열을 벗어난 셀 삭제",
        RowsColumnsCommandWord::MoveColumnsLeft => "선택한 열을 왼쪽으로 이동",
        RowsColumnsCommandWord::MoveColumnsRight => "선택한 열을 오른쪽으로 이동",
        RowsColumnsCommandWord::ResetColumns => "열 순서 원래대로",
        RowsColumnsCommandWord::ResetWidths => "열 너비 원래대로",
        RowsColumnsCommandWord::FreezeColumns => "커서 열까지 왼쪽 열 고정",
        RowsColumnsCommandWord::UnfreezeColumns => "열 고정 해제",
    }
}

/// 「移動と選択」の区分の操作の名前。
const fn moving(word: MoveCommandWord) -> &'static str {
    match word {
        MoveCommandWord::Top => "표의 맨 처음으로 이동",
        MoveCommandWord::Bottom => "표의 맨 끝으로 이동",
        MoveCommandWord::GoTo => "행으로 이동…",
        MoveCommandWord::JumpByLabels => "표시로 이동",
        MoveCommandWord::SelectAll => "모든 셀 선택",
        MoveCommandWord::SelectRows => "행 전체 선택",
        MoveCommandWord::SelectColumns => "열 전체 선택",
    }
}

/// 「読み方・文字コード」の区分の操作の名前。
const fn reading(word: ReadingCommandWord) -> &'static str {
    match word {
        ReadingCommandWord::ChooseDialect => "감지된 형식 후보에서 선택해 다시 열기…",
        ReadingCommandWord::ChooseEncoding => "인코딩을 선택해 다시 열기…",
        ReadingCommandWord::ChooseDelimiter => "구분 기호를 선택해 다시 열기…",
        ReadingCommandWord::ChooseQuoting => "따옴표 처리 방식을 선택해 다시 열기…",
        ReadingCommandWord::ChooseUnclosedQuote => {
            "닫히지 않은 따옴표를 읽는 방식을 선택해 다시 열기…"
        }
        ReadingCommandWord::ChooseHeader => "머리글 행 선택…",
    }
}

/// 「表示」の区分の操作の名前。
const fn view(word: ViewCommandWord) -> &'static str {
    match word {
        ViewCommandWord::CloseDetail => "세부 정보 창 닫기",
        ViewCommandWord::OpenDetail => "세부 정보 창 열기",
        ViewCommandWord::ZoomIn => "글자 크게",
        ViewCommandWord::ZoomOut => "글자 작게",
        ViewCommandWord::ZoomReset => "글자 크기 원래대로",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::SideBySide) => "좌우로 분할",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Stacked) => "위아래로 분할",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::OpenOther) => {
            "다른 창 영역에서 다른 파일 열기…"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Switch) => "다른 창 영역으로 이동",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::ToggleSync) => "스크롤 동기화 전환",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Close) => "이 창 영역 닫기",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Enlarge) => "이 창 크게",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Shrink) => "이 창 작게",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Equalize) => "창 크기를 같게",
        ViewCommandWord::ToggleFullscreen => "전체 화면 전환",
        ViewCommandWord::ToggleFocusMotion => "커서 애니메이션 켜기/끄기",
        ViewCommandWord::ChooseTheme => "색 테마 선택…",
        ViewCommandWord::ChooseLanguage => "표시 언어 선택 (Language)…",
    }
}

/// 「ヘルプ」の区分の操作の名前。
const fn help(word: HelpCommandWord) -> &'static str {
    match word {
        HelpCommandWord::VimHelp => "Vim 사용법 및 연습…",
        HelpCommandWord::ShowKeys => "단축키 목록 보기…",
        HelpCommandWord::ShowAbout => "이 앱 정보…",
    }
}
