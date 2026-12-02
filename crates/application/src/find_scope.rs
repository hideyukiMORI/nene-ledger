//! 何を探すか（ADR 0030 の決定 2）：見えている値で、行の中の列を左から右へ照らす。

use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;

use nene_ledger_core::cell_change::CellChange;
use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::find_options::FindOptions;
use nene_ledger_core::find_query::FindQuery;
use nene_ledger_core::order_run::OrderRun;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::structure_problem::StructureProblem;

/// 探す問いと、表示の順の列（同一性）と、書き換えの写し。裏の検索のスレッドにも渡す（原本の行は scan が読む）。
/// 書き換えたセルは書き換えた値で照らし、元の値では当たらない。「セルが無い」にしたセルと、足した列の書き換えていない
/// セル（空）は当たらない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindScope {
    query: FindQuery,
    columns: Vec<ColumnId>,
    edits: CellEdits,
    /// 値の問いの代わりに、列の数がこれと違う原本の行（の 1 列目）に当たる（列の数が見出しと違う次の行へ・GitHub Issue #338）。
    shape: Option<usize>,
    problem: Option<StructureProblem>,
    /// 照らす表示の列をこの範囲に限る（列を選んで検索・置換を開いたとき・GitHub Issue #411）。`None` なら全部の列。
    within: Option<Range<usize>>,
    /// 照らす行をこの区間（行の並びの区間・行の同一性）に限る（矩形の範囲を選んで検索・置換を開いたとき・GitHub
    /// Issue #513）。`None` なら全部の行。
    rows: Option<Vec<OrderRun>>,
}

impl FindScope {
    /// 問い `query` を、表示の順の列 `columns` と書き換え `edits` で照らす。
    #[must_use]
    pub fn new(query: FindQuery, columns: Vec<ColumnId>, edits: CellEdits) -> Self {
        Self {
            query,
            columns,
            edits,
            shape: None,
            problem: None,
            within: None,
            rows: None,
        }
    }

    /// 照らす行を、行の並びの区間 `rows` に限る（`None` なら全部・GitHub Issue #513）。
    #[must_use]
    pub fn rows(self, rows: Option<Vec<OrderRun>>) -> Self {
        Self { rows, ..self }
    }

    /// 行 `row` を照らすか。
    fn covers_row(&self, row: RowId) -> bool {
        let Some(runs) = &self.rows else {
            return true;
        };
        runs.iter().any(|run| match (run, row) {
            (OrderRun::Source { first, count }, RowId::Source(record)) => {
                record >= *first && count.is_none_or(|count| record.saturating_sub(*first) < count)
            }
            (OrderRun::Added(added), RowId::Added(id)) => added.contains(&id),
            (OrderRun::Source { .. }, RowId::Added(_)) | (OrderRun::Added(_), RowId::Source(_)) => {
                false
            }
        })
    }

    /// 照らす表示の列を `within` に限る（`None` なら全部・GitHub Issue #411）。
    #[must_use]
    pub fn within(self, within: Option<Range<usize>>) -> Self {
        Self { within, ..self }
    }

    /// 表示の `display` 列目を照らすか。
    fn covers(&self, display: usize) -> bool {
        self.within
            .as_ref()
            .is_none_or(|within| within.contains(&display))
    }

    /// 列の数が `expected`（見出しのセルの数）と違う原本の行に当たる問い（GitHub Issue #338）。値は照らさない。足した行は
    /// 当たらない（原本に無い）。
    #[must_use]
    pub fn shape(expected: usize, columns: Vec<ColumnId>) -> Self {
        Self::structure(StructureProblem::Columns, Some(expected), columns)
    }

    /// 原本の構造上の問題を探す。値の検索とは独立した全行の問い。
    #[must_use]
    pub fn structure(
        kind: StructureProblem,
        expected: Option<usize>,
        columns: Vec<ColumnId>,
    ) -> Self {
        Self {
            query: FindQuery::new("", FindOptions::standard()),
            columns,
            edits: CellEdits::empty(),
            shape: expected,
            problem: Some(kind),
            within: None,
            rows: None,
        }
    }

    /// 列の数の問いなら、見出しのセルの数。
    #[must_use]
    pub const fn expected_cells(&self) -> Option<usize> {
        self.shape
    }

    /// 構造の検索なら、探す問題の種類。
    #[must_use]
    pub const fn problem_kind(&self) -> Option<StructureProblem> {
        self.problem
    }

