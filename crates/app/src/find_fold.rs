//! 原本のレコードを裏の仕事で探す畳み込み（ADR 0030 の決定 2・4）。

use core::ops::ControlFlow;
use nene_ledger_application::{find_completion::FindCompletion, found_cell::FoundCell};
use std::sync::Arc;

use crate::structure_inspection::has_problem;
use nene_ledger_application::find_scope::FindScope;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::row_order::RowOrder;
use nene_ledger_core::structure_problem::StructureProblem;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_core::value::value;
use nene_ledger_scan::decoding::decode;
use nene_ledger_scan::record_fold::RecordFold;
use nene_ledger_scan::split_fold::SplitFold;
use nene_ledger_scan::window_record::WindowRecord;

use nene_ledger_application::find_bound::FindBound;

/// 原本のレコードを順に照らす。境（`FindBound`）より後ろを原本順に探すときは最初に当たった所で止まり、前を探すときは最後まで
/// 読んで最後に当たった所を残す。見出しのレコードと、
/// 並びから消したレコードは照らさない。列数の検査では前書きも除く（件数と同じ対象・GitHub Issue #556）。
/// 足した行は application が探す（原本に無い）。
#[derive(Debug, Clone)]
pub(crate) struct FindFold {
    scope: Arc<FindScope>,
    format: TextFormat,
    header: Option<HeaderRows>,
    rows: RowOrder,
    bound: FindBound,
    display_order: bool,
    found: Option<(u64, usize)>,
}

impl FindFold {
    /// 問いと列と書き換え `scope` を、読み方 `format` で照らす。見出しのレコードは `header`、行の並びは `rows`。
    pub(crate) fn new(
        scope: impl Into<Arc<FindScope>>,
        (format, header): (TextFormat, Option<HeaderRows>),
        rows: RowOrder,
        bound: FindBound,
    ) -> Self {
        let scope = scope.into();
        Self {
            display_order: scope.uses_display_order(&rows),
            scope,
            format,
            header,
            rows,
            bound,
            found: None,
        }
    }

    /// 当たったレコードの番号（表示順の検索なら表示位置）と表示の列（無ければ `None`）。
    pub(crate) fn found(&self) -> Option<(u64, usize)> {
        self.found
    }

    /// 原本と追加行を同じスナップショットで合わせる。
    pub(crate) fn complete<F: FnMut() -> bool>(
        self,
        plan: FindCompletion,
        stopped: &mut F,
    ) -> ControlFlow<(), FoundCell> {
        if self.display_order {
            return plan.finish(&self.scope, self.found, stopped);
        }
        let source = self.found.and_then(|(record, column)| {
            self.rows
                .position_of(RowId::Source(record))
                .map(|line| (line, column))
        });
        plan.finish(&self.scope, source, stopped)
    }

    fn candidate_line(&self, number: u64) -> Option<u64> {
        if !self.display_order {
            return Some(number);
        }
        let row = RowId::Source(number);
        let line = if self.scope.has_projection() {
            self.scope.projected_line(row)?
        } else {
            self.rows.position_of(row)?
        };
        match self.bound {
            FindBound::After(Some((at, _))) if line < at => None,
            FindBound::Before(Some((at, _))) if line > at => None,
            FindBound::After(_) | FindBound::Before(_) => Some(line),
        }
    }

    fn nearer(&self, next: Option<(u64, usize)>) -> Option<(u64, usize)> {
        let hits = self.found.into_iter().chain(next);
        match self.bound {
            FindBound::After(_) => hits.min(),
            FindBound::Before(_) => hits.max(),
        }
    }

    /// 値の検索は見出しを、列数の検査は前書きも除く。他の検査は全行。
    fn skips_header(&self, number: u64) -> bool {
        self.header
            .is_some_and(|header| match self.scope.problem_kind() {
                None => header.contains(number),
                Some(StructureProblem::Columns) => number < header.end(),
                Some(
                    StructureProblem::UnclosedQuote
                    | StructureProblem::InvalidEncoding
                    | StructureProblem::TrailingQuote,
                ) => false,
            })
    }

