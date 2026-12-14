//! 全部の置換で、原本のレコードの当たりを裏の仕事で数える畳み込み（ADR 0030 の決定 6）。

use core::ops::ControlFlow;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use nene_ledger_application::find_scope::FindScope;
use nene_ledger_application::{
    prepared_replacement::PreparedReplacement, replace_completion::ReplaceCompletion,
};
use nene_ledger_core::cell_change::CellChange;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::row_order::RowOrder;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_core::value::value;
use nene_ledger_scan::decoding::decode;
use nene_ledger_scan::record_fold::RecordFold;
use nene_ledger_scan::split_fold::SplitFold;
use nene_ledger_scan::window_record::WindowRecord;

/// 原本のレコードを順に照らし、当たったセルを置き換える書き換え（と、そのセルのファイルの値）を集める。見出しのレコードと、
/// 並びから消したレコードは照らさない（検索と同じ）。選択範囲内で 1 MiB で切り詰めたレコードは値の全体が見えないので照らさずに数える。
/// 上限 `limit` を越えたら集めるのをやめる。数は並列の部分の間で分け合う（`found`・どれかの部分で全体が上限を越えれば
/// 全部の部分がやめる。全体が上限を越えたときだけやめるので、答えは分け方に依らない・QLT-008）。足した行は application が
/// 数える（原本に無い）。
#[derive(Debug, Clone)]
pub(crate) struct ReplaceFold {
    scope: Arc<FindScope>,
    replacement: String,
    format: TextFormat,
    header: Option<HeaderRows>,
    rows: RowOrder,
    limit: usize,
    found: Arc<AtomicUsize>,
    changes: Vec<(CellChange, String)>,
    skipped: u64,
    too_many: bool,
}

impl ReplaceFold {
    /// 問いと列と書き換え `scope` の当たりを `replacement` に置き換える。読み方は `format`・見出しのレコードは `header`・
    /// 行の並びは `rows`。`limit` セルを越えたらやめる。
    pub(crate) fn new(
        (scope, replacement): (FindScope, String),
        (format, header): (TextFormat, Option<HeaderRows>),
        rows: RowOrder,
        limit: usize,
    ) -> Self {
        Self {
            scope: Arc::new(scope),
            replacement,
            format,
            header,
            rows,
            limit,
            found: Arc::new(AtomicUsize::new(0)),
            changes: Vec::new(),
            skipped: 0,
            too_many: false,
        }
    }

    /// 全部分を合わせた後、追加行と確認文を一度だけ仕上げる。
    pub(crate) fn complete<F: FnMut() -> bool>(
        self,
        plan: ReplaceCompletion,
        stopped: &mut F,
    ) -> ControlFlow<(), PreparedReplacement> {
        plan.finish(
            (&self.scope, &self.replacement),
            ((self.changes, self.skipped), self.too_many),
            stopped,
        )
    }

    /// 集めた書き換えと、切り詰めたので飛ばしたレコードの数。上限を越えたかどうか。
    #[cfg(test)]
    pub(crate) fn result(self) -> ((Vec<(CellChange, String)>, u64), bool) {
        ((self.changes, self.skipped), self.too_many)
    }
}

impl RecordFold for ReplaceFold {
    fn skips_record(&self, number: u64, bytes: &[u8]) -> bool {
        // 上限を共有する別の部分が止まったら、次の record_checked で中止を引き継ぐ。
        self.format.encoding().keeps_ascii()
            && self.found.load(Ordering::Relaxed) <= self.limit
            && self
                .scope
                .skips_ascii_record(RowId::Source(number), bytes, &self.format.dialect())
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
        if self.too_many || self.found.load(Ordering::Relaxed) > self.limit {
            self.too_many = true;
            self.changes.clear();
            return ControlFlow::Continue(());
        }
        if self.header.is_some_and(|header| header.contains(number)) {
            return ControlFlow::Continue(());
        }
        let row = RowId::Source(number);
        if !self.rows.is_whole() && self.rows.position_of(row).is_none() {
            return ControlFlow::Continue(());
        }
        if record.is_truncated() {
            if self.scope.covers_row(row) {
                self.skipped = self.skipped.saturating_add(1);
            }
            return ControlFlow::Continue(());
        }
        let dialect = self.format.dialect();
        let encoding = self.format.encoding();
        let fields = record.record().fields();
        let source = |index: usize| {
            fields.get(index).map(|&field| {
                let raw = value(record.bytes(), field, &dialect);
                String::from(decode(encoding, &raw).text())
            })
        };
        for display in 0..self.scope.width() {
            let Some(change) = self.scope.replaced_cell_checked(
                (row, display),
                (&source, &self.replacement),
                &mut || report().is_break(),
            )?
            else {
                continue;
            };
            self.changes.push(change);
            let total = self.found.fetch_add(1, Ordering::Relaxed).saturating_add(1);
            if total > self.limit {
                self.too_many = true;
                self.changes.clear();
                return ControlFlow::Continue(());
            }
        }
        report()
    }