    /// 問い。
    #[must_use]
    pub const fn query(&self) -> &FindQuery {
        &self.query
    }

    /// 表示の列の数。
    #[must_use]
    pub fn width(&self) -> usize {
        self.columns.len()
    }

    /// 原本の行 `row` を、方言 `dialect` で書いた ASCII だけのレコードのバイト列 `raw` から照らさずに除けるか（書き換えた
    /// 行は除かない）。
    #[must_use]
    pub fn skips_ascii_record(&self, row: RowId, raw: &[u8], dialect: &Dialect) -> bool {
        self.problem.is_none()
            && !self.edits.touches_row(row)
            && raw.is_ascii()
            && self.query.rules_out_ascii(raw, dialect)
    }

    /// 行 `row` の表示の列 `columns` のうち、左から見て最初に当たる列。`source` は原本の `n` 列目の値（無ければ `None`）。
    pub fn first_in_row<S: Fn(usize) -> Option<String>>(
        &self,
        row: RowId,
        columns: Range<usize>,
        source: S,
    ) -> Option<usize> {
        columns
            .into_iter()
            .find(|&display| self.hits(row, display, &source))
    }

    /// 行 `row` の表示の列 `columns` のうち、右から見て最初に当たる列（前へ探すとき）。
    pub fn last_in_row<S: Fn(usize) -> Option<String>>(
        &self,
        row: RowId,
        columns: Range<usize>,
        source: S,
    ) -> Option<usize> {
        columns
            .into_iter()
            .rev()
            .find(|&display| self.hits(row, display, &source))
    }

    /// 行 `row` の表示の `display` 列目のセルの当たった所を `replacement` に置き換える書き換えと、そのセルのファイルの今の値
    /// （置換・ADR 0030 の決定 6）。`source` は原本の `n` 列目の値。当たらないか、置き換えても見えている値が変わらなければ
    /// `None`。照らすセルは `first_in_row` と同じ（書き換えた値・「セルが無い」と足した列の書き換えていないセルは当たらない）。
    pub fn replaced_cell<S: Fn(usize) -> Option<String>>(
        &self,
        (row, display): (RowId, usize),
        source: &S,
        replacement: &str,
    ) -> Option<(CellChange, String)> {
        if !self.covers(display) || !self.covers_row(row) {
            return None;
        }
        let &column = self.columns.get(display)?;
        let file = match column {
            ColumnId::Source(index) => source(index),
            ColumnId::Added(_) => None,
        };
        let shown = match self.edits.get(row, column) {
            Some(CellValue::Text(value)) => value.clone(),
            Some(CellValue::Absent) => return None,
            None => match column {
                ColumnId::Source(_) => file.clone()?,
                ColumnId::Added(_) => return None,
            },
        };
        let after = self.query.replaced(&shown, replacement)?;
        (after != shown).then(|| {
            (
                CellChange::new(row, column, shown, after),
                file.unwrap_or_default(),
            )
        })
    }

