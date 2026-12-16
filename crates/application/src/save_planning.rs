//! 原本 ＋ 差分から、保存の計画を作る（ADR 0024 の決定 4・ADR 0025 の決定 1・ADR 0027 の決定 5）。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use nene_ledger_core::cell_edits::{CellEdits, EditedRows};
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::cell_writing::{
    CellWriteFailure, needs_bom_quote, written_cell, written_cell_checked,
};
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::line_ending::LineEnding;
use nene_ledger_core::order_run::OrderRun;
use nene_ledger_core::plan_sink::PlanSink;
use nene_ledger_core::record::Record;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::row_piece::RowPiece;
use nene_ledger_core::row_write_failure::RowWriteFailure;
use nene_ledger_core::row_writing::{edited_row, restructured_row, trimmed_row};
use nene_ledger_core::save_plan::SavePlan;

use crate::added_row_shape::AddedRowShape;
use crate::located_record::LocatedRecord;
use crate::record_columns::{RecordColumns, try_added_cells};
use crate::record_lookup::{CHUNK_BYTES, CHUNK_RECORDS, RecordLookup};
use crate::save_plan_failure::SavePlanFailure;
use crate::table_changes::TableChanges;

/// 原本（長さ `source_length`）に差分 `changes` を重ねた内容を書く、保存の計画。
///
/// 行の並びの区間を頭から辿る。原本の区間は、書き換えていない行を原本の区間として写し、書き換えた行は
/// `edited_row` で組み立てる。足した行は方言どおりに書く。並びに無い行（消した行）の書き換えは使わない。
/// 列を足し消ししていれば、原本の行は全部を列の並びどおりに組み立て直す（触っていないセルのバイト列は写す）。
/// 最初のレコードより前のバイト列（BOM）は、最初のレコードを消しても残す。
/// 🔴 並びも書き換えも触っていなければ、原本の全体を写す 1 歩になり、原本は引かない（KEEP-02）。
///
/// # Errors
///
/// [`SavePlanFailure`] のとおり。
pub fn save_plan<L: RecordLookup>(
    changes: TableChanges<'_>,
    lookup: &mut L,
    source_length: u64,
    dialect: Dialect,
) -> Result<SavePlan, SavePlanFailure<L::Failure>> {
    let mut plan = SavePlan::empty();
    write_plan(changes, lookup, (source_length, dialect), &mut plan)?;
    Ok(plan)
}

/// [`save_plan`] と同じ計画を、歩を記憶に持たずに書き先 `sink` へ順に渡す（GitHub Issue #130）。
/// 列を足し消しした表の原本は 4,096 行か 1 MiB に達した行までで区切る。
/// 書き先が書けなくなったら（[`PlanSink::stopped`]）、塊の境目でやめて [`SavePlanFailure::Stopped`] を返す。
///
/// # Errors
///
/// [`SavePlanFailure`] のとおり。
pub fn write_plan<L: RecordLookup, S: PlanSink + ?Sized>(
    changes: TableChanges<'_>,
    lookup: &mut L,
    (source_length, dialect): (u64, Dialect),
    sink: &mut S,
) -> Result<(), SavePlanFailure<L::Failure>> {
    // 追加行は added_rows が列順に直接読む。削除した列の差分は Undo 用にだけ残す。
    let whole = changes.columns().is_whole();
    let mut kept = BTreeMap::new();
    let keep = |row, column| {
        if matches!(row, RowId::Added(_)) {
            return false;
        }
        if whole {
            return matches!(column, ColumnId::Source(_));
        }
        *kept
            .entry(column)
            .or_insert_with(|| changes.columns().position_of(column).is_some())
    };
    let edited = match changes
        .edits()
        .rows_matching_checked(keep, &|| sink.stopped())
    {
        core::ops::ControlFlow::Continue(rows) => rows,
        core::ops::ControlFlow::Break(()) => return Err(SavePlanFailure::Stopped),
    };
    let width = changes.shape().columns();
    let mut planner = Planner {
        first_cell: changes
            .order()
            .row_at(0)
            .zip(changes.columns().column_at(0)),
        lookup,
        transforms: changes
            .edits()
            .transformed_columns()
            .filter(|&id| changes.columns().position_of(id).is_some())
            .collect(),
        edits: changes.edits(),
        source_length,
        dialect,
        plan: sink,
        shape: changes.shape(),
        unterminated: false,
        after_cr: false,
        body_start: 0,
        columns: RecordColumns::new(changes.columns(), width),
    };
    if !changes.order().is_whole() || planner.scans_records() {
        planner.body_start = planner.offset_of(0)?.unwrap_or(source_length);
        planner.plan.copy(0, planner.body_start);
    }
    for run in changes.order().runs() {
        match run {
            OrderRun::Source { first, count } if planner.scans_records() => {
                planner.restructured_run((*first, *count), &edited)?;
            }
            OrderRun::Source { first, count } => planner.source_run((*first, *count), &edited)?,
            OrderRun::Added(rows) => planner.added_rows(rows)?,
        }
        if planner.plan.stopped() {
            return Err(SavePlanFailure::Stopped);
        }
    }
    Ok(())
}

/// 計画を組み立てる途中の状態。`unterminated` は、書いた最後の行が終わり方の無い原本の最後の行か。
/// `after_cr` は、書いた最後の行が `\r` だけで終わったか（次に `\n` で始まる行を書くとつながる）。
struct Planner<'lookup, L, S: ?Sized> {
    lookup: &'lookup mut L,
    transforms: Vec<ColumnId>,
    edits: &'lookup CellEdits,
    source_length: u64,
    dialect: Dialect,
    plan: &'lookup mut S,
    shape: AddedRowShape,
    unterminated: bool,
    after_cr: bool,
    body_start: u64,
    first_cell: Option<(RowId, ColumnId)>,
    /// 列を足し消ししていれば、表の列の順の同一性（原本の行を全部組み立て直す）。
    columns: RecordColumns<'lookup>,
}

impl<L: RecordLookup, S: PlanSink + ?Sized> Planner<'_, L, S> {
    fn scans_records(&self) -> bool {
        !self.transforms.is_empty() || !self.columns.is_whole()
    }

    /// レコード `number` を引く。
    fn located(
        &mut self,
        number: u64,
    ) -> Result<Option<LocatedRecord>, SavePlanFailure<L::Failure>> {
        self.lookup.record(number).map_err(SavePlanFailure::Lookup)
    }

    /// レコード `number` の始まりの位置。ファイルの外なら `None`。
    fn offset_of(&mut self, number: u64) -> Result<Option<u64>, SavePlanFailure<L::Failure>> {
        Ok(self.located(number)?.map(|located| located.offset()))
    }

    /// 終端改行のない行の後ろに、実際に次の行を書くときだけ区切る。
    fn separate_unterminated(&mut self) {
        if self.unterminated {
            let ending = self.shape.line_ending();
            self.plan.text(line_text(ending));
            self.unterminated = false;
            self.after_cr = ending == LineEnding::Cr;
        }
    }

    /// 原本のレコード `first` から `count` 行（`None` は終わりまで）。書き換えた行は組み立て、ほかは写す。
    fn source_run(
        &mut self,
        (first, count): (u64, Option<u64>),
        edited: &EditedRows<'_>,
    ) -> Result<(), SavePlanFailure<L::Failure>> {
        let start = if first == 0 {
            self.body_start
        } else {
            match self.offset_of(first)? {
                Some(offset) => offset,
                // 並びの終わりの、空の「終わりまで」の区間。
                None => return Ok(()),
            }
        };
        self.separate_unterminated();
        if self.after_cr
            && edited
                .binary_search_by_key(&RowId::Source(first), |(row, _)| *row)
                .is_err()
        {
            self.keep_apart(first)?;
        }
        let end_record = count.map(|count| first.saturating_add(count));
        let end = match end_record {
            Some(number) => self.offset_of(number)?.unwrap_or(self.source_length),
            None => self.source_length,
        };
        let mut cursor = start;
        // rows_checked は行の昇順。区間ごとに全編集を読み直さず、最初の候補から走査する。
        let from = edited.partition_point(|(row, _)| *row < RowId::Source(first));
        for (row, cells) in edited.iter().skip(from) {
            if self.plan.stopped() {
                return Err(SavePlanFailure::Stopped);
            }
            let RowId::Source(number) = *row else {
                break;
            };
            if end_record.is_some_and(|end_record| number >= end_record) {
                break;
            }
            cursor = self.edited_row(number, cells, cursor)?;
            // 書き換えた行ごとに原本を引くので、書き先が止まったら（中止）ここでもやめる。
            if self.plan.stopped() {
                return Err(SavePlanFailure::Stopped);
            }
        }
        self.plan.copy(cursor, end.saturating_sub(cursor));
        // 区間の最後の行の終わり方。後ろに続く行（足した行・離れた原本の行）の書き方が変わる。
        let last = match end_record {
            Some(end_record) if end_record > first => self.located(end_record.saturating_sub(1))?,
            Some(_) | None => None,
        };
        let ending = last.map(|located| located.record().terminator());
        self.unterminated = ending == Some(LineEnding::EndOfInput);
        self.after_cr = ending == Some(LineEnding::Cr);
        Ok(())
    }

    /// 列を足し消しした表の、原本のレコード `first` から `count` 行（`None` は終わりまで）。続いた行をまとめて読み、
    /// 1 行ずつ列の並びどおりに組み立て直す。
    fn restructured_run(
        &mut self,
        (first, count): (u64, Option<u64>),
        edited: &EditedRows<'_>,
    ) -> Result<(), SavePlanFailure<L::Failure>> {
        let end = count.map(|count| first.saturating_add(count));
        let mut number = first;
        let mut ending = None;
        loop {
            let left = end.map_or(CHUNK_RECORDS, |end| {
                usize::try_from(end.saturating_sub(number))
                    .unwrap_or(usize::MAX)
                    .min(CHUNK_RECORDS)
            });
            if left == 0 {
                break;
            }
            if self.plan.stopped() {
                return Err(SavePlanFailure::Stopped);
            }
            let records = self
                .lookup
                .records_prefix(number, left, CHUNK_BYTES)
                .map_err(SavePlanFailure::Lookup)?;
            if records.is_empty() {
                break;
            }
            self.separate_unterminated();
            for located in records {
                let row = edited
                    .binary_search_by_key(&RowId::Source(number), |(row, _)| *row)
                    .ok()
                    .and_then(|at| edited.get(at))
                    .map_or(&[][..], |(_, cells)| cells.as_slice());
                self.write_record(number, &located, row)?;
                ending = Some(located.record().terminator());
                self.after_cr = ending == Some(LineEnding::Cr);
                number = number.saturating_add(1);
            }
        }
        self.unterminated = ending == Some(LineEnding::EndOfInput);
        Ok(())
    }

    /// 変換結果はこの行だけに保持する。値が変わらない列は元の断片を使う。
    fn write_record(
        &mut self,
        number: u64,
        located: &LocatedRecord,
        cells: &[(ColumnId, &CellValue)],
    ) -> Result<(), SavePlanFailure<L::Failure>> {
        if self.transforms.is_empty() {
            return self.restructured_record(number, located, cells);
        }
        if !located.is_whole() {
            return Err(SavePlanFailure::TooLong(number));
        }
        let changed = self.transformed_cells(number, located)?;
        let mut applied = cells.to_vec();
        if !changed.is_empty() {
            applied.retain(|(id, _)| {
                changed
                    .binary_search_by_key(id, |(column, _)| *column)
                    .is_err()
            });
            applied.extend(changed.iter().map(|(column, value)| (*column, value)));
            applied.sort_unstable_by_key(|(column, _)| *column);
        }
        if !self.columns.is_whole() {
            return self.restructured_record(number, located, &applied);
        }
        if applied.is_empty() {
            if self.after_cr {
                self.separate_blank(located.record());
            }
            self.plan.copy(
                located.offset(),
                widen(located.record().end_with_terminator()),
            );
        } else {
            self.write_edited(number, located, &applied)?;
        }
        Ok(())
    }

    fn transformed_cells(
        &self,
        number: u64,
        located: &LocatedRecord,
    ) -> Result<Vec<(ColumnId, CellValue)>, SavePlanFailure<L::Failure>> {
        let row = RowId::Source(number);
        let mut changed = Vec::new();
        for &column in &self.transforms {
            if self.plan.stopped() {
                return Err(SavePlanFailure::Stopped);
            }
            if !self.edits.has_transform(row, column) {
                continue;
            }
            if let Some(result) = changed_cell(
                self.edits,
                (&*self.lookup, self.dialect),
                (number, column),
                located,
            )? {
                changed.push((column, result));
            }
        }
        Ok(changed)
    }

    /// 列を足し消しした表の 1 行（原本のレコード `number`・書き換え `cells`）を組み立て直して書く。
    fn restructured_record(
        &mut self,
        number: u64,
        located: &LocatedRecord,
        cells: &[(ColumnId, &CellValue)],
    ) -> Result<(), SavePlanFailure<L::Failure>> {
        if self.plan.stopped() {
            return Err(SavePlanFailure::Stopped);
        }
        if !located.is_whole() {
            return Err(SavePlanFailure::TooLong(number));
        }
        let record = located.record();
        let mut values = BTreeMap::new();
        for &(column, value) in cells {
            let CellValue::Text(text) = value else {
                values.insert(column, None);
                continue;
            };
            let quoted = match column {
                ColumnId::Source(source) => record
                    .fields()
                    .get(source)
                    .is_some_and(|field| field.quoted()),
                ColumnId::Added(_) => false,
            };
            let first = self.first_cell == Some((RowId::Source(number), column));
            let quote = quoted || needs_bom_quote(first, text);
            let cell =
                written_cell_checked(text, quote, (&self.dialect, record.terminator()), &|| {
                    self.plan.stopped()
                })
                .map_err(|failure| match failure {
                    CellWriteFailure::Stopped => SavePlanFailure::Stopped,
                    CellWriteFailure::NeedsQuoting => SavePlanFailure::Unwritable {
                        row: number,
                        column: match column {
                            ColumnId::Source(source) => source,
                            ColumnId::Added(_) => usize::MAX,
                        },
                    },
                })?;
            values.insert(column, Some(cell));
        }
        let lone = written_cell("", true, &self.dialect, record.terminator()).unwrap_or_default();
        let delimiter = self.dialect.units().syntax(self.dialect.delimiter().byte());
        let source_width = record
            .fields()
            .len()
            .max(self.edits.edited_width(RowId::Source(number)));
        let columns = self.columns.for_source(source_width);
        let pieces = restructured_row(record, columns, &values, (delimiter, &lone));
        for piece in pieces {
            match piece {
                RowPiece::Source(range) => {
                    let start = located.offset().saturating_add(widen(range.start()));
                    self.plan.copy(start, widen(range.len()));
                }
                RowPiece::Text(text) => self.plan.text(&text),
            }
        }
        Ok(())
    }

    /// `\r` で終わった行の直後に、空の行 `first`（`\n` で終わる）を写すと `\r\n` につながって行が消える。
    /// 引用の方言なら、その行を `""`（空のセル 1 つ）と書く（ADR 0024 の決定 4 と同じ穴・同じ直し方）。
    /// `Plain` と `Backslash` の方言では引用できないので、この穴は残る。
    fn keep_apart(&mut self, first: u64) -> Result<(), SavePlanFailure<L::Failure>> {
        let Some(located) = self.located(first)? else {
            return Ok(());
        };
        self.separate_blank(located.record());
        Ok(())
    }

    fn separate_blank(&mut self, record: &Record) {
        if record.raw().is_empty() && record.terminator() == LineEnding::Lf {
            let cell = written_cell("", true, &self.dialect, LineEnding::Lf).unwrap_or_default();
            self.plan.text(&cell);
        }
    }

    /// 書き換えた行 `number` を、`cursor` からの続きとして書く。書いた後の位置を返す。
    fn edited_row(
        &mut self,
        number: u64,
        cells: &[(ColumnId, &CellValue)],
        cursor: u64,
    ) -> Result<u64, SavePlanFailure<L::Failure>> {
        let located = self
            .located(number)?
            .ok_or(SavePlanFailure::Missing(number))?;
        if !located.is_whole() {
            return Err(SavePlanFailure::TooLong(number));
        }
        self.plan
            .copy(cursor, located.offset().saturating_sub(cursor));
        self.write_edited(number, &located, cells)
    }

    fn write_edited(
        &mut self,
        number: u64,
        located: &LocatedRecord,
        cells: &[(ColumnId, &CellValue)],
    ) -> Result<u64, SavePlanFailure<L::Failure>> {
        let pieces = row_pieces(
            (
                number,
                self.first_cell == Some((RowId::Source(number), ColumnId::Source(0))),
            ),
            located.record(),
            cells,
            (self.dialect, &|| self.plan.stopped()),
        )?;
        let mut written = located.offset();
        for piece in pieces {
            match piece {
                RowPiece::Source(range) => {
                    let start = located.offset().saturating_add(widen(range.start()));
                    self.plan.copy(start, widen(range.len()));
                    written = start.saturating_add(widen(range.len()));
                }
                RowPiece::Text(text) => self.plan.text(&text),
            }
        }
        Ok(written.max(
            located
                .offset()
                .saturating_add(widen(located.record().end_with_terminator())),
        ))
    }

    /// 足した行 `rows` を方言どおりに書く（ADR 0027 の決定 5）。前が終わり方の無い最後の行なら、先に終わり方を書く。
    fn added_rows(&mut self, rows: &[u64]) -> Result<(), SavePlanFailure<L::Failure>> {
        let edits = self.edits;
        let shape = self.shape;
        let line_break = line_text(shape.line_ending());
        self.separate_unterminated();
        for &added in rows {
            let kept = self.columns.for_added(edits, RowId::Added(added));
            let line = added_line(
                (
                    added,
                    kept,
                    self.first_cell
                        .is_some_and(|(row, _)| row == RowId::Added(added)),
                ),
                edits,
                shape,
                (self.dialect, &|| self.plan.stopped()),
            )?;
            self.plan.text(&line);
            self.plan.text(line_break);
        }
        self.after_cr = !rows.is_empty() && shape.line_ending() == LineEnding::Cr;
        Ok(())
    }
}

