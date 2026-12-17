//! 原本 ＋ 差分の表を、別の方言で全部の行を組み立て直して書く（方言を変えた書き出し・ADR 0036 の決定 4）。
//!
//! 保存（[`crate::save_planning`]）は触っていないセルを原本のバイト列のまま写すが、書き出しは全部のセルを値から
//! 書き直す。行の 1 行の書き方の正本は core の [`nene_ledger_core::row_export::exported_row_checked`]。

use alloc::string::String;
use alloc::vec::Vec;

use nene_ledger_core::cell_edits::CellEdits;
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::cell_writing::CellWriteFailure;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::line_ending::LineEnding;
use nene_ledger_core::order_run::OrderRun;
use nene_ledger_core::plan_sink::PlanSink;
use nene_ledger_core::row_export::exported_row_at;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::value::value_bytes;

use crate::export_findings::ExportFindings;
use crate::export_shape::ExportShape;
use crate::located_record::LocatedRecord;
use crate::record_columns::{RecordColumns, projected_columns, projected_width, try_added_cells};
use crate::record_lookup::{CHUNK_BYTES, CHUNK_RECORDS, RecordLookup};
use crate::save_plan_failure::SavePlanFailure;
use crate::table_changes::TableChanges;

/// 書き出す 1 行の様子。`blank` は、触っていない原本の空の行か。`ended` は、行の終わり方があるか（原本の最後の行に
/// 終わり方が無ければ `false`）。
pub(crate) type RowTraits = (bool, bool);

/// 編集後の表から指定列を元の列位置で渡す。指定外は参照しないこと。false で中止する。
/// 列位置は [`crate::row_query::RowQuery::required_columns`] の昇順・重複なし。
///
/// # Errors
/// 読み取り失敗、長すぎる行、中止。
pub fn visit_rows<L, D, V>(
    changes: TableChanges<'_>,
    (lookup, source, decode): (&mut L, Dialect, D),
    selected: &[usize],
    mut visit: V,
) -> Result<(), SavePlanFailure<L::Failure>>
where
    V: FnMut(u64, &[Option<String>]) -> bool,
    L: RecordLookup,
    D: Fn(&[u8]) -> String,
{
    each_optional_row(
        (changes, Some(selected)),
        (lookup, source, decode, CHUNK_RECORDS),
        (&mut (), |()| false),
        |(), line, cells, _traits| {
            if visit(line, cells) {
                Ok(())
            } else {
                Err(SavePlanFailure::Stopped)
            }
        },
    )
}

/// 原本に差分 `changes` を重ねた表の全部の行を、書き出しの形 `shape` で書き先 `sink` へ順に渡す。
///
/// 原本のセルは、原本の方言 `source` で引用符とエスケープを外し、`decode` で復号した値を書く。BOM は書かない
/// （呼ぶ側が先に書く）。行の終わり方は `shape` の 1 つにそろえる。原本の終端改行が無い行にも、
/// 後ろに続く行があれば区切りを付ける。最後の行に付けるかはその行の終わり方に従う。「セルが無い」所は書かない（短い行は短いまま・KEEP-05）。原本の塊は4,096行か1MiBに達した行までに区切る。
/// 記憶は原本の塊と、その1行を復号・編集・引用した値に比例する。
///
/// # Errors
///
/// [`SavePlanFailure`] のとおり（書き出す方言で書けない値は `Unsupported`）。
pub fn write_export<L, D, S>(
    changes: TableChanges<'_>,
    (lookup, source, decode): (&mut L, Dialect, D),
    shape: ExportShape,
    sink: &mut S,
) -> Result<(), SavePlanFailure<L::Failure>>
where
    L: RecordLookup,
    D: Fn(&[u8]) -> String,
    S: PlanSink + ?Sized,
{
    let mut terminate_last = false;
    each_row(
        changes,
        (lookup, source, decode, CHUNK_RECORDS),
        (sink, PlanSink::stopped),
        |output, position, cells: &[String], (blank, ended): RowTraits| {
            if output.stopped() {
                return Err(SavePlanFailure::Stopped);
            }
            let written = written_row(cells, (position, blank), shape, &|| output.stopped())
                .map_err(|failure| match failure {
                    CellWriteFailure::Stopped => SavePlanFailure::Stopped,
                    CellWriteFailure::NeedsQuoting => SavePlanFailure::Unsupported,
                })?;
            if position > 0 {
                output.text(shape.line_break());
            }
            terminate_last = ended;
            output.text(&written);
            Ok(())
        },
    )?;
    if terminate_last {
        sink.text(shape.line_break());
    }
    Ok(())
}

/// [`write_export`] が書く表のセルのうち、`unwritable` が問題文字を返す値のセルを数える（書き始める前の検査・SAVE-04）。
/// `stopped` が真を返したら、原本の各セルの復号前や検査中にやめる（[`SavePlanFailure::Stopped`]）。
///
/// # Errors
///
/// [`SavePlanFailure`] のとおり。
pub fn count_cells<L, D, U, R, P>(
    changes: TableChanges<'_>,
    source: (&mut L, Dialect, D),
    inspection: (U, R, P),
) -> Result<ExportFindings, SavePlanFailure<L::Failure>>
where
    L: RecordLookup,
    D: Fn(&[u8]) -> String,
    U: Fn(&str) -> Option<char>,
    R: Fn(&str) -> Option<char>,
    P: Fn() -> bool,
{
    inspect_chunked(changes, source, inspection, (CHUNK_RECORDS, |_| {}))
}

/// 全件の計数と一覧が共有する検査。問題セルを現在表の位置で1度ずつ渡す。
///
/// # Errors
///
/// [`SavePlanFailure`] のとおり。中止時は完成した件数を返さない。
pub fn inspect_cells<L, D, U, R, P, V>(
    changes: TableChanges<'_>,
    source: (&mut L, Dialect, D),
    inspection: (U, R, P),
    visit: V,
) -> Result<ExportFindings, SavePlanFailure<L::Failure>>
where
    L: RecordLookup,
    D: Fn(&[u8]) -> String,
    U: Fn(&str) -> Option<char>,
    R: Fn(&str) -> Option<char>,
    P: Fn() -> bool,
    V: FnMut(crate::encoding_issue::EncodingIssue),
{
    inspect_chunked(changes, source, inspection, (1, visit))
}

