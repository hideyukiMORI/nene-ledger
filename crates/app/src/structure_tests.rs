//! 構造の件数と移動先を同じ原本で照合する（ADR 0038・QLT-008）。

use crate::find_fold::FindFold;
use crate::structure_fold::StructureFold;
use core::ops::ControlFlow;
use nene_ledger_application::find_bound::FindBound;
use nene_ledger_application::find_scope::FindScope;
use nene_ledger_application::structure_counts::StructureCounts;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::row_order::RowOrder;
use nene_ledger_core::structure_problem::StructureProblem;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_core::unclosed_quote::UnclosedQuote;
use nene_ledger_scan::indexed_source::IndexedSource;
use nene_ledger_scan::range_folding::fold_range;
use nene_ledger_scan::record_range::RecordRange;
use nene_ledger_scan::source::Source;
use nene_ledger_scan::sparse_index::SparseIndex;

fn format() -> TextFormat {
    TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180())
}

fn source(bytes: &[u8], format: TextFormat) -> IndexedSource {
    IndexedSource::new(Source::from_bytes(bytes), SparseIndex::empty(), format)
}

fn counts(from: &IndexedSource, format: TextFormat, header: Option<HeaderRows>) -> StructureCounts {
    let answers: Vec<_> = [1, 2, 100]
        .into_iter()
        .map(|chunk| {
            let mut fold = StructureFold::new(format, header, header.map(|_| 2));
            assert_eq!(
                fold_range(
                    from,
                    RecordRange::new(0, 100).chunks(chunk),
                    &mut fold,
                    |_| ControlFlow::Continue(())
                )
                .unwrap(),
                ControlFlow::Continue(())
            );
            fold.counts()
        })
        .collect();
    assert!(answers.windows(2).all(|pair| pair.first() == pair.last()));
    answers[0]
}

fn found(
    from: &IndexedSource,
    format: TextFormat,
    scope: &FindScope,
    bound: FindBound,
) -> Option<u64> {
    let answers: Vec<_> = [1, 2, 100]
        .into_iter()
        .map(|chunk| {
            let mut fold = FindFold::new(
                scope.clone(),
                (format, Some(HeaderRows::single(0))),
                RowOrder::whole(),
                bound,
            );
            assert_eq!(
                fold_range(
                    from,
                    RecordRange::new(0, 100).chunks(chunk),
                    &mut fold,
                    |_| ControlFlow::Continue(())
                )
                .unwrap(),
                ControlFlow::Continue(())
            );
            fold.found().map(|(row, _)| row)
        })
        .collect();
    assert!(answers.windows(2).all(|pair| pair.first() == pair.last()));
    answers[0]
}

fn scope(kind: StructureProblem) -> FindScope {
    FindScope::structure(
        kind,
        Some(2),
        vec![ColumnId::Source(0), ColumnId::Source(1)],
    )
}

#[test]
fn counts_and_navigation_agree_for_each_problem_even_in_headers() {
    let bytes = b"\xff,value\nshort\n\"x\"tail,\xff\n\"valid\"\"quote\",ok\n\"unclosed";
    let from = source(bytes, format());
    let result = counts(&from, format(), Some(HeaderRows::single(0)));
    for (kind, count, first, last) in [
        (StructureProblem::Columns, 2, 1, 4),
        (StructureProblem::InvalidEncoding, 2, 0, 2),
        (StructureProblem::TrailingQuote, 1, 2, 2),
        (StructureProblem::UnclosedQuote, 1, 4, 4),
    ] {
        assert_eq!(result.count(kind), count);
        assert_eq!(
            found(&from, format(), &scope(kind), FindBound::After(None)),
            Some(first)
        );
        assert_eq!(
            found(&from, format(), &scope(kind), FindBound::Before(None)),
            Some(last)
        );
        assert_eq!(
            found(
                &from,
                format(),
                &scope(kind),
                FindBound::After(Some((last, 0)))
            ),
            None
        );
        assert_eq!(
            found(
                &from,
                format(),
                &scope(kind),
                FindBound::Before(Some((first, 0)))
            ),
            None
        );
    }
    assert_eq!(result.skipped(), 0);
}

