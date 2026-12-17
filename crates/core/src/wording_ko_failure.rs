//! 文言の表: 韓国語の失敗の文と OS の画面の語（ADR 0011 の決定 2）。

use crate::desktop_word::DesktopWord;
use crate::failure_check_word::FailureCheckWord;
use crate::failure_save_word::FailureSaveWord;
use crate::failure_start_word::FailureStartWord;
use crate::failure_word::FailureWord;

/// 失敗の文の語 `word` の韓国語の型紙。
pub(crate) const fn text(word: FailureWord) -> &'static str {
    match word {
        FailureWord::Save(word) => save(word),
        FailureWord::Start(word) => start(word),
        FailureWord::Check(word) => check(word),
    }
}

/// 保存と書き出しができなかった理由の文（Windows はメッセージの窓・X11 は端末）。
const fn save(word: FailureSaveWord) -> &'static str {
    match word {
        FailureSaveWord::SourceUnreadable => {
            "파일을 읽지 못했습니다. 파일은 변경하지 않았습니다(자세한 내용: {0})"
        }
        FailureSaveWord::WriteFailed => "출력을 쓰지 못했습니다(자세한 내용: {0})",
        FailureSaveWord::PlanFailed => {
            "저장을 준비하지 못했습니다. 파일은 원래 그대로입니다(자세한 내용: {0})"
        }
        FailureSaveWord::NoFileYet => {
            "새 표에는 아직 파일이 없습니다. Ctrl+Shift+S로 이름을 지정해 저장해 주세요"
        }
        FailureSaveWord::Unrepresentable => {
            "“{0}” 문자를 파일의 인코딩으로 나타낼 수 없어 저장하지 못했습니다. 파일은 원래 그대로입니다"
        }
        FailureSaveWord::ReplaceInterrupted => {
            "파일 교체가 도중에 멈췄습니다. 새 내용은 {0}에 남겨 두었습니다"
        }
        FailureSaveWord::ReplaceFailed => {
            "파일을 교체하지 못했습니다. 파일은 원래 그대로입니다(자세한 내용: {0})"
        }
        FailureSaveWord::ChangedOutside => {
            "파일을 연 뒤 다른 앱에서 파일이 변경되어 덮어쓰지 않았습니다"
        }
        FailureSaveWord::Blocked => {
            "다른 앱에서 파일이 열려 있어 저장하지 않았습니다. 파일은 원래 그대로입니다"
        }
        FailureSaveWord::Cancelled => "저장을 취소했습니다. 파일은 원래 그대로입니다",
        FailureSaveWord::NoSpace => {
            "저장 위치의 여유 공간이 부족해 저장하지 않았습니다(필요 {0}바이트 · 여유 {1}바이트). 파일은 원래 그대로입니다"
        }
        FailureSaveWord::UnrepresentableCells => {
            "선택한 인코딩으로 나타낼 수 없는 문자가 있는 셀이 {0}개 있어 내보내지 않았습니다(첫 번째는 {1}행 {2}열)"
        }
        FailureSaveWord::SameAsSource => "내보낼 위치가 현재 파일과 같아 내보내지 않았습니다",
        FailureSaveWord::Other => "저장하지 못했습니다(자세한 내용: {0})",
    }
}

/// 開く・窓を出すことができなかった理由の文と、開く前の問い（Windows はメッセージの窓・X11 は端末）。
const fn start(word: FailureStartWord) -> &'static str {
    match word {
        FailureStartWord::FileUnreadable => {
            "파일을 열지 못했습니다. 파일은 변경하지 않았습니다(자세한 내용: {0})"
        }
        FailureStartWord::NoSuchTheme => {
            "“{0}” 테마가 없습니다(기본 제공되는 125개 이름 중에서 선택해 주세요)"
        }
        FailureStartWord::WindowFailed => {
            "시작하지 못했습니다(창을 열 수 없습니다). 파일은 변경하지 않았습니다(자세한 내용: {0})"
        }
        FailureStartWord::IndexFailed => {
            "파일 읽기를 시작하지 못했습니다. 파일은 변경하지 않았습니다(자세한 내용: {0})"
        }
        FailureStartWord::TickerFailed => {
            "시작하지 못했습니다(내부 타이머를 시작할 수 없습니다). 파일은 변경하지 않았습니다(자세한 내용: {0})"
        }
        FailureStartWord::WindowStopped => "창 처리가 멈춰 앱을 종료합니다(자세한 내용: {0})",
        FailureStartWord::LooksBinary => {
            "{0}은(는) 텍스트 파일이 아닌 것 같습니다(NUL 바이트가 있습니다 · Excel 통합 문서나 이미지일 수 있습니다).\n그래도 표로 여시겠습니까? (파일은 변경하지 않습니다)"
        }
        FailureStartWord::SettingsUnreadable => {
            "설정을 읽지 못해 기본 설정으로 엽니다(설정 파일은 고쳐 쓰지 않습니다 · 자세한 내용: {0})"
        }
        FailureStartWord::NoSettingsPlace => {
            "설정을 둘 위치가 없어 이번 실행에서 바꾼 설정은 저장되지 않습니다(자세한 내용: {0})"
        }
        FailureStartWord::NewWindowFailed => "새 표의 창을 열지 못했습니다: {0}",
        FailureStartWord::ReopenAfterSaveAsFailed => {
            "다른 이름으로 저장한 뒤 그 파일을 열지 못했습니다: {0}"
        }
        FailureStartWord::ReopenAfterSaveFailed => "저장한 뒤 파일을 다시 열지 못했습니다: {0}",
        FailureStartWord::DroppedWindowFailed => {
            "끌어다 놓은 파일의 창을 열지 못했습니다: {0}: {1}"
        }
    }
}