    fn is_done(&self) -> bool {
        self.too_many
    }
}

impl SplitFold for ReplaceFold {
    /// 前の部分の書き換えに後ろの部分を続ける（並びはレコードの順・分け方に依らない・QLT-008）。
    fn merged(mut self, later: Self) -> Self {
        self.skipped = self.skipped.saturating_add(later.skipped);
        self.too_many = self.too_many
            || later.too_many
            || self.changes.len().saturating_add(later.changes.len()) > self.limit;
        if self.too_many {
            self.changes.clear();
        } else {
            self.changes.extend(later.changes);
        }
        self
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

    /// 見本 `shift-jis-pipe.csv`（`Shift_JIS`・`|` 区切り・見出しの `コード|品名|単価` ＋ 3 行）の当たりを数える。
    /// 塊の大きさを変えても、2 つに分けて合わせても同じ答え。
    fn count(
        text: &str,
        (edits, rows): (CellEdits, RowOrder),
        limit: usize,
    ) -> ((Vec<(CellChange, String)>, u64), bool) {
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
        let fold = || {
            ReplaceFold::new(
                (scope.clone(), String::from("■")),
                (format, Some(HeaderRows::single(0))),
                rows.clone(),
                limit,
            )
        };
        let run = |mut folding: ReplaceFold, range: RecordRange, size: usize| {
            let flow = fold_range(&from, range.chunks(size), &mut folding, |_| {
                ControlFlow::Continue(())
            });
            assert_eq!(flow.unwrap(), ControlFlow::Continue(()));
            folding
        };
        let answers: Vec<_> = [1_usize, 2, 100]
            .iter()
            .map(|&size| run(fold(), RecordRange::new(0, 100), size).result())
            .collect();
        // 裏の仕事と同じく、1 つの畳み込みの写しを部分ごとに走らせる（数を分け合う）。
        let parts = fold();
        let split = run(parts.clone(), RecordRange::new(0, 2), 1)
            .merged(run(parts, RecordRange::new(2, 98), 1))
            .result();
        assert!(answers.iter().all(|answer| *answer == split), "{answers:?}");
        split
    }

    #[test]
    fn replace_count_preserves_sparse_hits_after_skipping_plain_rows() {
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::text_encoding::TextEncoding;

        let mut input = "item,book,ordinary,1200,active,001\r\n".repeat(65_536);
        input.push_str("item,book,ＮＥＥＤＬＥ,1200,active,001\r\nitem,book,needle,1,x,2");
        let format = TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180());
        let from = IndexedSource::new(
            Source::from_bytes(input.as_bytes()),
            SparseIndex::empty(),
            format,
        );
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(2),
            ColumnId::Source(2),
            CellValue::Text(String::from("needle")),
        );
        let scope = FindScope::new(
            FindQuery::new("needle", FindOptions::standard()),
            (0..6).map(ColumnId::Source).collect(),
            edits,
        );
        let mut fold = ReplaceFold::new(
            (scope, String::from("found")),
            (format, None),
            RowOrder::whole(),
            3,
        );
        let flow = fold_range(
            &from,
            RecordRange::new(0, 65_538).chunks(4096),
            &mut fold,
            |_| ControlFlow::Continue(()),
        );
        assert_eq!(flow.unwrap(), ControlFlow::Continue(()));
        let ((changes, skipped), too_many) = fold.result();
        assert!(!too_many);
        assert_eq!(skipped, 0);
        let ids: Vec<_> = changes.iter().map(|(cell, _)| cell.row()).collect();
        assert_eq!(
            ids,
            [
                RowId::Source(2),
                RowId::Source(65_536),
                RowId::Source(65_537)
            ]
        );
        assert!(changes.iter().all(|(cell, _)| cell.after() == "found"));
    }

    #[test]
    fn replace_prefilter_only_skips_safe_ascii_misses() {
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::text_encoding::TextEncoding;

        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(1),
            ColumnId::Source(0),
            CellValue::Text(String::from("needle")),
        );
        let scope = FindScope::new(
            FindQuery::new("needle", FindOptions::standard()),
            vec![ColumnId::Source(0)],
            edits,
        );
        for encoding in [TextEncoding::Utf8, TextEncoding::Utf16Le] {
            let format = TextFormat::new(encoding, Dialect::rfc4180());
            let fold = ReplaceFold::new(
                (scope.clone(), String::from("new")),
                (format, None),
                RowOrder::whole(),
                1,
            );
            assert_eq!(
                fold.skips_record(0, b"other"),
                encoding == TextEncoding::Utf8
            );
            assert!(!fold.skips_record(1, b"other"));
            assert!(!fold.skips_record(2, b"NEEDLE"));
            assert!(!fold.skips_record(3, "ＮＥＥＤＬＥ".as_bytes()));
            fold.found.store(2, Ordering::Relaxed);
            assert!(!fold.skips_record(4, b"other"));
        }
    }

    #[test]
    fn skipped_long_rows_only_count_inside_the_selected_rectangle() {
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::text_encoding::TextEncoding;
        use nene_ledger_scan::window_record::RECORD_READ_LIMIT;

        let long = "x".repeat(RECORD_READ_LIMIT.get() + 1);
        let source = Source::from_bytes(format!("x\n{long}\n{long}\nx").as_bytes());
        let format = TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180());
        let from = IndexedSource::new(source, SparseIndex::empty(), format);
        let mut rows = RowOrder::whole();
        let removed = rows.remove(1, 1);
        rows.restore(3, removed);
        // 表示は 0,2,3,1。先頭3行を選んだとき、長い原本行1は対象外、2は対象内。
        for (count, expected) in [(4_u64, 2_u64), (3, 1)] {
            let scope = FindScope::new(
                FindQuery::new("x", FindOptions::standard()),
                vec![ColumnId::Source(0)],
                CellEdits::empty(),
            )
            .rows(Some(rows.slice(0, count)));
            let mut fold =
                ReplaceFold::new((scope, String::from("y")), (format, None), rows.clone(), 10);
            let flow = fold_range(&from, RecordRange::new(0, 4).chunks(2), &mut fold, |_| {
                ControlFlow::Continue(())
            });
            assert_eq!(flow.unwrap(), ControlFlow::Continue(()));
            let ((changes, skipped), too_many) = fold.result();
            assert!(!too_many);
            let ids: Vec<_> = changes.iter().map(|(cell, _)| cell.row()).collect();
            assert_eq!(ids, [RowId::Source(0), RowId::Source(3)]);
            assert_eq!(skipped, expected);
        }
    }

    #[test]
    fn matching_cells_are_collected_in_record_order_over_shown_values() {
        let ((changes, skipped), too_many) =
            count("表", (CellEdits::empty(), RowOrder::whole()), 10);
        assert!(!too_many);
        assert_eq!(skipped, 0);
        let cells: Vec<(RowId, ColumnId)> = changes
            .iter()
            .map(|(change, _)| (change.row(), change.column()))
            .collect();
        assert_eq!(
            cells,
            [
                (RowId::Source(1), ColumnId::Source(1)),
                (RowId::Source(2), ColumnId::Source(1))
            ]
        );
        let (first, file) = changes.first().unwrap();
        assert_eq!(first.after(), first.before().replace('表', "■"));
        assert_eq!(file, first.before());
        // 見出しの「品名」は置き換えない。
        assert!(
            count("品名", (CellEdits::empty(), RowOrder::whole()), 10)
                .0
                .0
                .is_empty()
        );
    }

    #[test]
    fn edits_removed_rows_and_the_limit_are_respected() {
        let mut edits = CellEdits::empty();
        let _desk = edits.set(
            RowId::Source(1),
            ColumnId::Source(1),
            CellValue::Text(String::from("机")),
        );
        let ((edited, _), _) = count("表", (edits, RowOrder::whole()), 10);
        assert_eq!(edited.len(), 1);
        let mut rows = RowOrder::whole();
        let _removed = rows.remove(2, 1);
        let ((kept, _), _) = count("表", (CellEdits::empty(), rows), 10);
        assert_eq!(kept.len(), 1);
        let ((none, _), too_many) = count("表", (CellEdits::empty(), RowOrder::whole()), 1);
        assert!(too_many && none.is_empty());
    }
}
