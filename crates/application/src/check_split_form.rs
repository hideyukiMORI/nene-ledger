//! 検査の結果を分けて書く形（ADR 0053 の決定 2・3）。

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::language::Language;

use crate::export_shape::ExportShape;

/// 正常な行のファイルの形（元の表の方言・行の終わり方・BOM の有無）と、要確認の行のファイルの列の名前と理由の言語。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckSplitForm {
    header: Option<HeaderRows>,
    labels: Vec<String>,
    language: Language,
    shape: ExportShape,
    bom: bool,
}

impl CheckSplitForm {
    /// 見出しの行 `header`、表の列ごとの名前 `labels`（名前の無い列は空）、理由の言語 `language`、
    /// 正常な行の書き方 `shape` と、先頭に BOM を書くか `bom`。
    #[must_use]
    pub const fn new(
        header: Option<HeaderRows>,
        labels: Vec<String>,
        language: Language,
        (shape, bom): (ExportShape, bool),
    ) -> Self {
        Self {
            header,
            labels,
            language,
            shape,
            bom,
        }
    }

    /// 見出しの行。
    #[must_use]
    pub const fn header(&self) -> Option<HeaderRows> {
        self.header
    }

    /// 表の行 `position` が見出しの行か。
    pub(crate) fn is_header(&self, position: u64) -> bool {
        self.header.is_some_and(|header| header.contains(position))
    }

    /// 表の列 `column`（0 始まり）の名前。名前が無ければ列の番号（1 始まり）。
    pub(crate) fn label(&self, column: usize) -> String {
        self.labels
            .get(column)
            .filter(|name| !name.is_empty())
            .cloned()
            .unwrap_or_else(|| column.saturating_add(1).to_string())
    }

    /// 列の数（名前を持つ表の幅）。
    pub(crate) fn width(&self) -> usize {
        self.labels.len()
    }

    /// 理由の言語。
    pub(crate) const fn language(&self) -> Language {
        self.language
    }

    /// 正常な行の書き方。
    pub(crate) const fn shape(&self) -> ExportShape {
        self.shape
    }

    /// 正常な行のファイルの先頭に BOM を書くか。
    pub(crate) const fn bom(&self) -> bool {
        self.bom
    }
}
