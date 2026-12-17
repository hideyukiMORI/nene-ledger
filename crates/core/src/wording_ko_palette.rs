//! 文言の表: 한국어のパレット（見出し・欄の案内・段の文）（ADR 0011 の決定 2）。

use crate::column_menu_word::ColumnMenuWord;
use crate::formula_blank::FormulaBlank;
use crate::formula_fault::FormulaFault;
use crate::palette_about_word::PaletteAboutWord;
use crate::palette_aspect_word::PaletteAspectWord;
use crate::palette_columns_word::PaletteColumnsWord;
use crate::palette_compare_word::PaletteCompareWord;
use crate::palette_encoding_word::PaletteEncodingWord;
use crate::palette_export_word::PaletteExportWord;
use crate::palette_field_word::PaletteFieldWord;
use crate::palette_find_word::PaletteFindWord;
use crate::palette_formula_word::PaletteFormulaWord;
use crate::palette_group_word::PaletteGroupWord;
use crate::palette_heading_word::PaletteHeadingWord;
use crate::palette_hint_word::PaletteHintWord;
use crate::palette_key_word::PaletteKeyWord;
use crate::palette_procedure_fault_word::PaletteProcedureFaultWord;
use crate::palette_procedure_word::PaletteProcedureWord;
use crate::palette_reading_word::PaletteReadingWord;
use crate::palette_repair_word::PaletteRepairWord;
use crate::palette_row_word::PaletteRowWord;
use crate::palette_run_item_word::PaletteRunItemWord;
use crate::palette_split_word::PaletteSplitWord;
use crate::palette_structure_word::PaletteStructureWord;
use crate::palette_sum_word::PaletteSumWord;
use crate::palette_word::PaletteWord;
use crate::validation_word::ValidationWord;
use crate::vim_help_word::VimHelpWord;

/// 語 `word` の한국어の型紙。
pub(crate) const fn text(word: PaletteWord) -> &'static str {
    match word {
        PaletteWord::ColumnMenu(word) => column_menu(word),
        PaletteWord::Validation(word) => validation(word),
        PaletteWord::Theme => "색 테마",
        PaletteWord::Heading(word) => heading(word),
        PaletteWord::Field(word) => field(word),
        PaletteWord::Columns(word) => columns(word),
        PaletteWord::Formula(word) => formula(word),
        PaletteWord::Fault(word) => fault(word),
        PaletteWord::Blank(word) => blank(word),
        PaletteWord::Find(word) => find(word),
        PaletteWord::Hint(word) => hint(word),
        PaletteWord::Vim(word) => vim_help(word),
        PaletteWord::Row(word) => row(word),
        PaletteWord::Reading(word) => reading(word),
        PaletteWord::Aspect(word) => aspect(word),
        PaletteWord::Export(word) => export(word),
        PaletteWord::Key(word) => key(word),
        PaletteWord::About(word) => about(word),
        PaletteWord::Encoding(word) => encoding(word),
        PaletteWord::Repair(word) => repair(word),
        PaletteWord::Structure(word) => structure(word),
        PaletteWord::Split(word) => split(word),
        PaletteWord::Sum(word) => sum(word),
        PaletteWord::Compare(word) => compare(word),
        PaletteWord::RunItem(word) => run_item(word),
        PaletteWord::Procedure(word) => procedure(word),
        PaletteWord::ProcedureFault(word) => procedure_fault(word),
        PaletteWord::Group(word) => group(word),
    }
}

/// 何も打っていない操作の一覧の見出し。
const fn heading(word: PaletteHeadingWord) -> &'static str {
    match word {
        PaletteHeadingWord::Recent => "최근 사용한 작업",
        PaletteHeadingWord::Frequent => "자주 사용",
        PaletteHeadingWord::File => "파일",
        PaletteHeadingWord::Find => "찾기 및 바꾸기",
        PaletteHeadingWord::Edit => "편집",
        PaletteHeadingWord::RowsColumns => "행과 열",
        PaletteHeadingWord::MoveSelect => "이동 및 선택",
        PaletteHeadingWord::Reading => "읽는 방식·인코딩(글자가 깨질 때)",
        PaletteHeadingWord::View => "보기",
        PaletteHeadingWord::Help => "도움말",
        PaletteHeadingWord::Categories => "분류에서 선택",
    }
}

/// 欄が空のときの案内。
const fn field(word: PaletteFieldWord) -> &'static str {
    match word {
        PaletteFieldWord::Commands => "하려는 일을 입력해 찾기(예: 저장, 바꾸기, 인코딩)",
        PaletteFieldWord::GoTo => "행 번호(예: 1200, 열도 지정하려면 1200,3)",
        PaletteFieldWord::Find => "찾을 내용(Enter 다음, Shift+Enter 이전)",
        PaletteFieldWord::SavePath => "저장할 파일 경로(예: /srv/data/table.csv)",
        PaletteFieldWord::ExportPath => "내보낼 파일 경로(예: /srv/data/table-export.csv)",
        PaletteFieldWord::RoundtripSave => "저장을 계속할까요? (↑ ↓ 선택, Enter 확인)",
        PaletteFieldWord::RoundtripExport => "내보내기를 계속할까요? (↑ ↓ 선택, Enter 확인)",
        PaletteFieldWord::Export => "내보낼 형식 선택(↑ ↓ 항목 · ← → 값)",
        PaletteFieldWord::Keys => "키나 작업 이름으로 좁히기(예: ctrl, shift, 복사)",
        PaletteFieldWord::About => "이 앱 정보(Esc로 닫기)",
        PaletteFieldWord::Problems => "문제 목록(Enter로 첫 행으로 이동)",
        PaletteFieldWord::EncodingIssues => "인코딩 문제(Enter 이동, Esc 중지)",
        PaletteFieldWord::Themes => "색 테마 이름을 영문자로 입력(예: solarized)",
        PaletteFieldWord::Candidates => "영문자로 좁히기(예: tab, comma). 감지 점수가 높은 순",
    }
}

/// 式で列を作る段の文。
const fn formula(word: PaletteFormulaWord) -> &'static str {
    match word {
        PaletteFormulaWord::Argument => "{0} · {1}번째 인수 · {2}",
        PaletteFormulaWord::Condition => "조건",
        PaletteFormulaWord::WhenTrue => "참일 때 값",
        PaletteFormulaWord::WhenFalse => "거짓일 때 값",
        PaletteFormulaWord::Number => "숫자",
        PaletteFormulaWord::Digits => "반올림 자릿수",
        PaletteFormulaWord::Value => "값",
        PaletteFormulaWord::Fallback => "빈 셀일 때 값(선택 사항)",
        PaletteFormulaWord::TextValue => "문자열",
        PaletteFormulaWord::Characters => "문자 수(선택 사항)",
        PaletteFormulaWord::WithTax => "세금 포함 · {0}",
        PaletteFormulaWord::Multiply => "비율 곱하기 · {0}",
        PaletteFormulaWord::JoinColumns => "두 열 연결 · {0}",
        PaletteFormulaWord::Complete => "Tab으로 삽입 · {0}",
        PaletteFormulaWord::RewriteHint => "Enter 로 이 열 다시 쓰기 · Tab: 오른쪽에 새 열",
        PaletteFormulaWord::BesideHint => "Enter 로 오른쪽에 새 열 추가 · Tab: 이 열 다시 쓰기",
        PaletteFormulaWord::Field => "수식(예: 합계 = ROUNDDOWN([단가]*110%, 0))",
        PaletteFormulaWord::Hint => "Enter 로 오른쪽에 열 추가 · 빈 셀은 0 이 아님(NZ([열]) 로 0)",
        PaletteFormulaWord::Empty => "입력하면 보이는 행 미리 보기 · ↑ 기록 · [열]? 서식",
        PaletteFormulaWord::Name => "계산{0}",
        PaletteFormulaWord::At => "{0}번째 문자: {1}",
        PaletteFormulaWord::Blank => "(빈 결과: {0})",
    }
}

