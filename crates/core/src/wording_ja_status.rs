//! 文言の表: 日本語の状態の行（ADR 0011 の決定 2）。

use crate::status_word::StatusWord;

/// 状態の行の語 `word` の日本語の型紙。
pub(crate) const fn text(word: StatusWord) -> &'static str {
    match word {
        StatusWord::VimNormal => "NORMAL 移動",
        StatusWord::VimInsert => "INSERT 入力",
        StatusWord::IndexWaiting => "索引を作る準備をしています",
        StatusWord::IndexRunning => "索引を作っています {0}%",
        StatusWord::IndexRunningQuote => {
            "索引を作っています {0}% · {1} バイト目の引用符が閉じていないかもしれません"
        }
        StatusWord::IndexStopping => "索引を作るのをやめています（{0}% まで）",
        StatusWord::IndexFailed => "索引を作れませんでした",
        StatusWord::IndexCancelled => "索引を作るのをやめました",
        StatusWord::UnclosedRow => "{0} 行目の引用符が閉じていません（{1} バイト目）",
        StatusWord::UnclosedRowLiteral => "{0} 行目の閉じていない引用符を文字として読んでいます",
        StatusWord::UnclosedByte => "{0} バイト目の引用符が閉じていません（最後の行）",
        StatusWord::UnclosedByteLiteral => {
            "{0} バイト目の閉じていない引用符を文字として読んでいます"
        }
        StatusWord::Records => "{0} 行",
        StatusWord::DataRecords => "データ {0} 行（見出し {1} 行）",
        StatusWord::DataRecordsPreamble => "データ {0} 行（見出し {1} 行・前書き {2} 行）",
        StatusWord::Columns => "{0} 列",
        StatusWord::ColumnsMax => "{0} 列（最大 {1}）",
        StatusWord::UnclosedIsLiteral => "閉じていない引用符は文字",
        StatusWord::QuoteRfc => "\"\" で引用符（RFC 4180）",
        StatusWord::QuoteWith => "{0} で引用",
        StatusWord::QuoteBackslashInside => "{0} で引用・中は \\ で逃がす",
        StatusWord::BackslashEscape => "\\ で逃がす",
        StatusWord::NoQuote => "引用符なし",
        StatusWord::Cursor => "{0} 行目 · {1} 列目",
        StatusWord::Comma => "カンマ区切り",
        StatusWord::Tab => "タブ区切り",
        StatusWord::Semicolon => "セミコロン区切り",
        StatusWord::Pipe => "縦棒区切り",
        StatusWord::Space => "空白区切り",
        StatusWord::OtherDelimiter => "「{0}」区切り",
        StatusWord::MixedLineEndings => "改行が混在（CRLF {0} · LF {1} · CR {2}）",
        StatusWord::NoLineEnding => "改行なし",
    }
}
