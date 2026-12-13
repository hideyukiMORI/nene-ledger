//! 表が覚えている式（ADR 0046 の補足）。表を閉じるまでの間だけで、ファイルにも設定にも書かない。

use alloc::string::String;
use alloc::vec::Vec;

use nene_ledger_core::column_id::ColumnId;

/// 表が覚えている式。最後に書いた式（書いた直後の知らせに添える）と、式で作った列ごとの式（その列で段を開くと、式を
/// 直せる）。表ごとに持つ（窓にペインが増えても、別の表の式と混ざらない）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaMemory {
    last: String,
    made: Vec<(ColumnId, String)>,
}

impl FormulaMemory {
    /// 何も覚えていない。
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            last: String::new(),
            made: Vec::new(),
        }
    }

    /// 列 `column` に式 `text` の結果を書いたことを覚える（同じ列は新しい式で置き換える）。
    pub fn note(&mut self, column: ColumnId, text: &str) {
        self.last = String::from(text);
        self.made.retain(|(made, _)| *made != column);
        self.made.push((column, String::from(text)));
    }

    /// 最後に書いた式（まだ無ければ空）。
    #[must_use]
    pub fn last(&self) -> &str {
        &self.last
    }

    /// 式で作った列と式（覚えた順・書き直した列は後ろへ回る。後の式が前の式の列を読める順）。
    pub fn made(&self) -> impl Iterator<Item = (ColumnId, &str)> {
        self.made
            .iter()
            .map(|(column, text)| (*column, text.as_str()))
    }

    /// 列 `column` を作った式。式で作った列でなければ `None`。
    #[must_use]
    pub fn of(&self, column: ColumnId) -> Option<&str> {
        self.made
            .iter()
            .find(|(made, _)| *made == column)
            .map(|(_, text)| text.as_str())
    }
}
