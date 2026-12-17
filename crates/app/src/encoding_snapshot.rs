//! 文字コード検査が借りる現在表。差分の写しはページ間で共有し、原本の印は毎回照合する。

use crate::failure_text;
use crate::reader::Reader;
use crate::scan_lookup::ScanLookup;
use nene_ledger_application::added_row_shape::AddedRowShape;
use nene_ledger_application::encoding_issue::EncodingIssue;
use nene_ledger_application::encoding_issue_kind::EncodingIssueKind;
use nene_ledger_application::encoding_page::EncodingPage;
use nene_ledger_application::encoding_page_collector::EncodingPageCollector;
use nene_ledger_application::encoding_page_request::EncodingPageRequest;
use nene_ledger_application::encoding_target::EncodingTarget;
use nene_ledger_application::export_planning::inspect_cells;
use nene_ledger_application::file_stamp::FileStamp;
use nene_ledger_application::table_changes::TableChanges;
use nene_ledger_application::write_kind::WriteKind;
use nene_ledger_core::cell_edits::CellEdits;
#[cfg(test)]
use nene_ledger_core::cell_value::CellValue;
use nene_ledger_core::column_order::ColumnOrder;
use nene_ledger_core::failure_check_word::FailureCheckWord;
use nene_ledger_core::language::Language;
use nene_ledger_core::row_order::RowOrder;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_scan::decoding::decode_into;
use nene_ledger_scan::source::Source;
use nene_ledger_scan::sparse_index::SparseIndex;
use nene_ledger_store::encoding::first_unrepresentable_checked;
use nene_ledger_store::encoding_check_control::EncodingCheckControl;
use nene_ledger_store::encoding_check_failure::EncodingCheckFailure;
use nene_ledger_store::stamping::{stamp_of, stamp_of_metadata};
use std::path::PathBuf;

/// cloneしたSourceも外部上書きを受ける。各走査の前後で印を確かめる。
#[derive(Debug)]
pub(crate) struct EncodingSnapshot {
    source: Source,
    index: SparseIndex,
    format: TextFormat,
    path: Option<PathBuf>,
    opened: Option<FileStamp>,
    rows: RowOrder,
    export_view: Option<nene_ledger_application::export_view::ExportView>,
    columns: ColumnOrder,
    edits: CellEdits,
    shape: AddedRowShape,
    target: EncodingTarget,
    /// 検査を始めたときの表示言語（裏の仕事の失敗の文に使う・ADR 0011）。
    language: Language,
}

impl EncodingSnapshot {
    pub(crate) fn capture(
        reader: &Reader,
        changes: TableChanges<'_>,
        (target, language): (EncodingTarget, Language),
    ) -> Result<Self, EncodingCheckFailure> {
        let snapshot = Self {
            source: reader.source_copy().map_err(|_failure| {
                EncodingCheckFailure::Read(failure_text::check(
                    language,
                    FailureCheckWord::SourceUnreadableReopen,
                    &[],
                ))
            })?,
            index: reader.index_copy(),
            format: reader.format(),
            path: reader.path().map(std::path::Path::to_path_buf),
            opened: reader.opened(),
            rows: changes.order().clone(),
            export_view: changes.export_view().cloned(),
            columns: changes.columns().clone(),
            edits: changes.edits().clone(),
            shape: changes.shape(),
            target,
            language,
        };
        snapshot.check_source()?;
        Ok(snapshot)
    }

    /// 検査を始めたときの表示言語。
    pub(crate) fn language(&self) -> Language {
        self.language
    }

    pub(crate) fn matches(&self, reader: &Reader) -> bool {
        self.format == reader.format()
            && self.path.as_deref() == reader.path()
            && self.opened == reader.opened()
    }

