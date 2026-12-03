//! 保存に成功した出力の印と、実際に計画したセル値（GitHub Issue #657）。

use nene_ledger_application::file_stamp::FileStamp;
use nene_ledger_core::cell_edits::CellEdits;

/// 書込み成功後だけ返す。書き出しと既成計画では、表へ反映する値は空。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveOutput {
    stamp: FileStamp,
    edits: CellEdits,
}

impl SaveOutput {
    pub(crate) fn new(stamp: FileStamp, edits: CellEdits) -> Self {
        Self { stamp, edits }
    }

    /// 同期した出力の印。
    #[must_use]
    pub const fn stamp(&self) -> FileStamp {
        self.stamp
    }

    /// 印と、保存の計画に使った編集値を取り出す。
    #[must_use]
    pub fn into_parts(self) -> (FileStamp, CellEdits) {
        (self.stamp, self.edits)
    }
}
