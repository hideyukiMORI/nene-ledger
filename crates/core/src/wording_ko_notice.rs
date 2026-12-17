//! 文言の表: 한국어の知らせ（操作の結果・状態の行の右側）（ADR 0011 の決定 2）。

use crate::notice_columns_word::NoticeColumnsWord;
use crate::notice_copy_word::NoticeCopyWord;
use crate::notice_edit_word::NoticeEditWord;
use crate::notice_export_word::NoticeExportWord;
use crate::notice_find_word::NoticeFindWord;
use crate::notice_outside_word::NoticeOutsideWord;
use crate::notice_paste_word::NoticePasteWord;
use crate::notice_reading_word::NoticeReadingWord;
use crate::notice_replace_word::NoticeReplaceWord;
use crate::notice_rows_word::NoticeRowsWord;
use crate::notice_save_problem_word::NoticeSaveProblemWord;
use crate::notice_save_word::NoticeSaveWord;
use crate::notice_sheet_word::NoticeSheetWord;
use crate::notice_totals_word::NoticeTotalsWord;
use crate::notice_view_word::NoticeViewWord;
use crate::notice_word::NoticeWord;

/// 語 `word` の한국어の型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => "설정을 저장하지 못했습니다(이번 실행 동안만 적용됩니다)",
        NoticeWord::Find(word) => find(word),
        NoticeWord::Replace(word) => replace(word),
        NoticeWord::Paste(word) => paste(word),
        NoticeWord::Copy(word) => copy(word),
        NoticeWord::View(word) => view(word),
        NoticeWord::Edit(word) => edit(word),
        NoticeWord::Save(word) => save(word),
        NoticeWord::SaveProblem(word) => save_problem(word),
        NoticeWord::Reading(word) => reading(word),
        NoticeWord::Rows(word) => rows(word),
        NoticeWord::Columns(word) => columns(word),
        NoticeWord::Outside(word) => outside(word),
        NoticeWord::Export(word) => export(word),
        NoticeWord::Totals(word) => totals(word),
        NoticeWord::Sheet(word) => sheet(word),
    }
}

/// 探した結果の知らせ。
const fn find(word: NoticeFindWord) -> &'static str {
    match word {
        NoticeFindWord::HeaderProblemAt => "머리글 {0}행에 문제가 있습니다(F8로 다음 문제로)",
        NoticeFindWord::Wrapped => "표의 끝까지 찾은 뒤 반대쪽 끝에서 이어서 찾았습니다",
        NoticeFindWord::NotFound => "찾는 내용이 없습니다",
        NoticeFindWord::Stopped => "찾기를 취소했습니다",
        NoticeFindWord::Failed => "파일을 읽지 못해 찾기를 중단했습니다",
        NoticeFindWord::NothingToRepeat => "이어서 찾을 내용이 없습니다(Ctrl+F로 찾기)",
        NoticeFindWord::BrokenPattern => {
            "정규식이 올바르지 않아 찾지 않았습니다(Alt+R로 문자 그대로 찾기)"
        }
        NoticeFindWord::EditedStructure => {
            "저장하지 않은 변경이 있습니다. 저장한 뒤 다시 검사합니다"
        }
        NoticeFindWord::NoRagged => "해당하는 행을 찾지 못했습니다",
        NoticeFindWord::NoShape => "머리글의 열 수를 알 수 없어 열 수를 비교할 수 없습니다",
        NoticeFindWord::NoUnclosedQuote => {
            "닫히지 않은 따옴표를 아직 찾지 못했습니다(색인이 완성되어야 확실히 알 수 있습니다)"
        }
    }
}