/// 式が読めなかった理由。
const fn fault(word: FormulaFault) -> &'static str {
    match word {
        FormulaFault::Empty => "수식을 입력하세요",
        FormulaFault::TooLong => "수식이 너무 깁니다(1,000자까지)",
        FormulaFault::TooDeep => "괄호나 함수가 너무 깊게 중첩되었습니다(32단계까지)",
        FormulaFault::Unexpected => "여기에 올 수 없는 문자이거나 수식이 중간에 끝났습니다",
        FormulaFault::UnclosedText => "문자열의 닫는 \" 가 없습니다",
        FormulaFault::UnclosedColumn => "열의 닫는 ] 가 없습니다",
        FormulaFault::UnknownColumn => "그 이름의 열이 없습니다([#3] 처럼 번호로도 됩니다)",
        FormulaFault::AmbiguousColumn => {
            "같은 이름의 열이 둘 이상 있습니다([#3] 처럼 번호로 지정하세요)"
        }
        FormulaFault::UnknownFunction => {
            "알 수 없는 함수입니다(IF, AND, OR, NOT, ROUND, ROUNDDOWN, ROUNDUP, NZ, LEFT)"
        }
        FormulaFault::Arguments => "함수의 인수 개수가 맞지 않습니다",
        FormulaFault::BadNumber => "숫자로 읽을 수 없습니다",
        FormulaFault::Percent => "% 는 110% 처럼 숫자 뒤에만 붙일 수 있습니다",
        FormulaFault::Power => "^(거듭제곱)는 사용할 수 없습니다",
        FormulaFault::Chain => "비교는 이어서 쓸 수 없습니다(AND 를 사용하세요)",
        FormulaFault::Truth => {
            "조건(TRUE/FALSE)은 숫자나 문자열로 쓸 수 없습니다. 조건 자리에는 비교를 넣습니다"
        }
        FormulaFault::Compare => "이 조합은 비교할 수 없습니다(문자열과 숫자, 문자열끼리의 대소)",
    }
}

/// 式の結果が空になる理由の呼び名。
const fn blank(word: FormulaBlank) -> &'static str {
    match word {
        FormulaBlank::Empty => "빈 셀",
        FormulaBlank::Unreadable => "숫자로 읽을 수 없는 값",
        FormulaBlank::DivideByZero => "0 으로 나눔",
        FormulaBlank::Overflow => "자릿수 초과",
        FormulaBlank::Argument => "잘못된 인수",
    }
}

/// 列の分割と結合の段の文。
const fn columns(word: PaletteColumnsWord) -> &'static str {
    match word {
        PaletteColumnsWord::SplitLiteral => "나눌 기준이 될 구분 기호(예: - 또는 공백)",
        PaletteColumnsWord::SplitPattern => "나눌 위치의 정규식(예: [-/년월])",
        PaletteColumnsWord::SplitWidths => "글자 수를 쉼표로 구분해 입력(예: 3,5,2)",
        PaletteColumnsWord::Join => "사이에 넣을 구분 기호(비워 두어도 됨)",
        PaletteColumnsWord::SplitHint => {
            "Enter로 오른쪽에 열 추가(원래 열은 남음) · Tab으로 나누는 방식 전환: {0}"
        }
        PaletteColumnsWord::JoinHint => {
            "Enter로 선택한 열을 합친 열 하나를 오른쪽에 추가(원래 열은 남음)"
        }
        PaletteColumnsWord::SplitEmpty => "입력하면 보이는 행이 어떻게 나뉘는지 여기에 표시됩니다",
        PaletteColumnsWord::JoinEmpty => "구분 기호를 입력하지 않으면 그대로 이어 붙입니다",
    }
}

/// 探す段と置換の段の文。
const fn find(word: PaletteFindWord) -> &'static str {
    match word {
        PaletteFindWord::MatchCase => "대소문자 구분",
        PaletteFindWord::WholeCell => "셀 전체",
        PaletteFindWord::Regex => "정규식",
        PaletteFindWord::MatchWidth => "전각/반각 구분",
        PaletteFindWord::MatchKana => "히라가나/가타카나 구분",
        PaletteFindWord::FindLabel => "찾기",
        PaletteFindWord::ReplaceLabel => "바꾸기",
        PaletteFindWord::FindText => "찾을 내용",
        PaletteFindWord::ReplaceText => "바꿀 내용(비워 두면 찾은 부분을 지움)",
        PaletteFindWord::BrokenRegex => "잘못된 정규식",
        PaletteFindWord::ReplaceScoped => "{0} · Enter 바꾸고 다음으로 · Alt+A 모두 바꾸기",
        PaletteFindWord::ReplaceKeys => {
            "Enter 바꾸고 다음으로 · Alt+A 모두 바꾸기 · Tab 입력란 전환"
        }
    }
}

/// 欄の下の案内と、候補の所に出す 1 行。
const fn hint(word: PaletteHintWord) -> &'static str {
    match word {
        PaletteHintWord::Print => "인쇄",
        PaletteHintWord::TryTheme => "Enter로 적용 · Esc로 취소 · 미리 보기: {0}",
        PaletteHintWord::TryReopen => "Enter로 다시 열기 · Esc로 취소 · 미리 보기: {0}",
        PaletteHintWord::ExportTurn => "Enter 또는 ← →로 값 바꾸기 · 현재 파일은 바뀌지 않습니다",
        PaletteHintWord::ExportChoose => "Enter로 내보낼 위치 선택 · 현재 파일은 바뀌지 않습니다",
        PaletteHintWord::RoundtripCells => {
            "다시 읽으면 글자가 바뀔 수 있음: 셀 {0}개(엔화 기호, 윗줄 등)"
        }
        PaletteHintWord::GoToHelp => "행 번호를 숫자로 입력(열도 지정하려면 1200,3)",
        PaletteHintWord::GoToRow => "Enter로 {0}행으로 이동",
        PaletteHintWord::GoToCell => "Enter로 {0}행 · {1}열로 이동",
        PaletteHintWord::Overwrite => {
            "이 파일은 이미 있습니다. Enter를 한 번 더 누르면 덮어씁니다 · Esc로 취소"
        }
        PaletteHintWord::SaveHere => "Enter로 이 경로에 다른 이름으로 저장(형식과 인코딩은 그대로)",
        PaletteHintWord::ExportHere => "Enter로 내보내기({0})",
        PaletteHintWord::NoMatch => "“{0}”에 맞는 {1} 없음",
        PaletteHintWord::Planned => "“{0}” 기능은 아직 없습니다(이후 버전에 추가할 예정입니다)",
    }
}

/// 候補の行の名前・右の字・候補の呼び名。
const fn row(word: PaletteRowWord) -> &'static str {
    match word {
        PaletteRowWord::Command => "작업",
        PaletteRowWord::Key => "키",
        PaletteRowWord::Line => "줄",
        PaletteRowWord::Kind => "종류",
        PaletteRowWord::Problem => "문제",
        PaletteRowWord::Language => "언어",
        PaletteRowWord::Candidate => "후보",
        PaletteRowWord::Light => "라이트",
        PaletteRowWord::Dark => "다크",
        PaletteRowWord::CurrentTheme => "현재 색 테마 · {0}",
        PaletteRowWord::Count => "{0}건",
        PaletteRowWord::InspectEncoding => "취소하고 문제 목록 열기",
        PaletteRowWord::EnterToGo => "Enter로 이동",
        PaletteRowWord::Score => "{0}% · {1}열",
        PaletteRowWord::RoundtripSave => "글자가 바뀔 수 있음을 확인하고 저장",
        PaletteRowWord::RoundtripSaveStop => "저장 취소",
        PaletteRowWord::RoundtripExport => "글자가 바뀔 수 있음을 확인하고 내보내기",
        PaletteRowWord::RoundtripExportStop => "내보내기 취소",
        PaletteRowWord::Back => "뒤로",
    }
}