    pub(crate) fn query(
        &self,
        mut query: nene_ledger_application::row_query::RowQuery,
        header: Option<nene_ledger_core::header_rows::HeaderRows>,
        control: &EncodingCheckControl,
    ) -> Result<nene_ledger_application::query_results::QueryResults, EncodingCheckFailure> {
        self.check_source()?;
        let unique = query.unique_columns();
        if !unique.is_empty() {
            self.query_pass(&mut query, header, (control, &unique, true))?;
            self.check_source()?;
            if !query.finish_unique() {
                return Err(EncodingCheckFailure::Read(String::from("⚠ unique")));
            }
        }
        if self.export_view.is_none() {
            query.use_save_order(self.rows.len(self.index.records()));
        }
        let columns = query.required_columns();
        self.query_pass(&mut query, header, (control, &columns, false))?;
        let results = query.finish();
        self.check_source()?;
        Ok(results)
    }

    /// 検査 `query` を書く時点の表に当て、対象外・正常・要確認に分けて数える。書き先 `sinks`（正常・要確認）があれば
    /// 書く（ADR 0053）。一意の規則は、画面の検査と同じ先行の走査で全部の行を見てから判定する。
    pub(crate) fn split(
        &self,
        (mut query, form): (
            nene_ledger_application::row_query::RowQuery,
            &nene_ledger_application::check_split_form::CheckSplitForm,
        ),
        sinks: Option<[&mut dyn nene_ledger_core::plan_sink::PlanSink; 2]>,
        control: &EncodingCheckControl,
    ) -> Result<nene_ledger_application::check_split_counts::CheckSplitCounts, EncodingCheckFailure>
    {
        self.check_source()?;
        let unique = query.unique_columns();
        if !unique.is_empty() {
            self.query_pass(&mut query, form.header(), (control, &unique, true))?;
            self.check_source()?;
            if !query.finish_unique() {
                return Err(EncodingCheckFailure::Read(String::from("⚠ unique")));
            }
        }
        let stopped = || control.stopped();
        let mut lookup = self.lookup(&stopped);
        let encoding = self.format.encoding();
        let counts = nene_ledger_application::check_split::split_rows(
            self.changes(),
            (
                &mut lookup,
                self.format.dialect(),
                |bytes: &[u8], text: &mut String| decode_into(encoding, bytes, text),
            ),
            (&query, form),
            (sinks, &stopped),
        )
        .map_err(|failure| self.split_failure(failure))?;
        self.check_source()?;
        Ok(counts)
    }

    fn split_failure(
        &self,
        failure: nene_ledger_application::check_split_failure::CheckSplitFailure<
            nene_ledger_scan::scan_failure::ScanFailure,
        >,
    ) -> EncodingCheckFailure {
        use nene_ledger_application::check_split_failure::CheckSplitFailure;
        use nene_ledger_core::palette_split_word::PaletteSplitWord;
        match failure {
            CheckSplitFailure::Plan(plan) => inspection_failure(&plan, self.language),
            CheckSplitFailure::Undecodable(row) => {
                EncodingCheckFailure::Read(nene_ledger_core::wording::fill(
                    self.language,
                    nene_ledger_core::word::Word::Palette(
                        nene_ledger_core::palette_word::PaletteWord::Split(
                            PaletteSplitWord::Undecodable,
                        ),
                    ),
                    &[&row.to_string()],
                ))
            }
            CheckSplitFailure::TooManyUnits(label) => {
                EncodingCheckFailure::Read(nene_ledger_core::wording::fill(
                    self.language,
                    nene_ledger_core::word::Word::Palette(
                        nene_ledger_core::palette_word::PaletteWord::Sum(
                            nene_ledger_core::palette_sum_word::PaletteSumWord::TooManyUnits,
                        ),
                    ),
                    &[&label],
                ))
            }
            CheckSplitFailure::Unevaluable => EncodingCheckFailure::Read(failure_text::check(
                self.language,
                FailureCheckWord::ValuesFailed,
                &[],
            )),
        }
    }