/// 保存で文字列から書く値だけを現在表の位置で渡す。編集済みの原本は二重に数えない。
///
/// # Errors
/// 原本を読めない、または中止したとき。
pub fn visit_written<L: RecordLookup, V: FnMut(u64, usize, &str)>(
    changes: TableChanges<'_>,
    (lookup, dialect): (&mut L, Dialect),
    stopped: &dyn Fn() -> bool,
    mut visit: V,
) -> Result<(), SavePlanFailure<L::Failure>> {
    let edits = changes.edits();
    for item in changes.edits_in_table_checked(stopped) {
        let (line, index, value) = item.continue_value().ok_or(SavePlanFailure::Stopped)?;
        let CellValue::Text(text) = value else {
            continue;
        };
        let row = changes
            .order()
            .row_at(line)
            .ok_or(SavePlanFailure::Unsupported)?;
        let column = changes
            .columns()
            .column_at(index)
            .ok_or(SavePlanFailure::Unsupported)?;
        let transformed = edits.transformed(row, column, text);
        visit(line, index, transformed.as_deref().unwrap_or(text));
    }
    let columns: Vec<_> = edits
        .transformed_columns()
        .filter_map(|id| match id {
            ColumnId::Source(_) => Some((id, changes.columns().position_of(id)?)),
            ColumnId::Added(_) => None,
        })
        .collect();
    if stopped() {
        return Err(SavePlanFailure::Stopped);
    }
    if columns.is_empty() {
        return Ok(());
    }
    visit_sources(changes, lookup, stopped, |reader, number, located| {
        if !located.is_whole() {
            return Err(SavePlanFailure::TooLong(number));
        }
        let row = RowId::Source(number);
        for &(column, index) in &columns {
            if stopped() {
                return Err(SavePlanFailure::Stopped);
            }
            if edits.get(row, column).is_some() || !edits.has_transform(row, column) {
                continue;
            }
            if let Some(CellValue::Text(text)) =
                changed_cell(edits, (reader, dialect), (number, column), located)?
            {
                let line = changes
                    .order()
                    .position_of(row)
                    .ok_or(SavePlanFailure::Unsupported)?;
                visit(line, index, &text);
            }
        }
        Ok(())
    })?;
    if stopped() {
        return Err(SavePlanFailure::Stopped);
    }
    Ok(())
}

/// 保存・書き出し対象に残る原本行・原本列の値の変更を、原本行ごとに連続して渡す。
/// 引数は原本行・原本列・変更前・変更後。追加削除した行や列は構成変更として別に数える。
/// 途中で失敗した場合、呼び出し側は集計を破棄する。
///
/// # Errors
/// 対象行の欠落、原本の読取・復号失敗、中止のとき。
pub(crate) fn visit_cell_changes<
    L: RecordLookup,
    V: FnMut(u64, usize, Option<&str>, Option<&str>),
>(
    changes: TableChanges<'_>,
    (lookup, dialect): (&mut L, Dialect),
    stopped: &dyn Fn() -> bool,
    mut visit: V,
) -> Result<(), SavePlanFailure<L::Failure>> {
    if stopped() {
        return Err(SavePlanFailure::Stopped);
    }
    let mut compare = |reader: &L, number, located: &LocatedRecord| {
        compare_record(
            changes,
            (reader, dialect),
            (number, located),
            (stopped, &mut visit),
        )
    };
    let transformed = changes
        .edits()
        .transformed_columns()
        .any(|id| matches!(id, ColumnId::Source(_)) && included_column(changes, id));
    if let Some(view) = changes.export_view() {
        return visit_export_sources((changes, view, transformed), lookup, stopped, compare);
    }
    if transformed {
        return visit_sources(changes, lookup, stopped, compare);
    }
    visit_edited_sources(changes, lookup, stopped, &mut compare)
}

fn included_column(changes: TableChanges<'_>, id: ColumnId) -> bool {
    changes.columns().position_of(id).is_some_and(|position| {
        changes
            .export_view()
            .and_then(crate::export_view::ExportView::columns)
            .is_none_or(|columns| columns.contains(&position))
    })
}

