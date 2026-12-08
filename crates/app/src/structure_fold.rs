//! 原本の構造上の問題を一度の走査で数える（ADR 0038）。

use nene_ledger_application::structure_counts::StructureCounts;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::structure_problem::StructureProblem;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_scan::record_fold::RecordFold;
use nene_ledger_scan::structure_inspection::summary;
use nene_ledger_scan::window_record::WindowRecord;

/// 四種類の件数。長い行も全体の要約で検査し、比較基準が不明なら列数の比較を省く。
#[derive(Debug, Clone)]
pub(crate) struct StructureFold {
    format: TextFormat,
    header: Option<HeaderRows>,
    expected: Option<usize>,
    counts: StructureCounts,
}

impl StructureFold {
    /// 読み方と任意の見出し・列数で検査する。
    pub(crate) const fn new(
        format: TextFormat,
        header: Option<HeaderRows>,
        expected: Option<usize>,
    ) -> Self {
        Self {
            format,
            header,
            expected,
            counts: StructureCounts::empty()
                .with_columns_unknown(header.is_some() && expected.is_none()),
        }
    }

    /// 種類ごとの件数と検査できなかった件数。
    pub(crate) const fn counts(&self) -> StructureCounts {
        self.counts
    }
}

impl RecordFold for StructureFold {
    fn inspects_structure(&self) -> bool {
        true
    }

    fn record(&mut self, number: u64, record: &WindowRecord) {
        let Some(summary) = summary(record, self.format) else {
            self.counts.skip();
            return;
        };
        for kind in StructureProblem::ALL {
            if kind == StructureProblem::Columns
                && self.header.is_none_or(|header| number < header.end())
            {
                continue;
            }
            if !summary.has_problem(kind, self.expected) {
                continue;
            }
            self.counts.add(kind);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::opening::guess_format;
    use core::ops::ControlFlow;
    use nene_ledger_scan::indexed_source::IndexedSource;
    use nene_ledger_scan::range_folding::fold_range;
    use nene_ledger_scan::record_range::RecordRange;
    use nene_ledger_scan::source::Source;
    use nene_ledger_scan::sparse_index::SparseIndex;
    use std::path::PathBuf;

    #[test]
    fn truncated_header_leaves_columns_unchecked_but_checks_other_problems() {
        let source = Source::from_bytes(b"a,b\n1,2,3\n\"x\"tail,z\n");
        let format = TextFormat::new(
            nene_ledger_core::text_encoding::TextEncoding::Utf8,
            nene_ledger_core::dialect::Dialect::rfc4180(),
        );
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let mut fold = StructureFold::new(format, Some(HeaderRows::single(0)), None);
        assert_eq!(
            fold_range(&from, RecordRange::new(0, 3).chunks(1), &mut fold, |_| {
                ControlFlow::Continue(())
            })
            .unwrap(),
            ControlFlow::Continue(())
        );
        let counts = fold.counts();
        assert!(counts.columns_unknown());
        assert_eq!(counts.count(StructureProblem::Columns), 0);
        assert_eq!(counts.count(StructureProblem::TrailingQuote), 1);
        let message = nene_ledger_application::structure_wording::check_message(
            nene_ledger_core::language::Language::Japanese,
            nene_ledger_application::structure_check::StructureCheck::Counted(counts),
        );
        assert!(message.contains("列の数が分からないので比べていません"));
        assert!(!message.contains("問題は見つかりません"));
        let mut partial = counts;
        partial.skip();
        let partial_message = nene_ledger_application::structure_wording::check_message(
            nene_ledger_core::language::Language::Japanese,
            nene_ledger_application::structure_check::StructureCheck::Counted(partial),
        );
        assert!(partial_message.contains("まだ読んでいない 1 行"));
        assert!(
            !StructureFold::new(format, None, None)
                .counts()
                .columns_unknown()
        );
    }

    fn counted(name: &str, header: HeaderRows, expected: usize, records: usize) -> Vec<u64> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join(name);
        let source = Source::open(&path).unwrap();
        let format = guess_format(&source).unwrap().format();
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        [1, 2, records]
            .into_iter()
            .map(|chunk| {
                let mut fold = StructureFold::new(format, Some(header), Some(expected));
                let flow = fold_range(
                    &from,
                    RecordRange::new(0, records).chunks(chunk),
                    &mut fold,
                    |_| ControlFlow::Continue(()),
                );
                assert_eq!(flow.unwrap(), ControlFlow::Continue(()));
                fold.counts().count(StructureProblem::Columns)
            })
            .collect()
    }

    /// 見本 `ragged.csv`（見出し 3 列・2 行目が 2 列・4 行目が 4 列）は 2 行。塊の大きさに依らない。
    #[test]
    fn rows_whose_cells_differ_from_the_header_are_counted() {
        assert_eq!(
            counted("ragged.csv", HeaderRows::single(0), 3, 5),
            [2, 2, 2]
        );
    }

    /// 見出しより前の前書き（列の数が違う）と見出しは数えない（見本 `preamble.csv`：見出しは 3 行目・4 列）。
    #[test]
    fn the_preamble_and_the_header_are_not_counted() {
        assert_eq!(
            counted("preamble.csv", HeaderRows::single(2), 4, 5),
            [0, 0, 0]
        );
    }

    #[test]
    fn preamble_and_multiple_headers_are_excluded_from_navigation_count() {
        assert_eq!(
            counted("ragged-preamble.csv", HeaderRows::new(1, 2).unwrap(), 3, 6),
            [2, 2, 2]
        );
    }
}