    /// 開いている原本の元のバイト列の大きさと SHA-256（実行の記録・ADR 0054 の決定 5）。書き出しと同じ読み口から
    /// 塊ごとに読み、塊ごとに中止 `stopped` を確かめる。前後で原本の印を確かめる。未保存の編集は入らない。
    pub(crate) fn source_digest(
        &self,
        stopped: &dyn Fn() -> bool,
    ) -> Result<(u64, String), EncodingCheckFailure> {
        use nene_ledger_scan::block_size::BlockSize;
        self.check_source()?;
        let size = self.source.len();
        let mut digest = nene_ledger_core::sha256::Sha256::empty();
        let mut offset = 0_u64;
        while offset < size {
            if stopped() {
                return Err(EncodingCheckFailure::Cancelled);
            }
            let rest = usize::try_from(size.saturating_sub(offset)).unwrap_or(usize::MAX);
            let wanted =
                BlockSize::new(rest.min(BlockSize::MEBIBYTE.get())).unwrap_or(BlockSize::MEBIBYTE);
            let block = self
                .source
                .read_block(offset, wanted)
                .map_err(|_failure| self.unreadable())?;
            if block.is_empty() {
                return Err(EncodingCheckFailure::ChangedOutside);
            }
            digest.feed(&block);
            offset = offset.saturating_add(u64::try_from(block.len()).unwrap_or(u64::MAX));
        }
        self.check_source()?;
        Ok((size, digest.finish()))
    }

    /// 原本を読めなかった（開き直しを勧める文）。
    fn unreadable(&self) -> EncodingCheckFailure {
        EncodingCheckFailure::Read(failure_text::check(
            self.language,
            FailureCheckWord::SourceUnreadableReopen,
            &[],
        ))
    }

    /// 原本の大きさ（バイト・書き出しの空きの見積もり）。
    pub(crate) fn source_size(&self) -> u64 {
        self.source.len()
    }

    /// 原本の文字コード。
    pub(crate) fn encoding(&self) -> nene_ledger_core::text_encoding::TextEncoding {
        self.format.encoding()
    }

    /// 走査が渡す `line` 番目の行の、保存順の位置。絞り込みや並べ替えの表示を走査しているときは、表示の順で渡されるので戻す。
    fn saved_position(&self, line: u64) -> Option<u64> {
        self.export_view
            .as_ref()
            .map_or(Some(line), |view| view.original(line))
    }

    fn query_pass(
        &self,
        query: &mut nene_ledger_application::row_query::RowQuery,
        header: Option<nene_ledger_core::header_rows::HeaderRows>,
        (control, columns, first_pass): (&EncodingCheckControl, &[usize], bool),
    ) -> Result<(), EncodingCheckFailure> {
        use nene_ledger_application::export_planning::visit_rows;

        let stopped = || control.stopped();
        let mut lookup = self.lookup(&stopped);
        let decode = |bytes: &[u8]| {
            let mut text = String::new();
            decode_into(self.format.encoding(), bytes, &mut text);
            text
        };

        let mut full = false;
        let outcome = visit_rows(
            self.changes(),
            (&mut lookup, self.format.dialect(), decode),
            columns,
            |line, cells| {
                if control.stopped() {
                    return false;
                }
                let Some(position) = self.saved_position(line) else {
                    return false;
                };
                control.examined();
                if header.is_some_and(|h| h.contains(position)) {
                    return true;
                }
                let ok = if first_pass {
                    query.observe_unique(cells)
                } else {
                    query.push(position, cells)
                };
                if !ok {
                    full = true;
                    return false;
                }
                !query.values_limited()
            },
        );
        if full {
            return Err(EncodingCheckFailure::Read(String::from("⚠ 128 MiB")));
        }
        // 上限に到達した一覧はすでに破棄した。利用者の取消と読み取り失敗はそのまま返す。
        if !(query.values_limited()
            && !control.stopped()
            && matches!(
                &outcome,
                Err(nene_ledger_application::save_plan_failure::SavePlanFailure::Stopped)
            ))
        {
            outcome.map_err(|failure| inspection_failure(&failure, self.language))?;
        }
        Ok(())
    }