/// 置き換えた結果の知らせ。
const fn replace(word: NoticeReplaceWord) -> &'static str {
    match word {
        NoticeReplaceWord::Replaced => "셀 {0}개를 바꿨습니다{1}(Ctrl+Z로 실행 취소)",
        NoticeReplaceWord::NothingToReplace => "바꿀 셀이 없었습니다{0}",
        NoticeReplaceWord::TooMany => {
            "셀이 100만 개를 넘어 바꾸지 않았습니다(범위나 조건을 좁혀 주세요)"
        }
        NoticeReplaceWord::Changed => "세는 동안 표가 바뀌어 바꾸지 않았습니다(다시 세어 주세요)",
        NoticeReplaceWord::Stopped => "바꾸기를 취소했습니다",
        NoticeReplaceWord::Failed => "파일을 읽지 못해 바꾸기를 중단했습니다",
        NoticeReplaceWord::SkippedNote => {
            ", 1 MiB에서 잘린 행 {0}개는 값 전체가 보이지 않아 건너뛰었습니다"
        }
    }
}

/// 貼り付けと切り取りの知らせ。
const fn paste(word: NoticePasteWord) -> &'static str {
    match word {
        NoticePasteWord::Cut => {
            "{0}행 × {1}열을 잘라냈습니다(붙여넣을 때까지 원본은 남습니다 · Esc로 취소)"
        }
        NoticePasteWord::Unread => "붙여넣을 위치의 행을 파일에서 읽지 못해 붙여넣지 않았습니다",
        NoticePasteWord::CutManyRanges => {
            "떨어진 범위는 잘라낼 수 없습니다(범위를 하나만 선택해 주세요)"
        }
        NoticePasteWord::TooLarge => {
            "붙여넣을 내용이 너무 커서 붙여넣지 않았습니다(100만 셀 · 64 MiB까지)"
        }
        NoticePasteWord::AwaitIndex => {
            "표의 끝을 넘을 수 있으므로 행을 다 센 뒤에 붙여넣어 주세요(지금은 보이는 곳까지만 세었습니다)"
        }
        NoticePasteWord::Pasted => "{0}행 × {1}열을 붙여넣었습니다",
        NoticePasteWord::Moved => "{0}행 × {1}열을 옮겼습니다",
        NoticePasteWord::AddedColumns => "{0}(열 {1}개를 추가했습니다)",
        NoticePasteWord::AddedRows => "{0}(행 {1}개를 추가했습니다)",
        NoticePasteWord::AddedBoth => "{0}(행 {1}개와 열 {2}개를 추가했습니다)",
    }
}

/// コピーの知らせ。
const fn copy(word: NoticeCopyWord) -> &'static str {
    match word {
        NoticeCopyWord::Copied => "{0}행 × {1}열을 복사했습니다",
        NoticeCopyWord::CopiedCut => {
            "{0}행 × {1}열을 복사했습니다(그중 행 {2}개는 1 MiB에서 잘린 값)"
        }
        NoticeCopyWord::TooLarge => "선택 범위가 너무 커서 복사하지 않았습니다",
        NoticeCopyWord::LooksBinary => "텍스트 파일이 아닌 것 같습니다(NUL 바이트가 있습니다)",
        NoticeCopyWord::RangesNotAligned => "떨어진 범위는 행이나 열이 맞아야 복사할 수 있습니다",
        NoticeCopyWord::AwaitsIndex => {
            "파일 끝까지 행을 다 센 뒤에 복사해 주세요(색인을 만드는 중입니다)"
        }
        NoticeCopyWord::Failed => "클립보드로 복사하지 못했습니다",
        NoticeCopyWord::Nothing => "복사할 행이 없습니다",
    }
}

/// 表示と窓の知らせ。
const fn view(word: NoticeViewWord) -> &'static str {
    match word {
        NoticeViewWord::Zoom => "글자 크기 {0}%",
        NoticeViewWord::FocusMotionOn => "커서 애니메이션: 켬",
        NoticeViewWord::FocusMotionOff => "커서 애니메이션: 끔",
        NoticeViewWord::Theme => "색 테마 {0}({1} / {2})",
        NoticeViewWord::FrozenOff => "열 고정을 해제했습니다",
        NoticeViewWord::Frozen => "왼쪽 열 {0}개를 고정했습니다(가로로 스크롤해도 그대로 보입니다)",
        NoticeViewWord::NewWindowFailed => "새 표 창을 열지 못했습니다",
        NoticeViewWord::DropInPane => "파일을 이 창에 놓으면 옆 창에서 열립니다",
        NoticeViewWord::NoFileChooser => {
            "여기서는 파일 선택 대화 상자를 열 수 없습니다. 열 파일을 창에 끌어다 놓거나 실행할 때 인수로 지정해 주세요"
        }
    }
}

