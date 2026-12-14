//! 表が覚えている式（ADR 0046 の補足）。表を閉じるまでの間だけで、ファイルにも設定にも書かない。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::column_order::ColumnOrder;

/// 表が覚えている式。最後に書いた式（書いた直後の知らせに添える）と、式で作った列ごとの式（その列で段を開くと、式を
/// 直せる）。表ごとに持つ（窓にペインが増えても、別の表の式と混ざらない）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaMemory {
    made: Vec<(ColumnId, String)>,
    reference: String,
}

impl FormulaMemory {
    /// 何も覚えていない。
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            made: Vec::new(),
            reference: String::new(),
        }
    }

    /// 式ファイルの診断に添える列名。通知は行番号だけを持つ。
    pub(crate) fn set_reference(&mut self, reference: String) {
        self.reference = reference;
    }

    pub(crate) fn reference(&self) -> &str {
        &self.reference
    }

    /// 列 `column` に式 `text` の結果を書いたことを覚える（同じ列は新しい式で置き換える）。
    pub fn note(&mut self, column: ColumnId, text: &str) {
        self.made.retain(|(made, _)| *made != column);
        self.note_created(column, text);
    }

    /// 新たに発行した列の同一性にだけ使う。書き直しは [`Self::note`] で以前の式を除く。
    pub(crate) fn note_created(&mut self, column: ColumnId, text: &str) {
        self.made.push((column, String::from(text)));
    }

    /// 現在の表での位置。消した列は None。
    pub(crate) fn positions(
        &self,
        columns: &ColumnOrder,
        width: usize,
    ) -> BTreeMap<ColumnId, Option<usize>> {
        // 式を作った順と表の順は異なる。今も残る列の位置を表の順で一度だけ引く。
        let mut positions: BTreeMap<ColumnId, Option<usize>> =
            self.made().map(|(id, _)| (id, None)).collect();
        let mut remaining = positions.len();
        for column in 0..width {
            if remaining == 0 {
                break;
            }
            if let Some(id) = columns.column_at(column)
                && let Some(position) = positions.get_mut(&id)
            {
                *position = Some(column);
                remaining = remaining.saturating_sub(1);
            }
        }
        positions
    }

    /// 保存後は残った列がすべて原本の列になる。再利用する追加列の番号に古い式を残さない。
    pub(crate) fn saved(&mut self, columns: &ColumnOrder, width: usize) {
        let positions = self.positions(columns, width);
        self.made.retain_mut(|(id, _)| {
            let Some(&Some(position)) = positions.get(id) else {
                return false;
            };
            *id = ColumnId::Source(position);
            true
        });
    }

    /// 最後に書いた式（まだ無ければ空）。
    #[must_use]
    pub fn last(&self) -> &str {
        self.made.last().map_or("", |(_, text)| text.as_str())
    }

    /// 式で作った列と式（覚えた順・書き直した列は後ろへ回る。計算順は読み込み時に決める）。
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