    /// 列 `columns`（昇順）だけを読んで、見出しを除く行を表示の順に `visit` へ渡す（グループ集計・ADR 0055 の決定 2）。
    /// `visit` が `false` を返せばそこでやめる（呼ぶ側が理由を持つ）。やめたとき・読めないときは失敗を返す。
    pub(crate) fn visit(
        &self,
        (columns, header): (&[usize], Option<nene_ledger_core::header_rows::HeaderRows>),
        control: &EncodingCheckControl,
        mut visit: impl FnMut(&[Option<String>]) -> bool,
    ) -> Result<(), EncodingCheckFailure> {
        use nene_ledger_application::export_planning::visit_rows;
        self.check_source()?;
        let stopped = || control.stopped();
        let mut lookup = self.lookup(&stopped);
        let decode = |bytes: &[u8]| {
            let mut text = String::new();
            decode_into(self.format.encoding(), bytes, &mut text);
            text
        };
        let mut refused = false;
        let outcome = visit_rows(
            self.changes(),
            (&mut lookup, self.format.dialect(), decode),
            columns,
            |line, cells| {
                if control.stopped() {
                    return false;
                }
                let Some(position) = self.saved_position(line) else {
                    return false;
                };
                control.examined();
                if header.is_some_and(|h| h.contains(position)) {
                    return true;
                }
                refused = !visit(cells);
                !refused
            },
        );
        if control.stopped() {
            return Err(EncodingCheckFailure::Cancelled);
        }
        if !refused {
            outcome.map_err(|failure| inspection_failure(&failure, self.language))?;
        }
        self.check_source()
    }

    pub(crate) fn inspect(
        &self,
        request: EncodingPageRequest,
        control: &EncodingCheckControl,
    ) -> Result<EncodingPage, EncodingCheckFailure> {
        self.check_source()?;
        let mut collector = EncodingPageCollector::new(request);
        match self.target.kind() {
            WriteKind::Save => self.inspect_edits(&mut collector, control)?,
            WriteKind::Export => self.inspect_table(&mut collector, control)?,
        }
        self.check_source()?;
        if control.stopped() {
            return Err(EncodingCheckFailure::Cancelled);
        }
        Ok(collector.finish().with_candidates(|issue| {
            crate::encoding_candidates::candidate(issue, self.target.encoding())
        }))
    }

    pub(crate) fn check_source(&self) -> Result<(), EncodingCheckFailure> {
        let actual = self
            .source
            .metadata()
            .map_err(|_failure| EncodingCheckFailure::ChangedOutside)?
            .map(|metadata| stamp_of_metadata(&metadata));
        match (&self.path, self.opened) {
            (None, None) if actual.is_none() => Ok(()),
            (Some(path), Some(expected))
                if expected.modified().is_some()
                    && actual == Some(expected)
                    && stamp_of(path).ok() == Some(expected) =>
            {
                Ok(())
            }
            (None | Some(_), None | Some(_)) => Err(EncodingCheckFailure::ChangedOutside),
        }
    }

    fn lookup<'a>(&'a self, stopped: &'a dyn Fn() -> bool) -> ScanLookup<'a> {
        ScanLookup::stoppable(&self.source, (&self.index, self.format), stopped)
            .for_order(&self.rows, self.export_view.is_some())
    }