/// 編集と読み取り専用の知らせ。
const fn edit(word: NoticeEditWord) -> &'static str {
    match word {
        NoticeEditWord::Undone => "실행 취소했습니다(셀 {0}개)",
        NoticeEditWord::Redone => "다시 실행했습니다(셀 {0}개)",
        NoticeEditWord::NothingToUndo => "실행 취소할 작업이 없습니다",
        NoticeEditWord::NothingToRedo => "다시 실행할 작업이 없습니다",
        NoticeEditWord::CutRecord => {
            "1 MiB에서 잘린 행의 셀은 편집할 수 없습니다(행 전체를 읽을 수 없어 저장할 때 행을 복원할 수 없습니다)"
        }
        NoticeEditWord::MissingCell => "이 행에는 이 열의 셀이 없습니다",
        NoticeEditWord::NoHeaderToRename => {
            "머리글 행이 없어 열 이름을 바꿀 수 없습니다(명령 팔레트의 “머리글 행 선택…”에서 지정할 수 있습니다)"
        }
        NoticeEditWord::TrimNoShape => "머리글의 열 수를 알 수 없어 벗어난 셀을 확인할 수 없습니다",
        NoticeEditWord::TrimNone => "이 행에는 머리글 열을 벗어난 셀이 없습니다",
        NoticeEditWord::Trimmed => {
            "머리글 열을 벗어난 셀 {0}개를 지웠습니다(Ctrl+Z로 실행 취소 · 저장하면 행이 짧아집니다)"
        }
        NoticeEditWord::ReadOnlyOn => {
            "읽기 전용으로 전환했습니다(표를 바꾸는 작업은 실행하지 않습니다)"
        }
        NoticeEditWord::ReadOnlyOff => "읽기 전용을 해제했습니다",
        NoticeEditWord::ReadOnlyRefused => {
            "읽기 전용입니다. 편집하려면 Ctrl+Shift+P의 “읽기 전용 전환”으로 해제해 주세요"
        }
        NoticeEditWord::OpenedLocked => "다른 앱(Excel 등)에서 열려 있어 읽기 전용으로 열었습니다",
        NoticeEditWord::OpenedDenied => "쓰기 권한이 없어 읽기 전용으로 열었습니다",
    }
}

/// 保存の知らせ。
const fn save(word: NoticeSaveWord) -> &'static str {
    match word {
        NoticeSaveWord::NothingToSave => "변경 내용이 없어 저장하지 않았습니다",
        NoticeSaveWord::StillSaving => "저장하는 중입니다. 끝날 때까지 편집할 수 없습니다",
        NoticeSaveWord::ReopenFailed => {
            "저장했습니다. 다시 열지 못해 화면에는 저장 전 내용이 그대로 보입니다"
        }
        NoticeSaveWord::Saved => "저장했습니다(셀 {0}개 · {1} 유지)",
        NoticeSaveWord::SavedArranged => "저장했습니다(셀 {0}개 · 행과 열의 순서 포함 · {1} 유지)",
        NoticeSaveWord::SavedPlain => "저장했습니다",
        NoticeSaveWord::Unrepresentable => {
            "{0}의 “{1}” U+{2} 문자를 {3} 인코딩으로 나타낼 수 없어 저장하지 못했습니다(고친 뒤 Ctrl+S · 편집한 값은 남아 있습니다)"
        }
        NoticeSaveWord::UnrepresentableMany => {
            "{0}의 “{1}” U+{2} 문자를 {3} 인코딩으로 나타낼 수 없어 저장하지 못했습니다(이 글자가 있는 셀 {4}개 · 고친 뒤 Ctrl+S · 편집한 값은 남아 있습니다)"
        }
    }
}