/// 文字コードの問題の一覧の検査ができなかった理由の文（一覧の段に出す）。
const fn check(word: FailureCheckWord) -> &'static str {
    match word {
        FailureCheckWord::NumberExhausted => "검사를 시작하지 못했습니다. 앱을 다시 시작해 주세요",
        FailureCheckWord::Cancelled => "검사를 취소했습니다",
        FailureCheckWord::SourceChanged => {
            "앱 밖에서 파일이 변경되었습니다. F5로 다시 읽은 뒤 한 번 더 검사해 주세요"
        }
        FailureCheckWord::NotStarted => {
            "검사를 시작하지 못했습니다. 목록을 다시 열어 주세요(자세한 내용: {0})"
        }
        FailureCheckWord::Incomplete => "검사를 끝내지 못했습니다. 목록을 다시 열어 주세요",
        FailureCheckWord::SourceUnreadableReopen => {
            "파일을 읽지 못했습니다. 목록을 다시 열어 주세요"
        }
        FailureCheckWord::RowTooLong => "{0}행이 너무 길어 읽을 수 없어 전체를 검사하지 못했습니다",
        FailureCheckWord::SourceUnreadableReload => {
            "파일을 읽지 못했습니다. F5로 다시 읽은 뒤 한 번 더 검사해 주세요"
        }
        FailureCheckWord::ValuesFailed => "표의 값을 검사하지 못했습니다. 목록을 다시 열어 주세요",
        FailureCheckWord::TableChanged => {
            "검사하는 동안 표가 바뀌었습니다. 목록을 다시 열어 주세요"
        }
        FailureCheckWord::RowUnreadable => {
            "행을 읽지 못했습니다. F5로 다시 읽은 뒤 한 번 더 검사해 주세요(자세한 내용: {0})"
        }
    }
}

/// OS の画面（ファイルを選ぶ画面）に渡す語と、まだファイルの無い表の名前。
pub(crate) const fn desktop(word: DesktopWord) -> &'static str {
    match word {
        DesktopWord::ChecksSaveTitle => "새 파일에 검사 규칙 저장",
        DesktopWord::ChecksOpenTitle => "검사 규칙 열기",
        DesktopWord::FilterChecks => "검사 규칙",
        DesktopWord::RunRecordOpenTitle => "비교할 실행 기록 선택",
        DesktopWord::RecipeOpenTitle => "적용할 절차 파일 선택",
        DesktopWord::RecipeSaveTitle => "절차를 새 파일에 저장",
        DesktopWord::FilterRecipes => "절차",
        DesktopWord::FilterRunRecords => "실행 기록",
        DesktopWord::OpenTitle => "열기 — NeNe Ledger",
        DesktopWord::SaveAsTitle => "다른 이름으로 저장 — NeNe Ledger",
        DesktopWord::ExportTitle => "내보낼 위치 — NeNe Ledger",
        DesktopWord::FilterTables => "CSV, TSV, 텍스트",
        DesktopWord::FilterTsvText => "TSV, 텍스트",
        DesktopWord::FilterAll => "모든 파일",
        DesktopWord::Untitled => "제목 없음",
        DesktopWord::ExportSuffix => "내보내기",
        DesktopWord::FormulaExportTitle => "수식을 내보낼 위치 — NeNe Ledger",
        DesktopWord::FormulaImportTitle => "가져올 수식 파일 — NeNe Ledger",
        DesktopWord::FilterFormulas => "수식 파일",
    }
}