    fn changes(&self) -> TableChanges<'_> {
        TableChanges::new((&self.rows, &self.columns), &self.edits, self.shape)
            .with_export_view(self.export_view.as_ref())
    }

    pub(crate) fn match_rows(
        &self,
        (right, header): (bool, Option<nene_ledger_core::header_rows::HeaderRows>),
        (requested, builder): (
            &[usize],
            &mut nene_ledger_application::match_builder::MatchBuilder,
        ),
        control: &EncodingCheckControl,
    ) -> Result<usize, EncodingCheckFailure> {
        use nene_ledger_application::{export_planning::visit_rows, match_failure::MatchFailure};
        self.check_source()?;
        let stopped = || control.stopped();
        let mut lookup = self.lookup(&stopped);
        let mut columns = requested.to_vec();
        columns.sort_unstable();
        let decode = |bytes: &[u8]| {
            let mut text = String::new();
            decode_into(self.format.encoding(), bytes, &mut text);
            text
        };
        let mut failed = None;
        let result = visit_rows(
            self.changes(),
            (&mut lookup, self.format.dialect(), decode),
            &columns,
            |line, cells| {
                if stopped() {
                    return false;
                }
                if header.is_some_and(|h| h.contains(line)) {
                    return true;
                }
                let Some(row) = self.rows.row_at(line) else {
                    failed = Some(MatchFailure::Invalid);
                    return false;
                };
                let fields = requested
                    .iter()
                    .map(|&i| cells.get(i).cloned().flatten())
                    .collect::<Vec<_>>();
                failed = builder.push(right, (line, row), &fields).err();
                control.examined();
                failed.is_none()
            },
        );
        if let Some(error) = failed {
            return Err(crate::table_match::failure(self.language, error));
        }
        result.map_err(|error| inspection_failure(&error, self.language))?;
        self.check_source()?;
        let count = self
            .rows
            .len(self.index.records())
            .saturating_sub(header.map_or(0, nene_ledger_core::header_rows::HeaderRows::count));
        usize::try_from(count)
            .map_err(|_error| crate::table_match::failure(self.language, MatchFailure::Limit))
    }

    pub(crate) fn save_summary(
        &self,
        visible: Option<&nene_ledger_application::export_view::ExportView>,
        control: &EncodingCheckControl,
    ) -> Result<Vec<String>, EncodingCheckFailure> {
        use nene_ledger_application::{
            format_summary::FormatSummary, save_cell_counts::SaveCellCounts, save_rows::SaveRows,
        };
        self.check_source()?;
        let stopped = || control.stopped();
        let changes = self.changes();
        let rows = SaveRows::summarize(changes, Some(self.index.records()), &stopped)
            .continue_value()
            .ok_or(EncodingCheckFailure::Cancelled)?;
        let visible = match visible {
            Some(view) => Some(
                view.visibility(self.rows.len(self.index.records()), &stopped)
                    .continue_value()
                    .ok_or(EncodingCheckFailure::Cancelled)?,
            ),
            None => None,
        };
        let cells = SaveCellCounts::summarize(
            changes,
            (&mut self.lookup(&stopped), self.format.dialect()),
            &stopped,
            |number| {
                visible.as_ref().is_none_or(|view| {
                    self.rows
                        .position_of(nene_ledger_core::row_id::RowId::Source(number))
                        .is_some_and(view)
                })
            },
        )
        .map_err(|failure| inspection_failure(&failure, self.language))?;
        self.check_source()?;
        let format = FormatSummary::new(self.format, self.index.line_endings());
        Ok(nene_ledger_application::save_summary::lines(
            self.language,
            changes,
            format,
            (rows, cells),
        ))
    }

    fn inspect_edits(
        &self,
        collector: &mut EncodingPageCollector,
        control: &EncodingCheckControl,
    ) -> Result<(), EncodingCheckFailure> {
        let stopped = || control.stopped();
        let mut lookup = self.lookup(&stopped);
        nene_ledger_application::save_planning::visit_written(
            self.changes(),
            (&mut lookup, self.format.dialect()),
            &stopped,
            |row, column, text| {
                control.examined();
                let kind = self
                    .unwritable(text, control)
                    .map(EncodingIssueKind::Unrepresentable)
                    .or_else(|| {
                        self.roundtrip(text, control)
                            .map(EncodingIssueKind::Roundtrip)
                    });
                if let Some(kind) = kind {
                    collector.add(EncodingIssue::new((row, column), kind));
                }
            },
        )
        .map_err(|failure| inspection_failure(&failure, self.language))
    }

    fn inspect_table(
        &self,
        collector: &mut EncodingPageCollector,
        control: &EncodingCheckControl,
    ) -> Result<(), EncodingCheckFailure> {
        let stopped = || control.stopped();
        let mut lookup = self.lookup(&stopped);
        let decode = |bytes: &[u8]| {
            let mut text = String::new();
            decode_into(self.format.encoding(), bytes, &mut text);
            text
        };
        inspect_cells(
            self.changes(),
            (&mut lookup, self.format.dialect(), decode),
            (
                |text: &str| {
                    control.examined();
                    self.unwritable(text, control)
                },
                |text: &str| self.roundtrip(text, control),
                || control.stopped(),
            ),
            |issue| collector.add(issue),
        )
        .map_err(|failure| inspection_failure(&failure, self.language))?;
        Ok(())
    }

    fn unwritable(&self, text: &str, control: &EncodingCheckControl) -> Option<char> {
        // 中止はinspect末尾とjobの停止確認で結果全体を破棄する。
        first_unrepresentable_checked(text, self.target.encoding(), || control.stopped())
            .continue_value()
            .flatten()
    }

    fn roundtrip(&self, text: &str, control: &EncodingCheckControl) -> Option<char> {
        nene_ledger_core::shift_jis_roundtrip::first_risk_in_checked(
            text,
            self.target.encoding(),
            || control.stopped(),
        )
        .continue_value()
        .flatten()
    }
}