/// 読み方の候補の名前。
const fn reading(word: PaletteReadingWord) -> &'static str {
    match word {
        PaletteReadingWord::UnclosedToEnd => "파일 끝까지 하나의 셀로 읽기(기본값, RFC 4180)",
        PaletteReadingWord::UnclosedLiteral => {
            "닫히지 않은 따옴표를 일반 문자로 읽기(그 뒤는 평소대로 나눔)"
        }
        PaletteReadingWord::NoHeader => "머리글 없음",
        PaletteReadingWord::HeaderOne => "{0}행이 머리글",
        PaletteReadingWord::HeaderRange => "{0}~{1}행이 머리글",
        PaletteReadingWord::QuoteRfc => "따옴표 안의 \"\"는 따옴표(RFC 4180)",
        PaletteReadingWord::QuoteSingle => "작은따옴표(')로 감싸기",
        PaletteReadingWord::QuoteOther => "{0} 문자로 감싸고 {0}{0} 문자로 {0} 표시",
        PaletteReadingWord::QuoteBackslash => "따옴표 안에서 \\ 문자로 이스케이프",
        PaletteReadingWord::QuoteOtherBackslash => {
            "{0} 문자로 감싸고 안에서는 \\ 문자로 이스케이프"
        }
        PaletteReadingWord::NoQuoteBackslash => "따옴표 없음, \\ 문자로 이스케이프",
        PaletteReadingWord::Plain => "따옴표도 이스케이프도 사용 안 함",
        PaletteReadingWord::Dialect => "{0}, {1}",
        PaletteReadingWord::Current => "현재 읽는 방식",
    }
}

/// 読み方の面ごとの欄の案内・呼び名と、文字コードの注。
const fn aspect(word: PaletteAspectWord) -> &'static str {
    match word {
        PaletteAspectWord::NoteJis => "JIS X 0201/0208 확장 없음",
        PaletteAspectWord::FilterDelimiter => {
            "영문자로 좁히거나 구분 기호 한 글자 입력(예: tab, #)"
        }
        PaletteAspectWord::FilterEncoding => "영문자로 좁히기(예: sjis, utf8)",
        PaletteAspectWord::FilterQuoting => "영문자로 좁히기(예: single)",
        PaletteAspectWord::FilterHeader => "행 번호로 좁히기(예: 2, 2-3)",
        PaletteAspectWord::FilterUnclosed => "영문자로 좁히기(예: literal)",
        PaletteAspectWord::Encoding => "인코딩",
        PaletteAspectWord::Delimiter => "구분 기호",
        PaletteAspectWord::Quoting => "따옴표 처리 방식",
        PaletteAspectWord::HeaderRow => "머리글 행",
        PaletteAspectWord::UnclosedQuote => "닫히지 않은 따옴표를 읽는 방식",
        PaletteAspectWord::NoteUtf8 => "대부분의 도구에서 표준",
        PaletteAspectWord::NoteUtf8Bom => "Excel에서 열 수 있는 UTF-8",
        PaletteAspectWord::NoteShiftJis => "Windows·Excel의 일본어",
        PaletteAspectWord::NoteEucJp => "예전 Unix의 일본어",
        PaletteAspectWord::NoteWindows1252 => "서유럽어 Windows",
        PaletteAspectWord::NoteUtf16 => "Excel의 유니코드 텍스트",
    }
}

/// 書き出しの段の文。
const fn export(word: PaletteExportWord) -> &'static str {
    match word {
        PaletteExportWord::Template => "지정 순서로 왼쪽 열을 선택하고 내보내기 설정 열기",
        PaletteExportWord::TemplateRepeated => "{0}번째 이름 중복",
        PaletteExportWord::TemplateAmbiguous => "{0}번째 이름과 일치하는 열이 여러 개입니다",
        PaletteExportWord::TemplateMissing => "{0}번째 이름과 일치하는 열이 없습니다",
        PaletteExportWord::SaveCount => "출력 {0}행   추가 {1}   삭제 {2}",
        PaletteExportWord::SaveOrder => "원본 행 순서 변경",
        PaletteExportWord::SaveSchema => "열 구성 변경",
        PaletteExportWord::SaveCells => "변경 {0}행 (숨김 {1}행)   {2}셀",
        PaletteExportWord::SaveExamples => "원본 행과 열  {0}",
        PaletteExportWord::SaveBreaks => "원본 줄 바꿈 {0}   추가 행 {1}",
        PaletteExportWord::MatchScope => "저장 전 편집 포함 전체 행   왼쪽 / 오른쪽",
        PaletteExportWord::MatchEqual => "일치",
        PaletteExportWord::MatchChanged => "변경",
        PaletteExportWord::MatchLeft => "왼쪽만",
        PaletteExportWord::MatchRight => "오른쪽만",
        PaletteExportWord::MatchDuplicate => "중복 · 후보 확인",
        PaletteExportWord::MatchMissing => "키 누락",
        PaletteExportWord::MatchLimit => "비교 한도 초과",
        PaletteExportWord::MatchHelp => "다른 표를 열고 저장 순서의 열 번호를 지정하세요",
        PaletteExportWord::MatchTotal => "입력 행",
        PaletteExportWord::MatchKeys => "↓ 예외   Ctrl+Shift+S CSV",
        PaletteExportWord::MatchJump => "↑↓ 예외   ← 왼쪽 행   → 오른쪽 행   Tab 열",
        PaletteExportWord::MatchSave => "예외 CSV 새로 만들기   Enter / Esc",
        PaletteExportWord::MatchSaved => "내보내기 완료",
        PaletteExportWord::MatchFailed => "내보낼 수 없습니다. 기존 파일은 그대로입니다",
        PaletteExportWord::MatchAdded => "추가 행",
        PaletteExportWord::MatchAbsent => "셀 없음",
        PaletteExportWord::TemplateWait => "머리글과 표시 행, 색인 완료를 확인하세요",
        PaletteExportWord::Tab => "탭",
        PaletteExportWord::Semicolon => "세미콜론",
        PaletteExportWord::Pipe => "세로 막대",
        PaletteExportWord::Comma => "쉼표",
        PaletteExportWord::AsNeeded => "필요할 때만",
        PaletteExportWord::AllCells => "모든 셀",
        PaletteExportWord::Describe => "{0} · {1} · {2} · 따옴표 {3}",
        PaletteExportWord::Encoding => "인코딩",
        PaletteExportWord::Delimiter => "구분 기호",
        PaletteExportWord::LineBreak => "줄 바꿈",
        PaletteExportWord::Quotes => "따옴표",
        PaletteExportWord::Rows => "행",
        PaletteExportWord::AllRows => "전체 · 저장 순서",
        PaletteExportWord::Selection => "선택 영역",
        PaletteExportWord::SelectedColumns => "머리글 포함 선택 열",
        PaletteExportWord::VisibleRows => "표시된 행 · 표시 순서",
        PaletteExportWord::Write => "이 형식으로 내보내기…",
    }
}

/// キーの一覧に出す、パレットに無い操作の名前。
const fn key(word: PaletteKeyWord) -> &'static str {
    match word {
        PaletteKeyWord::MoveCursor => "커서 이동",
        PaletteKeyWord::ExtendSelection => "선택 범위 확장",
        PaletteKeyWord::Page => "한 화면씩 이동",
        PaletteKeyWord::RowEnds => "행의 양 끝으로 이동",
        PaletteKeyWord::ExtendClick => "클릭한 셀까지 선택 범위 확장",
        PaletteKeyWord::AddRange => "떨어진 범위 추가",
        PaletteKeyWord::Sideways => "가로로 이동",
        PaletteKeyWord::WheelZoom => "글자 크기 바꾸기",
        PaletteKeyWord::NextTheme => "다음 색 테마 미리 보기",
        PaletteKeyWord::PreviousTheme => "이전 색 테마 미리 보기",
        PaletteKeyWord::Palette => "명령 팔레트 열기",
        PaletteKeyWord::Cancel => "취소·원래대로",
        PaletteKeyWord::EditCell => "셀 내용을 이어서 편집(입력/편집 모드 전환)",
        PaletteKeyWord::SwitchTyping => "입력 위치를 셀과 세부 정보 창 사이에서 전환",
        PaletteKeyWord::ClearCell => "셀 비우기",
        PaletteKeyWord::BreakLine => "셀 안에서 줄 바꿈",
        PaletteKeyWord::FillSelection => "선택한 범위의 모든 셀에 입력",
        PaletteKeyWord::Advance => "입력을 마치고 오른쪽·왼쪽·위로 이동",
    }
}

