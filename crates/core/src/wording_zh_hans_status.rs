//! 文言の表: 简体中文の状態の行（ADR 0011 の決定 2）。

use crate::status_word::StatusWord;

/// 状態の行の語 `word` の简体中文の型紙。
pub(crate) const fn text(word: StatusWord) -> &'static str {
    match word {
        StatusWord::VimNormal => "NORMAL 普通",
        StatusWord::VimInsert => "INSERT 插入",
        StatusWord::IndexWaiting => "正在准备建立索引",
        StatusWord::IndexRunning => "正在建立索引 {0}%",
        StatusWord::IndexRunningQuote => "正在建立索引 {0}% · 第 {1} 字节处的引号可能未闭合",
        StatusWord::IndexStopping => "正在停止建立索引（已到 {0}%）",
        StatusWord::IndexFailed => "无法建立索引",
        StatusWord::IndexCancelled => "已取消建立索引",
        StatusWord::UnclosedRow => "第 {0} 行的引号未闭合（第 {1} 字节）",
        StatusWord::UnclosedRowLiteral => "第 {0} 行未闭合的引号按普通字符读取",
        StatusWord::UnclosedByte => "第 {0} 字节处的引号未闭合（最后一行）",
        StatusWord::UnclosedByteLiteral => "第 {0} 字节处未闭合的引号按普通字符读取",
        StatusWord::Records => "{0} 行",
        StatusWord::DataRecords => "数据 {0} 行（表头 {1} 行）",
        StatusWord::DataRecordsPreamble => "数据 {0} 行（表头 {1} 行 · 表头前 {2} 行）",
        StatusWord::Columns => "{0} 列",
        StatusWord::ColumnsMax => "{0} 列（最多 {1}）",
        StatusWord::UnclosedIsLiteral => "未闭合的引号按普通字符读取",
        StatusWord::QuoteRfc => "用 \"\" 表示引号（RFC 4180）",
        StatusWord::QuoteWith => "用 {0} 括起",
        StatusWord::QuoteBackslashInside => "用 {0} 括起 · 内部用 \\ 转义",
        StatusWord::BackslashEscape => "用 \\ 转义",
        StatusWord::NoQuote => "不使用引号",
        StatusWord::Cursor => "第 {0} 行 · 第 {1} 列",
        StatusWord::Comma => "逗号分隔",
        StatusWord::Tab => "制表符分隔",
        StatusWord::Semicolon => "分号分隔",
        StatusWord::Pipe => "竖线分隔",
        StatusWord::Space => "空格分隔",
        StatusWord::OtherDelimiter => "以“{0}”分隔",
        StatusWord::MixedLineEndings => "换行符混用（CRLF {0} · LF {1} · CR {2}）",
        StatusWord::NoLineEnding => "无换行符",
    }
}