fn inspection_failure(
    failure: &nene_ledger_application::save_plan_failure::SavePlanFailure<
        nene_ledger_scan::scan_failure::ScanFailure,
    >,
    language: Language,
) -> EncodingCheckFailure {
    use nene_ledger_application::save_plan_failure::SavePlanFailure;
    let message = match failure {
        SavePlanFailure::Stopped => return EncodingCheckFailure::Cancelled,
        SavePlanFailure::TooLong(row) => failure_text::check(
            language,
            FailureCheckWord::RowTooLong,
            &[&row.saturating_add(1).to_string()],
        ),
        SavePlanFailure::Lookup(_) | SavePlanFailure::Missing(_) => {
            failure_text::check(language, FailureCheckWord::SourceUnreadableReload, &[])
        }
        SavePlanFailure::Unwritable { .. }
        | SavePlanFailure::Unordered { .. }
        | SavePlanFailure::UnwritableAdded { .. }
        | SavePlanFailure::Unsupported => {
            failure_text::check(language, FailureCheckWord::ValuesFailed, &[])
        }
    };
    EncodingCheckFailure::Read(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_application::wakeup::Wakeup;
    use nene_ledger_core::column_id::ColumnId;
    use nene_ledger_core::dialect::Dialect;
    use nene_ledger_core::line_ending::LineEnding;
    use nene_ledger_core::row_id::RowId;
    use nene_ledger_core::text_encoding::TextEncoding;
    use nene_ledger_store::encoding_check_job::EncodingCheckJob;
    use std::sync::Arc;

    struct Quiet;
    impl Wakeup for Quiet {
        fn wake(&self) {}
    }

    fn run(snapshot: EncodingSnapshot) -> Result<EncodingPage, EncodingCheckFailure> {
        EncodingCheckJob::spawn(
            move |control| snapshot.inspect(EncodingPageRequest::First, control),
            Arc::new(Quiet),
        )?
        .wait()
    }

    fn changed_snapshot(kind: WriteKind) -> EncodingSnapshot {
        let source = Source::from_bytes(b"id,name,unused\n1,\x81\x60,x\n2,clean,y\n3,removed,z\n");
        let format = TextFormat::new(TextEncoding::ShiftJis, Dialect::rfc4180());
        let reader = Reader::new((source, None, None), format, Arc::new(Quiet));
        let mut rows = RowOrder::whole();
        let mut columns = ColumnOrder::whole();
        let mut edits = CellEdits::empty();
        for (row, column) in [(2, 1), (3, 1), (2, 2)] {
            edits.set(
                RowId::Source(row),
                ColumnId::Source(column),
                CellValue::Text(String::from("prefix😀")),
            );
        }
        rows.remove(3, 1);
        columns.remove(2, 1);
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(3, LineEnding::Lf),
        );
        EncodingSnapshot::capture(
            &reader,
            changes,
            (
                EncodingTarget::new(kind, TextEncoding::ShiftJis),
                Language::Japanese,
            ),
        )
        .unwrap()
    }

    fn jis_problem(kind: WriteKind, value: char) -> EncodingPage {
        let mut snapshot = changed_snapshot(kind);
        let encoding = TextEncoding::JisShift;
        snapshot.format = TextFormat::new(encoding, Dialect::rfc4180());
        snapshot.target = EncodingTarget::new(kind, encoding);
        snapshot.edits.set(
            RowId::Source(2),
            ColumnId::Source(1),
            CellValue::Text(format!("表{value}")),
        );
        run(snapshot).unwrap()
    }

    #[test]
    fn jis_shift_suggestions_are_stable_for_save_and_export() {
        use nene_ledger_store::encoding::encoded;
        let jis = TextEncoding::JisShift;
        for (original, partner, trail) in [
            ('～', '〜', 0x60_u8),
            ('∥', '‖', 0x61),
            ('－', '−', 0x7c),
            ('￠', '¢', 0x91),
            ('￡', '£', 0x92),
            ('￢', '¬', 0xca),
        ] {
            assert_eq!(encoded(&original.to_string(), jis), None);
            let bytes = encoded(&partner.to_string(), jis).unwrap();
            assert_eq!(bytes, [0x81, trail]);
            assert_eq!(
                nene_ledger_scan::decoding::decode(jis, &bytes).text(),
                partner.to_string()
            );
            check_jis_partner(original, partner);
        }
    }

    fn check_jis_partner(original: char, partner: char) {
        use nene_ledger_application::encoding_candidate::EncodingCandidate;
        for kind in [WriteKind::Save, WriteKind::Export] {
            let page = jis_problem(kind, original);
            assert_eq!(
                (page.findings().count(), page.findings().roundtrip_count()),
                (1, 0)
            );
            assert_eq!(page.issues()[0].position(), (2, 1));
            assert_eq!(
                page.issues()[0].kind(),
                EncodingIssueKind::Unrepresentable(original)
            );
            assert_eq!(
                page.issues()[0].candidate(),
                Some(EncodingCandidate::Mapping(partner))
            );
            assert!(jis_problem(kind, partner).issues().is_empty());
        }
    }

    #[test]
    fn jis_shift_inspection_does_not_guess_or_warn_for_stable_symbols() {
        for kind in [WriteKind::Save, WriteKind::Export] {
            for original in ['髙', '①', '😀', '~', '＼'] {
                let page = jis_problem(kind, original);
                assert_eq!(page.issues()[0].candidate(), None);
                assert_eq!(
                    page.issues()[0].kind(),
                    EncodingIssueKind::Unrepresentable(original)
                );
            }
            for stable in ['¥', '\\', '‾'] {
                assert!(jis_problem(kind, stable).issues().is_empty());
            }
        }
    }

    #[test]
    fn euc_jp_encoding_inspection_matches_the_encoder_and_current_table() {
        for kind in [WriteKind::Save, WriteKind::Export] {
            let mut snapshot = changed_snapshot(kind);
            snapshot.target = EncodingTarget::new(kind, TextEncoding::EucJp);
            snapshot.edits.set(
                RowId::Source(2),
                ColumnId::Source(1),
                CellValue::Text(String::from("¥‾−")),
            );
            let page = run(snapshot).unwrap();
            assert_eq!(
                (page.findings().count(), page.findings().roundtrip_count()),
                (0, 1)
            );
            assert_eq!(page.issues()[0].position(), (2, 1));
            assert_eq!(
                page.issues()[0].candidate(),
                Some(
                    nene_ledger_application::encoding_candidate::EncodingCandidate::Readback('\\')
                )
            );
        }
        for character in "¥‾−\\~－～∥￠￡￢".chars() {
            let text = character.to_string();
            let bytes = nene_ledger_store::encoding::encoded(&text, TextEncoding::EucJp).unwrap();
            let readback = nene_ledger_scan::decoding::decode(TextEncoding::EucJp, &bytes);
            let risk = nene_ledger_core::shift_jis_roundtrip::first_risk_in_checked(
                &text,
                TextEncoding::EucJp,
                || false,
            )
            .continue_value()
            .unwrap();
            assert_eq!(risk.is_some(), readback.text() != text);
        }
    }

    #[test]
    fn encoding_inspection_checks_transformed_values_only_when_written() {
        use nene_ledger_core::{column_transform::ColumnTransform, transform::Transform};
        let mut snapshot = changed_snapshot(WriteKind::Save);
        let column = ColumnId::Source(1);
        snapshot.edits.push_transform(ColumnTransform {
            column,
            header: None,
            rule: Transform::Upper,
        });
        snapshot
            .edits
            .set(RowId::Source(2), column, CellValue::Text("ß".into()));
        let page = run(snapshot).unwrap();
        assert_eq!(page.findings().count(), 0);
        assert_eq!(page.findings().roundtrip_count(), 0);
    }

    #[test]
    fn encoding_inspection_distinguishes_current_edits_from_the_whole_table() {
        let saved = run(changed_snapshot(WriteKind::Save)).unwrap();
        assert_eq!(saved.findings().count(), 1);
        assert_eq!(saved.findings().roundtrip_count(), 0);
        assert_eq!(saved.issues()[0].position(), (2, 1));
        let exported = run(changed_snapshot(WriteKind::Export)).unwrap();
        assert_eq!(exported.findings().count(), 1);
        assert_eq!(exported.findings().roundtrip_count(), 1);
        assert_eq!(exported.issues()[0].position(), (1, 1));
        assert_eq!(exported.issues()[1].position(), (2, 1));
    }

    #[test]
    fn encoding_inspection_maps_moved_and_added_rows_and_columns_to_current_positions() {
        for kind in [WriteKind::Save, WriteKind::Export] {
            let mut snapshot = changed_snapshot(kind);
            let moved_rows = snapshot.rows.remove(2, 1);
            snapshot.rows.restore(0, moved_rows);
            let moved_columns = snapshot.columns.remove(1, 1);
            snapshot.columns.restore(0, moved_columns);
            let added_row = snapshot.rows.insert(1, 1)[0];
            let added_column = snapshot.columns.insert(1, 1)[0];
            snapshot
                .edits
                .set(added_row, added_column, CellValue::Text(String::from("😀")));
            let page = run(snapshot).unwrap();
            let positions: Vec<_> = page.issues().iter().map(|issue| issue.position()).collect();
            let expected = match kind {
                WriteKind::Save => vec![(0, 0), (1, 1)],
                WriteKind::Export => vec![(0, 0), (1, 1), (3, 0)],
            };
            assert_eq!(positions, expected);
        }
    }

    #[test]
    fn encoding_inspection_reports_an_unread_long_row_instead_of_a_complete_page() {
        let mut snapshot = changed_snapshot(WriteKind::Export);
        snapshot.source = Source::from_bytes(&vec![b'x'; 2 * 1024 * 1024]);
        snapshot.rows = RowOrder::whole();
        snapshot.columns = ColumnOrder::whole();
        snapshot.edits = CellEdits::empty();
        assert_eq!(
            run(snapshot),
            Err(EncodingCheckFailure::Read(failure_text::check(
                Language::Japanese,
                FailureCheckWord::RowTooLong,
                &["1"],
            )))
        );
    }

    #[test]
    fn encoding_inspection_rejects_a_changed_source_before_using_a_page() {
        let folder =
            std::env::temp_dir().join(format!("nene-ledger-inspection-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("changed.csv");
        std::fs::write(&path, b"id,name\n1,safe\n").unwrap();
        let source = Source::open(&path).unwrap();
        let stamp = stamp_of(&path).unwrap();
        let reader = Reader::new(
            (source, Some(path.clone()), Some(stamp)),
            TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180()),
            Arc::new(Quiet),
        );
        let rows = RowOrder::whole();
        let columns = ColumnOrder::whole();
        let edits = CellEdits::empty();
        let changes = TableChanges::new(
            (&rows, &columns),
            &edits,
            AddedRowShape::new(2, LineEnding::Lf),
        );
        let snapshot = EncodingSnapshot::capture(
            &reader,
            changes,
            (
                EncodingTarget::new(WriteKind::Export, TextEncoding::ShiftJis),
                Language::Japanese,
            ),
        )
        .unwrap();
        std::fs::write(&path, b"outside,change,has,more,bytes\n").unwrap();
        assert_eq!(run(snapshot), Err(EncodingCheckFailure::ChangedOutside));
        drop(reader);
        std::fs::remove_file(path).unwrap();
    }
}