/// 「このアプリについて」の行。
const fn about(word: PaletteAboutWord) -> &'static str {
    match word {
        PaletteAboutWord::License => "사용은 자유 · 수정 시 저작자 표시 필수",
        PaletteAboutWord::Distribution => "배포는 무상 · 판매 금지",
        PaletteAboutWord::Warranty => {
            "무보증(NeNe Ledger License 1.0 · LicenseRef-NeNe-Ledger-1.0)"
        }
        PaletteAboutWord::Notices => {
            "전문은 LICENSE, 구성 요소의 저작권 표시는 THIRD-PARTY-NOTICES.txt"
        }
    }
}

/// 文字コードの問題の一覧の文。
const fn encoding(word: PaletteEncodingWord) -> &'static str {
    match word {
        PaletteEncodingWord::ScopeSave => "저장할 편집된 셀",
        PaletteEncodingWord::ScopeExport => "내보낼 표 전체",
        PaletteEncodingWord::Counting => "검사 중 · 셀 {0}개 확인 · Esc로 중지",
        PaletteEncodingWord::NoIssues => "인코딩 문제를 찾지 못했습니다",
        PaletteEncodingWord::PageSummary => "{0}–{1} / 셀 {2}개 · 쓸 수 없음 {3} · 글자 바뀜 {4}",
        PaletteEncodingWord::IssueUnrepresentable => "{0}행 · {1}열 · 쓸 수 없음 “{2}” U+{3}",
        PaletteEncodingWord::IssueRoundtrip => "{0}행 · {1}열 · 글자 바뀜 “{2}” U+{3}",
        PaletteEncodingWord::FirstPage => "처음 100건으로",
        PaletteEncodingWord::PreviousPage => "이전 100건으로",
        PaletteEncodingWord::NextPage => "다음 100건으로",
        PaletteEncodingWord::LastPage => "마지막 100건으로",
        PaletteEncodingWord::ContinueSave => "{0} 저장을 계속할까요? (↑ ↓ · Enter 확인)",
        PaletteEncodingWord::ContinueExport => "{0} 내보내기를 계속할까요? (↑ ↓ · Enter 확인)",
        PaletteEncodingWord::HiddenRow => "{1}행 {2}열은 숨겨져 있습니다 · {0}",
        PaletteEncodingWord::InHeader => "{0} · 머리글 {1}행, {2}열",
        PaletteEncodingWord::InTable => "{0} · 표 {1}행, {2}열",
    }
}

/// 文字コードの問題の字の、置き換えの候補の案内。
const fn repair(word: PaletteRepairWord) -> &'static str {
    match word {
        PaletteRepairWord::Readback => "대체 후보 “{0}” U+{1} · 다시 읽은 값",
        PaletteRepairWord::Mapping => "대체 후보 “{0}” U+{1} · 매핑 차이",
        PaletteRepairWord::NoCandidate => "대체 후보 없음",
        PaletteRepairWord::DifferentCharacter => "다른 문자입니다. 같은 뜻인지 확인하세요",
        PaletteRepairWord::KeepWithUtf8 => "원래 글자를 유지하려면 UTF-8로 다른 형식 내보내기",
        PaletteRepairWord::ReceiverDiffers => {
            "받는 쪽 환경에 따라 글자가 달라질 수 있으니 주의하세요"
        }
        PaletteRepairWord::FirstOnly => "첫 번째 문제 문자만 표시. 고친 뒤에도 저장 전에 다시 검사",
        PaletteRepairWord::CopyCandidate => "Ctrl+C로 후보 복사 · 편집·찾아 바꾸기는 Esc 후",
        PaletteRepairWord::MoveOnly => "Enter는 이동만 합니다. 편집·찾아 바꾸기는 Esc 후에",
    }
}

/// 構造の問題の一覧の文。
const fn structure(word: PaletteStructureWord) -> &'static str {
    match word {
        PaletteStructureWord::Columns => "열 수가 머리글과 다름",
        PaletteStructureWord::UnclosedQuote => "따옴표가 닫히지 않음",
        PaletteStructureWord::InvalidEncoding => "인코딩에 맞지 않는 바이트",
        PaletteStructureWord::TrailingQuote => "닫는 따옴표 뒤에 문자가 있음",
        PaletteStructureWord::Unasked => "색인이 만들어지면 구조를 검사합니다",
        PaletteStructureWord::Counting => "구조를 검사하는 중…",
        PaletteStructureWord::Stale => "파일이 외부에서 변경되었습니다. F5로 다시 읽으세요",
        PaletteStructureWord::Failed => "구조를 검사하지 못했습니다. 다시 읽은 뒤 다시 시도하세요",
        PaletteStructureWord::Edited => {
            "저장하지 않은 변경이 있습니다. 저장한 뒤 구조를 다시 검사합니다"
        }
        PaletteStructureWord::PartialUnknown => {
            "일부만 검사 · 머리글의 열 수를 알 수 없어 비교하지 않음"
        }
        PaletteStructureWord::PartialUnknownSkipped => {
            "일부만 검사 · 머리글의 열 수를 알 수 없어 비교하지 않음 · 읽지 않은 행 {0}개"
        }
        PaletteStructureWord::PartialLong => "일부만 검사 · 긴 행 {0}개는 전체를 읽지 못했습니다",
        PaletteStructureWord::NoProblems => "구조 문제를 찾지 못했습니다",
        PaletteStructureWord::Keys => {
            "Enter로 첫 행으로 이동 · F8 / Shift+F8로 같은 종류의 다음 / 이전 문제로"
        }
    }
}