    /// 列の数の問い（GitHub Issue #338）：セルを読まずに、レコード `number` のセルの数 `cells` が `expected` と違い、境より
    /// 先（前へ探すなら手前）なら、その 1 列目に当たる。
    fn problem(&mut self, number: u64, matches: bool) {
        if !matches {
            return;
        }
        let Some(line) = self.candidate_line(number) else {
            return;
        };
        let beyond = match self.bound {
            FindBound::After(after) => after.is_none_or(|(at, _)| line > at),
            FindBound::Before(before) => before.is_none_or(|(at, _)| line < at),
        };
        if beyond {
            self.found = self.nearer(Some((line, 0)));
        }
    }
}

impl RecordFold for FindFold {
    fn inspects_structure(&self) -> bool {
        self.scope.problem_kind().is_some()
    }

    fn skips_record(&self, number: u64, bytes: &[u8]) -> bool {
        let row = RowId::Source(number);
        self.skips_header(number)
            || (self.format.encoding().keeps_ascii()
                && self
                    .scope
                    .skips_ascii_record(row, bytes, &self.format.dialect()))
            || (!self.rows.is_whole() && self.rows.position_of(row).is_none())
    }

    fn record(&mut self, number: u64, record: &WindowRecord) {
        let _flow = self.record_checked(number, record, || ControlFlow::Continue(()));
    }

    fn record_checked<R: FnMut() -> ControlFlow<()>>(
        &mut self,
        number: u64,
        record: &WindowRecord,
        mut report: R,
    ) -> ControlFlow<()> {
        report()?;
        if self.skips_record(number, record.bytes()) {
            return ControlFlow::Continue(());
        }
        let row = RowId::Source(number);
        if let Some(kind) = self.scope.problem_kind() {
            self.problem(
                number,
                has_problem(record, self.format, kind, self.scope.expected_cells()),
            );
            return ControlFlow::Continue(());
        }
        let Some(line) = self.candidate_line(number) else {
            return report();
        };
        let width = self.scope.width();
        let dialect = self.format.dialect();
        let encoding = self.format.encoding();
        let fields = record.record().fields();
        let source = |index: usize| {
            fields.get(index).map(|&field| {
                let raw = value(record.bytes(), field, &dialect);
                String::from(decode(encoding, &raw).text())
            })
        };
        let found = match self.bound {
            FindBound::After(after) => {
                let first = match after {
                    Some((at, column)) if at == line => column.saturating_add(1),
                    Some(_) | None => 0,
                };
                self.scope
                    .in_row_checked((row, first..width), source, &mut || report().is_break())?
            }
            FindBound::Before(before) => {
                let end = match before {
                    Some((at, column)) if at == line => column,
                    Some(_) | None => width,
                };
                self.scope
                    .in_row_checked((row, (0..end).rev()), source, &mut || report().is_break())?
            }
        };
        if let Some(column) = found {
            self.found = self.nearer(Some((line, column)));
        }
        report()
    }

    fn is_done(&self) -> bool {
        match self.bound {
            FindBound::After(_) => !self.display_order && self.found.is_some(),
            FindBound::Before(_) => false,
        }
    }
}