#[test]
fn no_header_still_checks_bytes_and_quotes_and_valid_replacement_characters() {
    let from = source("�,ok\n\"a\"b,\"c\"d\n\"unclosed".as_bytes(), format());
    let result = counts(&from, format(), None);
    assert_eq!(result.count(StructureProblem::Columns), 0);
    assert_eq!(result.count(StructureProblem::InvalidEncoding), 0);
    assert_eq!(result.count(StructureProblem::TrailingQuote), 1);
    assert_eq!(result.count(StructureProblem::UnclosedQuote), 1);
}

#[test]
fn utf16_and_literal_unclosed_quotes_use_the_selected_reading() {
    let format = TextFormat::new(
        TextEncoding::Utf16Le,
        Dialect::rfc4180().with_unclosed_quote(UnclosedQuote::Literal),
    );
    let bytes: Vec<_> = "a,b\n\"x\"y,z\n\"open,z"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let from = source(&bytes, format);
    let result = counts(&from, format, Some(HeaderRows::single(0)));
    assert_eq!(result.count(StructureProblem::TrailingQuote), 1);
    assert_eq!(result.count(StructureProblem::UnclosedQuote), 1);
    assert_eq!(result.count(StructureProblem::InvalidEncoding), 0);
    assert_eq!(
        found(
            &from,
            format,
            &scope(StructureProblem::UnclosedQuote),
            FindBound::After(None)
        ),
        Some(2)
    );
}

#[test]
fn truncated_records_are_reported_as_unchecked_and_never_as_problems() {
    let mut bytes = b"a,b\n\"".to_vec();
    bytes.extend(vec![b'x'; 1_048_576]);
    bytes.extend_from_slice(b"\",ok\n");
    let from = source(&bytes, format());
    let result = counts(&from, format(), Some(HeaderRows::single(0)));
    assert_eq!(result.skipped(), 1);
    assert_eq!(result.total(), 0);
    for kind in StructureProblem::ALL {
        assert_eq!(
            found(&from, format(), &scope(kind), FindBound::After(None)),
            None
        );
    }
}

#[test]
fn split_navigation_merges_to_the_same_first_and_last_problem() {
    use nene_ledger_scan::split_fold::SplitFold;
    let format = TextFormat::new(
        TextEncoding::Utf8,
        Dialect::rfc4180().with_unclosed_quote(UnclosedQuote::Literal),
    );
    let mut bytes = b"a,b\n".to_vec();
    let samples: [&[u8]; 4] = [b"short\n", b"a,\xff\n", b"\"a\"b,c\n", b"a,b\n"];
    for number in 0_usize..47 {
        bytes.extend_from_slice(samples[number.wrapping_mul(17) % samples.len()]);
    }
    let from = source(&bytes, format);
    for (kind, bound) in StructureProblem::ALL.into_iter().flat_map(|kind| {
        [FindBound::After(None), FindBound::Before(None)].map(|bound| (kind, bound))
    }) {
        let expected = found(&from, format, &scope(kind), bound);
        for size in [1, 7, 19, 48] {
            let base = FindFold::new(
                scope(kind),
                (format, Some(HeaderRows::single(0))),
                RowOrder::whole(),
                bound,
            );
            let mut merged = base.clone();
            for range in RecordRange::new(0, 48).chunks(size) {
                let mut part = base.clone();
                assert_eq!(
                    fold_range(&from, core::iter::once(range), &mut part, |_| {
                        ControlFlow::Continue(())
                    })
                    .unwrap(),
                    ControlFlow::Continue(())
                );
                merged = merged.merged(part);
            }
            assert_eq!(merged.found().map(|(row, _)| row), expected);
        }
    }
}
