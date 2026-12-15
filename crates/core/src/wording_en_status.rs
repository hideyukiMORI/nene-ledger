//! 文言の表: Englishの状態の行（ADR 0011 の決定 2）。

use crate::status_word::StatusWord;

/// 状態の行の語 `word` のEnglishの型紙。
pub(crate) const fn text(word: StatusWord) -> &'static str {
    match word {
        StatusWord::VimNormal => "NORMAL",
        StatusWord::VimInsert => "INSERT",
        StatusWord::IndexWaiting => "Preparing to index",
        StatusWord::IndexRunning => "Indexing {0}%",
        StatusWord::IndexRunningQuote => "Indexing {0}% · the quote at byte {1} may be unclosed",
        StatusWord::IndexStopping => "Stopping indexing (at {0}%)",
        StatusWord::IndexFailed => "Couldn't build the index",
        StatusWord::IndexCancelled => "Indexing canceled",
        StatusWord::UnclosedRow => "The quote in row {0} isn't closed (byte {1})",
        StatusWord::UnclosedRowLiteral => "Reading the unclosed quote in row {0} as text",
        StatusWord::UnclosedByte => "The quote at byte {0} isn't closed (last row)",
        StatusWord::UnclosedByteLiteral => "Reading the unclosed quote at byte {0} as text",
        StatusWord::Records => "Rows: {0}",
        StatusWord::DataRecords => "Data rows: {0} (header rows: {1})",
        StatusWord::DataRecordsPreamble => "Data rows: {0} (header rows: {1} · preamble rows: {2})",
        StatusWord::Columns => "Columns: {0}",
        StatusWord::ColumnsMax => "Columns: {0} (max {1})",
        StatusWord::UnclosedIsLiteral => "unclosed quotes read as text",
        StatusWord::QuoteRfc => "\"\" quotes (RFC 4180)",
        StatusWord::QuoteWith => "quoted with {0}",
        StatusWord::QuoteBackslashInside => "quoted with {0} · \\ escapes inside",
        StatusWord::BackslashEscape => "\\ escapes",
        StatusWord::NoQuote => "no quoting",
        StatusWord::Cursor => "Row {0} · Column {1}",
        StatusWord::Comma => "Comma-separated",
        StatusWord::Tab => "Tab-separated",
        StatusWord::Semicolon => "Semicolon-separated",
        StatusWord::Pipe => "Pipe-separated",
        StatusWord::Space => "Space-separated",
        StatusWord::OtherDelimiter => "Separated by “{0}”",
        StatusWord::MixedLineEndings => "Mixed line endings (CRLF {0} · LF {1} · CR {2})",
        StatusWord::NoLineEnding => "No line endings",
    }
}