    /// 行 `row` の表示の `display` 列目のセルが当たるか。
    fn hits<S: Fn(usize) -> Option<String>>(&self, row: RowId, display: usize, source: &S) -> bool {
        // 列の数の問いは、行のレコード全体で照らす（`FindFold`）。セルごとには当たらない。
        if self.problem.is_some() || !self.covers(display) || !self.covers_row(row) {
            return false;
        }
        let Some(&column) = self.columns.get(display) else {
            return false;
        };
        match self.edits.get(row, column) {
            Some(CellValue::Text(value)) => self.query.matches(value),
            Some(CellValue::Absent) => false,
            None => match column {
                ColumnId::Source(index) => {
                    source(index).is_some_and(|value| self.query.matches(&value))
                }
                ColumnId::Added(_) => false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use nene_ledger_core::find_options::FindOptions;

    fn scope(text: &str, edits: CellEdits) -> FindScope {
        FindScope::new(
            FindQuery::new(text, FindOptions::standard()),
            vec![ColumnId::Source(1), ColumnId::Source(0), ColumnId::Added(0)],
            edits,
        )
    }

    fn cells(index: usize) -> Option<String> {
        ["tokyo", "osaka"]
            .get(index)
            .map(|&value| String::from(value))
    }

    #[test]
    fn rows_are_searched_in_the_shown_order_with_edits_over_the_source() {
        let row = RowId::Source(4);
        // 表示の順は osaka・tokyo・足した列。
        assert_eq!(
            scope("o", CellEdits::empty()).first_in_row(row, 0..3, cells),
            Some(0)
        );
        assert_eq!(
            scope("o", CellEdits::empty()).last_in_row(row, 0..3, cells),
            Some(1)
        );
        assert_eq!(
            scope("tok", CellEdits::empty()).first_in_row(row, 0..1, cells),
            None
        );
        let mut edits = CellEdits::empty();
        let _kyoto = edits.set(
            row,
            ColumnId::Source(0),
            CellValue::Text(String::from("kyoto")),
        );
        let _tokyo = edits.set(
            row,
            ColumnId::Added(0),
            CellValue::Text(String::from("Tokyo")),
        );
        // 書き換えた値で当たり、元の値（tokyo）では当たらない。
        let edited = scope("tok", edits.clone());
        assert_eq!(edited.first_in_row(row, 0..3, cells), Some(2));
        assert_eq!(
            scope("kyoto", edits).first_in_row(row, 0..3, cells),
            Some(1)
        );
    }

    /// 置き換えは当たるセルと同じセルに、見えている値（書き換えた値）を元に書く。ファイルの値も添える。
    #[test]
    fn replacing_writes_over_the_shown_value_of_matching_cells() {
        let row = RowId::Source(4);
        let plain = scope("o", CellEdits::empty());
        let (change, file) = plain.replaced_cell((row, 0), &cells, "0").unwrap();
        assert_eq!(
            change,
            CellChange::new(
                row,
                ColumnId::Source(1),
                String::from("osaka"),
                String::from("0saka")
            )
        );
        assert_eq!(file, "osaka");
        // 足した列の書き換えていないセルと、置き換えても変わらないセルは書かない。
        assert_eq!(plain.replaced_cell((row, 2), &cells, "0"), None);
        assert_eq!(plain.replaced_cell((row, 0), &cells, "o"), None);
        let mut edits = CellEdits::empty();
        let _kyoto = edits.set(
            row,
            ColumnId::Source(0),
            CellValue::Text(String::from("kyoto")),
        );
        let (edited, original) = scope("kyo", edits)
            .replaced_cell((row, 1), &cells, "X")
            .unwrap();
        assert_eq!(edited.after(), "Xto");
        assert_eq!(original, "tokyo");
    }

    /// 列を選んで開いたら、その表示の列だけを照らし、置き換える（GitHub Issue #411）。
    #[test]
    fn a_scope_within_columns_skips_the_others() {
        // 表示の 0 列目は原本の 1 列目、1 列目は原本の 0 列目。
        let source = |index: usize| Some(String::from(["送料無料", "送料無料 対象"][index]));
        let all = scope("送料無料", CellEdits::empty());
        assert_eq!(all.first_in_row(RowId::Source(0), 0..3, source), Some(0));
        let second = all.clone().within(Some(1..2));
        assert_eq!(second.first_in_row(RowId::Source(0), 0..3, source), Some(1));
        assert_eq!(second.last_in_row(RowId::Source(0), 0..3, source), Some(1));
        assert!(
            second
                .replaced_cell((RowId::Source(0), 0), &source, "無料")
                .is_none()
        );
        assert!(
            second
                .replaced_cell((RowId::Source(0), 1), &source, "無料")
                .is_some()
        );
    }

    /// 行の区間に限ると、区間の外の行は当たらない。原本の行は番号の範囲で、足した行は通し番号で照らす（GitHub Issue
    /// #513）。
    #[test]
    fn a_row_span_covers_source_ranges_and_added_rows() {
        let query = FindQuery::new("a", FindOptions::standard());
        let columns = vec![ColumnId::Source(0)];
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Added(7),
            ColumnId::Source(0),
            CellValue::Text(String::from("a")),
        );
        edits.set(
            RowId::Added(8),
            ColumnId::Source(0),
            CellValue::Text(String::from("a")),
        );
        let runs = vec![
            OrderRun::Source {
                first: 2,
                count: Some(2),
            },
            OrderRun::Added(vec![7]),
        ];
        let scope = FindScope::new(query, columns, edits).rows(Some(runs));
        let value = |_: usize| Some(String::from("a"));
        let hit = |row: RowId| scope.first_in_row(row, 0..1, value).is_some();
        assert!(!hit(RowId::Source(1)));
        assert!(hit(RowId::Source(2)));
        assert!(hit(RowId::Source(3)));
        assert!(!hit(RowId::Source(4)));
        assert!(hit(RowId::Added(7)));
        assert!(!hit(RowId::Added(8)));
    }
}