/// 保存できなかった理由の知らせ。
const fn save_problem(word: NoticeSaveProblemWord) -> &'static str {
    match word {
        NoticeSaveProblemWord::ChangedOutside => {
            "파일을 연 뒤 다른 앱에서 파일이 변경되어 덮어쓰지 않았습니다"
        }
        NoticeSaveProblemWord::Locked => "다른 앱에서 파일이 열려 있어 저장하지 못했습니다",
        NoticeSaveProblemWord::Unrepresentable => {
            "“{0}” 문자를 파일의 인코딩으로 나타낼 수 없어 저장하지 못했습니다"
        }
        NoticeSaveProblemWord::HardLinked => "하드 링크가 있는 파일이라 저장하지 않았습니다",
        NoticeSaveProblemWord::NoSpace => {
            "저장 위치의 여유 공간이 부족해 저장하지 않았습니다(필요 {0} · 여유 {1})"
        }
        NoticeSaveProblemWord::Interrupted => {
            "파일 교체가 도중에 멈췄습니다. 새 내용은 같은 폴더의 .nene-ledger-*.tmp에 남겼습니다"
        }
        NoticeSaveProblemWord::Unplannable => "수정한 행을 읽을 수 없어 저장하지 못했습니다",
        NoticeSaveProblemWord::Cancelled => "저장을 취소했습니다. 파일은 원래 그대로입니다",
        NoticeSaveProblemWord::Untitled => {
            "새 표에는 아직 파일이 없습니다. Ctrl+Shift+S로 이름을 지정해 저장해 주세요"
        }
        NoticeSaveProblemWord::Other => "저장하지 못했습니다",
        NoticeSaveProblemWord::Kept => "{0}(편집한 값은 남아 있습니다)",
        NoticeSaveProblemWord::KeptLocked => {
            "{0}(편집한 값은 남아 있습니다 · 다른 앱에서 닫은 뒤 Ctrl+S · 다른 이름으로 저장은 Ctrl+Shift+S)"
        }
        NoticeSaveProblemWord::Bytes => "{0}바이트",
    }
}

/// 読み方と判別の知らせ。
const fn reading(word: NoticeReadingWord) -> &'static str {
    match word {
        NoticeReadingWord::NeedsFile => {
            "새 표는 읽는 방식을 바꿀 수 없습니다(먼저 다른 이름으로 저장해 주세요)"
        }
        NoticeReadingWord::NeedsSave => {
            "저장하지 않은 변경이 있으면 읽는 방식을 바꿀 수 없습니다(먼저 Ctrl+S로 저장해 주세요)"
        }
        NoticeReadingWord::MemoryChanged => {
            "원본이 바뀌어 기억해 둔 읽는 방식을 쓰지 않고 자동으로 감지했습니다"
        }
        NoticeReadingWord::MemoryUnavailable => {
            "기억해 둔 읽는 방식을 불러오지 못해 자동으로 감지했습니다(설정은 바꾸지 않습니다)"
        }
        NoticeReadingWord::MemoryUnsaved => {
            "읽는 방식을 기억하지 못했습니다(표 작업은 완료되었습니다)"
        }
        NoticeReadingWord::BothUnsure => {
            "인코딩과 형식이 확실하지 않습니다({0} 인코딩으로 열었습니다) · Ctrl+Shift+P → “인코딩” / “감지”"
        }
        NoticeReadingWord::EncodingUnsure => {
            "인코딩이 확실하지 않습니다({0} 인코딩으로 열었습니다) · Ctrl+Shift+P → “인코딩”에서 다시 선택"
        }
        NoticeReadingWord::QuotingUnsure => {
            "구분 기호는 확실합니다({0}). 따옴표 처리 방식을 정하지 못했습니다(현재: {1} · 다른 후보: {2}) · 다시 선택하려면 Ctrl+Shift+P → “감지”"
        }
        NoticeReadingWord::DialectUnsureRival => {
            "형식 감지가 확실하지 않습니다(현재: {0} · 다른 후보: {1}) · 다시 선택하려면 Ctrl+Shift+P → “감지”"
        }
        NoticeReadingWord::DialectUnsure => {
            "형식 감지가 확실하지 않습니다(현재: {0}) · 다시 선택하려면 Ctrl+Shift+P → “감지”"
        }
        NoticeReadingWord::DialectName => "{0}, {1}",
    }
}