fn visit_export_sources<L: RecordLookup>(
    (changes, view, transformed): (TableChanges<'_>, &crate::export_view::ExportView, bool),
    lookup: &mut L,
    stopped: &dyn Fn() -> bool,
    mut visit: impl FnMut(&L, u64, &LocatedRecord) -> Result<(), SavePlanFailure<L::Failure>>,
) -> Result<(), SavePlanFailure<L::Failure>> {
    if !transformed && changes.edits().is_empty() {
        return Ok(());
    }
    for line in 0..view.lines() {
        if stopped() {
            return Err(SavePlanFailure::Stopped);
        }
        let row = view
            .original(line)
            .and_then(|position| changes.order().row_at(position))
            .ok_or(SavePlanFailure::Missing(line))?;
        let RowId::Source(number) = row else { continue };
        if !transformed && !changes.edits().touches_row(row) {
            continue;
        }
        let located = lookup
            .record(number)
            .map_err(SavePlanFailure::Lookup)?
            .ok_or(SavePlanFailure::Missing(number))?;
        visit(lookup, number, &located)?;
    }
    Ok(())
}

fn visit_edited_sources<L: RecordLookup>(
    changes: TableChanges<'_>,
    lookup: &mut L,
    stopped: &dyn Fn() -> bool,
    visit: &mut impl FnMut(&L, u64, &LocatedRecord) -> Result<(), SavePlanFailure<L::Failure>>,
) -> Result<(), SavePlanFailure<L::Failure>> {
    let mut last = None;
    for (row, column, _) in changes.edits().cells() {
        if stopped() {
            return Err(SavePlanFailure::Stopped);
        }
        let (RowId::Source(number), ColumnId::Source(_)) = (row, column) else {
            continue;
        };
        if last == Some(row) || changes.columns().position_of(column).is_none() {
            continue;
        }
        last = Some(row);
        if changes.order().position_of(row).is_some() {
            let located = lookup
                .record(number)
                .map_err(SavePlanFailure::Lookup)?
                .ok_or(SavePlanFailure::Missing(number))?;
            visit(lookup, number, &located)?;
        }
    }
    Ok(())
}

fn compare_record<L: RecordLookup>(
    changes: TableChanges<'_>,
    (lookup, dialect): (&L, Dialect),
    (number, located): (u64, &LocatedRecord),
    (stopped, visit): (
        &dyn Fn() -> bool,
        &mut impl FnMut(u64, usize, Option<&str>, Option<&str>),
    ),
) -> Result<(), SavePlanFailure<L::Failure>> {
    if !located.is_whole() {
        return Err(SavePlanFailure::TooLong(number));
    }
    let row = RowId::Source(number);
    let edits = changes.edits();
    let fields = located.record().fields();
    let width = fields.len().max(edits.edited_width(row));
    for index in 0..width {
        if stopped() {
            return Err(SavePlanFailure::Stopped);
        }
        let column = ColumnId::Source(index);
        if (edits.get(row, column).is_none() && !edits.has_transform(row, column))
            || !included_column(changes, column)
        {
            continue;
        }
        let original = fields
            .get(index)
            .map(|&field| {
                let bytes = nene_ledger_core::value::value_bytes(located.bytes(), field, &dialect);
                lookup
                    .decode_cell(&bytes)
                    .ok_or(SavePlanFailure::Unwritable {
                        row: number,
                        column: index,
                    })
            })
            .transpose()?;
        let after = edits.effective(row, column, original.as_deref());
        if original.as_deref() != after.as_deref() {
            visit(number, index, original.as_deref(), after.as_deref());
        }
    }
    Ok(())
}

fn visit_sources<L: RecordLookup>(
    changes: TableChanges<'_>,
    lookup: &mut L,
    stopped: &dyn Fn() -> bool,
    mut visit: impl FnMut(&L, u64, &LocatedRecord) -> Result<(), SavePlanFailure<L::Failure>>,
) -> Result<(), SavePlanFailure<L::Failure>> {
    for run in changes.order().runs() {
        let OrderRun::Source { first, count } = *run else {
            continue;
        };
        let mut number = first;
        let end = count.map_or(u64::MAX, |n| first.saturating_add(n));
        while number < end {
            if stopped() {
                return Err(SavePlanFailure::Stopped);
            }
            let left = usize::try_from(end.saturating_sub(number))
                .unwrap_or(usize::MAX)
                .min(CHUNK_RECORDS);
            let records = lookup
                .records_prefix(number, left, CHUNK_BYTES)
                .map_err(SavePlanFailure::Lookup)?;
            if records.is_empty() {
                break;
            }
            for located in records {
                visit(lookup, number, &located)?;
                number = number.saturating_add(1);
            }
        }
    }
    Ok(())
}
fn changed_cell<L: RecordLookup>(
    edits: &CellEdits,
    (lookup, dialect): (&L, Dialect),
    (number, column): (u64, ColumnId),
    located: &LocatedRecord,
) -> Result<Option<CellValue>, SavePlanFailure<L::Failure>> {
    let row = RowId::Source(number);
    let source;
    let value = match (edits.get(row, column), column) {
        (Some(CellValue::Text(text)), _) => text.as_str(),
        (Some(CellValue::Absent), _) | (None, ColumnId::Added(_)) => return Ok(None),
        (None, ColumnId::Source(index)) => {
            let Some(&field) = located.record().fields().get(index) else {
                return Ok(None);
            };
            let bytes = nene_ledger_core::value::value_bytes(located.bytes(), field, &dialect);
            source = lookup
                .decode_cell(&bytes)
                .ok_or(SavePlanFailure::Unwritable {
                    row: number,
                    column: index,
                })?;
            source.as_str()
        }
    };
    Ok(edits
        .transformed(row, column, value)
        .map(|result| CellValue::Text(result.into_owned())))
}

/// 足した行 `added` の 1 行（終わり方を除く）。セルは表の列の順 `columns`。書いていないセルは空のセル。
/// 列が 1 つで空なら、空の行にしない。
fn added_line<F>(
    (added, columns, first_row): (u64, &[ColumnId], bool),
    edits: &CellEdits,
    shape: AddedRowShape,
    (dialect, stopped): (Dialect, &dyn Fn() -> bool),
) -> Result<String, SavePlanFailure<F>> {
    let delimiter = dialect.units().syntax(dialect.delimiter().byte());
    let mut line = String::new();
    let values = try_added_cells(edits, RowId::Added(added), (columns, None), |value| {
        if stopped() {
            return Err(SavePlanFailure::Stopped);
        }
        Ok(value.unwrap_or_default())
    })?;
    let width = values.len().max(1);
    for column in 0..width {
        if column > 0 {
            line.push(delimiter);
        }
        let value = values.get(column).map_or("", AsRef::as_ref);
        let lone_empty = value.is_empty() && width == 1;
        let protect = needs_bom_quote(first_row && column == 0, value);
        let cell = written_cell_checked(
            value,
            lone_empty || protect,
            (&dialect, shape.line_ending()),
            stopped,
        )
        .map_err(|failure| match failure {
            CellWriteFailure::Stopped => SavePlanFailure::Stopped,
            CellWriteFailure::NeedsQuoting => SavePlanFailure::UnwritableAdded { column },
        })?;
        for part in nene_ledger_core::text_chunks::chunks(&cell) {
            if stopped() {
                return Err(SavePlanFailure::Stopped);
            }
            line.push_str(part);
        }
    }
    Ok(line)
}

/// 終わり方の文字列（足した行に書く）。
fn line_text(ending: LineEnding) -> &'static str {
    match ending {
        LineEnding::CrLf => "\r\n",
        LineEnding::Lf => "\n",
        LineEnding::Cr => "\r",
        LineEnding::EndOfInput => "",
    }
}

/// 書き換えた 1 行の部分の列。
fn row_pieces<F>(
    (number, first_row): (u64, bool),
    record: &Record,
    cells: &[(ColumnId, &CellValue)],
    (dialect, stopped): (Dialect, &dyn Fn() -> bool),
) -> Result<Vec<RowPiece>, SavePlanFailure<F>> {
    // 後ろの余計なセルを消した行（「セルが無い」にしたのが行の終わりまで続く原本のセル・GitHub Issue #413）。
    let kept = trimmed_from(record, cells)?;
    let mut written: Vec<(usize, String)> = Vec::with_capacity(cells.len());
    for &(column, value) in cells {
        let (ColumnId::Source(column), CellValue::Text(text)) = (column, value) else {
            if matches!((column, value), (ColumnId::Source(_), CellValue::Absent)) && kept.is_some()
            {
                continue;
            }
            return Err(SavePlanFailure::Unsupported);
        };
        // 原本の行に無いセルは足す（間は空のセル・ADR 0024 の施主の判断 4・5）。引用は必要なときだけ。
        let was_quoted = record
            .fields()
            .get(column)
            .is_some_and(|field| field.quoted());
        let lone_empty = text.is_empty() && kept.unwrap_or(record.fields().len()) == 1;
        let cell = written_cell_checked(
            text,
            was_quoted || lone_empty || needs_bom_quote(first_row && column == 0, text),
            (&dialect, record.terminator()),
            stopped,
        )
        .map_err(|failure| match failure {
            CellWriteFailure::Stopped => SavePlanFailure::Stopped,
            CellWriteFailure::NeedsQuoting => SavePlanFailure::Unwritable {
                row: number,
                column,
            },
        })?;
        written.push((column, cell));
    }
    // 余計なセルを消すだけでも、先頭の空セルがただ1つ残れば行が消え得る（ADR 0024）。
    if kept == Some(1)
        && written.is_empty()
        && record
            .fields()
            .first()
            .is_some_and(|field| field.raw().is_empty())
    {
        let lone = written_cell("", true, &dialect, record.terminator()).unwrap_or_default();
        written.push((0, lone));
    }
    let delimiter = dialect.units().syntax(dialect.delimiter().byte());
    let pieces = match kept {
        Some(kept) => trimmed_row(record, written, delimiter, kept),
        None => edited_row(record, written, delimiter),
    };
    pieces.map_err(|failure| match failure {
        RowWriteFailure::Unordered(column) => SavePlanFailure::Unordered {
            row: number,
            column,
        },
    })
}

/// 行の書き換え `cells` のうち「セルが無い」にした原本のセルが、ある列から行の終わりまで続いていれば、その列（残す
/// セルの数・1 以上）。無ければ `None`。続いていない・1 列目から消している・消した所より右を書き換えているなら書けない
/// （GitHub Issue #413）。
fn trimmed_from<F>(
    record: &Record,
    cells: &[(ColumnId, &CellValue)],
) -> Result<Option<usize>, SavePlanFailure<F>> {
    let absent: Vec<usize> = cells
        .iter()
        .filter_map(|&(column, value)| match (column, value) {
            (ColumnId::Source(index), CellValue::Absent) => Some(index),
            (ColumnId::Source(_) | ColumnId::Added(_), CellValue::Text(_) | CellValue::Absent) => {
                None
            }
        })
        .collect();
    let Some(&from) = absent.first() else {
        return Ok(None);
    };
    let whole_tail = from >= 1
        && absent.iter().copied().eq(from..record.fields().len())
        && cells.iter().all(|&(column, value)| {
            !matches!((column, value), (ColumnId::Source(index), CellValue::Text(_)) if index >= from)
        });
    if whole_tail {
        Ok(Some(from))
    } else {
        Err(SavePlanFailure::Unsupported)
    }
}

