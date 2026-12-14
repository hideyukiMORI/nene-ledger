//! 別ファイルへ表示順で書き出す範囲（GitHub #1074）。通常の保存には渡さない。

use crate::query_results::QueryResults;
use nene_ledger_core::header_rows::HeaderRows;

/// 書き出しを始めた時点の見出しと表示順。並べ替えの位置列は画面と共有する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportView {
    rows: QueryResults,
    header: Option<HeaderRows>,
}

impl ExportView {
    pub(crate) fn new(rows: &QueryResults, header: Option<HeaderRows>) -> Self {
        Self {
            rows: rows.clone(),
            header,
        }
    }

    /// 見出しを除いた対象行数。
    #[must_use]
    pub fn records(&self) -> u64 {
        self.rows.len()
    }

    pub(crate) fn lines(&self) -> u64 {
        self.records()
            .saturating_add(self.header.map_or(0, HeaderRows::count))
    }

    pub(crate) fn original(&self, line: u64) -> Option<u64> {
        self.rows.original_line(line, self.header)
    }
}