/// 行の足し消しの知らせ。
const fn rows(word: NoticeRowsWord) -> &'static str {
    match word {
        NoticeRowsWord::Inserted => "행 {0}개를 추가했습니다",
        NoticeRowsWord::Duplicated => "행 {0}개를 복제했습니다(Ctrl+Z로 실행 취소)",
        NoticeRowsWord::Moved => "행 {0}개를 옮겼습니다(Ctrl+Z로 실행 취소)",
        NoticeRowsWord::Removed => "행 {0}개를 지웠습니다(Ctrl+Z로 실행 취소)",
        NoticeRowsWord::Undone => "실행 취소했습니다(행 {0}개)",
        NoticeRowsWord::Redone => "다시 실행했습니다(행 {0}개)",
        NoticeRowsWord::Unread => "행을 읽지 못해 작업을 중단했습니다",
        NoticeRowsWord::TooMany => "행이 너무 많아 이 작업을 할 수 없습니다(행 {0}개까지)",
        NoticeRowsWord::AwaitIndex => {
            "표의 끝부분은 행 수를 다 센 뒤에 편집할 수 있습니다(색인을 만드는 중입니다)"
        }
    }
}

/// 列の足し消しの知らせ。
const fn columns(word: NoticeColumnsWord) -> &'static str {
    match word {
        NoticeColumnsWord::FormulaRewritten => {
            "수식 열을 다시 썼습니다({0}행 · Ctrl+Z 로 되돌리기)"
        }
        NoticeColumnsWord::FormulaReason => "{0} {1}",
        NoticeColumnsWord::FormulaNameTaken => "같은 이름의 열이 이미 있습니다(다른 이름을 쓰세요)",
        NoticeColumnsWord::FormulaText => "수식: {0}",
        NoticeColumnsWord::FormulaWritten => {
            "수식 열을 오른쪽에 추가했습니다({0}행 · Ctrl+Z 로 되돌리기)"
        }
        NoticeColumnsWord::FormulaBlank => "빈 결과 {0}행({1})",
        NoticeColumnsWord::FormulaPercent => "% 를 숫자로 읽은 {0}행",
        NoticeColumnsWord::UnreadableFormula => {
            "수식을 읽을 수 없습니다(입력란 아래의 안내를 확인하세요)"
        }
        NoticeColumnsWord::Inserted => "열 {0}개를 추가했습니다",
        NoticeColumnsWord::Removed => "열 {0}개를 지웠습니다(Ctrl+Z로 실행 취소)",
        NoticeColumnsWord::Undone => "실행 취소했습니다(열 {0}개)",
        NoticeColumnsWord::Redone => "다시 실행했습니다(열 {0}개)",
        NoticeColumnsWord::Reordered => {
            "순서를 바꾼 열이 서로 떨어져 있어 열을 추가하거나 지울 수 없습니다(먼저 “열 순서 원래대로”)"
        }
        NoticeColumnsWord::KeepOne => "모든 열을 지울 수는 없습니다",
        NoticeColumnsWord::Moved => "열 {0}개를 옮겼습니다(Ctrl+Z로 실행 취소)",
        NoticeColumnsWord::Duplicated => "열 {0}개를 복제했습니다(Ctrl+Z로 실행 취소)",
        NoticeColumnsWord::FormulaAwaitIndex => "색인 생성 후 수식 열을 사용할 수 있습니다",
        NoticeColumnsWord::FormulaView => {
            "수식을 사용하려면 정렬과 필터를 지우고 모든 행을 표시하세요"
        }
        NoticeColumnsWord::FormulaLimit => {
            "수식은 최대 {1}행까지 가능합니다. 머리글과 서문 포함 현재 {0}행"
        }
        NoticeColumnsWord::AwaitIndex => {
            "열 복제·나누기·합치기는 행 수를 다 센 뒤에 할 수 있습니다(색인을 만드는 중입니다)"
        }
        NoticeColumnsWord::Split => {
            "열을 나누어 오른쪽에 열 {0}개를 추가했습니다(원래 열은 남아 있습니다 · Ctrl+Z로 실행 취소)"
        }
        NoticeColumnsWord::Joined => {
            "열 {0}개를 합친 열 1개를 오른쪽에 추가했습니다(원래 열은 남아 있습니다 · Ctrl+Z로 실행 취소)"
        }
        NoticeColumnsWord::SplitNeedsOne => {
            "열은 한 번에 1개만 나눌 수 있습니다(열을 하나만 선택해 주세요)"
        }
        NoticeColumnsWord::JoinNeedsTwo => {
            "합칠 열을 연속으로 2개 이상 선택해 주세요(열 머리글을 클릭한 뒤 Shift를 누른 채 옆 열을 클릭)"
        }
        NoticeColumnsWord::UnreadableSplit => {
            "나누는 방식을 해석할 수 없습니다(구분 기호를 입력 · 정규식은 나눌 수 있는 식 · 고정 너비는 3,5처럼)"
        }
        NoticeColumnsWord::NothingSplits => {
            "그 방식으로는 어느 행의 값도 나뉘지 않습니다(열은 추가하지 않았습니다)"
        }
    }
}

