//! 巨大な編集値のセル内で中止し、途中の検索・置換結果を公開しない。

use crate::find_fold::FindFold;
use crate::opening::guess_format;
use crate::replace_fold::ReplaceFold;
use core::ops::ControlFlow;
use nene_ledger_application::find_bound::FindBound;
use nene_ledger_application::find_scope::FindScope;
use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::find_options::FindOptions;
use nene_ledger_core::find_query::FindQuery;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::row_order::RowOrder;
use nene_ledger_scan::indexed_source::IndexedSource;
use nene_ledger_scan::range_folding::fold_range;
use nene_ledger_scan::record_fold::RecordFold;
use nene_ledger_scan::record_range::RecordRange;
use nene_ledger_scan::source::Source;
use nene_ledger_scan::sparse_index::SparseIndex;

fn source() -> IndexedSource {
    let path =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/shift-jis-pipe.csv");
    let source = Source::open(&path).unwrap();
    let format = guess_format(&source).unwrap().format();
    IndexedSource::new(source, SparseIndex::empty(), format)
}

fn scope(text: &str) -> FindScope {
    let mut edits = CellEdits::empty();
    let _previous = edits.set(
        RowId::Source(0),
        ColumnId::Source(0),
        CellValue::Text("漢".repeat(128 * 1024)),
    );
    FindScope::new(
        FindQuery::new(text, FindOptions::standard()),
        vec![ColumnId::Source(0)],
        edits,
    )
}

fn cancel_inside<F: RecordFold>(from: &IndexedSource, fold: &mut F) {
    let mut checks = 0_usize;
    let outcome = fold_range(from, RecordRange::new(0, 1).chunks(1), fold, |_| {
        checks += 1;
        if checks == 8 {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    });
    assert_eq!(outcome.unwrap(), ControlFlow::Break(()));
    assert_eq!(checks, 8);
}

#[test]
fn find_cancellation_inside_an_edited_value_is_not_a_completed_search() {
    let from = source();
    let mut fold = FindFold::new(
        scope("見つからない"),
        (from.format(), None),
        RowOrder::whole(),
        FindBound::After(None),
    );
    cancel_inside(&from, &mut fold);
    assert_eq!(fold.found(), None);
}

#[test]
fn replace_cancellation_inside_an_edited_value_discards_the_partial_change() {
    let from = source();
    let mut fold = ReplaceFold::new(
        (scope("漢"), String::from("字")),
        (from.format(), None),
        RowOrder::whole(),
        100,
    );
    cancel_inside(&from, &mut fold);
    assert_eq!(fold.result(), ((Vec::new(), 0), false));
}
