//! 文言の表: Englishの表・詳細ペイン・セルの編集（ADR 0011 の決定 2）。

use crate::table_word::TableWord;

/// 語 `word` のEnglishの型紙。
pub(crate) const fn text(word: TableWord) -> &'static str {
    match word {
        TableWord::EmptyCell => "(empty)",
    }
}