/// 外からの変更と読み直しの知らせ。
const fn outside(word: NoticeOutsideWord) -> &'static str {
    match word {
        NoticeOutsideWord::Changed => "파일이 외부에서 변경되었습니다 · F5로 다시 읽기",
        NoticeOutsideWord::ChangedEdited => {
            "파일이 외부에서 변경되었습니다 · 편집한 값은 남아 있습니다 · 버리고 다시 읽으려면 F5"
        }
        NoticeOutsideWord::Missing => {
            "파일을 찾을 수 없습니다(삭제되었거나 이동되었습니다) · 복구한 뒤 F5로 다시 읽기"
        }
        NoticeOutsideWord::MissingEdited => {
            "파일을 찾을 수 없습니다(삭제되었거나 이동되었습니다) · 편집한 값은 남아 있습니다"
        }
        NoticeOutsideWord::DiscardToReload => {
            "편집한 값을 버리고 다시 읽으려면 F5를 한 번 더 누르세요(다른 키를 누르면 취소)"
        }
        NoticeOutsideWord::Reloaded => "다시 읽었습니다(읽는 방식은 그대로)",
        NoticeOutsideWord::ReloadFailed => {
            "다시 읽지 못했습니다(파일을 열 수 없습니다). 표는 이전 그대로입니다"
        }
        NoticeOutsideWord::NothingToReload => "새 표에는 다시 읽을 파일이 없습니다",
    }
}

/// 書き出しの知らせ。
const fn export(word: NoticeExportWord) -> &'static str {
    match word {
        NoticeExportWord::Written => "내보냈습니다({0}) · 현재 파일은 그대로입니다",
        NoticeExportWord::Busy => "내보내는 중입니다. 끝날 때까지 편집할 수 없습니다",
        NoticeExportWord::Unrepresentable => {
            "{0} 인코딩으로 나타낼 수 없는 글자가 있는 셀이 {1}개 있어 내보내지 않았습니다(첫 번째 셀로 이동했습니다)"
        }
        NoticeExportWord::SameFile => {
            "내보낼 위치가 현재 파일과 같습니다. 다른 이름을 지정해 주세요(내보내지 않았습니다)"
        }
        NoticeExportWord::Cancelled => "내보내기를 취소했습니다. 내보낼 파일은 만들지 않았습니다",
        NoticeExportWord::NoSpace => {
            "내보낼 위치의 여유 공간이 부족해 내보내지 않았습니다(필요 {0} · 여유 {1})"
        }
        NoticeExportWord::Locked => {
            "내보낼 파일이 다른 앱에서 열려 있어 내보내지 못했습니다(닫은 뒤 다시 시도해 주세요)"
        }
        NoticeExportWord::ChangedOutside => {
            "내보내는 동안 파일이 외부에서 변경되어 내보내기를 중단했습니다"
        }
        NoticeExportWord::Unplannable => {
            "읽을 수 없는 행이나 너무 긴 행이 있어 내보내지 못했습니다"
        }
        NoticeExportWord::Failed => "내보내지 못했습니다",
    }
}

