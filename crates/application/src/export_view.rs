//! 別ファイルへ表示順で書き出す範囲（GitHub #1074）。通常の保存には渡さない。

use crate::query_results::QueryResults;
use alloc::{sync::Arc, vec::Vec};
use nene_ledger_core::header_rows::HeaderRows;

/// 書き出しを始めた時点の見出しと表示順。並べ替えの位置列は画面と共有する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportView {
    rows: Option<QueryResults>,
    first: u64,
    count: u64,
    columns: Option<Arc<Vec<usize>>>,
    include_header: bool,
    header: Option<HeaderRows>,
}

impl ExportView {
    pub(crate) fn new(rows: &QueryResults, header: Option<HeaderRows>) -> Self {
        Self {
            rows: Some(rows.clone()),
            first: 0,
            count: rows.len(),
            columns: None,
            include_header: true,
            header,
        }
    }

    pub(crate) fn selected(
        rows: Option<&QueryResults>,
        (header, include_header): (Option<HeaderRows>, bool),
        (first, count): (u64, u64),
        columns: Vec<usize>,
    ) -> Self {
        Self {
            rows: rows.cloned(),
            header,
            first,
            count,
            columns: Some(Arc::new(columns)),
            include_header,
        }
    }

    pub(crate) fn columns(&self) -> Option<&[usize]> {
        self.columns.as_deref().map(Vec::as_slice)
    }

    /// 対象列数。表示行の全列を書き出すときは列を制限しない。
    #[must_use]
    pub fn selected_width(&self) -> Option<usize> {
        self.columns().map(<[usize]>::len)
    }

    fn fixed(&self) -> Option<HeaderRows> {
        self.header.filter(|_| self.include_header)
    }

    /// 見出しを除いた対象行数。
    #[must_use]
    pub fn records(&self) -> u64 {
        self.count
    }

    pub(crate) fn lines(&self) -> u64 {
        self.records()
            .saturating_add(self.fixed().map_or(0, HeaderRows::count))
    }

    pub(crate) fn original(&self, line: u64) -> Option<u64> {
        if line >= self.lines() {
            return None;
        }
        let fixed = self.fixed();
        if let Some(view) = &self.rows {
            return view.original_line(line.checked_add(self.first)?, fixed);
        }
        let heads = fixed.map_or(0, HeaderRows::count);
        if line < heads {
            return fixed?.first().checked_add(line);
        }
        let body = self.first.checked_add(line.checked_sub(heads)?)?;
        Some(crate::body_mapping::record_of(body, self.header))
    }
}
