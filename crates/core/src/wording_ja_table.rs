//! 文言の表: 日本語の表・詳細ペイン・セルの編集（ADR 0011 の決定 2）。

use crate::table_word::TableWord;

/// 語 `word` の日本語の型紙。
pub(crate) const fn text(word: TableWord) -> &'static str {
    match word {
        TableWord::EmptyCell => "（空）",
    }
}