const fn vim_help(word: VimHelpWord) -> &'static str {
    match word {
        VimHelpWord::Search => "Vim  키 또는 동작 검색",
        VimHelpWord::Practice => "Vim 처음 시작하기 · 예제 표로 연습",
        VimHelpWord::Toggle => "일반 / Vim 전환",
        VimHelpWord::Move => "왼쪽, 아래, 위, 오른쪽",
        VimHelpWord::Down => "두 행 아래로 이동",
        VimHelpWord::Top => "첫 행으로 이동",
        VimHelpWord::Bottom => "마지막 행 / 지정한 행",
        VimHelpWord::Cell => "표시 순서 5행 5열",
        VimHelpWord::Original => "머리글 포함 원본 5행 5열",
        VimHelpWord::Address => "지정 행 또는 범위 끝으로",
        VimHelpWord::Relative => "두 행 아래 / 한 행 위 / 끝",
        VimHelpWord::Ends => "첫 열 / 마지막 열",
        VimHelpWord::Nonblank => "처음 / 마지막 내용 있는 셀",
        VimHelpWord::Next => "다음 / 이전 값이 있는 셀",
        VimHelpWord::Lines => "다음 / 이전 행의 첫 값",
        VimHelpWord::Screen => "화면 위, 가운데, 아래",
        VimHelpWord::Scroll => "현재 행을 위, 가운데, 아래로",
        VimHelpWord::Page => "반 화면 아래 / 위",
        VimHelpWord::Find => "앞으로 / 뒤로 검색",
        VimHelpWord::Again => "다음 / 반대 / 세 번째",
        VimHelpWord::Exact => "현재 값과 일치하는 셀 찾기",
        VimHelpWord::Partial => "현재 값을 포함하는 셀 찾기",
        VimHelpWord::Edit => "처음 / 끝에서 편집",
        VimHelpWord::Escape => "편집 확정 후 일반 모드",
        VimHelpWord::Replace => "바꾸기 열기",
        VimHelpWord::One => "현재 셀 첫 A를 B로",
        VimHelpWord::All => "표 전체 A를 B로, 건수 확인",
        VimHelpWord::Undo => "실행 취소 / 다시 실행",
        VimHelpWord::Mark => "표시 / 셀로 돌아가기",
        VimHelpWord::Jump => "이전 / 다음 위치",
        VimHelpWord::Scan => "오른쪽 X / X 직전",
        VimHelpWord::Blank => "이전 / 다음 빈 행",
        VimHelpWord::Labels => "행과 열의 표시로 이동",
        VimHelpWord::Task => "여기에 영문 모드로 입력하세요",
        VimHelpWord::Type => "누를 키",
        VimHelpWord::Retry => "Backspace로 수정하거나 여기를 클릭해 지우기",
        VimHelpWord::Osaka => "Osaka 찾기",
        VimHelpWord::Nara => "Osaka를 Nara로 바꾸기 · 다음에 되돌립니다",
        VimHelpWord::Restore => "취소하여 Osaka 복원",
        VimHelpWord::Done => "완료! 원본 표는 그대로입니다",
        VimHelpWord::Intro => "Vim에서는 문자 키로 셀을 이동합니다",
        VimHelpWord::Mode => "왼쪽 아래 Vim으로 시작, Basic으로 복귀",
        VimHelpWord::Normal => "이동 중에는 문자 키가 명령으로 동작합니다",
        VimHelpWord::Safe => "연습 표 · 원본은 바뀌지 않습니다",
        VimHelpWord::Below => "Tokyo에서 한 칸 아래 Osaka로 이동",
        VimHelpWord::Above => "한 칸 위 Tokyo로 이동",
        VimHelpWord::Arrow => "화살표 키와 같아요. Enter는 필요 없어요",
        VimHelpWord::Twice => "2 다음에 j를 누르면 두 칸 내려갑니다",
        VimHelpWord::First => "소문자 g를 두 번 누르세요",
        VimHelpWord::Slash => "Ctrl+F처럼 / 뒤에 찾을 말을 입력하세요",
        VimHelpWord::Swap => ":s/이전값/새값/ 으로 현재 셀을 바꿉니다",
        VimHelpWord::Revert => "Ctrl+Z처럼 마지막 변경을 취소합니다",
        VimHelpWord::Quiz => "복습 · 직접 Kyoto를 찾아보세요",
        VimHelpWord::Reveal => "힌트 보기",
        VimHelpWord::Demo => "클릭해서 시연",
        VimHelpWord::AgainLesson => "다시 연습",
        VimHelpWord::Back => "안내로 돌아가기",
    }
}

const fn column_menu(word: ColumnMenuWord) -> &'static str {
    match word {
        ColumnMenuWord::EstimatedDistinct => "고유 값 수(추정)",
        ColumnMenuWord::KeepFirst => "첫 행 유지, 이후 중복 행 표시",
        ColumnMenuWord::KeepLast => "마지막 행 유지, 이전 중복 행 표시",
        ColumnMenuWord::RecheckDuplicates => "편집 후 :duplicates 를 다시 실행하세요",
        ColumnMenuWord::ReplaceLimit => "1 MiB 초과 · 적용 불가",
        ColumnMenuWord::ReplaceSkipped => "이후 편집 시 결과가 1 MiB를 넘으면 이 규칙을 건너뜁니다",
        ColumnMenuWord::UnreadDates => "읽을 수 없는 날짜 유지",
        ColumnMenuWord::TransformEffect => "이후 입력에도 적용 · 저장하면 실행 취소 기록 삭제",
        ColumnMenuWord::TransformConfirm => "Enter로 열에 적용 · Esc로 취소",
        ColumnMenuWord::TransformPreview => "변경 예정 / 전체 데이터 행(숨김 포함) · 미적용",
        ColumnMenuWord::Text => "텍스트",
        ColumnMenuWord::Number => "숫자",
        ColumnMenuWord::Empty | ColumnMenuWord::Blank => "빈 셀",
        ColumnMenuWord::Clear => "정렬 및 필터 해제",
        ColumnMenuWord::Prompt => "필터 값 입력",
        ColumnMenuWord::Select => "값 선택",
        ColumnMenuWord::Search => "값 검색",
        ColumnMenuWord::SelectAll => "모두 선택",
        ColumnMenuWord::Apply => "적용",
        ColumnMenuWord::Cancel => "취소",
        ColumnMenuWord::Contains => "포함",
        ColumnMenuWord::Equal => "일치",
        ColumnMenuWord::ClearColumn => "이 열 필터 해제",
        ColumnMenuWord::Limit => "값이 많거나 깁니다. 조건 입력",
        ColumnMenuWord::Scope => "전체 행 개수",
        ColumnMenuWord::Summary => "열 요약",
        ColumnMenuWord::Visible => "표시된 행",
        ColumnMenuWord::All => "모든 행",
        ColumnMenuWord::DeleteFiltered => "필터링된 행 삭제 · Enter로 개수 확인",
        ColumnMenuWord::DeleteCount => "표시된 {0}행 삭제 · {0} 입력 후 Enter · Esc 취소",
        ColumnMenuWord::DeleteLimit => "일부 행만 필터링하세요 (데이터 {0}행까지)",
        ColumnMenuWord::SaveVisible => "헤더와 표시된 행을 원래 형식으로 별도 저장",
        ColumnMenuWord::SaveVisibleLimit => "필터, 정렬 또는 숨기기 후 표시된 데이터 1~{0}행 필요",
        ColumnMenuWord::ColumnView => "열의 기본 비교 방법 설정 · 셀 내용은 유지됩니다",
        ColumnMenuWord::ApplySort => "표시 순서 적용 · Ctrl+Z 실행 취소 · Ctrl+S 저장",
        ColumnMenuWord::ApplySortLimit => "전체 행을 정렬하세요 (데이터 {0}행까지)",
        ColumnMenuWord::CompareSort => "정렬 방식 비교",
        ColumnMenuWord::Date => "날짜",
        ColumnMenuWord::UnreadableLast => "읽을 수 없는 값은 마지막에 표시",
        ColumnMenuWord::Nonempty => "비어 있지 않은 셀",
        ColumnMenuWord::Singletons => "한 번만 나온 값",
        ColumnMenuWord::DuplicateRows => "중복 행",
        ColumnMenuWord::BlankRows => "빈 값",
        ColumnMenuWord::Missing => "누락",
        ColumnMenuWord::Distinct => "고유 값",
        ColumnMenuWord::Repeated => "중복 값",
        ColumnMenuWord::Length => "글자 수",
        ColumnMenuWord::InvalidDates => "잘못된 날짜",
        ColumnMenuWord::AsNumbers => "숫자로 보기",
        ColumnMenuWord::Minimum => "최솟값",
        ColumnMenuWord::Top => "상위 5개 · 값이 있는 셀",
        ColumnMenuWord::Maximum => "최댓값",
        ColumnMenuWord::SummaryLimit => "한도 초과 · 중복 및 빈도 확인 불가",
    }
}