fn inspect_chunked<L, D, U, R, P, V>(
    changes: TableChanges<'_>,
    (lookup, source, decode): (&mut L, Dialect, D),
    (unwritable, roundtrip, mut stopped): (U, R, P),
    (chunk_records, mut visit): (usize, V),
) -> Result<ExportFindings, SavePlanFailure<L::Failure>>
where
    L: RecordLookup,
    D: Fn(&[u8]) -> String,
    U: Fn(&str) -> Option<char>,
    R: Fn(&str) -> Option<char>,
    P: Fn() -> bool,
    V: FnMut(crate::encoding_issue::EncodingIssue),
{
    let mut findings = ExportFindings::none();
    each_row(
        changes,
        (lookup, source, decode, chunk_records),
        (&mut stopped, |check| check()),
        |check, position, cells: &[String], _traits: RowTraits| {
            if check() {
                return Err(SavePlanFailure::Stopped);
            }
            let position = match changes.export_view() {
                Some(view) => view
                    .original(position)
                    .ok_or(SavePlanFailure::Missing(position))?,
                None => position,
            };
            let columns = changes
                .export_view()
                .and_then(crate::export_view::ExportView::columns);
            for (slot, cell) in cells.iter().enumerate() {
                let column = columns
                    .and_then(|ids| ids.get(slot))
                    .copied()
                    .unwrap_or(slot);
                if check() {
                    return Err(SavePlanFailure::Stopped);
                }
                let kind = if let Some(character) = unwritable(cell) {
                    findings.add(position, column);
                    Some(crate::encoding_issue_kind::EncodingIssueKind::Unrepresentable(character))
                } else if let Some(character) = roundtrip(cell) {
                    findings.add_roundtrip(position, column);
                    Some(crate::encoding_issue_kind::EncodingIssueKind::Roundtrip(
                        character,
                    ))
                } else {
                    None
                };
                if let Some(kind) = kind {
                    visit(crate::encoding_issue::EncodingIssue::new(
                        (position, column),
                        kind,
                    ));
                }
            }
            Ok(())
        },
    )?;
    Ok(findings)
}

/// 1 行を書いた文字列（終わり方を除く）。空の行になるとき（空のセルが 1 つだけ・セルが 1 つも残らない）は、触って
/// いない原本の空の行でなければ `""` と書く（行が消えたように読まれない・ADR 0024 の決定 4 と同じ）。
pub(crate) fn written_row(
    cells: &[String],
    (position, blank): (u64, bool),
    shape: ExportShape,
    stopped: &dyn Fn() -> bool,
) -> Result<String, CellWriteFailure> {
    let lone = cells.len() <= 1 && cells.iter().all(String::is_empty);
    if lone && blank {
        return Ok(String::new());
    }
    if lone {
        let quote = shape.dialect().units().syntax(shape.dialect().quote());
        return Ok(String::from_iter([quote, quote]));
    }
    exported_row_at(
        cells,
        (shape.dialect(), shape.policy()),
        (position, shape.line_ending()),
        stopped,
    )
}

/// 原本に差分 `changes` を重ねた表の行を、頭から順に `take` へ渡す。
fn each_row<L, D, C: ?Sized, T>(
    changes: TableChanges<'_>,
    (lookup, source, decode, chunk_records): (&mut L, Dialect, D, usize),
    control: (&mut C, fn(&C) -> bool),
    mut take: T,
) -> Result<(), SavePlanFailure<L::Failure>>
where
    L: RecordLookup,
    D: Fn(&[u8]) -> String,
    T: FnMut(&mut C, u64, &[String], RowTraits) -> Result<(), SavePlanFailure<L::Failure>>,
{
    let columns = changes
        .export_view()
        .and_then(crate::export_view::ExportView::columns);
    let selected = columns.map(|order| {
        let mut sorted = order.to_vec();
        sorted.sort_unstable();
        sorted
    });
    each_optional_row(
        (changes, selected.as_deref()),
        (lookup, source, decode, chunk_records),
        control,
        |context, position, cells, traits| {
            let filled: Vec<String> = match columns {
                None => core::mem::take(cells)
                    .into_iter()
                    .map(Option::unwrap_or_default)
                    .collect(),
                Some(order) => order
                    .iter()
                    .map(|&index| {
                        cells
                            .get_mut(index)
                            .and_then(Option::take)
                            .unwrap_or_default()
                    })
                    .collect(),
            };
            take(context, position, &filled, traits)
        },
    )
}

/// 書き出し用に穴を埋める前の、欠損と空欄を区別した行。
pub(crate) fn each_optional_row<L, D, C: ?Sized, T>(
    (changes, selected): (TableChanges<'_>, Option<&[usize]>),
    (lookup, source, decode, chunk_records): (&mut L, Dialect, D, usize),
    (context, stopped): (&mut C, fn(&C) -> bool),
    take: T,
) -> Result<(), SavePlanFailure<L::Failure>>
where
    L: RecordLookup,
    D: Fn(&[u8]) -> String,
    T: FnMut(
        &mut C,
        u64,
        &mut Vec<Option<String>>,
        RowTraits,
    ) -> Result<(), SavePlanFailure<L::Failure>>,
{
    let width = changes.shape().columns();
    let mut exporter = Exporter {
        lookup,
        source,
        decode,
        take,
        context,
        stopped,
        selected,
        edits: changes.edits(),
        columns: RecordColumns::new(changes.columns(), width),
        position: 0,
        cells: Vec::new(),
        chunk_records,
    };
    if let Some(view) = changes.export_view() {
        return exporter.visible(changes.order(), view);
    }
    exporter.runs(changes.order().runs())
}

/// 行を辿る途中の状態。`position` は、次に渡す行の位置。
struct Exporter<'export, L, D, C: ?Sized, T> {
    lookup: &'export mut L,
    source: Dialect,
    decode: D,
    take: T,
    context: &'export mut C,
    stopped: fn(&C) -> bool,
    selected: Option<&'export [usize]>,
    edits: &'export CellEdits,
    columns: RecordColumns<'export>,
    position: u64,
    cells: Vec<Option<String>>,
    chunk_records: usize,
}

