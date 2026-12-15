//! 文言の表: 한국어の状態の行（ADR 0011 の決定 2）。

use crate::status_word::StatusWord;

/// 状態の行の語 `word` の한국어の型紙。
pub(crate) const fn text(word: StatusWord) -> &'static str {
    match word {
        StatusWord::VimNormal => "NORMAL 일반",
        StatusWord::VimInsert => "INSERT 입력",
        StatusWord::IndexWaiting => "색인 준비 중",
        StatusWord::IndexRunning => "색인 만드는 중 {0}%",
        StatusWord::IndexRunningQuote => {
            "색인 만드는 중 {0}% · {1}바이트 위치의 따옴표가 닫히지 않았을 수 있습니다"
        }
        StatusWord::IndexStopping => "색인 작업 중지 중({0}%까지)",
        StatusWord::IndexFailed => "색인을 만들지 못했습니다",
        StatusWord::IndexCancelled => "색인 작업을 취소했습니다",
        StatusWord::UnclosedRow => "{0}행의 따옴표가 닫히지 않았습니다({1}바이트 위치)",
        StatusWord::UnclosedRowLiteral => "{0}행의 닫히지 않은 따옴표를 일반 문자로 읽고 있습니다",
        StatusWord::UnclosedByte => "{0}바이트 위치의 따옴표가 닫히지 않았습니다(마지막 행)",
        StatusWord::UnclosedByteLiteral => {
            "{0}바이트 위치의 닫히지 않은 따옴표를 일반 문자로 읽고 있습니다"
        }
        StatusWord::Records => "{0}행",
        StatusWord::DataRecords => "데이터 {0}행(머리글 {1}행)",
        StatusWord::DataRecordsPreamble => "데이터 {0}행(머리글 {1}행 · 머리글 앞 {2}행)",
        StatusWord::Columns => "{0}열",
        StatusWord::ColumnsMax => "{0}열(최대 {1})",
        StatusWord::UnclosedIsLiteral => "닫히지 않은 따옴표는 일반 문자로 읽음",
        StatusWord::QuoteRfc => "\"\"로 따옴표 표시(RFC 4180)",
        StatusWord::QuoteWith => "{0} 문자로 인용",
        StatusWord::QuoteBackslashInside => "{0} 문자로 인용 · 안에서는 \\ 문자로 이스케이프",
        StatusWord::BackslashEscape => "\\ 문자로 이스케이프",
        StatusWord::NoQuote => "인용 없음",
        StatusWord::Cursor => "{0}행 · {1}열",
        StatusWord::Comma => "쉼표로 구분",
        StatusWord::Tab => "탭으로 구분",
        StatusWord::Semicolon => "세미콜론으로 구분",
        StatusWord::Pipe => "세로 막대로 구분",
        StatusWord::Space => "공백으로 구분",
        StatusWord::OtherDelimiter => "구분 기호 ‘{0}’",
        StatusWord::MixedLineEndings => "줄 바꿈 혼용(CRLF {0} · LF {1} · CR {2})",
        StatusWord::NoLineEnding => "줄 바꿈 없음",
    }
}