const fn validation(word: ValidationWord) -> &'static str {
    match word {
        ValidationWord::NameMissing => "머리글이 ‘{0}’인 열이 없습니다",
        ValidationWord::NameAmbiguous => "머리글이 ‘{0}’인 열이 여러 개입니다",
        ValidationWord::Moved => "열 {0} → 열 {1}",
        ValidationWord::CheckedAll => "{0}행 검사 · 정상 {1}",
        ValidationWord::CheckedFiltered => "전체 {2}행 중 {0}행 검사 · 정상 {1}",
        ValidationWord::Preset => "제공된 규칙",
        ValidationWord::Verified => "파일에 기재된 확인일",
        ValidationWord::Duplicate => "중복된 값",
        ValidationWord::HeaderExpected => "열 {0}의 예상 머리글",
        ValidationWord::HeaderActual => "현재 머리글",
        ValidationWord::OutsideCp932 => "CP932로 표시할 수 없음 · U+{0}",
        ValidationWord::Emoji => "이모지가 포함되어 있습니다",
        ValidationWord::Unchecked => "미확인",
        ValidationWord::NoCheckRow => "검사 결과에서 행을 선택하세요",
        ValidationWord::Review => "적용 전 · Enter 검사 · Esc 취소",
        ValidationWord::Saved => "검사 규칙 저장됨",
        ValidationWord::Exists => "기존 파일을 옮기거나 이름을 바꾸세요",
        ValidationWord::NoRules => "먼저 :check 를 실행하세요",
        ValidationWord::BadFile => "잘못된 규칙 또는 열 번호",
        ValidationWord::BadVersion => "지원하지 않는 규칙 파일",
        ValidationWord::FileLimit => "규칙 파일 한도는 1 MiB입니다",
        ValidationWord::ReadFailed => "검사 규칙을 읽을 수 없습니다",
        ValidationWord::WriteFailed => "검사 규칙을 저장할 수 없습니다",
        ValidationWord::Check => "열 검사",
        ValidationWord::Required => "필수",
        ValidationWord::Digits => "반각 숫자 3자리",
        ValidationWord::Trim => "앞뒤 공백 검사",
        ValidationWord::Combined => "필수, 반각 3자리, 공백 없음",
        ValidationWord::Missing => "필수 열 누락",
        ValidationWord::Blank => "필수 값 없음",
        ValidationWord::Space => "앞뒤 공백",
        ValidationWord::Number => "반각 숫자 이외의 문자",
        ValidationWord::Characters => "{0}자 초과",
        ValidationWord::Width => "너비 {0} 초과(전각은 2)",
        ValidationWord::OutsideJis0201 => "JIS X 0201 범위 밖 U+{0}",
        ValidationWord::Pattern => "정규식과 일치하지 않음",
        ValidationWord::NotListed => "목록에 없는 값",
        ValidationWord::UnreadableNumber => "숫자로 읽을 수 없음",
        ValidationWord::UnreadableDate => "날짜로 읽을 수 없음",
        ValidationWord::HalfKana => "반각 가타카나 포함",
        ValidationWord::CheckKana => "반각 가타카나 검사",
        ValidationWord::Length => "반각 숫자 {0}자리 필요",
        ValidationWord::Corrected => "수정됨",
        ValidationWord::Previous => "마지막 검사",
        ValidationWord::Hidden => "숨김",
    }
}

/// 検査の結果を 2 つのファイルに書き出す段の文（ADR 0053）。
const fn split(word: PaletteSplitWord) -> &'static str {
    match word {
        PaletteSplitWord::Confirm => "원본과 같은 폴더에 파일 두 개 쓰기   Enter 쓰기 / Esc 취소",
        PaletteSplitWord::Counts => "전체 {0}행 = 대상 외 {1} + 정상 {2} + 확인 필요 {3}",
        PaletteSplitWord::OkFile => "정상 행 → {0}",
        PaletteSplitWord::ReviewFile => "확인 필요 행 → {0}",
        PaletteSplitWord::Done => "두 파일을 모두 썼습니다",
        PaletteSplitWord::NoCheck => "먼저 검사를 실행하세요 (:check …)",
        PaletteSplitWord::NoFile => "이 표는 아직 파일이 없습니다. 먼저 이름을 지정해 저장하세요",
        PaletteSplitWord::Exists => "{0} 파일이 이미 있습니다. 아무것도 쓰지 않았습니다",
        PaletteSplitWord::NoSpace => "여유 공간이 부족합니다. 아무것도 쓰지 않았습니다",
        PaletteSplitWord::Cancelled => "취소했습니다. 아무것도 쓰지 않았습니다",
        PaletteSplitWord::Changed => "원본 파일이 외부에서 바뀌었습니다. 아무것도 쓰지 않았습니다",
        PaletteSplitWord::Unwritable => "쓸 수 없습니다. 아무것도 쓰지 않았습니다",
        PaletteSplitWord::Unrepresentable => {
            "원래 인코딩으로 쓸 수 없는 값이 있습니다. 아무것도 쓰지 않았습니다"
        }
        PaletteSplitWord::Incomplete => "미완료: {0}은(는) 만들었지만 {1}은(는) 만들지 못했습니다",
        PaletteSplitWord::Recounted => {
            "건수가 바뀌었습니다. 아무것도 쓰지 않았습니다. 새 건수를 확인하고 Enter로 쓰세요"
        }
        PaletteSplitWord::Undecodable => {
            "{0}행에 이 인코딩으로 읽을 수 없는 바이트가 있습니다. 아무것도 쓰지 않았습니다"
        }
        PaletteSplitWord::ConfirmRecord => {
            "원본과 같은 폴더에 파일 세 개 쓰기   Enter 쓰기 / Esc 취소"
        }
        PaletteSplitWord::RecordFile => "실행 기록 → {0}",
        PaletteSplitWord::RecordRecipe => "기록할 절차: {0}",
        PaletteSplitWord::RecordFormula => "기록할 수식: 「{0}」= {1}",
        PaletteSplitWord::RecordConditions => "기록할 조건: {0}",
        PaletteSplitWord::RecordUnsaved => {
            "원본의 SHA-256은 저장된 내용이며, 저장하지 않은 편집은 포함하지 않습니다"
        }
        PaletteSplitWord::DoneRecord => "세 파일을 모두 썼습니다",
        PaletteSplitWord::ListJoin => "{0}, {1}",
    }
}

/// 書き出しの段の集計の文。
const fn sum(word: PaletteSumWord) -> &'static str {
    match word {
        PaletteSumWord::Line => "{0} [{1}]  {2}",
        PaletteSumWord::LineBare => "{0}  {1}",
        PaletteSumWord::UnitMarked => "{0} {1}",
        PaletteSumWord::NoUnit => "단위 없음",
        PaletteSumWord::Passed => "정상 {0}({1}건)",
        PaletteSumWord::PassedExcluded => "정상 {0}({1}건 · 제외 {2})",
        PaletteSumWord::Flagged => "확인 필요 {0}({1}건)",
        PaletteSumWord::FlaggedExcluded => "확인 필요 {0}({1}건 · 제외 {2})",
        PaletteSumWord::Both => "{0} · {1}",
        PaletteSumWord::Uncountable => "계산할 수 없음",
        PaletteSumWord::Syntax => "쓰는 법: :check-split sum 4; sum 6 by 5; record (열은 1…{0})",
        PaletteSumWord::NoColumn => {
            "{0}번째 열이 없습니다. 열은 1…{1} (:check-split sum 4; sum 6 by 5; record)"
        }
        PaletteSumWord::TooManyUnits => {
            "{0}의 단위가 20종류를 넘었습니다. by 열을 확인하세요. 아무것도 쓰지 않았습니다"
        }
        PaletteSumWord::Rule => "{0}의 계산 규칙: {1}",
        PaletteSumWord::OkClass => "정상",
        PaletteSumWord::ReviewClass => "확인 필요",
        PaletteSumWord::Ruled => {
            "{0} {1}(사용 {2}건 · 그중 0 {3} · 제외: 빈칸 {4} · 측정 불가 {5} · 숫자 아님 {6})"
        }
        PaletteSumWord::RuledZeroed => {
            "{0} {1}(사용 {2}건 · 그중 0 {3} · 그중 빈칸을 0으로 본 것 {4} · 제외: 측정 불가 {5} · 숫자 아님 {6})"
        }
        PaletteSumWord::Round => {
            "반올림은 round 자릿수 half|down|up each|total 세 가지를 모두 씁니다(자릿수 -38…10)"
        }
        PaletteSumWord::Repeated => "{0}은(는) sum 절 하나에 한 번만 쓸 수 있습니다",
        PaletteSumWord::Rate => {
            "환산은 by 열과 함께 rate 단위=비율,… to 단위로 씁니다. 비율은 0보다 큰 십진수입니다"
        }
        PaletteSumWord::RepeatedUnit => {
            "같은 단위는 한 번만 쓸 수 있습니다. to 단위의 비율은 1이므로 rate에 쓰지 않습니다"
        }
        PaletteSumWord::Name => {
            "이름에 ;와 제어 문자는 쓸 수 없습니다. 공백·쉼표·=·\"가 있는 이름은 \"…\"로 감쌉니다"
        }
        PaletteSumWord::SameSum => "열 {0}을(를) 규칙 없이 두 번 집계하고 있습니다. 한 번만 쓰세요",
    }
}