impl SplitFold for FindFold {
    /// 前へ探すときは前の部分の当たりを、後ろへ探すときは後ろの部分の当たりを残す（分け方に依らない・QLT-008）。
    fn merged(self, later: Self) -> Self {
        let found = self.nearer(later.found);
        Self { found, ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opening::guess_format;
    use core::ops::ControlFlow;
    use nene_ledger_core::cell_edits::CellEdits;
    use nene_ledger_core::cell_value::CellValue;
    use nene_ledger_core::column_id::ColumnId;
    use nene_ledger_core::find_options::FindOptions;
    use nene_ledger_core::find_query::FindQuery;
    use nene_ledger_scan::indexed_source::IndexedSource;
    use nene_ledger_scan::range_folding::fold_range;
    use nene_ledger_scan::record_range::RecordRange;
    use nene_ledger_scan::source::Source;
    use nene_ledger_scan::sparse_index::SparseIndex;
    use std::path::PathBuf;

    /// 見本 `shift-jis-pipe.csv`（`Shift_JIS`・`|` 区切り・見出しの `コード|品名|単価` ＋ 3 行）を探す。
    fn find(
        text: &str,
        (edits, rows): (CellEdits, RowOrder),
        bound: FindBound,
    ) -> Option<(u64, usize)> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join("shift-jis-pipe.csv");
        let source = Source::open(&path).unwrap();
        let format = guess_format(&source).unwrap().format();
        let columns = vec![
            ColumnId::Source(0),
            ColumnId::Source(1),
            ColumnId::Source(2),
        ];
        let scope = FindScope::new(
            FindQuery::new(text, FindOptions::standard()),
            columns,
            edits,
        );
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        // 塊の大きさに依らず同じ答え（QLT-008・ADR 0030 の強制）。
        let answers: Vec<Option<(u64, usize)>> = [1_usize, 2, 100]
            .iter()
            .map(|&size| {
                let mut fold = FindFold::new(
                    scope.clone(),
                    (format, Some(HeaderRows::single(0))),
                    rows.clone(),
                    bound,
                );
                let flow = fold_range(
                    &from,
                    RecordRange::new(0, 100).chunks(size),
                    &mut fold,
                    |_| ControlFlow::Continue(()),
                );
                assert_eq!(flow.unwrap(), ControlFlow::Continue(()));
                let plan = FindCompletion::new(
                    nene_ledger_application::search_stamp::SearchStamp::new(1, 0),
                    matches!(bound, FindBound::After(_)),
                    Vec::new(),
                );
                fold.complete(plan, &mut || false)
                    .continue_value()
                    .unwrap()
                    .cell()
            })
            .collect();
        assert!(
            answers.windows(2).all(|pair| pair.first() == pair.last()),
            "{answers:?}"
        );
        answers.first().copied().flatten()
    }

    fn plain() -> (CellEdits, RowOrder) {
        (CellEdits::empty(), RowOrder::whole())
    }

    #[test]
    fn the_first_match_after_the_bound_is_found_in_shown_values() {
        // 見出しの「品名」は探さない。「表」は 1 行目の 2 列目と 2 行目の 2 列目にある。
        assert_eq!(find("品名", plain(), FindBound::After(None)), None);
        assert_eq!(find("表", plain(), FindBound::After(None)), Some((1, 1)));
        assert_eq!(
            find("表", plain(), FindBound::After(Some((1, 1)))),
            Some((2, 1))
        );
        // 全角半角を区別しない（原本は全角の「ソース」・問いは半角）。
        assert_eq!(find("ｿｰｽ", plain(), FindBound::After(None)), Some((3, 1)));
        assert_eq!(find("表", plain(), FindBound::Before(None)), Some((2, 1)));
        assert_eq!(
            find("表", plain(), FindBound::Before(Some((2, 1)))),
            Some((1, 1))
        );
    }

    #[test]
    fn moved_source_hits_follow_display_order_in_both_directions() {
        let mut rows = RowOrder::whole();
        let first = rows.remove(1, 1);
        rows.restore(3, first);
        // 原本 0,2,3,1 の順。表は表示位置 1,3、ソースは 2 にある。
        for (text, bound, expected) in [
            ("表", FindBound::After(Some((1, 1))), Some((3, 1))),
            ("表", FindBound::Before(Some((3, 1))), Some((1, 1))),
            ("表", FindBound::After(Some((3, 1))), None),
            ("表", FindBound::Before(Some((1, 1))), None),
            ("表", FindBound::After(None), Some((1, 1))),
            ("表", FindBound::Before(None), Some((3, 1))),
            ("ｿｰｽ", FindBound::After(None), Some((2, 1))),
        ] {
            assert_eq!(
                find(text, (CellEdits::empty(), rows.clone()), bound),
                expected
            );
        }
    }

    #[test]
    fn edited_values_and_removed_rows_are_respected() {
        let mut edits = CellEdits::empty();
        let _old = edits.set(
            RowId::Source(1),
            ColumnId::Source(1),
            CellValue::Text(String::from("机")),
        );
        // 書き換えた 1 行目は元の「表計算ソフト」では当たらず、2 行目が先に当たる。
        assert_eq!(
            find(
                "表",
                (edits.clone(), RowOrder::whole()),
                FindBound::After(None)
            ),
            Some((2, 1))
        );
        assert_eq!(
            find("机", (edits, RowOrder::whole()), FindBound::After(None)),
            Some((1, 1))
        );
        // 2 行目（レコード 2）を並びから消すと、当たらない。
        let mut rows = RowOrder::whole();
        let _removed = rows.remove(2, 1);
        assert_eq!(
            find("能力", (CellEdits::empty(), rows), FindBound::After(None)),
            None
        );
    }

    #[test]
    fn early_prefilter_keeps_edits_unicode_column_order_and_bounds() {
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::text_encoding::TextEncoding;

        let text = "id,needle\r\n0,plain\r\n1,needle\r\n2,ＮＥＥＤＬＥ\r\n3,plain\r\n";
        let mut edits = CellEdits::empty();
        let _old = edits.set(
            RowId::Source(1),
            ColumnId::Source(1),
            CellValue::Text(String::from("needle")),
        );
        for encoding in [TextEncoding::Utf8, TextEncoding::Utf16Le] {
            let bytes = if encoding == TextEncoding::Utf8 {
                text.as_bytes().to_vec()
            } else {
                text.encode_utf16().flat_map(u16::to_le_bytes).collect()
            };
            let format = TextFormat::new(encoding, Dialect::rfc4180());
            let from = IndexedSource::new(Source::from_bytes(&bytes), SparseIndex::empty(), format);
            for (query, options) in [
                ("needle", FindOptions::standard()),
                ("nee.*le", FindOptions::standard().toggled_regex()),
            ] {
                let scope = FindScope::new(
                    FindQuery::new(query, options),
                    vec![ColumnId::Source(1), ColumnId::Source(0)],
                    edits.clone(),
                );
                assert_prefilter_bounds(&from, format, &scope);
                let mut rows = RowOrder::whole();
                let _removed = rows.remove(1, 2);
                let mut fold = FindFold::new(
                    scope,
                    (format, Some(HeaderRows::single(0))),
                    rows,
                    FindBound::After(None),
                );
                assert_eq!(
                    fold_range(&from, RecordRange::new(0, 100).chunks(2), &mut fold, |_| {
                        ControlFlow::Continue(())
                    })
                    .unwrap(),
                    ControlFlow::Continue(())
                );
                assert_eq!(fold.found(), Some((3, 0)));
            }
        }
    }

    fn assert_prefilter_bounds(from: &IndexedSource, format: TextFormat, scope: &FindScope) {
        // 実際のFindPassと同じく、境より後を探す範囲は境のレコードから始める。
        let cases = [
            (FindBound::After(None), 0_u64, 1_u64),
            (FindBound::After(Some((1, 0))), 1, 2),
            (FindBound::Before(None), 0, 3),
            (FindBound::After(Some((2, 0))), 2, 3),
        ];
        for (bound, first, expected) in cases {
            for size in [1_usize, 2, 100] {
                let mut fold = FindFold::new(
                    scope.clone(),
                    (format, Some(HeaderRows::single(0))),
                    RowOrder::whole(),
                    bound,
                );
                assert_eq!(
                    fold_range(
                        from,
                        RecordRange::new(first, 100).chunks(size),
                        &mut fold,
                        |_| ControlFlow::Continue(())
                    )
                    .unwrap(),
                    ControlFlow::Continue(())
                );
                assert_eq!(
                    fold.found(),
                    Some((expected, 0)),
                    "{format:?} {bound:?} {size}"
                );
            }
        }
    }

    /// 見本 `ragged.csv`（見出し 3 列・2 行目が 2 列・4 行目が 4 列）で、列の数の問いを境 `bound` から探す。塊の大きさに
    /// 依らず同じ答え。
    fn find_ragged(bound: FindBound) -> Option<(u64, usize)> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join("ragged.csv");
        let source = Source::open(&path).unwrap();
        let format = guess_format(&source).unwrap().format();
        let columns = (0..3).map(ColumnId::Source).collect();
        let scope = FindScope::shape(3, columns);
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let answers: Vec<Option<(u64, usize)>> = [1_usize, 2, 100]
            .iter()
            .map(|&size| {
                let mut fold = FindFold::new(
                    scope.clone(),
                    (format, Some(HeaderRows::single(0))),
                    RowOrder::whole(),
                    bound,
                );
                let flow = fold_range(
                    &from,
                    RecordRange::new(0, 100).chunks(size),
                    &mut fold,
                    |_| ControlFlow::Continue(()),
                );
                assert_eq!(flow.unwrap(), ControlFlow::Continue(()));
                fold.found()
            })
            .collect();
        assert!(
            answers.windows(2).all(|pair| pair.first() == pair.last()),
            "{answers:?}"
        );
        answers.first().copied().flatten()
    }

