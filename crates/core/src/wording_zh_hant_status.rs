//! 文言の表: 繁體中文の状態の行（ADR 0011 の決定 2）。

use crate::status_word::StatusWord;

/// 状態の行の語 `word` の繁體中文の型紙。
pub(crate) const fn text(word: StatusWord) -> &'static str {
    match word {
        StatusWord::VimNormal => "NORMAL 一般",
        StatusWord::VimInsert => "INSERT 插入",
        StatusWord::IndexWaiting => "正在準備建立索引",
        StatusWord::IndexRunning => "正在建立索引 {0}%",
        StatusWord::IndexRunningQuote => "正在建立索引 {0}% · 第 {1} 位元組處的引號可能未閉合",
        StatusWord::IndexStopping => "正在停止建立索引（已到 {0}%）",
        StatusWord::IndexFailed => "無法建立索引",
        StatusWord::IndexCancelled => "已取消建立索引",
        StatusWord::UnclosedRow => "第 {0} 列的引號未閉合（第 {1} 位元組）",
        StatusWord::UnclosedRowLiteral => "第 {0} 列未閉合的引號以文字讀取",
        StatusWord::UnclosedByte => "第 {0} 位元組處的引號未閉合（最後一列）",
        StatusWord::UnclosedByteLiteral => "第 {0} 位元組處未閉合的引號以文字讀取",
        StatusWord::Records => "{0} 列",
        StatusWord::DataRecords => "資料 {0} 列（標題 {1} 列）",
        StatusWord::DataRecordsPreamble => "資料 {0} 列（標題 {1} 列 · 前言 {2} 列）",
        StatusWord::Columns => "{0} 欄",
        StatusWord::ColumnsMax => "{0} 欄（最多 {1}）",
        StatusWord::UnclosedIsLiteral => "未閉合的引號以文字讀取",
        StatusWord::QuoteRfc => "以 \"\" 表示引號（RFC 4180）",
        StatusWord::QuoteWith => "以 {0} 括住",
        StatusWord::QuoteBackslashInside => "以 {0} 括住 · 內部以 \\ 跳脫",
        StatusWord::BackslashEscape => "以 \\ 跳脫",
        StatusWord::NoQuote => "不使用引號",
        StatusWord::Cursor => "第 {0} 列 · 第 {1} 欄",
        StatusWord::Comma => "逗號分隔",
        StatusWord::Tab => "Tab 分隔",
        StatusWord::Semicolon => "分號分隔",
        StatusWord::Pipe => "直線分隔",
        StatusWord::Space => "空格分隔",
        StatusWord::OtherDelimiter => "以「{0}」分隔",
        StatusWord::MixedLineEndings => "換行符號混用（CRLF {0} · LF {1} · CR {2}）",
        StatusWord::NoLineEnding => "無換行符號",
    }
}
