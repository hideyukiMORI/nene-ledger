//! 文言の表: 繁體中文の表・詳細ペイン・セルの編集（ADR 0011 の決定 2）。

use crate::table_word::TableWord;

/// 語 `word` の繁體中文の型紙。
pub(crate) const fn text(word: TableWord) -> &'static str {
    match word {
        TableWord::EmptyCell => "（空）",
    }
}
