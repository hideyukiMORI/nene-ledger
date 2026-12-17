//! 検査の結果を分けて書く形（ADR 0053 の決定 2・3）。

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::language::Language;

use crate::column_totals::ColumnTotals;
use crate::export_shape::ExportShape;
use crate::sum_column::SumColumn;

/// 正常な行のファイルの形（元の表の方言・行の終わり方・BOM の有無）と、要確認の行のファイルの列の名前と理由の言語。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckSplitForm {
    header: Option<HeaderRows>,
    labels: Vec<String>,
    language: Language,
    shape: ExportShape,
    bom: bool,
    /// 正常と要確認を別に集計する列（ADR 0053 の追記）。
    sums: Vec<SumColumn>,
    /// 実行の記録を付けるか（ADR 0054）。付けるときだけ、列と理由ごとの違反を数える。
    record: bool,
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
            sums: Vec::new(),
            record: false,
        }
    }

    /// 正常と要確認を別に集計する列 `sums` を持つ形（書く 2 つのファイルの形は変えない）。
    #[must_use]
    pub fn with_sums(self, sums: Vec<SumColumn>) -> Self {
        Self { sums, ..self }
    }

    /// 実行の記録を付ける形（列と理由ごとの違反も数える・書く 2 つのファイルの形は変えない）。
    #[must_use]
    pub fn with_record(self) -> Self {
        Self {
            record: true,
            ..self
        }
    }

    /// 実行の記録を付けるか。
    #[must_use]
    pub const fn records(&self) -> bool {
        self.record
    }

    /// 集計の列ごとの、まだ何も足していない合計。
    pub(crate) fn totals(&self) -> Vec<ColumnTotals> {
        self.sums
            .iter()
            .map(|sum| ColumnTotals::new(sum.clone(), self.label(sum.column())))
            .collect()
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
    #[must_use]
    pub fn label(&self, column: usize) -> String {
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