    /// 列の数の問いは、列の数が見出しと違う原本の行の 1 列目に当たる。今の行は飛ばし、前へも探せる（GitHub Issue #338）。
    #[test]
    fn rows_with_another_number_of_cells_are_found_in_order() {
        assert_eq!(find_ragged(FindBound::After(None)), Some((2, 0)));
        assert_eq!(find_ragged(FindBound::After(Some((2, 0)))), Some((4, 0)));
        assert_eq!(find_ragged(FindBound::After(Some((4, 0)))), None);
        assert_eq!(find_ragged(FindBound::Before(Some((4, 1)))), Some((2, 0)));
        assert_eq!(find_ragged(FindBound::Before(Some((2, 0)))), None);
    }

    fn preamble_match(scope: &FindScope, bound: FindBound) -> Option<(u64, usize)> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/ragged-preamble.csv");
        let source = Source::open(&path).unwrap();
        let format = guess_format(&source).unwrap().format();
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let header = HeaderRows::new(1, 2)?;
        let answers: Vec<_> = [1_usize, 2, 100]
            .into_iter()
            .map(|size| {
                let mut fold = FindFold::new(
                    scope.clone(),
                    (format, Some(header)),
                    RowOrder::whole(),
                    bound,
                );
                let flow = fold_range(
                    &from,
                    RecordRange::new(0, 100).chunks(size),
                    &mut fold,
                    |_| ControlFlow::Continue(()),
                );
                assert_eq!(flow.unwrap(), ControlFlow::Continue(()));
                fold.found()
            })
            .collect();
        assert!(answers.windows(2).all(|pair| pair.first() == pair.last()));
        answers.first().copied().flatten()
    }

    #[test]
    fn ragged_navigation_excludes_preamble_and_every_header_row() {
        let scope = FindScope::shape(3, (0..3).map(ColumnId::Source).collect());
        assert_eq!(preamble_match(&scope, FindBound::After(None)), Some((4, 0)));
        assert_eq!(
            preamble_match(&scope, FindBound::Before(None)),
            Some((5, 0))
        );
        assert_eq!(
            preamble_match(&scope, FindBound::Before(Some((5, 0)))),
            Some((4, 0))
        );
        assert_eq!(
            preamble_match(&scope, FindBound::Before(Some((4, 0)))),
            None
        );
        assert_eq!(preamble_match(&scope, FindBound::After(Some((5, 0)))), None);
    }

    #[test]
    fn value_search_still_finds_preamble_but_skips_every_header_row() {
        let scope = |text| {
            FindScope::new(
                FindQuery::new(text, FindOptions::standard()),
                (0..3).map(ColumnId::Source).collect(),
                CellEdits::empty(),
            )
        };
        assert_eq!(
            preamble_match(&scope("preamble"), FindBound::After(None)),
            Some((0, 0))
        );
        assert_eq!(
            preamble_match(&scope("preamble"), FindBound::Before(None)),
            Some((0, 0))
        );
        assert_eq!(
            preamble_match(&scope("units"), FindBound::After(None)),
            None
        );
        assert_eq!(preamble_match(&scope("name"), FindBound::After(None)), None);
    }
}
