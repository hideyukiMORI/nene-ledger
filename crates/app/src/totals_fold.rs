//! 選んだ範囲の集計を、裏の仕事で 1 レコードずつ足す畳み込み。

use nene_ledger_application::projected_rows::ProjectedRows;
use nene_ledger_application::row_band::RowBand;
use nene_ledger_application::selection_accumulator::SelectionAccumulator;
use nene_ledger_application::selection_stats::SelectionStats;
use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_core::value::value;
use nene_ledger_scan::decoding::decode_into;
use nene_ledger_scan::record_fold::RecordFold;
use nene_ledger_scan::window_record::WindowRecord;

/// 選んだ範囲の集計を、裏の仕事で 1 レコードずつ足す畳み込み。選んだ範囲の帯の列だけを、その場の集計
/// （`rows::read_rows`）と同じ規則で復号して `SelectionStats` に足す（重なりは 1 回だけ）。見出しのレコードは数えない。
#[derive(Debug)]
pub(crate) struct TotalsFold {
    stats: SelectionAccumulator,
    edits: CellEdits,
    decoded: String,
    projected: Option<ProjectedRows>,
    truncated: bool,
    bands: Vec<RowBand>,
    header: Option<HeaderRows>,
    format: TextFormat,
    /// 見出しのセルの数（違う行を数える・GitHub Issue #329）。
    expected: Option<usize>,
}

impl TotalsFold {
    /// 帯 `bands`（行はレコードの番号・上から）を数える。見出しのレコード `header` は除く。
    pub(crate) fn new(bands: Vec<RowBand>, header: Option<HeaderRows>, format: TextFormat) -> Self {
        Self {
            stats: SelectionAccumulator::new(false),
            edits: CellEdits::empty(),
            decoded: String::new(),
            projected: None,
            truncated: false,
            bands,
            header,
            format,
            expected: None,
        }
    }

    pub(crate) fn detailed(mut self, enabled: bool) -> Self {
        if enabled {
            self.stats = SelectionAccumulator::new(true);
        }
        self
    }

    /// 表示順の単一範囲に含まれる原本の番号。見出しは既に除外済み。
    pub(crate) fn with_projection(self, projected: Option<ProjectedRows>) -> Self {
        Self { projected, ..self }
    }

    fn selected_band(&self, number: u64) -> Option<usize> {
        if let Some(lines) = &self.projected {
            return lines.contains(number).then_some(0);
        }
        if self.header.is_some_and(|header| header.contains(number)) {
            return None;
        }
        self.bands
            .iter()
            .position(|band| band.rows().contains(&number))
    }

    /// 集計開始時点の未保存の差分を原本に重ねる。
    pub(crate) fn with_edits(self, edits: CellEdits) -> Self {
        Self { edits, ..self }
    }

    /// 列の数が見出しのセルの数 `expected` と違う行を数える（GitHub Issue #329）。
    pub(crate) fn with_expected(self, expected: Option<usize>) -> Self {
        Self { expected, ..self }
    }

    /// 全体を数えた集計。選んだ行を切り詰めていれば出さない。
    pub(crate) fn stats(&self) -> Option<SelectionStats> {
        (!self.truncated).then_some(())?;
        self.stats.stats()
    }
}

impl RecordFold for TotalsFold {
    fn finish_range(&mut self) {
        if !self.truncated {
            self.stats.finish();
        }
    }

    fn is_done(&self) -> bool {
        self.truncated
    }

