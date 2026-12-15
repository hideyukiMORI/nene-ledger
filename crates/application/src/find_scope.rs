//! 何を探すか（ADR 0030 の決定 2）：見えている値で、行の中の列を左から右へ照らす。

use crate::find_projection::FindProjection;
use alloc::string::String;
use alloc::vec::Vec;
use core::ops::{ControlFlow, Range};

use nene_ledger_core::cell_change::CellChange;
use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::find_options::FindOptions;
use nene_ledger_core::find_query::FindQuery;
use nene_ledger_core::order_run::OrderRun;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::row_order::RowOrder;
use nene_ledger_core::structure_problem::StructureProblem;

/// 探す問いと、表示の順の列（同一性）と、書き換えの写し。裏の検索のスレッドにも渡す（原本の行は scan が読む）。
/// 書き換えたセルは書き換えた値で照らし、元の値では当たらない。「セルが無い」にしたセルと、足した列の書き換えていない
/// セル（空）は当たらない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindScope {
    query: FindQuery,
    blank_rows: bool,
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
    positions: Option<FindProjection>,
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
            positions: None,
            blank_rows: false,
        }
    }

    /// 照らす行を、行の並びの区間 `rows` に限る（`None` なら全部・GitHub Issue #513）。
    #[must_use]
    pub fn rows(self, mut rows: Option<Vec<OrderRun>>) -> Self {
        // この写しは所属の判定専用。表示の順は呼び出し側の行の並びで決まる。
        for run in rows.iter_mut().flatten() {
            if let OrderRun::Added(ids) = run {
                ids.sort_unstable();
            }
        }
        Self { rows, ..self }
    }

    pub(crate) fn projected(mut self, mut positions: Vec<(RowId, u64)>) -> Self {
        // 絞り込みと並べ替えは行を複製しない。表示位置を保持したまま同一性で引ける順にする。
        positions.sort_by_key(|&(row, _)| row);
        self.positions = Some(FindProjection::Indexed(positions));
        self
    }

    /// 表示順の検索では表示位置で比較し、範囲外は飛ばす。
    #[must_use]
    pub fn projected_line(&self, row: RowId) -> Option<u64> {
        self.positions.as_ref()?.line(row)
    }

    pub(crate) fn natural(
        mut self,
        view: &crate::query_results::QueryResults,
        header: Option<nene_ledger_core::header_rows::HeaderRows>,
        lines: Range<u64>,
    ) -> Self {
        self.positions = Some(FindProjection::Natural {
            view: alloc::boxed::Box::new(view.clone()),
            header,
            lines,
        });
        self
    }

    /// 検索範囲に表示順の指定があるか。
    #[must_use]
    pub fn has_projection(&self) -> bool {
        self.positions.is_some()
    }

    /// 表示だけの並べ替え・絞り込み、または原本行の前後が変わった値検索は表示位置で比較する。
    /// 原本行の削除と行の追加だけなら、原本の番号順のまま探せる。
    #[must_use]
    pub fn uses_display_order(&self, rows: &RowOrder) -> bool {
        self.has_projection()
            || (self.problem.is_none()
                && !rows
                    .runs()
                    .iter()
                    .filter_map(|run| match run {
                        OrderRun::Source { first, .. } => Some(*first),
                        OrderRun::Added(_) => None,
                    })
                    .is_sorted())
    }

    /// 行 `row` を照らすか。
    #[must_use]
    pub fn covers_row(&self, row: RowId) -> bool {
        if self.has_projection() {
            return self.projected_line(row).is_some();
        }
        let Some(runs) = &self.rows else {
            return true;
        };
        runs.iter().any(|run| match (run, row) {
            (OrderRun::Source { first, count }, RowId::Source(record)) => {
                record >= *first && count.is_none_or(|count| record.saturating_sub(*first) < count)
            }
            (OrderRun::Added(added), RowId::Added(id)) => added.binary_search(&id).is_ok(),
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
            positions: None,
            blank_rows: false,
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

    pub(crate) fn blanks(mut self) -> Self {
        self.blank_rows = true;
        self
    }
    pub(crate) fn seeks_blank(&self) -> bool {
        self.blank_rows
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
        !self.blank_rows
            && self.problem.is_none()
            && self.edits.transformed_columns().next().is_none()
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
        self.in_row_checked((row, columns), source, &mut || false)
            .continue_value()
            .flatten()
    }

    /// 行 `row` の表示の列 `columns` のうち、右から見て最初に当たる列（前へ探すとき）。
    pub fn last_in_row<S: Fn(usize) -> Option<String>>(
        &self,
        row: RowId,
        columns: Range<usize>,
        source: S,
    ) -> Option<usize> {
        self.in_row_checked((row, columns.rev()), source, &mut || false)
            .continue_value()
            .flatten()
    }

    /// 指定順の列を照らし、セル内での取消も区別して返す。
    pub fn in_row_checked<S, I, F>(
        &self,
        (row, columns): (RowId, I),
        source: S,
        stopped: &mut F,
    ) -> ControlFlow<(), Option<usize>>
    where
        S: Fn(usize) -> Option<String>,
        I: Iterator<Item = usize>,
        F: FnMut() -> bool,
    {
        if stopped() {
            return ControlFlow::Break(());
        }
        if !self.covers_row(row) {
            return ControlFlow::Continue(None);
        }
        if self.blank_rows {
            if !columns.into_iter().any(|index| index == 0) {
                return ControlFlow::Continue(None);
            }
            return self.blank_hit(row, &source, stopped);
        }
        for display in columns {
            if self.hits_checked((row, display), &source, stopped)? {
                return ControlFlow::Continue(Some(display));
            }
        }
        ControlFlow::Continue(None)
    }

    fn blank_hit<S: Fn(usize) -> Option<String>, F: FnMut() -> bool>(
        &self,
        row: RowId,
        source: &S,
        stopped: &mut F,
    ) -> ControlFlow<(), Option<usize>> {
        for display in 0..self.width() {
            if self.hits_checked((row, display), source, stopped)? {
                return ControlFlow::Continue(None);
            }
        }
        ControlFlow::Continue(Some(0))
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
        self.replaced_cell_checked((row, display), (source, replacement), &mut || false)
            .continue_value()
            .flatten()
    }

    /// 置換途中の取消では書き換えを返さない。元の値の複製も短い区間ごとに確認する。
    pub fn replaced_cell_checked<S, F>(
        &self,
        (row, display): (RowId, usize),
        (source, replacement): (&S, &str),
        stopped: &mut F,
    ) -> ControlFlow<(), Option<(CellChange, String)>>
    where
        S: Fn(usize) -> Option<String>,
        F: FnMut() -> bool,
    {
        if stopped() {
            return ControlFlow::Break(());
        }
        if !self.covers(display) || !self.covers_row(row) {
            return ControlFlow::Continue(None);
        }
        let Some(&column) = self.columns.get(display) else {
            return ControlFlow::Continue(None);
        };
        let file = match column {
            ColumnId::Source(index) => source(index),
            ColumnId::Added(_) => None,
        };
        let Some(before) = self.edits.resolved(row, column, file.as_deref()) else {
            return ControlFlow::Continue(None);
        };
        let Some(change) = Self::replace_value(
            (&self.edits, row, column),
            before,
            (&self.query, replacement),
            stopped,
        )?
        else {
            return ControlFlow::Continue(None);
        };
        ControlFlow::Continue(Some((change, file.unwrap_or_default())))
    }

    pub(crate) fn replace_value<F: FnMut() -> bool>(
        (edits, row, column): (&CellEdits, RowId, ColumnId),
        before: &str,
        (query, replacement): (&FindQuery, &str),
        stopped: &mut F,
    ) -> ControlFlow<(), Option<CellChange>> {
        let display = edits.transformed(row, column, before);
        let shown = display.as_deref().unwrap_or(before);
        let Some(after) = query.replaced_checked(shown, replacement, stopped)? else {
            return ControlFlow::Continue(None);
        };
        // 表示値をそのまま書き戻すと、a → aa のような規則を二重に掛けてしまう。
        if after == shown
            || edits
                .transformed(row, column, &after)
                .as_deref()
                .unwrap_or(&after)
                == shown
        {
            return ControlFlow::Continue(None);
        }
        let mut original = String::with_capacity(before.len());
        for part in nene_ledger_core::text_chunks::chunks(before) {
            if stopped() {
                return ControlFlow::Break(());
            }
            original.push_str(part);
        }
        ControlFlow::Continue(Some(CellChange::new(row, column, original, after)))
    }

    pub(crate) fn preview_pair<'a>(
        &self,
        change: &'a CellChange,
    ) -> (alloc::borrow::Cow<'a, str>, alloc::borrow::Cow<'a, str>) {
        let shown = |text| {
            self.edits
                .transformed(change.row(), change.column(), text)
                .unwrap_or(alloc::borrow::Cow::Borrowed(text))
        };
        (shown(change.before()), shown(change.after()))
    }

    pub(crate) fn transforms(&self) -> bool {
        self.edits.transformed_columns().next().is_some()
    }

    /// 行 `row` の表示の `display` 列目のセルが当たるか。
    fn hits_checked<S: Fn(usize) -> Option<String>, F: FnMut() -> bool>(
        &self,
        (row, display): (RowId, usize),
        source: &S,
        stopped: &mut F,
    ) -> ControlFlow<(), bool> {
        if stopped() {
            return ControlFlow::Break(());
        }
        if self.problem.is_some() || !self.covers(display) {
            return ControlFlow::Continue(false);
        }
        let Some(&column) = self.columns.get(display) else {
            return ControlFlow::Continue(false);
        };
        let mut matches = |value: &str| {
            let changed = self.edits.transformed(row, column, value);
            let shown = changed.as_deref().unwrap_or(value);
            if self.blank_rows {
                ControlFlow::Continue(!shown.is_empty())
            } else {
                self.query.matches_checked(shown, stopped)
            }
        };
        match self.edits.get(row, column) {
            Some(CellValue::Text(value)) => matches(value),
            Some(CellValue::Absent) => ControlFlow::Continue(false),
            None => match column {
                ColumnId::Source(index) => match source(index) {
                    Some(value) => matches(&value),
                    None => ControlFlow::Continue(false),
                },
                ColumnId::Added(_) => ControlFlow::Continue(false),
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
    fn projected_lookup_keeps_mixed_row_ids_and_excludes_hidden_rows() {
        let row = |number| {
            if number % 2 == 0 {
                RowId::Source(number / 2)
            } else {
                RowId::Added(number / 2)
            }
        };
        let positions: Vec<_> = (0_u64..1024_u64)
            .filter(|number| number % 7 != 0)
            .zip(1_u64..)
            .map(|(number, line)| (row((number * 337) % 1024), line))
            .collect();
        let projected = scope("x", CellEdits::empty()).projected(positions.clone());
        for number in 0_u64..1024_u64 {
            let id = row(number);
            let expected = positions
                .iter()
                .find(|(key, _)| *key == id)
                .map(|(_, line)| *line);
            assert_eq!(projected.projected_line(id), expected);
            assert_eq!(projected.covers_row(id), expected.is_some());
        }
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
    fn transformed_find_keeps_raw_undo_and_shows_final_replacement() {
        use nene_ledger_core::{
            column_transform::ColumnTransform, dialect::Dialect, transform::Transform,
        };
        let row = RowId::Source(2);
        let column = ColumnId::Source(1);
        let mut edits = CellEdits::empty();
        for rule in [Transform::CompactSpaces, Transform::Upper] {
            edits.push_transform(ColumnTransform {
                column,
                rule,
                header: None,
            });
        }
        let query = scope("A B", edits);
        let source = |_| Some(String::from("a  b!"));
        assert!(!query.skips_ascii_record(row, b"x,a  b!", &Dialect::rfc4180()));
        assert_eq!(query.first_in_row(row, 0..1, source), Some(0));
        let (change, file) = query.replaced_cell((row, 0), &source, "z").unwrap();
        assert_eq!(change.before(), "a  b!");
        assert_eq!(file, "a  b!");
        let (from, to) = query.preview_pair(&change);
        assert_eq!(from, "A B!");
        assert_eq!(to, "Z!");
        assert!(query.replaced_cell((row, 0), &source, "a b").is_none());
    }

    #[test]
    fn transformed_find_same_replacement_keeps_shown_and_raw_text() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut edits = CellEdits::empty();
        let pattern = FindQuery::new("a", FindOptions::standard());
        edits.push_transform(ColumnTransform {
            column: ColumnId::Source(1),
            rule: Transform::Replace((pattern, String::from("aa")).into()),
            header: None,
        });
        let row = RowId::Source(2);
        let query = scope("1", edits).within(Some(0..1));
        let source = |_| Some(String::from("a1"));
        assert_eq!(query.first_in_row(row, 0..3, source), Some(0));
        assert!(query.replaced_cell((row, 0), &source, "1").is_none());
        assert!(query.replaced_cell((row, 1), &source, "2").is_none());
    }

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

    #[test]
    fn moved_added_rows_use_the_same_rectangle_for_find_and_replace() {
        let mut edits = CellEdits::empty();
        let mut ids = Vec::new();
        for id in (0_u64..4096).rev() {
            if id % 5 != 0 {
                ids.push(id);
            }
            for column in [ColumnId::Source(0), ColumnId::Source(1), ColumnId::Added(0)] {
                edits.set(RowId::Added(id), column, CellValue::Text(String::from("x")));
            }
        }
        ids.rotate_left(137);
        let selected = scope("x", edits)
            .rows(Some(vec![OrderRun::Added(ids)]))
            .within(Some(1..3));
        for id in 0_u64..4096 {
            let row = RowId::Added(id);
            let inside = id % 5 != 0;
            assert_eq!(
                selected.first_in_row(row, 0..3, |_| None),
                inside.then_some(1)
            );
            assert_eq!(
                selected.last_in_row(row, 0..3, |_| None),
                inside.then_some(2)
            );
            for display in 0..3 {
                let change = selected.replaced_cell((row, display), &|_| None, "y");
                assert_eq!(change.is_some(), inside && display > 0);
            }
        }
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
