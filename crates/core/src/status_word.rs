//! 状態の行の語（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 状態の行の文。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusWord {
    /// Vim の通常モード。
    VimNormal,
    /// Vim の挿入モード。
    VimInsert,
    /// 索引を作る前。
    IndexWaiting,
    /// 索引を作っている（{0} は百分率）。
    IndexRunning,
    /// 索引を作っていて、長い引用符の中にいる（{0} は百分率・{1} はバイトの位置）。
    IndexRunningQuote,
    /// 索引を止めている（{0} は百分率）。
    IndexStopping,
    /// 索引を作れなかった。
    IndexFailed,
    /// 索引を中止した。
    IndexCancelled,
    /// 閉じない引用符の行（{0} は行・{1} はバイトの位置）。
    UnclosedRow,
    /// 閉じない引用符を文字として読んでいる（{0} は行）。
    UnclosedRowLiteral,
    /// 閉じない引用符のバイトの位置（{0}）。
    UnclosedByte,
    /// 閉じない引用符を文字として読んでいる（{0} はバイトの位置）。
    UnclosedByteLiteral,
    /// 行の数（{0}）。
    Records,
    /// データの行の数（{0}）と見出しの行の数（{1}）。
    DataRecords,
    /// データ（{0}）・見出し（{1}）・前書き（{2}）の行の数。
    DataRecordsPreamble,
    /// 列の数（{0}）。
    Columns,
    /// 見出しの列の数（{0}）と最大の列の数（{1}）。
    ColumnsMax,
    /// 閉じていない引用符を文字として読む読み方。
    UnclosedIsLiteral,
    /// 引用符を 2 つ重ねる（RFC 4180）。
    QuoteRfc,
    /// 引用の字（{0}）。
    QuoteWith,
    /// 引用の字（{0}）と、中の逃がし方。
    QuoteBackslashInside,
    /// 逆斜線で逃がす。
    BackslashEscape,
    /// 引用しない。
    NoQuote,
    /// カーソルの行（{0}）と列（{1}）。
    Cursor,
    /// カンマ区切り。
    Comma,
    /// タブ区切り。
    Tab,
    /// セミコロン区切り。
    Semicolon,
    /// 縦棒区切り。
    Pipe,
    /// 空白区切り。
    Space,
    /// 名前の無い区切りの字（{0}）。
    OtherDelimiter,
    /// 改行が混ざっている（{0} は CRLF・{1} は LF・{2} は CR の数）。
    MixedLineEndings,
    /// 標本に改行が無い。
    NoLineEnding,
}

impl StatusWord {
    /// 全部の語。
    pub const ALL: [Self; 32] = [
        Self::VimNormal,
        Self::VimInsert,
        Self::IndexWaiting,
        Self::IndexRunning,
        Self::IndexRunningQuote,
        Self::IndexStopping,
        Self::IndexFailed,
        Self::IndexCancelled,
        Self::UnclosedRow,
        Self::UnclosedRowLiteral,
        Self::UnclosedByte,
        Self::UnclosedByteLiteral,
        Self::Records,
        Self::DataRecords,
        Self::DataRecordsPreamble,
        Self::Columns,
        Self::ColumnsMax,
        Self::UnclosedIsLiteral,
        Self::QuoteRfc,
        Self::QuoteWith,
        Self::QuoteBackslashInside,
        Self::BackslashEscape,
        Self::NoQuote,
        Self::Cursor,
        Self::Comma,
        Self::Tab,
        Self::Semicolon,
        Self::Pipe,
        Self::Space,
        Self::OtherDelimiter,
        Self::MixedLineEndings,
        Self::NoLineEnding,
    ];
}
