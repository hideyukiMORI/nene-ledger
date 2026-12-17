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

    /// 全行保存のための表示判定。並べ替えと絞り込みが重なるときだけ逆引き用に1行1ビットを使う。
    /// 確保できないときは通常の逆引きに戻る。表全体の表示条件を渡す。
    pub fn visibility(
        &self,
        total: u64,
        stopped: &dyn Fn() -> bool,
    ) -> core::ops::ControlFlow<(), impl Fn(u64) -> bool + '_> {
        let map = if self.rows.as_ref().is_some_and(|rows| !rows.in_save_order())
            && self.lines() < total
        {
            self.visible_bits(total, stopped)?
        } else {
            None
        };
        core::ops::ControlFlow::Continue(move |line| {
            if self.lines() == total {
                return line < total;
            }
            match &map {
                Some(bits) => usize::try_from(line / 64)
                    .ok()
                    .and_then(|word| bits.get(word))
                    .is_some_and(|word| word & (1_u64 << (line % 64)) != 0),
                None => self
                    .rows
                    .as_ref()
                    .is_some_and(|rows| rows.visible_line(line, self.header).is_some()),
            }
        })
    }

    fn visible_bits(
        &self,
        total: u64,
        stopped: &dyn Fn() -> bool,
    ) -> core::ops::ControlFlow<(), Option<Vec<u64>>> {
        use core::ops::ControlFlow;
        let Ok(size) = usize::try_from(total.div_ceil(64)) else {
            return ControlFlow::Continue(None);
        };
        let mut bits = Vec::new();
        if bits.try_reserve_exact(size).is_err() {
            return ControlFlow::Continue(None);
        }
        bits.resize(size, 0_u64);
        for index in 0..self.lines() {
            if stopped() {
                return ControlFlow::Break(());
            }
            let Some(line) = self.original(index) else {
                return ControlFlow::Continue(None);
            };
            let Some(word) = usize::try_from(line / 64)
                .ok()
                .and_then(|i| bits.get_mut(i))
            else {
                return ControlFlow::Continue(None);
            };
            *word |= 1_u64 << (line % 64);
        }
        ControlFlow::Continue(Some(bits))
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

    /// 渡す順の行 `line`（見出しを含む・0 から）の、保存順の位置。範囲の外なら `None`。
    #[must_use]
    pub fn original(&self, line: u64) -> Option<u64> {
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