/// 前の実行の記録と比べる段の文（ADR 0054 の決定 7）。
const fn compare(word: PaletteCompareWord) -> &'static str {
    match word {
        PaletteCompareWord::Same => "결과가 이전과 같습니다",
        PaletteCompareWord::SourceChanged => "원본 파일이 바뀌었습니다",
        PaletteCompareWord::CountsSame => "건수와 집계는 같습니다",
        PaletteCompareWord::UnsavedNow => {
            "현재 표의 저장하지 않은 편집 때문에 달라졌을 수 있습니다"
        }
        PaletteCompareWord::UnsavedBefore => {
            "기록할 때의 저장하지 않은 편집 때문에 달라졌을 수 있습니다"
        }
        PaletteCompareWord::UnsavedBoth => {
            "기록할 때와 지금 모두의 저장하지 않은 편집 때문에 달라졌을 수 있습니다"
        }
        PaletteCompareWord::Unexplained => "같은 입력과 조건인데 결과가 다릅니다",
        PaletteCompareWord::MadeDifferently => {
            "이전과 현재의 절차나 수식이 다릅니다. 결과가 다른 것은 그 때문일 수 있습니다"
        }
        PaletteCompareWord::Versions => "앱 버전: 이전 {0} → 현재 {1}",
        PaletteCompareWord::OtherConditions => "화면의 검사가 아니라 기록의 조건으로 비교했습니다",
        PaletteCompareWord::Conditions => "기록된 조건: {0}",
        PaletteCompareWord::Totals => "기록된 집계 지정: {0}",
        PaletteCompareWord::Change => "{0}: {1} → {2}",
        PaletteCompareWord::Unknown => "이 버전이 모르는 항목 {0}: {1}",
        PaletteCompareWord::NoFile => {
            "파일에 저장하지 않은 표와는 비교할 수 없습니다. 먼저 이름을 지정해 저장하세요"
        }
        PaletteCompareWord::NotRecord => "{0}은(는) 실행 기록이 아닙니다. 비교하지 않았습니다",
        PaletteCompareWord::BadRow => {
            "{0}의 {1}번째 줄이 항목과 값의 2열이 아닙니다. 비교하지 않았습니다"
        }
        PaletteCompareWord::MissingKey => "{0}에 항목 {1}이(가) 없습니다. 비교하지 않았습니다",
        PaletteCompareWord::RepeatedKey => {
            "{0}에 항목 {1}이(가) 두 번 있습니다. 비교하지 않았습니다"
        }
        PaletteCompareWord::BadValue => "{0}의 항목 {1} 값을 읽을 수 없습니다. 비교하지 않았습니다",
        PaletteCompareWord::Version => {
            "{0}은(는) 기록 형식 버전 {1}이라 이 앱에서는 비교할 수 없습니다"
        }
        PaletteCompareWord::Inapplicable => {
            "기록의 조건이나 집계 지정을 현재 표에 적용할 수 없습니다. 비교하지 않았습니다"
        }
        PaletteCompareWord::TooLarge => {
            "{0}은(는) 1 MiB를 넘어 읽지 않았습니다. 비교하지 않았습니다"
        }
        PaletteCompareWord::Unreadable => "{0}을(를) 읽을 수 없었습니다. 비교하지 않았습니다",
        PaletteCompareWord::Cancelled => "비교를 취소했습니다",
        PaletteCompareWord::Changed => "원본 파일이 밖에서 바뀌었습니다. 비교하지 않았습니다",
    }
}

/// 前の実行の記録と比べる段に出す、記録の項目の呼び名と値。
const fn run_item(word: PaletteRunItemWord) -> &'static str {
    match word {
        PaletteRunItemWord::RecipeName => "적용한 절차 이름",
        PaletteRunItemWord::RecipeVersion => "적용한 절차의 형식 버전",
        PaletteRunItemWord::RecipeSha256 => "적용한 절차의 SHA-256",
        PaletteRunItemWord::RecipeChanged => "절차 적용 후 변경",
        PaletteRunItemWord::Formula => "{0}번째 수식 열 「{1}」의 수식",
        PaletteRunItemWord::SourceName => "원본 파일 이름",
        PaletteRunItemWord::SourceBytes => "원본 파일 크기(바이트)",
        PaletteRunItemWord::Unsaved => "저장하지 않은 편집",
        PaletteRunItemWord::Conditions => "검사 조건",
        PaletteRunItemWord::Scope => "대상 범위",
        PaletteRunItemWord::Totals => "집계 지정",
        PaletteRunItemWord::RowsTotal => "전체 행",
        PaletteRunItemWord::RowsOutside => "대상 외 행",
        PaletteRunItemWord::RowsOk => "정상 행",
        PaletteRunItemWord::RowsReview => "확인 필요 행",
        PaletteRunItemWord::Fault => "{0}의 위반({1})",
        PaletteRunItemWord::Column => "{0}열 「{1}」",
        PaletteRunItemWord::ColumnUnit => "{0} [{1}]",
        PaletteRunItemWord::SumTotal => "{0} {1} 합계",
        PaletteRunItemWord::SumRows => "{0} {1} 집계 건수",
        PaletteRunItemWord::SumExcluded => "{0} {1} 제외 건수",
        PaletteRunItemWord::ClassOk => "정상",
        PaletteRunItemWord::ClassReview => "확인 필요",
        PaletteRunItemWord::Yes => "있음",
        PaletteRunItemWord::No => "없음",
        PaletteRunItemWord::ScopeAll => "전체",
        PaletteRunItemWord::ScopeFiltered => "필터링한 행",
        PaletteRunItemWord::Absent => "(없음)",
        PaletteRunItemWord::ReasonDigits => "자릿수",
        PaletteRunItemWord::ReasonCharacters => "글자 수 상한",
        PaletteRunItemWord::ReasonWidth => "너비 상한",
        PaletteRunItemWord::ReasonJis0201 => "JIS X 0201 밖의 문자",
        PaletteRunItemWord::ReasonCp932 => "CP932로 표현할 수 없는 문자",
        PaletteRunItemWord::SumZero => "{0} {1} 0 건수",
        PaletteRunItemWord::SumBlank => "{0} {1} 빈칸 건수",
        PaletteRunItemWord::SumBlankZero => "{0} {1} 빈칸을 0으로 본 건수",
        PaletteRunItemWord::SumUnmeasured => "{0} {1} 측정 불가 건수",
        PaletteRunItemWord::SumUnreadable => "{0} {1} 숫자 아님 건수",
        PaletteRunItemWord::SumClause => "{0}({1}번째 sum)",
    }
}

