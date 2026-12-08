//! 操作の名前の語：読み方・文字コード（FR-034・ADR 0011 の決定 2）。

/// 「読み方・文字コード」の区分の操作の名前。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReadingCommandWord {
    /// 「判別の候補から選んで開き直す…」。
    ChooseDialect,
    /// 「文字コードを選んで開き直す…」。
    ChooseEncoding,
    /// 「区切りを選んで開き直す…」。
    ChooseDelimiter,
    /// 「引用符の扱いを選んで開き直す…」。
    ChooseQuoting,
    /// 「閉じていない引用符の読み方を選んで開き直す…」。
    ChooseUnclosedQuote,
    /// 「見出しの行を選ぶ…」。
    ChooseHeader,
}

impl ReadingCommandWord {
    /// 全部の語。
    pub const ALL: [Self; 6] = [
        Self::ChooseDialect,
        Self::ChooseEncoding,
        Self::ChooseDelimiter,
        Self::ChooseQuoting,
        Self::ChooseUnclosedQuote,
        Self::ChooseHeader,
    ];
}