    fn record(&mut self, number: u64, record: &WindowRecord) {
        let Some(band) = self
            .selected_band(number)
            .and_then(|index| self.bands.get(index))
        else {
            return;
        };
        if record.is_truncated() {
            self.truncated = true;
            return;
        }
        let dialect = self.format.dialect();
        let fields = record.record().fields();
        if let Some(expected) = self.expected {
            self.stats.add_shape(fields.len(), expected);
        }
        for column in band.columns().iter().cloned().flatten() {
            let source = fields.get(column).map(|&field| {
                let raw = value(record.bytes(), field, &dialect);
                self.decoded.clear();
                decode_into(self.format.encoding(), &raw, &mut self.decoded);
                self.decoded.as_str()
            });
            if let Some(text) =
                self.edits
                    .effective(RowId::Source(number), ColumnId::Source(column), source)
            {
                self.stats.add(&text);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opening::guess_format;
    use crate::rows::read_rows;
    use core::ops::{ControlFlow, RangeInclusive};
    use nene_ledger_scan::indexed_source::IndexedSource;
    use nene_ledger_scan::range_folding::fold_range;
    use nene_ledger_scan::record_range::RecordRange;
    use nene_ledger_scan::source::Source;
    use nene_ledger_scan::sparse_index::SparseIndex;
    use std::path::PathBuf;

    #[test]
    fn projected_totals_skip_gaps_and_use_source_not_display_numbers() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/ragged.csv");
        let source = Source::open(&path).unwrap();
        let format = guess_format(&source).unwrap().format();
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let mut fold = TotalsFold::new(
            vec![RowBand::new(1..=2, core::iter::once(0..=0).collect())],
            Some(HeaderRows::single(0)),
            format,
        )
        .with_projection(ProjectedRows::new(&[1, 3]));
        let flow = fold_range(&from, RecordRange::new(0, 5).chunks(2), &mut fold, |_| {
            ControlFlow::Continue(())
        })
        .unwrap();
        assert_eq!(flow, ControlFlow::Continue(()));
        let stats = fold.stats().unwrap();
        assert_eq!(
            (stats.cells(), stats.sum().unwrap().to_plain()),
            (2, String::from("5"))
        );
    }

    #[test]
    fn transform_totals_fold_counts_trimmed_cells_once() {
        use nene_ledger_core::{
            cell_value::CellValue, column_transform::ColumnTransform, transform::Transform,
        };
        let source = Source::from_bytes(b"id,val\n1,  \n2,3\n3,4\n");
        let format = guess_format(&source).unwrap().format();
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let mut edits = CellEdits::empty();
        let column = ColumnId::Source(1);
        edits.set(RowId::Source(2), column, CellValue::Text("　".into()));
        edits.push_transform(ColumnTransform {
            column,
            header: Some(HeaderRows::single(0)),
            rule: Transform::Trim,
        });
        let mut fold = TotalsFold::new(
            vec![RowBand::new(1..=3, core::iter::once(1..=1).collect())],
            Some(HeaderRows::single(0)),
            format,
        )
        .with_edits(edits);
        let flow = fold_range(&from, RecordRange::new(0, 4).chunks(2), &mut fold, |_| {
            ControlFlow::Continue(())
        })
        .unwrap();
        assert_eq!(flow, ControlFlow::Continue(()));
        let stats = fold.stats().unwrap();
        assert_eq!((stats.empties(), stats.cells(), stats.numbers()), (2, 1, 1));
    }

    #[test]
    fn edited_totals_distinguish_missing_empty_and_extended_rows() {
        use nene_ledger_core::cell_value::CellValue;

        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/ragged.csv");
        let source = Source::open(&path).unwrap();
        let format = guess_format(&source).unwrap().format();
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let mut edits = CellEdits::empty();
        for (row, text) in [
            (0, Some("99")),
            (1, Some("-1.5")),
            (2, Some("1.5")),
            (3, None),
            (4, Some("")),
        ] {
            let value = text.map_or(CellValue::Absent, |text| {
                CellValue::Text(String::from(text))
            });
            edits.set(RowId::Source(row), ColumnId::Source(2), value);
        }
        let mut fold = TotalsFold::new(
            vec![RowBand::new(0..=4, core::iter::once(2..=2).collect())],
            Some(HeaderRows::single(0)),
            format,
        )
        .with_edits(edits);
        let flow = fold_range(&from, RecordRange::new(0, 5).chunks(2), &mut fold, |_| {
            ControlFlow::Continue(())
        })
        .unwrap();
        assert_eq!(flow, ControlFlow::Continue(()));
        let stats = fold.stats().unwrap();
        assert_eq!(
            (stats.numbers(), stats.empties(), stats.not_numbers()),
            (2, 1, 0)
        );
        assert_eq!(stats.sum().unwrap().to_plain(), "0.0");
    }

    #[test]
    fn truncated_totals_never_publish_a_partial_background_count() {
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::text_encoding::TextEncoding;
        use nene_ledger_scan::window_record::RECORD_READ_LIMIT;
        use nene_ledger_scan::windowing::read_records;

        let source = Source::from_bytes(&vec![b'1'; RECORD_READ_LIMIT.get() + 1]);
        let format = TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180());
        let window = read_records(
            &source,
            &SparseIndex::empty(),
            format,
            RecordRange::new(0, 1),
        )
        .unwrap();
        let record = &window.records()[0];
        assert!(record.is_truncated());
        let mut fold = TotalsFold::new(
            vec![RowBand::new(1..=2, core::iter::once(0..=0).collect())],
            Some(HeaderRows::single(0)),
            format,
        );
        fold.record(0, record);
        fold.record(3, record);
        assert_eq!(fold.stats(), Some(SelectionStats::empty()));
        assert!(!fold.is_done());
        fold.record(1, record);
        assert_eq!(fold.stats(), None);
        assert!(fold.is_done());
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let mut selected = TotalsFold::new(
            vec![RowBand::new(0..=0, core::iter::once(0..=0).collect())],
            None,
            format,
        );
        let flow = fold_range(
            &from,
            RecordRange::new(0, 1).chunks(1),
            &mut selected,
            |_| ControlFlow::Continue(()),
        )
        .unwrap();
        assert_eq!(flow, ControlFlow::Continue(()));
        assert_eq!(selected.stats(), None);
    }

    /// 見本 `name` を、その場の集計（行を読んで見出しを除く）と、畳み込みとで数える。
    fn both(name: &str, columns: RangeInclusive<usize>) -> (SelectionStats, SelectionStats) {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join(name);
        let source = Source::open(&path).unwrap();
        let format = guess_format(&source).unwrap().format();
        let range = RecordRange::new(0, 100);
        let rows = read_rows(&source, &SparseIndex::empty(), format, range).unwrap();
        let strings: Vec<Vec<String>> = rows
            .cells()
            .iter()
            .map(nene_ledger_application::cell_row::CellRow::to_strings)
            .collect();
        let body: Vec<&[String]> = strings.iter().skip(1).map(Vec::as_slice).collect();
        let at_once = SelectionStats::of(&body, &columns);
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let mut fold = TotalsFold::new(
            vec![RowBand::new(0..=u64::MAX, vec![columns.clone()])],
            Some(HeaderRows::single(0)),
            format,
        );
        let flow = fold_range(&from, range.chunks(2), &mut fold, |_| {
            ControlFlow::Continue(())
        });
        assert_eq!(flow.unwrap(), ControlFlow::Continue(()));
        (at_once, fold.stats().unwrap())
    }

    #[test]
    fn the_background_fold_counts_the_same_as_the_rows_read_at_once() {
        let (at_once, folded) = both("totals.csv", 0..=3);
        assert_eq!(folded, at_once);
        // 品目 5・単価 5・数量 4・備考 4（空の 1 つを除く）。数は 120・80.5・1,200・-15.25・１２・3・10・2・4・-1・0.1
        // （桁区切りと全角の数字は GitHub Issue #41 から数として読む）。
        assert_eq!((folded.cells(), folded.numbers()), (18, 11));
        let (sample_at_once, sample_folded) = both("screenshot.csv", 0..=5);
        assert_eq!(sample_folded, sample_at_once);
    }

    #[test]
    fn every_header_row_is_left_out_of_the_count() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join("two-header-rows.csv");
        let source = Source::open(&path).unwrap();
        let format = guess_format(&source).unwrap().format();
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let columns = 0..=1_usize;
        let count = |header| {
            let mut fold = TotalsFold::new(
                vec![RowBand::new(0..=u64::MAX, vec![columns.clone()])],
                header,
                format,
            );
            let flow = fold_range(&from, RecordRange::new(0, 100).chunks(2), &mut fold, |_| {
                ControlFlow::Continue(())
            });
            assert_eq!(flow.unwrap(), ControlFlow::Continue(()));
            let stats = fold.stats().unwrap();
            (stats.cells(), stats.numbers())
        };
        // 見出しの 2 行（売上・今年 / 前年）を除いた 4 つの数だけ（ADR 0034）。1 行の見出しなら 2 行目が混ざる。
        assert_eq!(count(HeaderRows::new(0, 2)), (4, 4));
        assert_eq!(count(Some(HeaderRows::single(0))), (6, 4));
    }

    /// 列の数が見出しと違う行（足りない・多い）を、裏の集計でも数える（GitHub Issue #329）。見出しのセルの数を渡さなければ
    /// 数えない。
    #[test]
    fn rows_with_another_number_of_cells_are_counted() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join("ragged.csv");
        let source = Source::open(&path).unwrap();
        let format = guess_format(&source).unwrap().format();
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let range = RecordRange::new(0, 100);
        let columns = 0..=2_usize;
        let count = |expected| {
            let mut fold = TotalsFold::new(
                vec![RowBand::new(0..=u64::MAX, vec![columns.clone()])],
                Some(HeaderRows::single(0)),
                format,
            )
            .with_expected(expected);
            let flow = fold_range(&from, range.chunks(2), &mut fold, |_| {
                ControlFlow::Continue(())
            });
            assert_eq!(flow.unwrap(), ControlFlow::Continue(()));
            fold.stats().unwrap()
        };
        assert_eq!(count(Some(3)).ragged_rows(), 2);
        assert_eq!(count(None).ragged_rows(), 0);
        assert_eq!(count(Some(3)).cells(), 11);
    }
}