/// 版付きの手順（レシピ）を確かめ・当て・保存する段の文（ADR 0052）。
const fn procedure(word: PaletteProcedureWord) -> &'static str {
    match word {
        PaletteProcedureWord::LoadReady => {
            "절차를 확인했습니다. 표는 아직 바꾸지 않았습니다. Enter를 한 번 더 누르면 적용합니다(Esc로 그만두기)"
        }
        PaletteProcedureWord::ResetDisplay => {
            "지금의 필터·정렬·숨긴 행·열 순서는 해제한 뒤 적용합니다"
        }
        PaletteProcedureWord::SaveReady => {
            "다음 절차를 새 파일에 씁니다. Enter를 한 번 더 누르면 씁니다(Esc로 그만두기)"
        }
        PaletteProcedureWord::Step => "단계 {0}: {1}",
        PaletteProcedureWord::Column => "「{0}」→ {1}열",
        PaletteProcedureWord::AddColumns => "전체 {0}행에 열을 추가합니다",
        PaletteProcedureWord::Counting => "건수를 세는 중…",
        PaletteProcedureWord::Shown => "표시 {0}행, 제외 {1}행(전체 {2}행)",
        PaletteProcedureWord::Checked => "검사한 {0}행 중 확인 필요 {1}행",
        PaletteProcedureWord::CountLater => "수식 열을 쓰므로 건수는 적용할 때 셉니다",
        PaletteProcedureWord::MatchLater => "옆 표와 대조합니다. 건수는 적용할 때 셉니다",
        PaletteProcedureWord::Output => "출력 예정: {0}",
        PaletteProcedureWord::NoOutput => {
            "출력 단계는 쓰지 않았습니다(이 표에서 아직 내보내지 않았습니다)"
        }
        PaletteProcedureWord::Saved => "절차를 저장했습니다",
        PaletteProcedureWord::Applied => {
            "절차를 적용했습니다. 수식 열은 Ctrl+Z 한 번으로 되돌릴 수 있습니다"
        }
        PaletteProcedureWord::OutputReady => "입력란의 내보내기 명령은 Enter로 시작합니다",
        PaletteProcedureWord::Cancelled => "그만두었습니다. 표는 적용하기 전 그대로입니다",
        PaletteProcedureWord::Stopped => {
            "단계 {0}에서 멈췄습니다: {1}. 표는 적용하기 전 그대로입니다"
        }
        PaletteProcedureWord::Changed => "표가 밖에서 바뀌었습니다",
        PaletteProcedureWord::Unapplied => "표에 적용할 수 없었습니다",
    }
}

/// 手順を読まない・当てない理由（ADR 0052）。
const fn procedure_fault(word: PaletteProcedureFaultWord) -> &'static str {
    match word {
        PaletteProcedureFaultWord::NotProcedure => {
            "{0}은(는) 절차 파일이 아닙니다(1행이 NeNe Ledger procedure 1이 아닙니다)"
        }
        PaletteProcedureFaultWord::Version => {
            "{0}은(는) 절차 버전 {1}이라 이 앱에서 읽을 수 없습니다"
        }
        PaletteProcedureFaultWord::Unknown => "읽을 수 없는 행입니다: {0}",
        PaletteProcedureFaultWord::Number => {
            "열은 머리글 이름으로 씁니다. 번호로는 쓸 수 없습니다: {0}"
        }
        PaletteProcedureFaultWord::Missing => "머리글 「{0}」인 열이 없습니다",
        PaletteProcedureFaultWord::Ambiguous => "머리글 「{0}」인 열이 2개 이상 있습니다",
        PaletteProcedureFaultWord::Repeated => "이 종류의 단계는 하나만 쓸 수 있습니다",
        PaletteProcedureFaultWord::NameTaken => {
            "수식 열 이름 「{0}」은(는) 이미 있는 머리글과 같습니다"
        }
        PaletteProcedureFaultWord::Formula => "수식을 읽을 수 없습니다: {0}",
        PaletteProcedureFaultWord::NoHeader => "머리글 행이 1행인 표에만 적용할 수 있습니다",
        PaletteProcedureFaultWord::NoOther => {
            "대조할 옆 표가 열려 있지 않습니다. 먼저 두 표를 나란히 여세요"
        }
        PaletteProcedureFaultWord::NeedsChecks => "두 파일로 내보내려면 검사 단계가 필요합니다",
        PaletteProcedureFaultWord::ReadOnly => "읽기 전용 표에는 수식 열을 추가할 수 없습니다",
        PaletteProcedureFaultWord::Busy => {
            "표를 준비하거나 편집하는 중입니다. 잠시 후 Enter를 누르세요"
        }
        PaletteProcedureFaultWord::Empty => "{0}에 단계가 없습니다",
        PaletteProcedureFaultWord::NothingToSave => {
            "아직 저장할 절차가 없습니다. 검사·필터·정렬·수식 열·대조·내보내기 중 하나를 먼저 하세요"
        }
        PaletteProcedureFaultWord::Extension => "절차 파일 이름은 .nlrecipe로 끝납니다",
        PaletteProcedureFaultWord::TooLarge => "{0}은(는) 1 MiB를 넘어 읽지 않습니다",
        PaletteProcedureFaultWord::Unreadable => "{0}을(를) 읽을 수 없었습니다",
        PaletteProcedureFaultWord::Exists => "{0}이(가) 이미 있습니다. 바꾸지 않습니다",
        PaletteProcedureFaultWord::Unwritable => "{0}에 쓸 수 없었습니다",
        PaletteProcedureFaultWord::Unsupported => {
            "화면의 {0}은(는) 절차로 쓸 수 없습니다. 저장하지 않았습니다"
        }
        PaletteProcedureFaultWord::FormulaRows => "수식 열을 추가할 수 없습니다. {0}",
        PaletteProcedureFaultWord::NoRowsLeft => {
            "행 조건을 적용한 뒤 남은 행이 없어 열 순서를 적용할 수 없습니다"
        }
        PaletteProcedureFaultWord::OutputScope => {
            "내보낼 행 범위 {0}에는 이를 만드는 단계가 필요합니다(visible은 검사·필터·정렬, selection은 열 순서)"
        }
    }
}

/// 複数の列でまとめて集計する段の文（ADR 0055 の決定 2）。
const fn group(word: PaletteGroupWord) -> &'static str {
    match word {
        PaletteGroupWord::Syntax => {
            "쓰는 법: :group by 2, 3 month; sum 5 (그룹 열 1~8개, 열은 1…{0}, 날짜는 year|month|day)"
        }
        PaletteGroupWord::NoColumn => {
            "{0}번째 열이 없습니다. 열은 1…{1} (:group by 2, 3 month; sum 5)"
        }
        PaletteGroupWord::Scope => "범위: {0} · 대상 {1}행 / 전체 {2}행 · {3}개 그룹",
        PaletteGroupWord::ScopeAll => "전체 행",
        PaletteGroupWord::ScopeShown => "표시 중인 행 (필터 중)",
        PaletteGroupWord::Export => "{0}에 내보내기  ↵",
        PaletteGroupWord::Confirm => {
            "{0}을(를) 새로 만듭니다 ({1}개 그룹, {2}행). Enter를 한 번 더 누르면 씁니다"
        }
        PaletteGroupWord::Exists => "{0}이(가) 이미 있습니다. 바꾸지 않습니다",
        PaletteGroupWord::Written => "{0}을(를) 썼습니다 ({1}행)",
        PaletteGroupWord::Failed => "{0}을(를) 쓰지 못했습니다. 아무것도 만들지 않았습니다",
        PaletteGroupWord::Entry => "{0}  —  {1}행  ↵",
        PaletteGroupWord::Blank => "(빈 셀)",
        PaletteGroupWord::Missing => "(셀 없음)",
        PaletteGroupWord::Unreadable => "(날짜로 읽을 수 없음)",
        PaletteGroupWord::Sum => {
            "합계 {0} · 평균 {1} (사용 {2}건, 그중 0 {3} · 제외: 빈 셀 {4}, 측정 불가 {5}, 숫자로 읽을 수 없음 {6})"
        }
        PaletteGroupWord::SumZeroed => {
            "합계 {0} · 평균 {1} (사용 {2}건, 그중 0 {3}, 빈 셀을 0으로 본 {4} · 제외: 측정 불가 {5}, 숫자로 읽을 수 없음 {6})"
        }
        PaletteGroupWord::NoAverage => "없음",
        PaletteGroupWord::TooManyGroups => {
            "그룹이 10,000개를 넘었습니다. 그룹 열을 줄이거나 먼저 필터하세요. 결과를 표시하지 않았습니다"
        }
        PaletteGroupWord::TooManyUnits => {
            "{0}의 단위가 한 그룹에서 20종류를 넘었습니다. by 열을 확인하세요. 결과를 표시하지 않았습니다"
        }
        PaletteGroupWord::Stale => {
            "센 뒤에 표가 바뀌었습니다. 이 건수는 지금 표의 것이 아닙니다. Enter로 다시 셉니다"
        }
        PaletteGroupWord::NoRows => "대상 행이 없습니다",
    }
}