/// `usize` を `u64` に広げる（64 ビットより広い `usize` は無いので飽和は起きない）。
fn widen(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use nene_ledger_core::column_order::ColumnOrder;
    use nene_ledger_core::records::Records;
    use nene_ledger_core::row_order::RowOrder;
    use nene_ledger_core::save_step::SaveStep;

    /// 入力を記憶に持ち、参照実装で切って引く。
    struct InMemory<'a> {
        input: &'a [u8],
        lookups: usize,
    }

    impl RecordLookup for InMemory<'_> {
        type Failure = ();

        fn record(&mut self, number: u64) -> Result<Option<LocatedRecord>, ()> {
            self.lookups += 1;
            let start = if self.input.starts_with(b"\xEF\xBB\xBF") {
                3
            } else {
                0
            };
            let body = self.input.get(start..).unwrap_or_default();
            let nth = usize::try_from(number).unwrap_or(usize::MAX);
            let Some(record) = Records::new(body, Dialect::rfc4180()).nth(nth) else {
                return Ok(None);
            };
            let bytes = body
                .get(record.raw().start()..)
                .unwrap_or_default()
                .to_vec();
            let Some(again) = Records::new(&bytes, Dialect::rfc4180()).next() else {
                return Ok(None);
            };
            let offset = u64::try_from(start + record.raw().start()).unwrap_or(u64::MAX);
            Ok(Some(LocatedRecord::new(offset, bytes, again, true)))
        }
    }

    #[test]
    fn save_summary_compares_decoded_values_once_per_surviving_edited_row() {
        let mut source = InMemory {
            input: b"001,\"a\"\"b\",c\n2,y,z\n3,q,r\n",
            lookups: 0,
        };
        let mut rows = RowOrder::whole();
        rows.remove(1, 1);
        let mut columns = ColumnOrder::whole();
        columns.remove(2, 1);
        let mut edits = CellEdits::empty();
        for (row, column, text) in [
            (0, 0, "1"),
            (0, 1, "a\"b"),
            (1, 0, "removed"),
            (2, 2, "hidden"),
            (0, 3, ""),
        ] {
            edits.set(
                RowId::Source(row),
                ColumnId::Source(column),
                CellValue::Text(text.into()),
            );
        }
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(4, LineEnding::Lf),
        );
        let mut found = Vec::new();
        visit_cell_changes(
            changes,
            (&mut source, Dialect::rfc4180()),
            &|| false,
            |row, col, before, after| {
                found.push((row, col, before.map(String::from), after.map(String::from)));
            },
        )
        .unwrap();
        assert_eq!(source.lookups, 1);
        assert_eq!(
            found,
            [
                (0, 0, Some(String::from("001")), Some(String::from("1"))),
                (0, 3, None, Some(String::new()))
            ]
        );
    }

    #[test]
    fn save_summary_transforms_can_restore_a_value_and_stop_mid_record() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut source = InMemory {
            input: b"A,1\nb,2\n",
            lookups: 0,
        };
        let rows = RowOrder::whole();
        let columns = ColumnOrder::whole();
        let mut edits = CellEdits::empty();
        let column = ColumnId::Source(0);
        edits.set(RowId::Source(0), column, text("a"));
        edits.push_transform(ColumnTransform {
            column,
            header: None,
            rule: Transform::Upper,
        });
        let changes = TableChanges::new((&rows, &columns), &edits, shape());
        let mut found = Vec::new();
        visit_cell_changes(
            changes,
            (&mut source, Dialect::rfc4180()),
            &|| false,
            |row, col, before, after| {
                found.push((row, col, before.map(String::from), after.map(String::from)));
            },
        )
        .unwrap();
        assert_eq!(
            found,
            [(1, 0, Some(String::from("b")), Some(String::from("B")))]
        );
        let stop = core::cell::Cell::new(false);
        assert_eq!(
            visit_cell_changes(
                changes,
                (&mut source, Dialect::rfc4180()),
                &|| stop.get(),
                |_, _, _, _| stop.set(true)
            ),
            Err(SavePlanFailure::Stopped)
        );
    }

    #[test]
    fn save_summary_counts_rows_once_limits_examples_and_discards_partial_counts() {
        use crate::save_cell_counts::SaveCellCounts;
        let mut source = InMemory {
            input: b"a,b\nc,d\n",
            lookups: 0,
        };
        let rows = RowOrder::whole();
        let columns = ColumnOrder::whole();
        let mut edits = CellEdits::empty();
        for row in 0..2 {
            for col in 0..2 {
                edits.set(RowId::Source(row), ColumnId::Source(col), text("new"));
            }
        }
        let changes = TableChanges::new((&rows, &columns), &edits, shape());
        let counts = SaveCellCounts::summarize(
            changes,
            (&mut source, Dialect::rfc4180()),
            &|| false,
            |row| row == 1,
        )
        .unwrap();
        assert_eq!(
            counts,
            SaveCellCounts {
                rows: 2,
                hidden_rows: 1,
                cells: 4,
                examples: [Some((0, 0)), Some((0, 1)), Some((1, 0))]
            }
        );
        let stop = core::cell::Cell::new(false);
        let result = SaveCellCounts::summarize(
            changes,
            (&mut source, Dialect::rfc4180()),
            &|| stop.get(),
            |_| {
                stop.set(true);
                true
            },
        );
        assert_eq!(result, Err(SavePlanFailure::Stopped));
    }

    #[test]
    fn save_summary_export_uses_output_order_header_and_selected_columns() {
        use crate::{
            export_view::ExportView, query_results::QueryResults, save_cell_counts::SaveCellCounts,
        };
        use nene_ledger_core::header_rows::HeaderRows;
        let mut source = InMemory {
            input: b"h,i\na,b\nc,d\ne,f\n",
            lookups: 0,
        };
        let mut rows = RowOrder::whole();
        rows.insert(1, 1);
        let mut columns = ColumnOrder::whole();
        columns.insert(0, 1);
        let mut edits = CellEdits::empty();
        for row in 0..4 {
            for column in 0..2 {
                edits.set(RowId::Source(row), ColumnId::Source(column), text("new"));
            }
        }
        let changes = TableChanges::new((&rows, &columns), &edits, shape());
        let results = QueryResults::new(String::new(), alloc::vec![4, 1, 2], 0, None);
        let header = Some(HeaderRows::single(0));
        let projection = ExportView::new(&results, header);
        let shown = projection
            .visibility(5, &|| false)
            .continue_value()
            .unwrap();
        assert!(shown(0) && shown(1) && shown(2) && !shown(3) && shown(4));
        assert!(projection.visibility(5, &|| true).is_break());
        let mut summarize = |view: &ExportView| {
            SaveCellCounts::summarize(
                changes.with_export_view(Some(view)),
                (&mut source, Dialect::rfc4180()),
                &|| false,
                |_| true,
            )
            .unwrap()
        };
        let all = summarize(&projection);
        assert_eq!((all.rows, all.cells), (3, 6));
        assert_eq!(all.examples, [Some((0, 0)), Some((0, 1)), Some((3, 0))]);
        let selected =
            ExportView::selected(Some(&results), (header, false), (0, 2), alloc::vec![2]);
        let subset = summarize(&selected);
        assert_eq!((subset.rows, subset.cells), (1, 1));
        assert_eq!(subset.examples, [Some((3, 1)), None, None]);
        assert_eq!(source.lookups, 4);
    }

    fn apply(input: &[u8], plan: &SavePlan) -> Vec<u8> {
        let mut out = Vec::new();
        for step in plan.steps() {
            match step {
                SaveStep::Copy { offset, length } => {
                    let start = usize::try_from(*offset).unwrap();
                    out.extend_from_slice(&input[start..start + usize::try_from(*length).unwrap()]);
                }
                SaveStep::Text(text) => out.extend_from_slice(text.as_bytes()),
            }
        }
        out
    }

    #[test]
    fn restructured_save_continues_at_each_short_prefix_and_respects_run_ends() {
        struct Short<'a>(InMemory<'a>, Vec<u64>);
        impl RecordLookup for Short<'_> {
            type Failure = ();

            fn record(&mut self, number: u64) -> Result<Option<LocatedRecord>, ()> {
                self.0.record(number)
            }

            fn records_prefix(
                &mut self,
                first: u64,
                count: usize,
                byte_limit: usize,
            ) -> Result<Vec<LocatedRecord>, ()> {
                (byte_limit == 1_048_576).then_some(()).ok_or(())?;
                self.1.push(first);
                self.0.records(first, count.min(1))
            }
        }
        let input = b"a,0\nb,1\nc,2\nd,3\ne,4";
        let mut lookup = Short(InMemory { input, lookups: 0 }, Vec::new());
        let mut rows = RowOrder::whole();
        rows.remove(2, 1);
        let mut columns = ColumnOrder::whole();
        columns.remove(0, 1);
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(4), ColumnId::Source(1), text("last"));
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(1, LineEnding::Lf),
        );
        let length = u64::try_from(input.len()).unwrap();
        let plan = save_plan(changes, &mut lookup, length, Dialect::rfc4180()).unwrap();
        assert_eq!(apply(input, &plan), b"0\n1\n3\nlast");
        assert_eq!(lookup.1, [0, 1, 3, 4, 5]);
    }

    /// 表の既知幅より広い後続行でも、列操作で選んでいない原本末尾は残す。
    #[test]
    fn unseen_wide_source_tail_survives_column_changes() {
        let input = b"a,b\r\nx,y,\"hidden\",\r\n";
        let mut inserted = ColumnOrder::whole();
        inserted.insert(1, 1);
        let mut removed = ColumnOrder::whole();
        removed.remove(0, 1);
        let mut moved = ColumnOrder::whole();
        let block = moved.remove(1, 1);
        moved.restore(0, block);
        for (columns, width, expected) in [
            (inserted, 3, "a,,b\r\nx,,y,\"hidden\",\r\n"),
            (removed, 1, "b\r\ny,\"hidden\",\r\n"),
            (moved, 2, "b,a\r\ny,x,\"hidden\",\r\n"),
        ] {
            let order = RowOrder::whole();
            let edits = CellEdits::empty();
            let changes = TableChanges::new(
                (&order, &columns),
                &edits,
                AddedRowShape::new(width, LineEnding::CrLf),
            );
            let plan = save_plan(
                changes,
                &mut InMemory { input, lookups: 0 },
                u64::try_from(input.len()).unwrap(),
                Dialect::rfc4180(),
            )
            .unwrap();
            assert_eq!(apply(input, &plan), expected.as_bytes());
        }
    }

    #[test]
    fn a_wide_source_does_not_expand_the_shape_of_a_later_added_saved_row() {
        let input = b"a,b\r\nx,y,tail,\r\nz,w";
        let mut order = RowOrder::whole();
        order.insert(2, 1);
        let mut columns = ColumnOrder::whole();
        columns.insert(1, 1);
        let edits = CellEdits::empty();
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(3, LineEnding::CrLf),
        );
        let plan = save_plan(
            changes,
            &mut InMemory { input, lookups: 0 },
            u64::try_from(input.len()).unwrap(),
            Dialect::rfc4180(),
        )
        .unwrap();
        assert_eq!(apply(input, &plan), b"a,,b\r\nx,,y,tail,\r\n,,\r\nz,,w");
    }

    #[test]
    fn a_source_edit_beyond_known_width_survives_structured_save() {
        let input = b"a,b\n";
        let order = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        columns.insert(1, 1);
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(0),
            ColumnId::Source(3),
            CellValue::Text(String::from("tail")),
        );
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(3, LineEnding::Lf),
        );
        let plan = save_plan(
            changes,
            &mut InMemory { input, lookups: 0 },
            u64::try_from(input.len()).unwrap(),
            Dialect::rfc4180(),
        )
        .unwrap();
        assert_eq!(apply(input, &plan), b"a,,b,,tail\n");
    }

    #[test]
    fn absent_source_tail_is_not_restored_by_a_column_insert() {
        let input = b"a,b,hidden,tail\n";
        let order = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        columns.insert(1, 1);
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(0), ColumnId::Source(2), CellValue::Absent);
        edits.set(RowId::Source(0), ColumnId::Source(3), CellValue::Absent);
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(3, LineEnding::Lf),
        );
        let plan = save_plan(
            changes,
            &mut InMemory { input, lookups: 0 },
            u64::try_from(input.len()).unwrap(),
            Dialect::rfc4180(),
        )
        .unwrap();
        assert_eq!(apply(input, &plan), b"a,,b\n");
    }

    #[test]
    fn a_split_added_row_stays_short_after_column_changes() {
        let mut left = ColumnOrder::whole();
        left.insert(0, 1);
        let mut right = ColumnOrder::whole();
        right.insert(3, 1);
        let mut removed = ColumnOrder::whole();
        removed.remove(0, 1);
        let mut moved = ColumnOrder::whole();
        let block = moved.remove(0, 1);
        moved.restore(2, block);
        for (columns, extra, expected) in [
            (left.clone(), None, ",a,b,c\n,new\n"),
            (right.clone(), None, "a,b,c,\nnew,,,\n"),
            (
                right,
                Some((ColumnId::Added(0), CellValue::Absent)),
                "a,b,c,\nnew\n",
            ),
            (removed, None, "b,c\n\"\"\n"),
            (moved, None, "b,c,a\n,,new\n"),
            (
                left,
                Some((ColumnId::Source(2), text(""))),
                ",a,b,c\n,new,,\n",
            ),
        ] {
            assert_eq!(short_added_output(&columns, extra), expected.as_bytes());
        }
    }

    #[test]
    fn wide_added_row_keeps_the_last_edit_in_save_and_export() {
        let far = (ColumnId::Source(4), text("far"));
        assert_eq!(
            short_added_output(&ColumnOrder::whole(), Some(far)),
            b"a,b,c\nnew,,,,far\n"
        );
    }

    #[test]
    fn wide_added_row_keeps_the_last_edit_after_column_changes() {
        let mut inserted = ColumnOrder::whole();
        inserted.insert(1, 1);
        let mut removed = ColumnOrder::whole();
        removed.remove(1, 1);
        let mut moved = ColumnOrder::whole();
        let block = moved.remove(0, 1);
        moved.restore(2, block);
        for (columns, expected) in [
            (inserted, "a,,b,c\nnew,,,,,far\n"),
            (removed, "a,c\nnew,,,far\n"),
            (moved, "b,c,a\n,,new,,far\n"),
        ] {
            let far = (ColumnId::Source(4), text("far"));
            assert_eq!(short_added_output(&columns, Some(far)), expected.as_bytes());
        }
    }

    fn short_added_output(columns: &ColumnOrder, extra: Option<(ColumnId, CellValue)>) -> Vec<u8> {
        short_output_with_width(columns, extra, 3)
    }

    #[test]
    fn split_added_row_extends_only_to_the_last_new_value() {
        let extra = Some((ColumnId::Source(3), text("z")));
        assert_eq!(
            short_output_with_width(&ColumnOrder::whole(), extra, 5),
            b"a,b,c\nnew,,,z\n"
        );
    }

    fn short_output_with_width(
        columns: &ColumnOrder,
        extra: Option<(ColumnId, CellValue)>,
        width: usize,
    ) -> Vec<u8> {
        let input = b"a,b,c\n";
        let mut rows = RowOrder::whole();
        let added = rows.insert(1, 1)[0];
        let mut edits = CellEdits::empty();
        edits.set(added, ColumnId::Source(0), text("new"));
        edits.set(added, ColumnId::Source(1), CellValue::Absent);
        edits.set(added, ColumnId::Source(2), CellValue::Absent);
        if let Some((column, value)) = extra {
            edits.set(added, column, value);
        }
        let changes = TableChanges::new(
            (&rows, columns),
            &edits,
            AddedRowShape::new(columns.len(width), LineEnding::Lf),
        );
        let plan = save_plan(
            changes,
            &mut InMemory { input, lookups: 0 },
            u64::try_from(input.len()).unwrap(),
            Dialect::rfc4180(),
        )
        .unwrap();
        let mut exported = SavePlan::empty();
        crate::export_planning::write_export(
            changes,
            (
                &mut InMemory { input, lookups: 0 },
                Dialect::rfc4180(),
                |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap(),
            ),
            crate::export_shape::ExportShape::new(
                Dialect::rfc4180(),
                nene_ledger_core::quote_policy::QuotePolicy::AsNeeded,
                LineEnding::Lf,
            ),
            &mut exported,
        )
        .unwrap();
        let saved = apply(input, &plan);
        assert_eq!(saved, apply(input, &exported));
        saved
    }

    /// 編集した先頭行は `keep_apart` を通らないが、引用によってCRとの結合を防ぐ。
    #[test]
    fn an_edited_blank_row_moved_after_cr_stays_a_separate_record() {
        let input = b"a\rb\n\n";
        let mut rows = RowOrder::whole();
        let moved = rows.remove(2, 1);
        rows.restore(1, moved);
        for (value, expected) in [
            (None, "a\r\"\"\nb\n"),
            (Some(""), "a\r\"\"\nb\n"),
            (Some("x"), "a\rx\nb\n"),
            (Some("a,b"), "a\r\"a,b\"\nb\n"),
            (Some("a\"b"), "a\r\"a\"\"b\"\nb\n"),
            (Some("a\nb"), "a\r\"a\nb\"\nb\n"),
        ] {
            let mut edits = CellEdits::empty();
            if let Some(value) = value {
                edits.set(RowId::Source(2), ColumnId::Source(0), text(value));
            }
            assert_eq!(
                saved_with(input, (&rows, &edits, shape())),
                expected.as_bytes()
            );
            assert_eq!(
                Records::new(expected.as_bytes(), Dialect::rfc4180()).count(),
                3
            );
        }
    }

    fn test_window() -> crate::window_view::WindowView {
        use crate::window_view::WindowView;
        use nene_ledger_core::{
            glyph_metrics::GlyphMetrics, pixel_size::PixelSize, window_placement::WindowPlacement,
        };
        WindowView::new(
            PixelSize::new(800, 600),
            GlyphMetrics::new(8, 16, 12),
            WindowPlacement::Normal,
            None,
        )
    }

    fn narrow_document() -> (crate::document::Document, crate::window_view::WindowView) {
        use crate::{
            cell_row::CellRow, document::Document, format_summary::FormatSummary,
            index_summary::IndexSummary, job_report::JobReport,
        };
        use nene_ledger_core::{
            line_ending_counts::LineEndingCounts, text_encoding::TextEncoding,
            text_format::TextFormat,
        };
        let format = FormatSummary::new(
            TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180()),
            LineEndingCounts::tally([LineEnding::CrLf].into_iter()),
        );
        let mut document = Document::open(
            String::from("wide.csv"),
            format,
            None,
            vec![CellRow::new(&["a", "b"])],
        );
        document.report(JobReport::Finished(IndexSummary::new(2, None)));
        let window = test_window();
        document.apply(
            crate::intent::Intent::Move {
                step: crate::cursor_step::CursorStep::Down,
                mode: crate::selection_mode::SelectionMode::Collapse,
            },
            window,
        );
        (document, window)
    }

    fn document_output(document: &crate::document::Document, input: &[u8]) -> Vec<u8> {
        let plan = save_plan(
            document.changes(),
            &mut InMemory { input, lookups: 0 },
            u64::try_from(input.len()).unwrap(),
            Dialect::rfc4180(),
        )
        .unwrap();
        apply(input, &plan)
    }

    #[test]
    fn visible_copy_order_preserves_original_field_bytes_and_mixed_endings() {
        let (mut doc, _) = narrow_document();
        let input = b"\"001\",\"a,b\"\r\n\"002\",z\n";
        doc.project(Some(crate::query_results::QueryResults::new(
            String::from(":sort 1 text desc"),
            vec![1, 0],
            0,
            None,
        )));
        let order = doc.visible_copy_order().unwrap();
        assert_eq!(
            saved_with(input, (&order, doc.changes().edits(), shape())),
            b"\"002\",z\n\"001\",\"a,b\"\r\n"
        );
        doc.change_row_visibility(":hide 2");
        let subset = doc.visible_copy_order().unwrap();
        assert_eq!(
            saved_with(input, (&subset, doc.changes().edits(), shape())),
            b"\"001\",\"a,b\"\r\n"
        );
        assert_eq!(document_output(&doc, input), input);
    }

    fn duplicate_wide_output(insert: bool, (before, after): (&str, &str)) {
        use crate::{cell_row::CellRow, column_place::ColumnPlace, intent::Intent};
        let input = b"a,b\r\nx,y,\"hidden\",\r\n";
        let (mut document, window) = narrow_document();
        if insert {
            document.apply(Intent::InsertColumns(ColumnPlace::Left), window);
        }
        assert_eq!(document.duplicate_rows_request(), Some((1, 1)));
        let rows = [CellRow::new(&["x", "y", "hidden", ""])];
        document.duplicate_rows(1, (&rows, &[]));
        assert_eq!(document_output(&document, input), after.as_bytes());
        document.apply(Intent::Undo, window);
        assert_eq!(document_output(&document, input), before.as_bytes());
        document.apply(Intent::Redo, window);
        assert_eq!(document_output(&document, input), after.as_bytes());
    }

    #[test]
    fn duplicating_unseen_wide_row_keeps_saved_tail_and_history() {
        duplicate_wide_output(
            false,
            (
                "a,b\r\nx,y,\"hidden\",\r\n",
                "a,b\r\nx,y,\"hidden\",\r\nx,y,hidden,\r\n",
            ),
        );
        duplicate_wide_output(
            true,
            (
                ",a,b\r\n,x,y,\"hidden\",\r\n",
                ",a,b\r\n,x,y,\"hidden\",\r\n,x,y,hidden,\r\n",
            ),
        );
    }

    #[test]
    fn pasting_into_added_column_keeps_unseen_source_in_saved_bytes() {
        use crate::{
            cell_row::CellRow, cursor_step::CursorStep, intent::Intent,
            selection_mode::SelectionMode,
        };
        let input = b"a,b\r\nx,y,\"hidden\",\r\n";
        let (mut document, window) = narrow_document();
        document.apply(
            Intent::Move {
                step: CursorStep::Right,
                mode: SelectionMode::Collapse,
            },
            window,
        );
        document.paste("new\thidden");
        document.paste_rows(1, (&[CellRow::new(&["x", "y", "hidden", ""])], &[]), window);
        let expected = b"a,b,\r\nx,new,hidden,\"hidden\",\r\n";
        assert_eq!(document_output(&document, input), expected);
        document.apply(Intent::Undo, window);
        assert_eq!(document_output(&document, input), input);
        document.apply(Intent::Redo, window);
        assert_eq!(document_output(&document, input), expected);
    }

    fn shape() -> AddedRowShape {
        AddedRowShape::new(2, LineEnding::CrLf)
    }

    fn plan_of(
        input: &[u8],
        (order, edits, shape): (&RowOrder, &CellEdits, AddedRowShape),
    ) -> Result<SavePlan, SavePlanFailure<()>> {
        plan_with_columns(input, (order, &ColumnOrder::whole()), (edits, shape))
    }

    fn plan_with_columns(
        input: &[u8],
        (order, columns): (&RowOrder, &ColumnOrder),
        (edits, shape): (&CellEdits, AddedRowShape),
    ) -> Result<SavePlan, SavePlanFailure<()>> {
        let mut lookup = InMemory { input, lookups: 0 };
        let length = u64::try_from(input.len()).unwrap_or(u64::MAX);
        let changes = TableChanges::new((order, columns), edits, shape);
        save_plan(changes, &mut lookup, length, Dialect::rfc4180())
    }

    fn saved_with(input: &[u8], changes: (&RowOrder, &CellEdits, AddedRowShape)) -> Vec<u8> {
        apply(input, &plan_of(input, changes).unwrap())
    }

    fn saved(input: &[u8], edits: &CellEdits) -> Vec<u8> {
        saved_with(input, (&RowOrder::whole(), edits, shape()))
    }

    fn text(value: &str) -> CellValue {
        CellValue::Text(String::from(value))
    }

    #[test]
    fn leading_feff_follows_the_first_output_column() {
        let input = b"a,b,c\n1,2,3\n";
        let rows = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        columns.remove(0, 1);
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(0), ColumnId::Source(1), text("\u{feff}b"));
        edits.set(RowId::Source(0), ColumnId::Source(2), text("\u{feff}c"));
        let plan = plan_with_columns(input, (&rows, &columns), (&edits, shape())).unwrap();
        assert_eq!(
            apply(input, &plan),
            "\"\u{feff}b\",\u{feff}c\n2,3\n".as_bytes()
        );
    }

    #[test]
    fn leading_feff_follows_an_inserted_first_row() {
        let mut rows = RowOrder::whole();
        let added = rows.insert(0, 1)[0];
        let mut edits = CellEdits::empty();
        edits.set(added, ColumnId::Source(0), text("\u{feff}x"));
        edits.set(RowId::Source(0), ColumnId::Source(0), text("\u{feff}a"));
        let output = saved_with(b"a,b\n", (&rows, &edits, shape()));
        assert_eq!(output, "\"\u{feff}x\",\r\n\u{feff}a,b\n".as_bytes());
    }

    #[test]
    fn without_edits_the_whole_source_is_one_copy() {
        let input = b"\xEF\xBB\xBFa,\"b\"\r\n0012,1-2\n";
        let mut lookup = InMemory { input, lookups: 0 };
        let order = RowOrder::whole();
        let columns = ColumnOrder::whole();
        let edits = CellEdits::empty();
        let changes = TableChanges::new((&order, &columns), &edits, shape());
        let plan = save_plan(changes, &mut lookup, 22, Dialect::rfc4180()).unwrap();
        assert_eq!(
            plan.steps(),
            [SaveStep::Copy {
                offset: 0,
                length: 22
            }]
        );
        assert_eq!(lookup.lookups, 0);
    }

    #[test]
    fn one_cell_is_rewritten_and_everything_else_is_kept() {
        let input = b"\xEF\xBB\xBFid,name\r\n0012,\"Sato\"\r\n0013, x \r\nlast";
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), ColumnId::Source(1), text("Su,zuki"));
        assert_eq!(
            saved(input, &edits),
            b"\xEF\xBB\xBFid,name\r\n0012,\"Su,zuki\"\r\n0013, x \r\nlast"
        );
        let mut last = CellEdits::empty();
        last.set(RowId::Source(3), ColumnId::Source(0), text("a\nb"));
        assert_eq!(
            saved(input, &last),
            b"\xEF\xBB\xBFid,name\r\n0012,\"Sato\"\r\n0013, x \r\n\"a\nb\""
        );
    }

    #[test]
    fn several_rows_keep_their_line_endings() {
        let input = b"a,b\nc,d\r\ne,f\n";
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(0), ColumnId::Source(0), text("A"));
        edits.set(RowId::Source(1), ColumnId::Source(1), text("x\ny"));
        edits.set(RowId::Source(2), ColumnId::Source(1), text(""));
        assert_eq!(saved(input, &edits), b"A,b\nc,\"x\r\ny\"\r\ne,\n");
    }

    #[test]
    fn emptying_a_lone_cell_after_a_carriage_return_keeps_the_row() {
        let input = b"a\rb\nc";
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), ColumnId::Source(0), text(""));
        assert_eq!(saved(input, &edits), b"a\r\"\"\nc");
    }

    #[test]
    fn trimming_to_one_empty_cell_keeps_an_unterminated_row_and_undo() {
        use crate::{
            cell_row::CellRow, document::Document, format_summary::FormatSummary, intent::Intent,
        };
        use nene_ledger_core::{
            header_rows::HeaderRows, line_ending_counts::LineEndingCounts,
            text_encoding::TextEncoding, text_format::TextFormat,
        };
        let input = b"id\n,x";
        let format = FormatSummary::new(
            TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180()),
            LineEndingCounts::tally([LineEnding::Lf].into_iter()),
        );
        let mut document = Document::open(
            String::from("t.csv"),
            format,
            Some(HeaderRows::single(0)),
            vec![CellRow::new(&["id"]), CellRow::new(&["", "x"])],
        );
        let window = test_window();
        document.apply(Intent::TrimExtraCells, window);
        let output = document_output(&document, input);
        assert_eq!(output, b"id\n\"\"");
        assert_eq!(Records::new(&output, Dialect::rfc4180()).count(), 2);
        document.apply(Intent::Undo, window);
        assert_eq!(document_output(&document, input), input);
    }

    #[test]
    fn trimming_to_one_empty_cell_after_cr_cannot_swallow_the_lf() {
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), ColumnId::Source(1), CellValue::Absent);
        for (input, expected) in [
            ("id\r,x\n", "id\r\"\"\n"),
            ("id\r\"\",x\n", "id\r\"\"\n"),
            ("id\r ,x\n", "id\r \n"),
        ] {
            assert_eq!(saved(input.as_bytes(), &edits), expected.as_bytes());
        }
        edits.set(RowId::Source(1), ColumnId::Source(0), text("v"));
        assert_eq!(saved(b"id\r,x\n", &edits), b"id\rv\n");
    }

    /// 行の後ろの余計なセルを「セルが無い」にしたら、残すセルまでを原本のまま写し、終わり方を残す。ほかの行はそのまま。
    /// 消す所が行の終わりまで続かない・消した所より右を書き換えているなら書けない（GitHub Issue #413）。
    #[test]
    fn extra_cells_at_the_end_of_a_row_are_trimmed() {
        let input = b"id,name\r\n1,\"a\",x,y\r\n2,b\r\n";
        let mut trim = CellEdits::empty();
        trim.set(RowId::Source(1), ColumnId::Source(2), CellValue::Absent);
        trim.set(RowId::Source(1), ColumnId::Source(3), CellValue::Absent);
        assert_eq!(saved(input, &trim), b"id,name\r\n1,\"a\"\r\n2,b\r\n");
        let mut both = trim.clone();
        both.set(RowId::Source(1), ColumnId::Source(1), text("A"));
        // 書き換えたセルは元の引用のまま（KEEP-03）。
        assert_eq!(saved(input, &both), b"id,name\r\n1,\"A\"\r\n2,b\r\n");
        let plan = |edits: &CellEdits| plan_of(input, (&RowOrder::whole(), edits, shape()));
        let mut gap = CellEdits::empty();
        gap.set(RowId::Source(1), ColumnId::Source(2), CellValue::Absent);
        assert_eq!(plan(&gap), Err(SavePlanFailure::Unsupported));
        let mut beyond = trim;
        beyond.set(RowId::Source(1), ColumnId::Source(3), text("z"));
        beyond.set(RowId::Source(1), ColumnId::Source(2), CellValue::Absent);
        assert_eq!(plan(&beyond), Err(SavePlanFailure::Unsupported));
    }

    #[test]
    fn unsupported_and_missing_edits_are_refused() {
        let input = b"a,b\n";
        let plan = |edits: &CellEdits| plan_of(input, (&RowOrder::whole(), edits, shape()));
        let mut absent = CellEdits::empty();
        absent.set(RowId::Source(0), ColumnId::Source(0), CellValue::Absent);
        assert_eq!(plan(&absent), Err(SavePlanFailure::Unsupported));
        let mut missing = CellEdits::empty();
        missing.set(RowId::Source(4), ColumnId::Source(0), text("x"));
        assert_eq!(plan(&missing), Err(SavePlanFailure::Missing(4)));
        // 並びに無い行（足して消した行）の書き換えは使わない。
        let mut added = CellEdits::empty();
        added.set(RowId::Added(0), ColumnId::Source(0), text("x"));
        assert_eq!(saved(input, &added), input);
    }

    #[test]
    fn transform_added_row_keeps_quotes_and_empty_terminator() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut order = RowOrder::whole();
        let rows = order.insert(1, 1);
        let mut edits = CellEdits::empty();
        let column = ColumnId::Source(0);
        edits.set(rows[0], column, text("ß,a"));
        edits.push_transform(ColumnTransform {
            column,
            header: None,
            rule: Transform::Upper,
        });
        assert_eq!(
            saved_with(b"1,2\r\n3,4", (&order, &edits, shape())),
            b"1,2\r\n\"SS,A\",\r\n3,4"
        );
    }

    #[test]
    fn added_rows_are_written_in_the_dialect_between_untouched_rows() {
        let input = b"a,b\r\n\"c\",d\r\n";
        let mut order = RowOrder::whole();
        let rows = order.insert(1, 2);
        let mut edits = CellEdits::empty();
        edits.set(rows[0], ColumnId::Source(0), text("x,y"));
        edits.set(rows[1], ColumnId::Source(1), text("z"));
        assert_eq!(
            saved_with(input, (&order, &edits, shape())),
            b"a,b\r\n\"x,y\",\r\n,z\r\n\"c\",d\r\n"
        );
    }

    #[test]
    fn removed_added_column_edits_do_not_block_saving_the_remaining_cells() {
        let input = b"id,name\n01,A\n02,B";
        let mut columns = ColumnOrder::whole();
        let added = columns.insert(1, 1)[0];
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), added, text("hidden"));
        edits.set(RowId::Source(2), ColumnId::Source(1), text("new"));
        let removed = columns.remove(1, 1);
        let rows = RowOrder::whole();
        let save = |order: &ColumnOrder| {
            let plan = plan_with_columns(input, (&rows, order), (&edits, shape())).unwrap();
            apply(input, &plan)
        };
        assert_eq!(save(&columns), b"id,name\n01,A\n02,new");
        columns.restore(1, removed);
        assert_eq!(save(&columns), b"id,,name\n01,hidden,A\n02,,new");
    }

    #[test]
    fn removed_source_column_edits_do_not_require_quoting() {
        use nene_ledger_core::{delimiter::Delimiter, quoting::Quoting};
        let input = b"1,x\n2,y";
        let dialect = Dialect::new(Delimiter::COMMA, Quoting::Plain, b'"').unwrap();
        let mut columns = ColumnOrder::whole();
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(0), ColumnId::Source(1), text("a,b"));
        let rows = RowOrder::whole();
        let save = |order: &ColumnOrder| {
            let changes = TableChanges::new(
                (&rows, order),
                &edits,
                AddedRowShape::new(order.len(2), LineEnding::Lf),
            );
            save_plan(
                changes,
                &mut InMemory { input, lookups: 0 },
                widen(input.len()),
                dialect,
            )
        };
        let removed = columns.remove(1, 1);
        assert_eq!(apply(input, &save(&columns).unwrap()), b"1\n2");
        columns.restore(1, removed);
        assert_eq!(
            save(&columns),
            Err(SavePlanFailure::Unwritable { row: 0, column: 1 })
        );
    }

    #[test]
    fn removed_rows_are_skipped_and_their_edits_are_not_used() {
        let input = b"\xEF\xBB\xBFh\r\n1\r\n2";
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), ColumnId::Source(0), text("one"));
        let mut order = RowOrder::whole();
        let _gone = order.remove(1, 1);
        assert_eq!(
            saved_with(input, (&order, &edits, shape())),
            b"\xEF\xBB\xBFh\r\n2"
        );
        // 最初の行を消しても BOM は残る。
        let mut head = RowOrder::whole();
        let _first = head.remove(0, 1);
        assert_eq!(
            saved_with(input, (&head, &edits, shape())),
            b"\xEF\xBB\xBFone\r\n2"
        );
    }

    #[test]
    fn an_empty_row_after_a_carriage_return_is_kept_apart_when_rows_between_are_removed() {
        // 1 行目は `\r`、3 行目は空の行（`\n`）。間の 2 行目を消すと `\r\n` につながって 3 行目が消えるので、`""` と書く。
        let input = b"a\rb\r\n\nc";
        let mut order = RowOrder::whole();
        let _gone = order.remove(1, 1);
        let edits = CellEdits::empty();
        assert_eq!(saved_with(input, (&order, &edits, shape())), b"a\r\"\"\nc");
    }

    #[test]
    fn columns_added_and_removed_rebuild_every_row_and_keep_untouched_cells() {
        let input = b"\xEF\xBB\xBFid,name\r\n1,\"Sato\"\r\n2\r\n";
        let order = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        let added = columns.insert(1, 1);
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(0), added[0], text("age"));
        edits.set(RowId::Source(1), added[0], text("4,0"));
        let shape = AddedRowShape::new(3, LineEnding::CrLf);
        let plan = plan_with_columns(input, (&order, &columns), (&edits, shape)).unwrap();
        assert_eq!(
            apply(input, &plan),
            b"\xEF\xBB\xBFid,age,name\r\n1,\"4,0\",\"Sato\"\r\n2,\r\n"
        );
        // 最初の列を消すと、`2` だけの行は空の行にせず `""` と書く。
        let mut first_gone = ColumnOrder::whole();
        let _id = first_gone.remove(0, 1);
        let narrow = AddedRowShape::new(1, LineEnding::CrLf);
        let none = CellEdits::empty();
        let removed = plan_with_columns(input, (&order, &first_gone), (&none, narrow)).unwrap();
        assert_eq!(
            apply(input, &removed),
            b"\xEF\xBB\xBFname\r\n\"Sato\"\r\n\"\"\r\n"
        );
    }

    #[test]
    fn added_rows_follow_the_column_order() {
        let input = b"a,b\n";
        let mut order = RowOrder::whole();
        let rows = order.insert(1, 1);
        let mut columns = ColumnOrder::whole();
        let added = columns.insert(0, 1);
        let mut edits = CellEdits::empty();
        edits.set(rows[0], added[0], text("new"));
        edits.set(rows[0], ColumnId::Source(1), text("y"));
        let shape = AddedRowShape::new(3, LineEnding::Lf);
        let plan = plan_with_columns(input, (&order, &columns), (&edits, shape)).unwrap();
        assert_eq!(apply(input, &plan), b",a,b\nnew,,y\n");
    }

    #[test]
    fn moved_unterminated_row_before_a_blank_lf_keeps_two_records() {
        let input = b"\nlast";
        let mut rows = RowOrder::whole();
        let moved = rows.remove(1, 1);
        rows.restore(0, moved);
        let cr = AddedRowShape::new(1, LineEnding::Cr);
        assert_eq!(
            saved_with(input, (&rows, &CellEdits::empty(), cr)),
            b"last\r\"\"\n"
        );
    }

    #[test]
    fn moved_unterminated_row_before_source_with_column_insert_keeps_two_records() {
        let input = b"a,b\nc,d";
        let mut rows = RowOrder::whole();
        let moved = rows.remove(1, 1);
        rows.restore(0, moved);
        let mut columns = ColumnOrder::whole();
        columns.insert(1, 1);
        let plan = plan_with_columns(
            input,
            (&rows, &columns),
            (&CellEdits::empty(), AddedRowShape::new(3, LineEnding::Lf)),
        )
        .unwrap();
        assert_eq!(apply(input, &plan), b"c,,d\na,,b\n");
    }

    #[test]
    fn moved_unterminated_row_before_an_edited_source_uses_table_ending() {
        let input = b"a,b\nc,d";
        let mut rows = RowOrder::whole();
        let moved = rows.remove(1, 1);
        rows.restore(0, moved);
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(0), ColumnId::Source(1), text("x,y"));
        assert_eq!(
            saved_with(input, (&rows, &edits, shape())),
            b"c,d\r\na,\"x,y\"\n"
        );
    }

    #[test]
    fn rows_added_after_an_unterminated_last_row_start_on_a_new_line() {
        let input = b"a\nb";
        let mut order = RowOrder::whole();
        let rows = order.insert(2, 1);
        let mut edits = CellEdits::empty();
        edits.set(rows[0], ColumnId::Source(0), text("c"));
        let lf = AddedRowShape::new(1, LineEnding::Lf);
        assert_eq!(saved_with(input, (&order, &edits, lf)), b"a\nb\nc\n");
        // 列が 1 つの表の空の行は、空の行にしない。
        let empty = CellEdits::empty();
        assert_eq!(saved_with(input, (&order, &empty, lf)), b"a\nb\n\"\"\n");
    }

    #[test]
    fn cells_beyond_a_short_row_are_appended_after_empty_cells() {
        // 1 行目は 2 列、2 行目は 1 列。2 行目の 3 列目に書くと、間の 2 列目は空のセルになる。
        let input = b"a,b,c\r\n\"d\"\r\ne,f,g\r\n";
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(1), ColumnId::Source(2), text("x,y"));
        assert_eq!(
            saved(input, &edits),
            b"a,b,c\r\n\"d\",,\"x,y\"\r\ne,f,g\r\n"
        );
        // すぐ後ろの列は区切り 1 つ。終わり方の無い最後の行。
        let mut next = CellEdits::empty();
        next.set(RowId::Source(0), ColumnId::Source(1), text("2"));
        assert_eq!(saved(b"1", &next), b"1,2");
    }

    /// 決まった種から作る疑似乱数（テストの決定性）。
    struct Xorshift(u64);

    impl Xorshift {
        fn below(&mut self, bound: usize) -> usize {
            self.0 ^= self.0 << 13_u32;
            self.0 ^= self.0 >> 7_u32;
            self.0 ^= self.0 << 17_u32;
            usize::try_from(self.0 % u64::try_from(bound).unwrap()).unwrap()
        }

        fn pick<'a>(&mut self, choices: &[&'a str]) -> &'a str {
            choices[self.below(choices.len())]
        }
    }

    const CELLS: [&str; 9] = [
        "a",
        "",
        "\"q\"\"x\"",
        "\"a,b\"",
        "0012",
        " 1-2 ",
        "\"a\"",
        "\"\"",
        "\"l\r\nm\"",
    ];
    const VALUES: [&str; 7] = ["z", "", "a,b", "say \"hi\"", "p\nq", "x\r\ny", "  "];
    const ENDINGS: [&str; 3] = ["\n", "\r\n", "\r"];

    fn random_table(rng: &mut Xorshift) -> Vec<u8> {
        let mut out = String::new();
        let rows = 1 + rng.below(8);
        for row in 0..rows {
            let cells = 1 + rng.below(4);
            let line: Vec<&str> = (0..cells).map(|_| rng.pick(&CELLS)).collect();
            out.push_str(&line.join(","));
            if row + 1 < rows || rng.below(2) == 0 {
                out.push_str(rng.pick(&ENDINGS));
            }
        }
        out.into_bytes()
    }

    fn values(input: &[u8], record: &Record) -> Vec<Vec<u8>> {
        record
            .fields()
            .iter()
            .map(|&field| nene_ledger_core::value::value(input, field, &Dialect::rfc4180()))
            .collect()
    }

    fn expected_value(value: &str, record: &Record) -> Vec<u8> {
        let unified = value.replace("\r\n", "\n").replace('\r', "\n");
        let line_break = match record.terminator().bytes() {
            b"" => "\n",
            other => core::str::from_utf8(other).unwrap(),
        };
        unified.replace('\n', line_break).into_bytes()
    }

    /// 1 行の値が、書き換えたセルだけ変わり、書き換えていない行はバイト列のまま。
    fn assert_row(
        row: usize,
        (old, input): (&Record, &[u8]),
        (new, output): (&Record, &[u8]),
        expected: &[(usize, usize, &str)],
    ) {
        let edited: Vec<(usize, &str)> = expected
            .iter()
            .filter(|&&(r, _, _)| r == row)
            .map(|&(_, column, value)| (column, value))
            .collect();
        let mut want = values(input, old);
        for &(column, value) in &edited {
            // 原本の行に無いセルは足す。間の列は空のセル。
            if want.len() <= column {
                want.resize(column + 1, Vec::new());
            }
            want[column] = expected_value(value, old);
        }
        assert_eq!(values(output, new), want, "{input:?} -> {output:?}");
        assert_eq!(old.terminator(), new.terminator());
        for (column, field) in old.fields().iter().enumerate() {
            if !edited.iter().any(|&(changed, _)| changed == column) {
                assert_eq!(
                    field.raw().slice(input),
                    new.fields()[column].raw().slice(output),
                    "untouched cell at row {row}, column {column}: {input:?} -> {output:?}"
                );
            }
        }
        if edited.is_empty() {
            assert_eq!(old.raw().slice(input), new.raw().slice(output));
        }
    }

    #[test]
    fn random_edits_change_only_the_edited_cells() {
        let mut rng = Xorshift(0x5EED_1234_ABCD_0001);
        for _ in 0..2_000_u32 {
            let input = random_table(&mut rng);
            let before: Vec<Record> = Records::new(&input, Dialect::rfc4180()).collect();
            if before.is_empty() {
                continue;
            }
            let mut edits = CellEdits::empty();
            let mut expected: Vec<(usize, usize, &str)> = Vec::new();
            for _ in 0..rng.below(4) {
                let row = rng.below(before.len());
                // 行のセルの数より 2 つ先まで（列の数が足りない行への書き込み・GitHub Issue #83）。
                let column = rng.below(before[row].fields().len() + 2);
                let value = rng.pick(&VALUES);
                let row_id = RowId::Source(u64::try_from(row).unwrap());
                edits.set(row_id, ColumnId::Source(column), text(value));
                expected.retain(|&(r, c, _)| (r, c) != (row, column));
                expected.push((row, column, value));
            }
            let output = saved(&input, &edits);
            let after: Vec<Record> = Records::new(&output, Dialect::rfc4180()).collect();
            assert_eq!(after.len(), before.len(), "{input:?} -> {output:?}");
            for (row, (old, new)) in before.iter().zip(&after).enumerate() {
                assert_row(row, (old, &input), (new, &output), &expected);
            }
        }
    }

    /// 足した行の値（2 列・終わり方は LF）。
    fn added_values(value: Option<&str>) -> Vec<Vec<u8>> {
        let first = value.map_or_else(Vec::new, |value| {
            value.replace("\r\n", "\n").replace('\r', "\n").into_bytes()
        });
        vec![first, Vec::new()]
    }

    /// 足した行 `row` の 1 列目に、半分の割合で値を書く。
    fn random_added_value(
        rng: &mut Xorshift,
        row: RowId,
        edits: &mut CellEdits,
    ) -> Option<&'static str> {
        let value = (rng.below(2) == 0).then(|| rng.pick(&VALUES))?;
        edits.set(row, ColumnId::Source(0), text(value));
        Some(value)
    }

    /// 無作為に行を足し消しした並びと、素朴な列。足した行の 1 列目には値を書くことがある。
    fn random_order<'v>(
        rng: &mut Xorshift,
        records: usize,
        edits: &mut CellEdits,
    ) -> (RowOrder, Vec<(RowId, Option<&'v str>)>) {
        let mut order = RowOrder::whole();
        let mut model: Vec<(RowId, Option<&str>)> = (0..records)
            .map(|n| (RowId::Source(u64::try_from(n).unwrap()), None))
            .collect();
        for _ in 0..rng.below(5) {
            let at = rng.below(model.len() + 1);
            let position = u64::try_from(at).unwrap();
            if rng.below(2) == 0 {
                let rows = order.insert(position, u64::try_from(1 + rng.below(2)).unwrap());
                let added: Vec<(RowId, Option<&str>)> = rows
                    .into_iter()
                    .map(|row| (row, random_added_value(rng, row, edits)))
                    .collect();
                model.splice(at..at, added);
            } else {
                let count = rng.below(model.len() - at + 1);
                let _gone = order.remove(position, u64::try_from(count).unwrap());
                model.drain(at..at + count);
            }
        }
        (order, model)
    }

    /// 並びの 1 行 `row` が、原本の行なら値とバイト列のまま、足した行なら書いた値で書かれた。
    /// `\r` の直後に来た空の行だけは `""` と書き直す（行がつながって消えないように）。
    fn assert_kept_row(
        (row, value): (RowId, Option<&str>),
        (before, input): (&[Record], &[u8]),
        (new, output): (&Record, &[u8]),
    ) {
        let RowId::Source(n) = row else {
            assert_eq!(values(output, new), added_values(value), "{output:?}");
            return;
        };
        let old = &before[usize::try_from(n).unwrap()];
        assert_eq!(
            values(output, new),
            values(input, old),
            "{input:?} -> {output:?}"
        );
        let kept = new.raw().slice(output);
        if kept != Some(b"\"\"".as_slice()) || !old.raw().is_empty() {
            assert_eq!(old.raw().slice(input), kept, "{output:?}");
        }
    }

    #[test]
    fn random_row_insertions_and_removals_keep_the_other_rows_byte_for_byte() {
        let mut rng = Xorshift(0x5EED_0027_0000_0001);
        let lf = AddedRowShape::new(2, LineEnding::Lf);
        for _ in 0..2_000_u32 {
            let input = random_table(&mut rng);
            let before: Vec<Record> = Records::new(&input, Dialect::rfc4180()).collect();
            let mut edits = CellEdits::empty();
            let (order, model) = random_order(&mut rng, before.len(), &mut edits);
            let output = saved_with(&input, (&order, &edits, lf));
            let after: Vec<Record> = Records::new(&output, Dialect::rfc4180()).collect();
            assert_eq!(
                after.len(),
                model.len(),
                "{input:?} {order:?} -> {output:?}"
            );
            for (&(row, value), new) in model.iter().zip(&after) {
                assert_kept_row((row, value), (&before, &input), (new, &output));
            }
        }
    }

    /// 列を足し消しした後の 1 行の値（`restructured_row` の決め方）：表の列の順に、原本のセル・書いた値・足した列の空の
    /// セル。原本の行より後ろの何も無い原本の列は書かず、何も残らなければ空のセル 1 つ。
    fn restructured_values(
        old: &[Vec<u8>],
        columns: &[ColumnId],
        written: &BTreeMap<ColumnId, &str>,
    ) -> Vec<Vec<u8>> {
        let present = |column: &ColumnId| match column {
            ColumnId::Source(source) => *source < old.len() || written.contains_key(column),
            ColumnId::Added(_) => true,
        };
        let last = columns.iter().rposition(present);
        let mut row: Vec<Vec<u8>> = columns
            .iter()
            .take(last.map_or(0, |last| last + 1))
            .map(|column| match (written.get(column), column) {
                (Some(value), _) => value.replace("\r\n", "\n").replace('\r', "\n").into_bytes(),
                (None, ColumnId::Source(source)) => old.get(*source).cloned().unwrap_or_default(),
                (None, ColumnId::Added(_)) => Vec::new(),
            })
            .collect();
        if row.is_empty() {
            row.push(Vec::new());
        }
        row
    }

    /// 無作為に列を足し消しした並びと、表の列の数（開いたときは 4 列）。
    fn random_columns(rng: &mut Xorshift) -> (ColumnOrder, usize) {
        let mut columns = ColumnOrder::whole();
        let mut width = 4_usize;
        for _ in 0..=rng.below(3) {
            let at = rng.below(width + 1);
            let adding = rng.below(2) == 0;
            if adding {
                let _added = columns.insert(at, 1);
                width += 1;
            } else if at < width {
                let _gone = columns.remove(at, 1);
                width -= 1;
            }
        }
        (columns, width)
    }

    /// 無作為の書き換え（`records` 行の表の、列 `ids` のどれか）と、行と列ごとの書いた値。
    fn random_column_edits(
        rng: &mut Xorshift,
        records: usize,
        ids: &[ColumnId],
    ) -> (CellEdits, BTreeMap<(usize, ColumnId), &'static str>) {
        let mut edits = CellEdits::empty();
        let mut written = BTreeMap::new();
        if records == 0 || ids.is_empty() {
            return (edits, written);
        }
        for _ in 0..rng.below(4) {
            let (row, value) = (rng.below(records), rng.pick(&VALUES));
            let column = ids[rng.below(ids.len())];
            edits.set(
                RowId::Source(u64::try_from(row).unwrap()),
                column,
                text(value),
            );
            written.insert((row, column), value);
        }
        (edits, written)
    }

    /// 行 `row` の、組み立て直した後に読める値。
    fn rebuilt_values(
        (row, old, input): (usize, &Record, &[u8]),
        ids: &[ColumnId],
        written: &BTreeMap<(usize, ColumnId), &str>,
    ) -> Vec<Vec<u8>> {
        let mine: BTreeMap<ColumnId, &str> = written
            .iter()
            .filter(|((r, _), _)| *r == row)
            .map(|((_, column), value)| (*column, *value))
            .collect();
        let mut want = restructured_values(&values(input, old), ids, &mine);
        // 書いた値の改行は、その行の終わり方で書く（読み直すと終わり方の改行になる）。
        for (at, column) in ids.iter().enumerate() {
            if let (Some(value), Some(slot)) = (mine.get(column), want.get_mut(at)) {
                *slot = expected_value(value, old);
            }
        }
        want
    }

    /// 残した原本列のうち、書き換えていないセルは引用符を含む生バイトを保つ。
    fn assert_kept_columns(
        (row, old, input): (usize, &Record, &[u8]),
        (new, output): (&Record, &[u8]),
        (ids, restructured): (&[ColumnId], bool),
        written: &BTreeMap<(usize, ColumnId), &str>,
    ) {
        for (at, &id) in ids.iter().enumerate() {
            let ColumnId::Source(column) = id else {
                continue;
            };
            if written.contains_key(&(row, id)) {
                continue;
            }
            let Some(field) = old.fields().get(column) else {
                continue;
            };
            // 構造変更後の空セル1つは、行を消さないため引用する（ADR 0024の決定4）。
            let expected = if restructured && new.fields().len() == 1 && field.raw().is_empty() {
                Some(b"\"\"".as_slice())
            } else {
                field.raw().slice(input)
            };
            assert_eq!(
                expected,
                new.fields()[at].raw().slice(output),
                "retained cell at row {row}, source column {column}: {input:?} -> {output:?}"
            );
        }
    }

    #[test]
    fn random_column_changes_rebuild_rows_with_the_same_values() {
        let mut rng = Xorshift(0x5EED_0027_C011_0001);
        for _ in 0..1_000_u32 {
            let input = random_table(&mut rng);
            let before: Vec<Record> = Records::new(&input, Dialect::rfc4180()).collect();
            let (columns, width) = random_columns(&mut rng);
            let ids = columns.columns(width);
            let (edits, written) = random_column_edits(&mut rng, before.len(), &ids);
            let shape = AddedRowShape::new(width, LineEnding::Lf);
            let order = RowOrder::whole();
            let plan = plan_with_columns(&input, (&order, &columns), (&edits, shape)).unwrap();
            let output = apply(&input, &plan);
            let after: Vec<Record> = Records::new(&output, Dialect::rfc4180()).collect();
            assert_eq!(after.len(), before.len(), "{input:?} -> {output:?}");
            for (row, (old, new)) in before.iter().zip(&after).enumerate() {
                let want = rebuilt_values((row, old, &input), &ids, &written);
                assert_eq!(
                    values(&output, new),
                    want,
                    "{input:?} {ids:?} -> {output:?}"
                );
                assert_kept_columns(
                    (row, old, &input),
                    (new, &output),
                    (&ids, !columns.is_whole()),
                    &written,
                );
            }
        }
    }

    /// 書けなくなった書き先には、計画を作るのを途中でやめる（GitHub Issue #130）。
    #[test]
    fn a_stopped_sink_stops_the_plan() {
        struct Broken;
        impl PlanSink for Broken {
            fn copy(&mut self, _: u64, _: u64) {
                panic!("stopped before output");
            }
            fn text(&mut self, _: &str) {
                panic!("stopped before output");
            }
            fn stopped(&self) -> bool {
                true
            }
        }
        let input = b"a,b\nc,d\n";
        let order = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        let _added = columns.insert(0, 1);
        let edits = CellEdits::empty();
        let changes = TableChanges::new(
            (&order, &columns),
            &edits,
            AddedRowShape::new(3, LineEnding::Lf),
        );
        let mut lookup = InMemory { input, lookups: 0 };
        let stopped = write_plan(
            changes,
            &mut lookup,
            (u64::try_from(input.len()).unwrap(), Dialect::rfc4180()),
            &mut Broken,
        );
        assert_eq!(stopped, Err(SavePlanFailure::Stopped));
        assert_eq!(lookup.lookups, 0);
    }

    /// 区間外の編集まで毎回走査していないことを、中止確認の回数で検査する。
    #[test]
    fn fragmented_source_only_visits_edits_in_each_run() {
        struct Count {
            plan: SavePlan,
            calls: core::cell::Cell<usize>,
        }
        impl PlanSink for Count {
            fn copy(&mut self, offset: u64, length: u64) {
                self.plan.copy(offset, length);
            }
            fn text(&mut self, value: &str) {
                self.plan.text(value);
            }
            fn stopped(&self) -> bool {
                self.calls.set(self.calls.get() + 1);
                false
            }
        }
        let input = b"a\n".repeat(256);
        let mut rows = RowOrder::whole();
        let mut edits = CellEdits::empty();
        for number in (0..256_u64).rev() {
            let even = number % 2 == 0;
            edits.set(
                RowId::Source(number),
                ColumnId::Source(0),
                text(if even { "keep" } else { "gone" }),
            );
            if !even {
                rows.remove(number, 1);
            }
        }
        let mut sink = Count {
            plan: SavePlan::empty(),
            calls: core::cell::Cell::new(0),
        };
        let columns = ColumnOrder::whole();
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(1, LineEnding::Lf),
        );
        write_plan(
            changes,
            &mut InMemory {
                input: &input,
                lookups: 0,
            },
            (widen(input.len()), Dialect::rfc4180()),
            &mut sink,
        )
        .unwrap();
        assert_eq!(apply(&input, &sink.plan), b"keep\n".repeat(128));
        assert!(sink.calls.get() < 128 * 16, "{}", sink.calls.get());
    }

    #[test]
    fn stopping_while_collecting_edits_never_reads_the_source() {
        struct Stop(core::cell::Cell<usize>);
        impl PlanSink for Stop {
            fn copy(&mut self, _: u64, _: u64) {
                panic!("stopped before output");
            }
            fn text(&mut self, _: &str) {
                panic!("stopped before output");
            }
            fn stopped(&self) -> bool {
                self.0.set(self.0.get() + 1);
                self.0.get() == 2
            }
        }
        let mut edits = CellEdits::empty();
        for column in 0..3000 {
            edits.set(RowId::Source(0), ColumnId::Source(column), text("x"));
        }
        let rows = RowOrder::whole();
        let columns = ColumnOrder::whole();
        let changes = TableChanges::new((&rows, &columns), &edits, shape());
        let mut lookup = InMemory {
            input: b"a,b\n",
            lookups: 0,
        };
        let mut sink = Stop(core::cell::Cell::new(0));
        assert_eq!(
            write_plan(changes, &mut lookup, (4, Dialect::rfc4180()), &mut sink),
            Err(SavePlanFailure::Stopped)
        );
        assert_eq!(sink.0.get(), 2);
        assert_eq!(lookup.lookups, 0);
    }

    #[test]
    fn restructured_reversed_rows_find_edits_by_source_identity() {
        let input = b"a,b\nc,d\ne,f\n";
        let mut rows = RowOrder::whole();
        let last = rows.remove(2, 1);
        rows.restore(0, last);
        let middle = rows.remove(2, 1);
        rows.restore(1, middle);
        let mut columns = ColumnOrder::whole();
        columns.insert(0, 1);
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(0), ColumnId::Source(1), text("B"));
        edits.set(RowId::Source(2), ColumnId::Source(1), text("F"));
        let plan = plan_with_columns(
            input,
            (&rows, &columns),
            (&edits, AddedRowShape::new(3, LineEnding::Lf)),
        )
        .unwrap();
        assert_eq!(apply(input, &plan), b",e,F\n,c,d\n,a,B\n");
    }

    /// 書き換えた行でも、触っていないセルの見た目のバイト列を保つ：BOM・最後の行の改行の無さ・末尾の区切り・
    /// 引用符つきの空（`""`）と無しの空・セルの無い所（短い行）・前後の空白（KEEP-03・04・05・07）。列を足して全部の行を
    /// 組み立て直しても同じ（足した列のほかは原本のバイト列。短い行には、足した列までを空のセルで足す・ADR 0027）。
    #[test]
    fn transform_source_preserves_header_bytes_mixed_endings_absence_and_quotes() {
        use nene_ledger_core::{
            column_transform::ColumnTransform, header_rows::HeaderRows, transform::Transform,
        };
        let input = b"\xef\xbb\xbfid,\xff\r\n1,\"a\"\"b\"\n2,ABC\r\n3\r\n\xff,b\n4,no";
        let mut edits = CellEdits::empty();
        let column = ColumnId::Source(1);
        edits.set(RowId::Source(5), column, text("yes,ok"));
        edits.push_transform(ColumnTransform {
            column,
            header: Some(HeaderRows::single(0)),
            rule: Transform::Upper,
        });
        assert_eq!(
            saved(input, &edits),
            b"\xef\xbb\xbfid,\xff\r\n1,\"A\"\"B\"\n2,ABC\r\n3\r\n\xff,B\n4,\"YES,OK\""
        );
        let invalid = b"id,name\n1,\xffa";
        assert_eq!(
            plan_of(invalid, (&RowOrder::whole(), &edits, shape())),
            Err(SavePlanFailure::Unwritable { row: 1, column: 1 })
        );
    }

    #[test]
    fn transform_source_separates_blank_lf_moved_after_cr() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut edits = CellEdits::empty();
        edits.push_transform(ColumnTransform {
            column: ColumnId::Source(0),
            header: None,
            rule: Transform::Upper,
        });
        let mut rows = RowOrder::whole();
        let moved = rows.remove(2, 1);
        rows.restore(1, moved);
        assert_eq!(
            saved_with(b"a\rb\n\n", (&rows, &edits, shape())),
            b"A\r\"\"\nB\n"
        );
    }

    #[test]
    fn visit_written_counts_only_changed_source_and_effective_edits_once() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut edits = CellEdits::empty();
        let mut rows = RowOrder::whole();
        let columns = ColumnOrder::whole();
        let added = rows.insert(1, 1);
        let column = ColumnId::Source(1);
        edits.set(added[0], column, text("new"));
        edits.set(RowId::Source(2), column, text("edit"));
        edits.set(RowId::Source(3), column, CellValue::Absent);
        edits.push_transform(ColumnTransform {
            column,
            header: None,
            rule: Transform::Upper,
        });
        let changes = TableChanges::new((&rows, &columns), &edits, shape());
        let mut lookup = InMemory {
            input: b"1,a\n2,B\n3,c\n4,d\n",
            lookups: 0,
        };
        let mut found = Vec::new();
        visit_written(
            changes,
            (&mut lookup, Dialect::rfc4180()),
            &|| false,
            |row, col, value| found.push((row, col, String::from(value))),
        )
        .unwrap();
        found.sort();
        assert_eq!(
            found,
            [
                (0, 1, "A".into()),
                (1, 1, "NEW".into()),
                (3, 1, "EDIT".into())
            ]
        );
        assert_eq!(
            visit_written(
                changes,
                (&mut lookup, Dialect::rfc4180()),
                &|| true,
                |_, _, _| panic!()
            ),
            Err(SavePlanFailure::Stopped)
        );
    }

    #[test]
    fn transform_source_lone_empty_and_reordered_columns() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut edits = CellEdits::empty();
        edits.push_transform(ColumnTransform {
            column: ColumnId::Source(0),
            header: None,
            rule: Transform::Trim,
        });
        assert_eq!(
            saved(b"   \n\" a \"\r\n\n x ", &edits),
            b"\"\"\n\"a\"\r\n\nx"
        );
        let mut columns = ColumnOrder::whole();
        columns.insert(0, 1);
        let input = b" a ,b\n c ,d";
        let plan =
            plan_with_columns(input, (&RowOrder::whole(), &columns), (&edits, shape())).unwrap();
        assert_eq!(apply(input, &plan), b",a,b\n,c,d");
    }

    #[test]
    fn untouched_cells_keep_bom_quotes_blanks_spaces_and_the_missing_end() {
        let input = b"\xEF\xBB\xBF a ,\"\",,x,\r\nshort\r\n\" q \",last";
        let mut edits = CellEdits::empty();
        edits.set(RowId::Source(0), ColumnId::Source(3), text("Y"));
        assert_eq!(
            saved(input, &edits),
            b"\xEF\xBB\xBF a ,\"\",,Y,\r\nshort\r\n\" q \",last"
        );
        let order = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        let added = columns.insert(2, 1);
        let mut inserted = CellEdits::empty();
        inserted.set(RowId::Source(2), added[0], text("n"));
        let shape = AddedRowShape::new(6, LineEnding::CrLf);
        let plan = plan_with_columns(input, (&order, &columns), (&inserted, shape)).unwrap();
        assert_eq!(
            apply(input, &plan),
            b"\xEF\xBB\xBF a ,\"\",,,x,\r\nshort,,\r\n\" q \",last,n"
        );
    }
    #[test]
    fn restructured_save_stops_before_the_next_buffered_row() {
        #[derive(Default)]
        struct StopOnFirstCopy {
            stopped: bool,
            later_rows: usize,
        }
        impl PlanSink for StopOnFirstCopy {
            fn copy(&mut self, offset: u64, length: u64) {
                self.stopped |= length > 0;
                self.later_rows += usize::from(offset >= 4 && offset.is_multiple_of(4));
            }
            fn text(&mut self, _text: &str) {}
            fn stopped(&self) -> bool {
                self.stopped
            }
        }
        let input = b"a,b\n".repeat(32);
        let mut lookup = InMemory {
            input: &input,
            lookups: 0,
        };
        let rows = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        columns.insert(1, 1);
        let edits = CellEdits::empty();
        let changes = TableChanges::new((&rows, &columns), &edits, shape());
        let mut sink = StopOnFirstCopy::default();
        let source = (widen(input.len()), Dialect::rfc4180());
        assert_eq!(
            write_plan(changes, &mut lookup, source, &mut sink),
            Err(SavePlanFailure::Stopped)
        );
        assert!(sink.stopped);
        assert_eq!(sink.later_rows, 0);
    }

    #[test]
    fn a_stop_during_a_large_edited_cell_reaches_the_planner() {
        struct StopAfter(core::cell::Cell<u32>);
        impl PlanSink for StopAfter {
            fn copy(&mut self, _offset: u64, _length: u64) {}
            fn text(&mut self, text: &str) {
                assert!(text.len() < 16 * 1024);
            }
            fn stopped(&self) -> bool {
                self.0.set(self.0.get() + 1);
                self.0.get() >= 4
            }
        }
        let mut lookup = InMemory {
            input: b"a,b\n",
            lookups: 0,
        };
        let mut edits = CellEdits::empty();
        edits.set(
            RowId::Source(0),
            ColumnId::Source(1),
            CellValue::Text("x".repeat(128 * 1024)),
        );
        let rows = RowOrder::whole();
        let columns = ColumnOrder::whole();
        let changes = TableChanges::new((&rows, &columns), &edits, shape());
        let mut sink = StopAfter(core::cell::Cell::new(0));
        assert_eq!(
            write_plan(changes, &mut lookup, (4, Dialect::rfc4180()), &mut sink),
            Err(SavePlanFailure::Stopped)
        );
    }
}