/// 選んだ範囲の集計の文。
const fn totals(word: NoticeTotalsWord) -> &'static str {
    match word {
        NoticeTotalsWord::Estimate => "추정",
        NoticeTotalsWord::DetailLimit => "집계 한도 초과",
        NoticeTotalsWord::Selection => "선택 범위",
        NoticeTotalsWord::ChooseCells => "범위 또는 열을 선택하세요",
        NoticeTotalsWord::Counting => "합계를 계산하는 중 {0}%(Esc로 중지)",
        NoticeTotalsWord::Stopped => "합계 계산을 중지했습니다",
        NoticeTotalsWord::Failed => "합계를 계산하지 못했습니다",
        NoticeTotalsWord::Truncated => "긴 행 전체를 읽을 수 없어 합계를 계산할 수 없습니다",
        NoticeTotalsWord::RaggedHead => "열 수가 다른 행",
        NoticeTotalsWord::RaggedRows => "열 수가 다른 행 {0}개 포함",
        NoticeTotalsWord::Count => "개수 {0}",
        NoticeTotalsWord::AllRows => "{0} (전체 행)",
        NoticeTotalsWord::VisibleRows => "{0} (표시된 행)",
        NoticeTotalsWord::Numbers => "숫자 {0}개",
        NoticeTotalsWord::NoNumbers => "숫자 없음",
        NoticeTotalsWord::MixedCurrencies => "⚠ 엔과 달러가 섞여 있습니다",
        NoticeTotalsWord::Sum => "합계 {0}",
        NoticeTotalsWord::Overflow => "자릿수 초과",
        NoticeTotalsWord::Median => "중앙값 {0}",
        NoticeTotalsWord::Quartile => "제{0}사분위수 {1}",
        NoticeTotalsWord::Histogram => "히스토그램",
        NoticeTotalsWord::QuartileLimit => "정확한 사분위수와 히스토그램은 숫자 {0}개까지",
        NoticeTotalsWord::Average => "평균 {0}",
        NoticeTotalsWord::Range => "범위 {0}~{1}",
        NoticeTotalsWord::Rewritten => "다른 표기로 읽은 수 {0}",
        NoticeTotalsWord::NotNumbers => "숫자 아님 {0}",
        NoticeTotalsWord::Empties => "빈 셀 {0}",
    }
}

/// 式のファイルの知らせ。
const fn sheet(word: NoticeSheetWord) -> &'static str {
    match word {
        NoticeSheetWord::NoFormulas => "수식으로 만든 열이 없습니다",
        NoticeSheetWord::Empty => "수식 파일에 수식이 없습니다",
        NoticeSheetWord::Form => {
            "수식 파일의 {0}번째 줄을 읽을 수 없습니다(이름 = 수식 형식으로 쓰세요)"
        }
        NoticeSheetWord::Name => "수식 파일의 {0}번째 줄: 같은 이름의 열이 이미 있습니다",
        NoticeSheetWord::Formula => "수식 파일의 {0}번째 줄의 수식을 읽을 수 없습니다: {1}",
        NoticeSheetWord::Cycle => "수식 파일의 {0}번째 줄에 순환 참조가 있습니다",
        NoticeSheetWord::Read => "수식 파일에서 {0}개 열을 추가했습니다(Ctrl+Z 로 되돌리기)",
        NoticeSheetWord::Written => "수식 {0}개를 내보냈습니다",
        NoticeSheetWord::Unwritable => "수식 파일에 쓸 수 없습니다",
        NoticeSheetWord::TooLarge => "수식 파일이 너무 커서 내보낼 수 없습니다",
        NoticeSheetWord::Unreadable => "수식 파일을 읽을 수 없습니다(UTF-8 텍스트, 1 MB 까지)",
        NoticeSheetWord::Source => "열려 있는 표의 파일에는 수식을 내보낼 수 없습니다",
    }
}