impl<L, D, C: ?Sized, T> Exporter<'_, L, D, C, T>
where
    L: RecordLookup,
    D: Fn(&[u8]) -> String,
    T: FnMut(
        &mut C,
        u64,
        &mut Vec<Option<String>>,
        RowTraits,
    ) -> Result<(), SavePlanFailure<L::Failure>>,
{
    fn runs(&mut self, runs: &[OrderRun]) -> Result<(), SavePlanFailure<L::Failure>> {
        for run in runs {
            match run {
                OrderRun::Source { first, count } => self.source_run(*first, *count)?,
                OrderRun::Added(rows) => self.added_rows(rows)?,
            }
        }
        Ok(())
    }

    /// 保存順で続いている間だけまとめて読む。作業域は全表示行数によらない。
    fn visible(
        &mut self,
        order: &nene_ledger_core::row_order::RowOrder,
        view: &crate::export_view::ExportView,
    ) -> Result<(), SavePlanFailure<L::Failure>> {
        let end = view.lines();
        let chunk = u64::try_from(self.chunk_records).unwrap_or(u64::MAX);
        while self.position < end {
            if (self.stopped)(self.context) {
                return Err(SavePlanFailure::Stopped);
            }
            let first = view
                .original(self.position)
                .ok_or(SavePlanFailure::Missing(self.position))?;
            let mut count = 1_u64;
            while count < chunk
                && self.position.saturating_add(count) < end
                && view.original(self.position.saturating_add(count)) == first.checked_add(count)
            {
                count = count.saturating_add(1);
            }
            let expected = self.position.saturating_add(count);
            if order.is_whole() {
                self.source_run(first, Some(count))?;
            } else {
                self.runs(&order.slice(first, count))?;
            }
            if self.position != expected {
                return Err(SavePlanFailure::Missing(first));
            }
        }
        Ok(())
    }

    /// 原本のレコード `first` から `count` 行（`None` は終わりまで）。
    fn source_run(
        &mut self,
        first: u64,
        count: Option<u64>,
    ) -> Result<(), SavePlanFailure<L::Failure>> {
        let end = count.map(|count| first.saturating_add(count));
        let mut number = first;
        loop {
            let left = end.map_or(self.chunk_records, |end| {
                usize::try_from(end.saturating_sub(number))
                    .unwrap_or(usize::MAX)
                    .min(self.chunk_records)
            });
            if left == 0 {
                return Ok(());
            }
            let records = self
                .lookup
                .records_prefix(number, left, CHUNK_BYTES)
                .map_err(SavePlanFailure::Lookup)?;
            let read = records.len();
            for located in records {
                self.source_record(number, &located)?;
                number = number.saturating_add(1);
            }
            if read == 0 {
                return Ok(());
            }
        }
    }

    /// 原本のレコード `number` の 1 行。
    fn source_record(
        &mut self,
        number: u64,
        located: &LocatedRecord,
    ) -> Result<(), SavePlanFailure<L::Failure>> {
        if !located.is_whole() {
            return Err(SavePlanFailure::TooLong(number));
        }
        let row = RowId::Source(number);
        let touched = self.edits.touches_row(row);
        let fields = located.record().fields();
        let width = self.edits.edited_width(row).max(fields.len());
        let columns = self.columns.for_source(width);
        let cells = &mut self.cells;
        cells.reserve(projected_width(columns.len(), self.selected));
        for (target, column) in projected_columns(columns, self.selected) {
            if cells.len() < target {
                cells.resize_with(target, || None);
            }
            if (self.stopped)(self.context) {
                return Err(SavePlanFailure::Stopped);
            }
            let edit = if touched {
                self.edits.get(row, column)
            } else {
                None
            };
            let mut cell = match (edit, column) {
                (Some(CellValue::Text(text)), _) => Some(text.clone()),
                (Some(CellValue::Absent), _) => None,
                (None, ColumnId::Source(index)) => fields.get(index).map(|&field| {
                    (self.decode)(&value_bytes(located.bytes(), field, &self.source))
                }),
                (None, ColumnId::Added(_)) => Some(String::new()),
            };
            if let Some(text) = &mut cell {
                self.edits.transform_owned(row, column, text);
            }
            cells.push(cell);
        }
        // 原本の空の行（触っていない）は、空の行のまま書く。
        let blank = !touched && located.record().raw().is_empty();
        let ended = located.record().terminator() != LineEnding::EndOfInput;
        self.row((blank, ended))
    }

    /// 足した行 `rows` を行ごとの幅で渡す。
    fn added_rows(&mut self, rows: &[u64]) -> Result<(), SavePlanFailure<L::Failure>> {
        for &added in rows {
            let row = RowId::Added(added);
            let columns = self.columns.for_added(self.edits, row);
            self.cells = try_added_cells(self.edits, row, (columns, self.selected), |value| {
                (!(self.stopped)(self.context))
                    .then(|| value.map(alloc::borrow::Cow::into_owned))
                    .ok_or(SavePlanFailure::Stopped)
            })?;
            self.row((false, true))?;
        }
        Ok(())
    }

    /// 1 行を渡す。後ろに続く「セルが無い」所は除き、途中の欠損は残す。
    fn row(&mut self, traits: RowTraits) -> Result<(), SavePlanFailure<L::Failure>> {
        let cells = &mut self.cells;
        while cells.last().is_some_and(Option::is_none) {
            cells.pop();
        }
        let position = self.position;
        self.position = position.saturating_add(1);
        (self.take)(self.context, position, cells, traits)?;
        // 次の行へ値を持ち越さない。広い行の後は配列も手放す（64ビットで96 KiBまで）。
        if cells.capacity() > 4096 {
            *cells = Vec::new();
        } else {
            cells.clear();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_core::column_order::ColumnOrder;
    use nene_ledger_core::delimiter::Delimiter;
    use nene_ledger_core::quote_policy::QuotePolicy;
    use nene_ledger_core::quoting::Quoting;
    use nene_ledger_core::records::Records;
    use nene_ledger_core::row_order::RowOrder;

    use crate::added_row_shape::AddedRowShape;

    /// 入力を記憶に持ち、参照実装で切って引く。
    struct InMemory<'a> {
        input: &'a [u8],
        dialect: Dialect,
    }

    impl RecordLookup for InMemory<'_> {
        type Failure = ();

        fn record(&mut self, number: u64) -> Result<Option<LocatedRecord>, ()> {
            let nth = usize::try_from(number).unwrap_or(usize::MAX);
            let Some(record) = Records::new(self.input, self.dialect).nth(nth) else {
                return Ok(None);
            };
            let bytes = self.input[record.raw().start()..].to_vec();
            let Some(again) = Records::new(&bytes, self.dialect).next() else {
                return Ok(None);
            };
            let offset = u64::try_from(record.raw().start()).unwrap_or(u64::MAX);
            Ok(Some(LocatedRecord::new(offset, bytes, again, true)))
        }
    }

    /// どの要求も1行で区切る読み口（短い返却は終端ではない）。
    struct PrefixLookup<'a>(InMemory<'a>);

    impl RecordLookup for PrefixLookup<'_> {
        type Failure = ();
        fn record(&mut self, number: u64) -> Result<Option<LocatedRecord>, ()> {
            self.0.record(number)
        }
        fn records_prefix(
            &mut self,
            first: u64,
            count: usize,
            _byte_limit: usize,
        ) -> Result<Vec<LocatedRecord>, ()> {
            self.0.records(first, count.min(1))
        }
    }

    #[test]
    fn export_and_inspection_stop_during_wide_row_decoding() {
        use core::cell::Cell;

        struct Stop<'a>(&'a Cell<usize>);
        impl PlanSink for Stop<'_> {
            fn copy(&mut self, _: u64, _: u64) {
                panic!("unexpected copy");
            }
            fn text(&mut self, _: &str) {
                panic!("unexpected partial row");
            }
            fn stopped(&self) -> bool {
                self.0.get() > 0
            }
        }
        let input = "x,".repeat(8191) + "x\n";
        let dialect = Dialect::rfc4180();
        let mut lookup = InMemory {
            input: input.as_bytes(),
            dialect,
        };
        let (rows, columns) = (RowOrder::whole(), ColumnOrder::whole());
        let edits = CellEdits::empty();
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(1, LineEnding::Lf),
        );
        let calls = Cell::new(0_usize);
        let counted = |bytes: &[u8]| {
            calls.set(calls.get() + 1);
            decode(bytes)
        };
        let mut sink = Stop(&calls);
        let written = write_export(
            changes,
            (&mut lookup, dialect, counted),
            shape(b',', QuotePolicy::All, LineEnding::CrLf),
            &mut sink,
        );
        assert_eq!(written, Err(SavePlanFailure::Stopped));
        let before_stop = calls.replace(0);
        let inspected = count_cells(
            changes,
            (&mut lookup, dialect, counted),
            (|_| None, |_| None, || sink.stopped()),
        );
        assert_eq!(inspected, Err(SavePlanFailure::Stopped));
        assert_eq!((before_stop, calls.get()), (1, 1));
    }

    #[test]
    fn export_stops_inside_a_long_quoted_cell_before_emitting_the_row() {
        struct Stop {
            checks: core::cell::Cell<usize>,
            bytes: usize,
        }
        impl PlanSink for Stop {
            fn copy(&mut self, _: u64, _: u64) {
                panic!("export does not copy source bytes");
            }
            fn text(&mut self, part: &str) {
                self.bytes += part.len();
            }
            fn stopped(&self) -> bool {
                self.checks.set(self.checks.get() + 1);
                self.checks.get() >= 6
            }
        }
        let mut lookup = InMemory {
            input: b"x\n",
            dialect: Dialect::rfc4180(),
        };
        let (rows, columns) = (RowOrder::whole(), ColumnOrder::whole());
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(0),
            ColumnId::Source(0),
            CellValue::Text("あ\"\n".repeat(65_536)),
        );
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(1, LineEnding::Lf),
        );
        let mut sink = Stop {
            checks: core::cell::Cell::new(0),
            bytes: 0,
        };
        let result = write_export(
            changes,
            (&mut lookup, Dialect::rfc4180(), decode),
            shape(b',', QuotePolicy::All, LineEnding::CrLf),
            &mut sink,
        );
        assert_eq!((result, sink.bytes), (Err(SavePlanFailure::Stopped), 0));
    }

    #[test]
    fn short_prefixes_are_not_eof_when_writing_or_counting() {
        let input = "id,memo\n1,😀\n2,ok\n3,😀";
        let mut lookup = PrefixLookup(InMemory {
            input: input.as_bytes(),
            dialect: Dialect::rfc4180(),
        });
        let (rows, columns, edits) = (RowOrder::whole(), ColumnOrder::whole(), CellEdits::empty());
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::Lf),
        );
        let found = count_cells(
            changes,
            (&mut lookup, Dialect::rfc4180(), decode),
            (
                |text: &str| text.contains('😀').then_some('😀'),
                |_text: &str| None,
                || false,
            ),
        )
        .unwrap();
        assert_eq!(found.count(), 2);
        assert_eq!(found.first(), Some((1, 1)));
        let mut sink = Collected(String::new());
        write_export(
            changes,
            (&mut lookup, Dialect::rfc4180(), decode),
            shape(b',', QuotePolicy::AsNeeded, LineEnding::Lf),
            &mut sink,
        )
        .unwrap();
        assert_eq!(sink.0, input);
    }

    /// 書いた文字列を集める書き先。
    struct Collected(String);

    impl PlanSink for Collected {
        fn copy(&mut self, _offset: u64, _length: u64) {
            panic!("書き出しは原本を写さない");
        }

        fn text(&mut self, text: &str) {
            self.0.push_str(text);
        }
    }

    fn dialect(delimiter: u8) -> Dialect {
        Dialect::new(Delimiter::new(delimiter).unwrap(), Quoting::Doubled, b'"').unwrap()
    }

    fn shape(delimiter: u8, policy: QuotePolicy, ending: LineEnding) -> ExportShape {
        ExportShape::new(dialect(delimiter), policy, ending)
    }

    fn decode(bytes: &[u8]) -> String {
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    fn exported(
        input: &str,
        (order, columns, edits): (&RowOrder, &ColumnOrder, &CellEdits),
        shape: ExportShape,
    ) -> String {
        let source = dialect(b',');
        let mut lookup = InMemory {
            input: input.as_bytes(),
            dialect: source,
        };
        let changes = TableChanges::new(
            (order, columns),
            edits,
            AddedRowShape::new(columns.len(3), LineEnding::CrLf),
        );
        let mut out = Collected(String::new());
        write_export(changes, (&mut lookup, source, decode), shape, &mut out).unwrap();
        out.0
    }

    #[test]
    fn unseen_wide_tail_is_exported_and_inspected_without_padding_later_rows() {
        let input = "a,b\nx,y,😀,\nz,w";
        let mut inserted = ColumnOrder::whole();
        inserted.insert(1, 1);
        let mut removed = ColumnOrder::whole();
        removed.remove(0, 1);
        let mut moved = ColumnOrder::whole();
        let block = moved.remove(1, 1);
        moved.restore(0, block);
        for (columns, width, column, expected) in [
            (inserted, 3, 3, "a;;b\nx;;y;😀;\nz;;w"),
            (removed, 1, 1, "b\ny;😀;\nw"),
            (moved, 2, 2, "b;a\ny;x;😀;\nw;z"),
        ] {
            let order = RowOrder::whole();
            let edits = CellEdits::empty();
            let changes = TableChanges::new(
                (&order, &columns),
                &edits,
                AddedRowShape::new(width, LineEnding::Lf),
            );
            let mut lookup = InMemory {
                input: input.as_bytes(),
                dialect: dialect(b','),
            };
            let mut out = Collected(String::new());
            write_export(
                changes,
                (&mut lookup, dialect(b','), decode),
                shape(b';', QuotePolicy::AsNeeded, LineEnding::Lf),
                &mut out,
            )
            .unwrap();
            assert_eq!(out.0, expected);
            let findings = count_cells(
                changes,
                (&mut lookup, dialect(b','), decode),
                (
                    |text: &str| text.contains('😀').then_some('😀'),
                    |_| None,
                    || false,
                ),
            )
            .unwrap();
            assert_eq!((findings.count(), findings.first()), (1, Some((1, column))));
        }
    }

    #[test]
    fn wide_added_row_is_inspected_without_extending_the_next_row() {
        let mut order = RowOrder::whole();
        let added = order.insert(1, 2);
        let mut columns = ColumnOrder::whole();
        columns.insert(1, 1);
        let mut edits = CellEdits::empty();
        edits.set(
            added[0],
            ColumnId::Source(4),
            CellValue::Text(String::from("😀")),
        );
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(4, LineEnding::Lf),
        );
        let mut lookup = InMemory {
            input: b"a,b,c\n",
            dialect: dialect(b','),
        };
        let findings = count_cells(
            changes,
            (&mut lookup, dialect(b','), decode),
            (
                |value: &str| value.contains('😀').then_some('😀'),
                |_| None,
                || false,
            ),
        )
        .unwrap();
        assert_eq!((findings.count(), findings.first()), (1, Some((1, 5))));
        assert_eq!(
            exported(
                "a,b,c\n",
                (&order, &columns, &edits),
                shape(b';', QuotePolicy::AsNeeded, LineEnding::Lf)
            ),
            "a;;b;c\n;;;;;😀\n;;;\n"
        );
    }

    #[test]
    fn a_wide_source_does_not_expand_the_shape_of_a_later_added_export_row() {
        let input = "a,b\nx,y,tail,\nz,w";
        let mut order = RowOrder::whole();
        order.insert(2, 1);
        let mut columns = ColumnOrder::whole();
        columns.insert(1, 1);
        let edits = CellEdits::empty();
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(3, LineEnding::Lf),
        );
        let mut lookup = InMemory {
            input: input.as_bytes(),
            dialect: dialect(b','),
        };
        let mut out = Collected(String::new());
        write_export(
            changes,
            (&mut lookup, dialect(b','), decode),
            shape(b';', QuotePolicy::AsNeeded, LineEnding::Lf),
            &mut out,
        )
        .unwrap();
        assert_eq!(out.0, "a;;b\nx;;y;tail;\n;;\nz;;w");
    }

    fn untouched(input: &str, shape: ExportShape) -> String {
        exported(
            input,
            (
                &RowOrder::whole(),
                &ColumnOrder::whole(),
                &CellEdits::empty(),
            ),
            shape,
        )
    }

    #[test]
    fn every_row_is_rewritten_in_the_chosen_dialect() {
        let input = "id,name,memo\r\n0012,\"a,b\",x\n3,\"say \"\"hi\"\"\",\"plain\"\r\n";
        assert_eq!(
            untouched(input, shape(b'\t', QuotePolicy::AsNeeded, LineEnding::Lf)),
            "id\tname\tmemo\n0012\ta,b\tx\n3\t\"say \"\"hi\"\"\"\tplain\n"
        );
        assert_eq!(
            untouched(input, shape(b',', QuotePolicy::All, LineEnding::CrLf)),
            "\"id\",\"name\",\"memo\"\r\n\"0012\",\"a,b\",\"x\"\r\n\"3\",\"say \"\"hi\"\"\",\"plain\"\r\n"
        );
    }

    #[test]
    fn short_rows_blank_rows_and_a_missing_last_break_stay_as_they_are() {
        let input = "a,b,c\n1\n\n\"\"\n4,,\n5,6,7";
        assert_eq!(
            untouched(input, shape(b';', QuotePolicy::AsNeeded, LineEnding::CrLf)),
            "a;b;c\r\n1\r\n\r\n\"\"\r\n4;;\r\n5;6;7"
        );
        // 終わり方のある最後の行は、選んだ終わり方で終わる。
        assert_eq!(
            untouched("a\r\n", shape(b',', QuotePolicy::AsNeeded, LineEnding::Lf)),
            "a\n"
        );
    }

    #[test]
    fn added_rows_after_an_unterminated_record_read_back_separately() {
        let input = "id,name,memo\n001,\"A\"\"B\",";
        let mut order = RowOrder::whole();
        let added = order.insert(2, 2);
        let mut edits = CellEdits::empty();
        edits.set(
            added[0],
            ColumnId::Source(0),
            CellValue::Text(String::from("002")),
        );
        edits.set(
            added[0],
            ColumnId::Source(1),
            CellValue::Text(String::from("東\t京")),
        );
        let expected = table(
            "id,name,memo\n001,\"A\"\"B\",\n002,東\t京,\n,,\n",
            dialect(b','),
        );
        for policy in [QuotePolicy::All, QuotePolicy::AsNeeded] {
            for ending in [LineEnding::Lf, LineEnding::CrLf] {
                let format = shape(b'\t', policy, ending);
                let out = exported(input, (&order, &ColumnOrder::whole(), &edits), format);
                assert_eq!(table(&out, dialect(b'\t')), expected, "{out:?}");
                assert!(out.ends_with(format.line_break()));
            }
        }
    }

    #[test]
    fn an_unterminated_record_moved_before_another_row_gets_a_separator() {
        let mut order = RowOrder::whole();
        let moved = order.remove(1, 1);
        order.restore(0, moved);
        let out = exported(
            "a,b\nc,d",
            (&order, &ColumnOrder::whole(), &CellEdits::empty()),
            shape(b';', QuotePolicy::AsNeeded, LineEnding::CrLf),
        );
        assert_eq!(out, "c;d\r\na;b\r\n");
    }

    #[test]
    fn column_transform_reaches_export_and_inspection_in_column_order() {
        use nene_ledger_core::{
            column_transform::ColumnTransform, header_rows::HeaderRows, transform::Transform,
        };
        let input = "id,name\n1,a\n2,b\n3,c\n";
        let mut edits = CellEdits::empty();
        let mut order = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        let added = order.insert(2, 1);
        let column = ColumnId::Source(1);
        edits.set(added[0], column, CellValue::Text("ß".into()));
        edits.set(RowId::Source(2), column, CellValue::Text("edit".into()));
        edits.set(RowId::Source(3), column, CellValue::Absent);
        edits.push_transform(ColumnTransform {
            column,
            header: Some(HeaderRows::single(0)),
            rule: Transform::Upper,
        });
        columns.insert(0, 1);
        let output = exported(
            input,
            (&order, &columns, &edits),
            shape(b',', QuotePolicy::AsNeeded, LineEnding::Lf),
        );
        assert_eq!(output, ",id,name\n,1,A\n,,SS,\n,2,EDIT\n,3\n");
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(4, LineEnding::Lf),
        );
        let mut lookup = InMemory {
            input: input.as_bytes(),
            dialect: dialect(b','),
        };
        let findings = count_cells(
            changes,
            (&mut lookup, dialect(b','), decode),
            (
                |value: &str| matches!(value, "SS" | "EDIT" | "A").then_some('!'),
                |_| None,
                || false,
            ),
        )
        .unwrap();
        assert_eq!((findings.count(), findings.first()), (3, Some((1, 2))));
        let mut visible = Vec::new();
        visit_rows(
            changes,
            (&mut lookup, dialect(b','), decode),
            &[2],
            |_, cells| {
                visible.push(cells.get(2).cloned().flatten());
                true
            },
        )
        .unwrap();
        assert_eq!(
            visible,
            [Some("name"), Some("A"), Some("SS"), Some("EDIT"), None]
                .map(|text| text.map(String::from))
        );
    }

    #[test]
    fn edits_row_order_and_column_order_are_all_applied() {
        let input = "id,name\n1,x\n2,y\n3,z\n";
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(1),
            ColumnId::Source(1),
            CellValue::Text(String::from("X,1")),
        );
        // 原本の行に無いセルへ書く（間は空のセル）。
        edits.set(
            RowId::Source(2),
            ColumnId::Source(3),
            CellValue::Text(String::from("far")),
        );
        // 後ろのセルを「セルが無い」にする。
        edits.set(RowId::Source(3), ColumnId::Source(1), CellValue::Absent);
        let mut order = RowOrder::whole();
        let removed = order.remove(0, 1);
        assert_eq!(removed.len(), 1);
        let added = order.insert(1, 1);
        edits.set(
            added[0],
            ColumnId::Source(0),
            CellValue::Text(String::from("new")),
        );
        let shape = shape(b',', QuotePolicy::AsNeeded, LineEnding::Lf);
        assert_eq!(
            exported(input, (&order, &ColumnOrder::whole(), &edits), shape),
            "1,\"X,1\"\nnew,,\n2,y,,far\n3\n"
        );
        let mut columns = ColumnOrder::whole();
        let extra = columns.insert(0, 1);
        columns.remove(2, 1);
        edits.set(
            RowId::Source(1),
            extra[0],
            CellValue::Text(String::from("head")),
        );
        assert_eq!(
            exported(input, (&order, &columns, &edits), shape),
            "head,1\n,new,\n,2,,far\n,3\n"
        );
    }

    /// 元の行を分割した追加行も、通常保存と同じ短さを保つ（GitHub Issue #563）。
    #[test]
    fn raw_split_added_rows_keep_short_empty_and_extended_shapes() {
        let mut order = RowOrder::whole();
        let rows = order.insert(1, 3);
        let mut edits = CellEdits::empty();
        edits.set(
            rows[0],
            ColumnId::Source(0),
            CellValue::Text(String::from("x")),
        );
        edits.set(rows[0], ColumnId::Source(1), CellValue::Absent);
        edits.set(rows[1], ColumnId::Source(0), CellValue::Text(String::new()));
        edits.set(rows[1], ColumnId::Source(1), CellValue::Absent);
        edits.set(
            rows[2],
            ColumnId::Source(3),
            CellValue::Text(String::from("far")),
        );
        let output = exported(
            "a,b,c\n",
            (&order, &ColumnOrder::whole(), &edits),
            shape(b';', QuotePolicy::AsNeeded, LineEnding::Lf),
        );
        assert_eq!(output, "a;b;c\nx\n\"\"\n;;;far\n");
    }

    /// 列を足して並べ直しても、無いセルと新しい空セルを混同しない。
    #[test]
    fn raw_split_added_rows_preserve_absence_through_column_changes() {
        let mut order = RowOrder::whole();
        let row = order.insert(1, 1)[0];
        let mut edits = CellEdits::empty();
        edits.set(row, ColumnId::Source(0), CellValue::Text(String::from("x")));
        edits.set(row, ColumnId::Source(1), CellValue::Absent);
        let mut columns = ColumnOrder::whole();
        let added = columns.insert(1, 1)[0];
        let shape = shape(b';', QuotePolicy::AsNeeded, LineEnding::Lf);
        assert_eq!(
            exported("a,b,c\n", (&order, &columns, &edits), shape),
            "a;;b;c\nx;\n"
        );
        edits.set(row, added, CellValue::Text(String::from("new")));
        assert_eq!(
            exported("a,b,c\n", (&order, &columns, &edits), shape),
            "a;;b;c\nx;new\n"
        );
        columns.remove(0, 1);
        assert_eq!(
            exported("a,b,c\n", (&order, &columns, &edits), shape),
            ";b;c\nnew\n"
        );
    }

    /// 通常の追加行は、列を消しても残る列を空セルとして保つ。
    #[test]
    fn ordinary_added_rows_keep_empty_cells_after_column_removal() {
        let mut order = RowOrder::whole();
        order.insert(1, 1);
        let mut columns = ColumnOrder::whole();
        columns.remove(0, 1);
        let shape = shape(b';', QuotePolicy::AsNeeded, LineEnding::Lf);
        assert_eq!(
            exported("a,b,c\n", (&order, &columns, &CellEdits::empty()), shape),
            "b;c\n;\n",
        );
        let mut middle = ColumnOrder::whole();
        middle.remove(1, 1);
        assert_eq!(
            exported("a,b,c\n", (&order, &middle, &CellEdits::empty()), shape),
            "a;c\n;\n",
        );
    }

    /// 書けないセルを、書き出す表の所で数える（消した行の値は数えない・書き換えた値を見る）。
    fn projection(
        positions: Vec<u64>,
        header: Option<nene_ledger_core::header_rows::HeaderRows>,
    ) -> crate::export_view::ExportView {
        let rows = crate::query_results::QueryResults::new(String::new(), positions, 0, None);
        crate::export_view::ExportView::new(&rows, header)
    }

    fn projected_text(changes: TableChanges<'_>, input: &str) -> String {
        let source = dialect(b',');
        let mut lookup = InMemory {
            input: input.as_bytes(),
            dialect: source,
        };
        let mut out = Collected(String::new());
        write_export(
            changes,
            (&mut lookup, source, decode),
            shape(b',', QuotePolicy::AsNeeded, LineEnding::Lf),
            &mut out,
        )
        .unwrap();
        out.0
    }

    #[test]
    fn projected_export_uses_the_fixed_header_and_the_order_of_visible_rows() {
        use nene_ledger_core::header_rows::HeaderRows;
        let input = "note,x\nid,name\nunit,y\n1,😀\n2,\"a\nb\"\n3,end\n";
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(5),
            ColumnId::Source(1),
            CellValue::Text(String::from("edit,😀")),
        );
        let order = RowOrder::whole();
        let cols = ColumnOrder::whole();
        let changes = TableChanges::new(
            (&order, &cols),
            &edits,
            AddedRowShape::new(2, LineEnding::Lf),
        );
        let view = projection(alloc::vec![5, 4, 0], HeaderRows::new(1, 2));
        let shown = changes.with_export_view(Some(&view));
        assert_eq!(
            projected_text(shown, input),
            "id,name\nunit,y\n3,\"edit,😀\"\n2,\"a\nb\"\nnote,x\n"
        );
        let source = dialect(b',');
        let mut lookup = InMemory {
            input: input.as_bytes(),
            dialect: source,
        };
        let emoji = |text: &str| text.contains('😀').then_some('😀');
        let found = count_cells(
            shown,
            (&mut lookup, source, decode),
            (emoji, |_| None, || false),
        )
        .unwrap();
        assert_eq!((found.count(), found.first()), (1, Some((5, 1))));
        let stopped = count_cells(
            shown,
            (&mut lookup, source, decode),
            (emoji, |_| None, || true),
        );
        assert!(matches!(stopped, Err(SavePlanFailure::Stopped)));
        let none = projection(Vec::new(), HeaderRows::new(1, 2));
        assert_eq!(
            projected_text(changes.with_export_view(Some(&none)), input),
            "id,name\nunit,y\n"
        );
        assert_eq!(
            projected_text(
                changes.with_export_view(Some(&projection(Vec::new(), None))),
                input
            ),
            ""
        );
    }

    #[test]
    fn selected_export_keeps_body_positions_and_maps_each_issue_to_the_table() {
        use crate::{export_view::ExportView, query_results::QueryResults};
        use nene_ledger_core::header_rows::HeaderRows;
        let input = "before,😀,A\nid,name,code\nunit,u,n\n1,😀,x\n2\n3,ok,z\n";
        let (order, cols) = (RowOrder::whole(), ColumnOrder::whole());
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(3),
            ColumnId::Source(2),
            CellValue::Text(String::from("a,😀")),
        );
        let changes = TableChanges::new(
            (&order, &cols),
            &edits,
            AddedRowShape::new(3, LineEnding::Lf),
        );
        let header = HeaderRows::new(1, 2);
        let rows = QueryResults::new(String::new(), alloc::vec![5, 4, 3, 0], 0, None);
        let view = ExportView::selected(Some(&rows), (header, false), (1, 2), alloc::vec![2, 0]);
        let chosen = changes.with_export_view(Some(&view));
        assert_eq!(projected_text(chosen, input), ",2\n\"a,😀\",1\n");
        let source = dialect(b',');
        let mut lookup = InMemory {
            input: input.as_bytes(),
            dialect: source,
        };
        let emoji = |text: &str| text.contains('😀').then_some('😀');
        let found = count_cells(
            chosen,
            (&mut lookup, source, decode),
            (emoji, |_| None, || false),
        )
        .unwrap();
        assert_eq!((found.count(), found.first()), (1, Some((3, 2))));
        let body = ExportView::selected(None, (header, false), (0, 3), alloc::vec![0]);
        assert_eq!(
            projected_text(changes.with_export_view(Some(&body)), input),
            "before\n1\n2\n"
        );
        let all = ExportView::selected(None, (header, true), (0, 4), alloc::vec![0]);
        assert_eq!(
            projected_text(changes.with_export_view(Some(&all)), input),
            "id\nunit\nbefore\n1\n2\n3\n"
        );
        let shown = ExportView::selected(Some(&rows), (header, true), (0, 4), alloc::vec![0]);
        assert_eq!(
            projected_text(changes.with_export_view(Some(&shown)), input),
            "id\nunit\n3\n2\n1\nbefore\n"
        );
    }

    #[test]
    fn projected_export_resolves_added_rows_by_identity_and_preserves_normal_output() {
        let input = "1,A\n2,B\n3,C\n";
        let mut order = RowOrder::whole();
        let added = order.insert(1, 1);
        let mut edits = CellEdits::empty();
        edits.set(
            added[0],
            ColumnId::Source(0),
            CellValue::Text(String::from("new")),
        );
        let cols = ColumnOrder::whole();
        let changes = TableChanges::new(
            (&order, &cols),
            &edits,
            AddedRowShape::new(2, LineEnding::Lf),
        );
        let view = projection(alloc::vec![3, 1, 2], None);
        assert_eq!(
            projected_text(changes.with_export_view(Some(&view)), input),
            "3,C\nnew,\n2,B\n"
        );
        let selected =
            crate::export_view::ExportView::selected(None, (None, false), (1, 2), alloc::vec![0]);
        assert_eq!(
            projected_text(changes.with_export_view(Some(&selected)), input),
            "new\n2\n"
        );
        assert_eq!(projected_text(changes, input), "1,A\nnew,\n2,B\n3,C\n");
    }

    #[test]
    fn unwritable_cells_are_counted_where_they_will_be_written() {
        let input = "id,name\n1,😀\n2,y\n3,z😀\n";
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(2),
            ColumnId::Source(0),
            CellValue::Text(String::from("😀2")),
        );
        let mut order = RowOrder::whole();
        order.remove(1, 1);
        let source = dialect(b',');
        let mut lookup = InMemory {
            input: input.as_bytes(),
            dialect: source,
        };
        let columns = ColumnOrder::whole();
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::Lf),
        );
        let emoji = |text: &str| text.contains('😀').then_some('😀');
        let found = count_cells(
            changes,
            (&mut lookup, source, decode),
            (emoji, |_| None, || false),
        );
        let found = found.unwrap();
        assert_eq!((found.count(), found.first()), (2, Some((1, 0))));
        let stopped = count_cells(
            changes,
            (&mut lookup, source, decode),
            (emoji, |_| None, || true),
        );
        assert_eq!(stopped, Err(SavePlanFailure::Stopped));
    }

    #[test]
    fn roundtrip_counts_use_edited_cells_headers_and_added_rows_once_each() {
        let input = "～,name\n1,～\n2,clean\n";
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(2),
            ColumnId::Source(1),
            CellValue::Text(String::from("¥～−")),
        );
        edits.set(
            RowId::Added(0),
            ColumnId::Source(0),
            CellValue::Text(String::from("～😀")),
        );
        let mut order = RowOrder::whole();
        order.remove(1, 1);
        order.insert(2, 1);
        let columns = ColumnOrder::whole();
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::Lf),
        );
        let source = dialect(b',');
        let mut lookup = InMemory {
            input: input.as_bytes(),
            dialect: source,
        };
        let mut collector = crate::encoding_page_collector::EncodingPageCollector::new(
            crate::encoding_page_request::EncodingPageRequest::First,
        );
        let found = inspect_cells(
            changes,
            (&mut lookup, source, decode),
            (
                |text: &str| text.contains('😀').then_some('😀'),
                nene_ledger_core::shift_jis_roundtrip::first_risk,
                || false,
            ),
            |issue| collector.add(issue),
        )
        .unwrap();
        let page = collector.finish();
        assert_eq!(page.findings(), found);
        assert_eq!(page.issues().len(), 3);
        assert_eq!(
            page.issues()[2].kind(),
            crate::encoding_issue_kind::EncodingIssueKind::Unrepresentable('😀')
        );
        assert_eq!((found.count(), found.first()), (1, Some((2, 0))));
        assert_eq!(
            (found.roundtrip_count(), found.roundtrip_first()),
            (2, Some((0, 0)))
        );
    }

    /// 種を固定した xorshift（テストは乱数の名前に頼らない・ARC-007）。
    struct Xorshift(u64);

    impl Xorshift {
        fn below(&mut self, bound: usize) -> usize {
            self.0 ^= self.0 << 13_u32;
            self.0 ^= self.0 >> 7_u32;
            self.0 ^= self.0 << 17_u32;
            usize::try_from(self.0 % u64::try_from(bound).unwrap()).unwrap()
        }
    }

    /// 入力 `input` を方言 `dialect` で読んだ表（行ごとのセルの値）。
    fn table(input: &str, dialect: Dialect) -> Vec<Vec<String>> {
        Records::new(input.as_bytes(), dialect)
            .map(|record| {
                record
                    .fields()
                    .iter()
                    .map(|&field| {
                        decode(&nene_ledger_core::value::value(
                            input.as_bytes(),
                            field,
                            &dialect,
                        ))
                    })
                    .collect()
            })
            .collect()
    }

    /// 無作為のセル（引用したセルには区切り・引用符・改行も混ぜる）。
    fn random_cell(rng: &mut Xorshift) -> String {
        const PARTS: [&str; 10] = ["a", "007", ",", "\t", "\"\"", ";", " ", "東京", "\n", "|"];
        let quoted = rng.below(2) == 0;
        let text: String = (0..rng.below(4))
            .map(|_| PARTS[rng.below(PARTS.len())])
            .filter(|part| quoted || !matches!(*part, "," | "\"\"" | "\n"))
            .collect();
        if quoted {
            alloc::format!("\"{text}\"")
        } else {
            text
        }
    }

    /// 無作為の表（カンマ区切り・行ごとに違う終わり方・短い行と空の行を含む）。
    fn random_input(rng: &mut Xorshift) -> String {
        let mut input = String::new();
        for _ in 0..rng.below(8) {
            let cells: Vec<String> = (0..rng.below(5)).map(|_| random_cell(rng)).collect();
            input.push_str(&cells.join(","));
            input.push_str(["\n", "\r\n"][rng.below(2)]);
        }
        if rng.below(2) == 0 {
            input.push_str("last,\"x\"");
        }
        input
    }

    /// 書き出したファイルを同じ方言で読み戻すと、セルの値が元の表と同じ（乱数の表 × 方言 × 引用符の付け方 × 改行・
    /// ADR 0036 の強制・QLT-008）。セルの中の改行は、選んだ終わり方にそろう。
    #[test]
    fn exported_tables_read_back_as_the_same_cells() {
        let mut rng = Xorshift(0x9E37_79B9_7F4A_7C15);
        for round in 0..2_000_usize {
            let input = random_input(&mut rng);
            let delimiter = b",\t;|"[round % 4];
            let policy = [QuotePolicy::AsNeeded, QuotePolicy::All][rng.below(2)];
            let (ending, line_break) =
                [(LineEnding::Lf, "\n"), (LineEnding::CrLf, "\r\n")][rng.below(2)];
            let out = untouched(&input, shape(delimiter, policy, ending));
            let wanted: Vec<Vec<String>> = table(&input, dialect(b','))
                .into_iter()
                .map(|row| {
                    row.into_iter()
                        .map(|cell| cell.replace('\n', line_break))
                        .collect()
                })
                .collect();
            assert_eq!(
                table(&out, dialect(delimiter)),
                wanted,
                "{input:?} → {out:?}"
            );
            assert!(
                !out.replace("\r\n", "")
                    .contains(if ending == LineEnding::CrLf {
                        '\n'
                    } else {
                        '\r'
                    })
            );
        }
    }

    #[test]
    fn row_query_decodes_only_requested_columns_after_moves_and_edits() {
        let mut lookup = InMemory {
            input: b"a,b,c,d\ne,f,g,h\ni,j\n",
            dialect: Dialect::rfc4180(),
        };
        let mut order = RowOrder::whole();
        let added = order.insert(1, 1)[0];
        let mut columns = ColumnOrder::whole();
        let moved = columns.remove(2, 1);
        columns.restore(0, moved);
        let inserted = columns.insert(2, 1)[0];
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(1),
            ColumnId::Source(2),
            CellValue::Text(String::from("edit")),
        );
        edits.set(added, inserted, CellValue::Text(String::from("new")));
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(5, LineEnding::Lf),
        );
        let calls = core::cell::Cell::new(0_usize);
        let counted = |bytes: &[u8]| {
            calls.set(calls.get() + 1);
            decode(bytes)
        };
        let mut seen = Vec::new();
        visit_rows(
            changes,
            (&mut lookup, Dialect::rfc4180(), counted),
            &[0, 2],
            |_, row| {
                seen.push((
                    row.first().cloned().flatten(),
                    row.get(2).cloned().flatten(),
                ));
                true
            },
        )
        .unwrap();
        assert_eq!(calls.get(), 1);
        assert_eq!(seen.len(), 4);
        assert_eq!(seen[0].0.as_deref(), Some("c"));
        assert_eq!(seen[1].1.as_deref(), Some("new"));
        assert_eq!(seen[2].0.as_deref(), Some("edit"));
        assert_eq!(seen[3].0, None);
    }
    #[test]
    fn row_query_distinguishes_moved_absence_from_inserted_blanks() {
        let mut order = RowOrder::whole();
        let added = order.insert(1, 2);
        let mut columns = ColumnOrder::whole();
        let moved = columns.remove(1, 1);
        columns.restore(0, moved);
        let mut edits = CellEdits::empty();
        edits.set(
            added[0],
            ColumnId::Source(0),
            CellValue::Text(String::from("x")),
        );
        edits.set(added[0], ColumnId::Source(1), CellValue::Absent);
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::Lf),
        );
        let mut lookup = InMemory {
            input: b"a,b\n",
            dialect: Dialect::rfc4180(),
        };
        let mut seen = Vec::new();
        visit_rows(
            changes,
            (&mut lookup, Dialect::rfc4180(), decode),
            &[0, 1],
            |_, row| {
                seen.push(row.to_vec());
                true
            },
        )
        .unwrap();
        assert_eq!(seen[1], [None, Some(String::from("x"))]);
        assert_eq!(seen[2], [Some(String::new()), Some(String::new())]);
        let mut out = Collected(String::new());
        write_export(
            changes,
            (&mut lookup, Dialect::rfc4180(), decode),
            shape(b';', QuotePolicy::AsNeeded, LineEnding::Lf),
            &mut out,
        )
        .unwrap();
        assert_eq!(out.0, "b;a\n;x\n;\n");
    }

    #[test]
    fn row_query_reads_selected_added_columns() {
        let mut order = RowOrder::whole();
        let rows = order.insert(0, 2);
        let columns = ColumnOrder::whole();
        let mut edits = CellEdits::empty();
        for &row in &rows {
            edits.set(
                row,
                ColumnId::Source(2),
                CellValue::Text(String::from("0123")),
            );
            edits.set(
                row,
                ColumnId::Source(511),
                CellValue::Text(String::from("outside")),
            );
        }
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(512, LineEnding::Lf),
        );
        let mut lookup = InMemory {
            input: b"",
            dialect: Dialect::rfc4180(),
        };
        let mut count = 0;
        visit_rows(
            changes,
            (&mut lookup, Dialect::rfc4180(), decode),
            &[2],
            |_, row| {
                assert_eq!(row.len(), 3);
                assert!(row[0].is_none() && row[1].is_none());
                assert_eq!(row.get(2).and_then(Option::as_deref), Some("0123"));
                count += 1;
                true
            },
        )
        .unwrap();
        assert_eq!(count, rows.len());
    }
}
