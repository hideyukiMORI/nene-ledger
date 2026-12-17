//! 検査の結果を、正常な行と要確認の行の 2 つの書き先へ分けて書く（ADR 0053）。
//!
//! 行の判定は画面の検査と同じ規則（[`RowQuery::verdict`]）で、書く時点の表に 1 回の走査で当てる。
//! 正常な行は書き出し（[`crate::export_planning::write_export`]）と同じ 1 行の書き方で、元の表の方言・保存の順のまま書く。
//! 要確認の行は先頭に理由の 4 列を付け、キーで比べた例外の出力（ADR 0051・[`crate::match_csv`]）と同じ RFC 4180・CRLF で書く。

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cell::Cell;

use nene_ledger_core::cell_fault::CellFault;
use nene_ledger_core::cell_writing::CellWriteFailure;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::line_ending::LineEnding;
use nene_ledger_core::plan_sink::PlanSink;
use nene_ledger_core::quote_policy::QuotePolicy;
use nene_ledger_core::row_export::exported_row_checked;
use nene_ledger_core::row_id::RowId;
use nene_ledger_core::row_order::RowOrder;

use crate::check_split_counts::CheckSplitCounts;
use crate::check_split_failure::CheckSplitFailure;
use crate::check_split_form::CheckSplitForm;
use crate::check_verdict::CheckVerdict;
use crate::column_check::ColumnCheck;
use crate::export_planning::{RowTraits, each_optional_row, written_row};
use crate::record_lookup::{CHUNK_RECORDS, RecordLookup};
use crate::row_query::RowQuery;
use crate::save_plan_failure::SavePlanFailure;
use crate::table_changes::TableChanges;

/// パレットで打つ命令（操作の一覧から選んでも、この命令になる）。
pub const COMMAND: &str = ":check-split";

/// 要確認の行のファイルの、元の表の列の前に置く列。
const PREFIX: [&str; 4] = ["source_row", "table_row", "violations", "reasons"];

/// 1 行の理由の間の区切り。
const REASON_SEPARATOR: &str = "; ";

/// 書き分けの途中の状態。書き先が無ければ数えるだけ（確認の画面）。
struct Splitting<'s, 'k> {
    query: &'s RowQuery,
    form: &'s CheckSplitForm,
    order: &'s RowOrder,
    /// 正常・要確認の書き先。
    sinks: Option<[&'k mut dyn PlanSink; 2]>,
    stopped: &'s dyn Fn() -> bool,
    /// 復号で読めないバイトに当たったか（行を渡す前に復号した値の印）。
    malformed: &'s Cell<bool>,
    counts: CheckSplitCounts,
    /// 正常な行のファイルに書いた行の数（見出しを含む）。
    written: u64,
    /// 正常な行のファイルの最後の行に終わり方を付けるか。
    terminate_last: bool,
    /// 読めないバイトのあった表の行（1 始まり）。
    undecodable: Option<u64>,
    /// 規則で判定できない行があった。
    unevaluable: bool,
    /// 単位の種類が上限を超えた集計の列の名前。
    too_many_units: Option<String>,
}

/// 原本に差分 `changes` を重ねた表の全部の行を、検査 `query` で対象外・正常・要確認に分け、`sinks`（正常・要確認）へ書く。
///
/// `decode` は原本のセルのバイト列を復号して足し、読めないバイトがあれば `true` を返す。そうした行や長すぎて全体を読めない
/// 行があれば、推し量って正常に数えず、そこでやめる。書き先が無ければ数えるだけ。見出しは正常な行のファイルだけに書き、
/// 数えない。どちらかの区分が 0 行でも、見出しの行は書く。
///
/// # Errors
///
/// [`CheckSplitFailure`] のとおり。
pub fn split_rows<L, D>(
    changes: TableChanges<'_>,
    (lookup, source, decode): (&mut L, Dialect, D),
    (query, form): (&RowQuery, &CheckSplitForm),
    (sinks, stopped): (Option<[&mut dyn PlanSink; 2]>, &dyn Fn() -> bool),
) -> Result<CheckSplitCounts, CheckSplitFailure<L::Failure>>
where
    L: RecordLookup,
    D: Fn(&[u8], &mut String) -> bool,
{
    let malformed = Cell::new(false);
    let decoding = |bytes: &[u8]| {
        let mut text = String::new();
        if decode(bytes, &mut text) {
            malformed.set(true);
        }
        text
    };
    let mut state = Splitting {
        query,
        form,
        order: changes.order(),
        sinks,
        stopped,
        malformed: &malformed,
        counts: if form.records() {
            CheckSplitCounts::with_totals(form.totals()).with_faults()
        } else {
            CheckSplitCounts::with_totals(form.totals())
        },
        written: 0,
        terminate_last: false,
        undecodable: None,
        unevaluable: false,
        too_many_units: None,
    };
    state.begin().map_err(CheckSplitFailure::Plan)?;
    let result = each_optional_row(
        (changes, None),
        (lookup, source, decoding, CHUNK_RECORDS),
        (&mut state, Splitting::halted),
        |splitting, position, cells: &mut Vec<Option<String>>, traits| {
            splitting.row(position, cells.as_mut_slice(), traits)
        },
    );
    state.finish(result)
}

impl Splitting<'_, '_> {
    /// やめるか（利用者の中止か、書き先が書けなくなった）。
    fn halted(&self) -> bool {
        (self.stopped)()
            || self
                .sinks
                .as_ref()
                .is_some_and(|sinks| sinks.iter().any(|sink| sink.stopped()))
    }

    /// 正常な行のファイルの BOM と、要確認の行のファイルの BOM と列の名前の行。
    fn begin<F>(&mut self) -> Result<(), SavePlanFailure<F>> {
        let mut names: Vec<String> = PREFIX.map(String::from).to_vec();
        names.extend((0..self.form.width()).map(|column| self.form.label(column)));
        let bom = self.form.bom();
        let Some([ok, review]) = self.sinks.as_mut() else {
            return Ok(());
        };
        if bom {
            ok.text("\u{FEFF}");
        }
        review.text("\u{FEFF}");
        emit(&mut **review, &names, self.stopped)
    }

    /// 表の行 `position` の 1 行。見出しは正常な行のファイルへ、ほかは判定して分ける。
    fn row<F>(
        &mut self,
        position: u64,
        cells: &mut [Option<String>],
        traits: RowTraits,
    ) -> Result<(), SavePlanFailure<F>> {
        if self.malformed.get() {
            self.undecodable = Some(position.saturating_add(1));
            return Err(SavePlanFailure::Stopped);
        }
        if self.form.is_header(position) {
            return self.write_ok(cells, traits);
        }
        let Some(verdict) = self.query.verdict(cells) else {
            self.unevaluable = true;
            return Err(SavePlanFailure::Stopped);
        };
        self.counts.add(&verdict);
        let class = match &verdict {
            CheckVerdict::Outside => None,
            CheckVerdict::Passed => Some(false),
            CheckVerdict::Flagged(_) => Some(true),
        };
        if let Some(flagged) = class
            && let Err(label) = self.counts.add_amounts(flagged, cells)
        {
            self.too_many_units = Some(label);
            return Err(SavePlanFailure::Stopped);
        }
        match verdict {
            CheckVerdict::Outside => Ok(()),
            CheckVerdict::Passed => self.write_ok(cells, traits),
            CheckVerdict::Flagged(faults) => {
                self.counts.add_faults(&faults);
                self.write_review(position, cells, &faults)
            }
        }
    }

    /// 正常な行のファイルへ、書き出しと同じ書き方で 1 行（「セルが無い」所は空にする・後ろの欠けは書かない）。
    fn write_ok<F>(
        &mut self,
        cells: &mut [Option<String>],
        (blank, ended): RowTraits,
    ) -> Result<(), SavePlanFailure<F>> {
        let Some([ok, _]) = self.sinks.as_mut() else {
            return Ok(());
        };
        let filled: Vec<String> = cells
            .iter_mut()
            .map(|cell| cell.take().unwrap_or_default())
            .collect();
        let shape = self.form.shape();
        let text = written_row(&filled, (self.written, blank), shape, self.stopped).map_err(
            |failure| match failure {
                CellWriteFailure::Stopped => SavePlanFailure::Stopped,
                CellWriteFailure::NeedsQuoting => SavePlanFailure::Unsupported,
            },
        )?;
        if self.written > 0 {
            ok.text(shape.line_break());
        }
        ok.text(&text);
        self.written = self.written.saturating_add(1);
        self.terminate_last = ended;
        if ok.stopped() {
            return Err(SavePlanFailure::Stopped);
        }
        Ok(())
    }

    /// 要確認の行のファイルへ、理由の 4 列と元の表の全部のセルを 1 行で（違反がいくつあっても 1 行）。
    fn write_review<F>(
        &mut self,
        position: u64,
        cells: &mut [Option<String>],
        faults: &[(usize, CellFault)],
    ) -> Result<(), SavePlanFailure<F>> {
        let reasons: Vec<String> = faults
            .iter()
            .map(|&(column, fault)| {
                let reason = ColumnCheck::reason(self.form.language(), Err(fault));
                alloc::format!("{}: {reason}", self.form.label(column))
            })
            .collect();
        let source_row = match self.order.row_at(position) {
            Some(RowId::Source(number)) => number.saturating_add(1).to_string(),
            Some(RowId::Added(_)) | None => String::new(),
        };
        let Some([_, review]) = self.sinks.as_mut() else {
            return Ok(());
        };
        let mut fields = alloc::vec![
            source_row,
            position.saturating_add(1).to_string(),
            faults.len().to_string(),
            reasons.join(REASON_SEPARATOR),
        ];
        fields.extend(cells.iter_mut().map(|cell| cell.take().unwrap_or_default()));
        emit(&mut **review, &fields, self.stopped)
    }

    /// 走査を終えた。判定できなかった理由を先に返す。書けていれば正常な行のファイルの最後の終わり方を付ける。
    fn finish<F>(
        mut self,
        result: Result<(), SavePlanFailure<F>>,
    ) -> Result<CheckSplitCounts, CheckSplitFailure<F>> {
        if let Some(row) = self.undecodable {
            return Err(CheckSplitFailure::Undecodable(row));
        }
        if self.unevaluable {
            return Err(CheckSplitFailure::Unevaluable);
        }
        if let Some(label) = self.too_many_units.take() {
            return Err(CheckSplitFailure::TooManyUnits(label));
        }
        result.map_err(CheckSplitFailure::Plan)?;
        let line_break = self.form.shape().line_break();
        if let Some([ok, _]) = self.sinks.as_mut()
            && self.terminate_last
        {
            ok.text(line_break);
        }
        if self.halted() {
            return Err(CheckSplitFailure::Plan(SavePlanFailure::Stopped));
        }
        Ok(self.counts)
    }
}

/// RFC 4180・CRLF の 1 行を書く（例外の出力と同じ・ADR 0051）。
fn emit<F>(
    sink: &mut dyn PlanSink,
    fields: &[String],
    stopped: &dyn Fn() -> bool,
) -> Result<(), SavePlanFailure<F>> {
    let line = exported_row_checked(
        fields,
        (&Dialect::rfc4180(), QuotePolicy::AsNeeded),
        LineEnding::CrLf,
        stopped,
    )
    .map_err(|failure| match failure {
        CellWriteFailure::Stopped => SavePlanFailure::Stopped,
        CellWriteFailure::NeedsQuoting => SavePlanFailure::Unsupported,
    })?;
    sink.text(&line);
    sink.text("\r\n");
    if sink.stopped() {
        return Err(SavePlanFailure::Stopped);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::added_row_shape::AddedRowShape;
    use crate::check_split_command::CheckSplitCommand;
    use crate::export_planning::visit_rows;
    use crate::export_shape::ExportShape;
    use crate::located_record::LocatedRecord;
    use nene_ledger_core::cell_edits::CellEdits;
    use nene_ledger_core::cell_value::CellValue;
    use nene_ledger_core::column_id::ColumnId;
    use nene_ledger_core::column_order::ColumnOrder;
    use nene_ledger_core::header_rows::HeaderRows;
    use nene_ledger_core::language::Language;
    use nene_ledger_core::palette_split_word::PaletteSplitWord;
    use nene_ledger_core::records::Records;

    /// 入力を記憶に持ち、参照実装で切って引く。
    struct InMemory<'a>(&'a [u8]);

    impl RecordLookup for InMemory<'_> {
        type Failure = ();

        fn record(&mut self, number: u64) -> Result<Option<LocatedRecord>, ()> {
            let dialect = Dialect::rfc4180();
            let nth = usize::try_from(number).unwrap_or(usize::MAX);
            let Some(record) = Records::new(self.0, dialect).nth(nth) else {
                return Ok(None);
            };
            let bytes = self.0[record.raw().start()..].to_vec();
            let Some(again) = Records::new(&bytes, dialect).next() else {
                return Ok(None);
            };
            let offset = u64::try_from(record.raw().start()).unwrap_or(u64::MAX);
            Ok(Some(LocatedRecord::new(offset, bytes, again, true)))
        }
    }

    /// 書いた文字列を集める書き先。
    struct Collected(String);

    impl PlanSink for Collected {
        fn copy(&mut self, _offset: u64, _length: u64) {
            panic!("書き分けは原本を写さない");
        }

        fn text(&mut self, text: &str) {
            self.0.push_str(text);
        }
    }

    /// 表の変更（行の並び・列の並び・書き換え）。
    struct Table {
        rows: RowOrder,
        columns: ColumnOrder,
        edits: CellEdits,
    }

    impl Table {
        fn whole() -> Self {
            Self {
                rows: RowOrder::whole(),
                columns: ColumnOrder::whole(),
                edits: CellEdits::empty(),
            }
        }

        fn changes(&self) -> TableChanges<'_> {
            TableChanges::new(
                (&self.rows, &self.columns),
                &self.edits,
                AddedRowShape::new(3, LineEnding::Lf),
            )
        }
    }

    fn form(bom: bool) -> CheckSplitForm {
        let shape = ExportShape::new(Dialect::rfc4180(), QuotePolicy::AsNeeded, LineEnding::Lf);
        CheckSplitForm::new(
            Some(HeaderRows::single(0)),
            ["id", "amount", "memo"].map(String::from).to_vec(),
            Language::Japanese,
            (shape, bom),
        )
    }

    fn decode(bytes: &[u8], text: &mut String) -> bool {
        if let Ok(value) = core::str::from_utf8(bytes) {
            text.push_str(value);
            false
        } else {
            text.push('\u{FFFD}');
            true
        }
    }

    /// 一意の規則があれば、画面の検査と同じく保存順の全部の行を先に見る。
    fn prepared(input: &str, table: &Table, query: &str) -> RowQuery {
        let mut parsed = RowQuery::parse(query, 3).unwrap();
        let unique = parsed.unique_columns();
        if !unique.is_empty() {
            let decoded = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
            visit_rows(
                table.changes(),
                (&mut InMemory(input.as_bytes()), Dialect::rfc4180(), decoded),
                &unique,
                |position, cells| position == 0 || parsed.observe_unique(cells),
            )
            .unwrap();
            assert!(parsed.finish_unique());
        }
        parsed
    }

    /// 書き分けた結果（件数・正常・要確認）。書かずに数えた件数と同じで、全体は対象外・正常・要確認の和。
    fn split(input: &str, table: &Table, query: &str) -> (CheckSplitCounts, String, String) {
        split_with(input, table, (query, ""))
    }

    /// 集計の指定 `sums`（`sum 2 by 3` など）を付けて書き分けた結果。
    fn split_with(
        input: &str,
        table: &Table,
        (query, sums): (&str, &str),
    ) -> (CheckSplitCounts, String, String) {
        let parsed = prepared(input, table, query);
        let command = alloc::format!("{COMMAND} {sums}");
        let columns = CheckSplitCommand::parse(command.trim_end(), 3)
            .unwrap()
            .unwrap()
            .sums()
            .to_vec();
        let shape = form(false).with_sums(columns);
        let (mut ok, mut review) = (Collected(String::new()), Collected(String::new()));
        let written = split_rows(
            table.changes(),
            (&mut InMemory(input.as_bytes()), Dialect::rfc4180(), decode),
            (&parsed, &shape),
            (Some([&mut ok, &mut review]), &|| false),
        );
        let counted = split_rows(
            table.changes(),
            (&mut InMemory(input.as_bytes()), Dialect::rfc4180(), decode),
            (&parsed, &shape),
            (None, &|| false),
        );
        assert_eq!(counted, written);
        let counts = written.unwrap();
        assert_eq!(
            counts.total(),
            counts.outside() + counts.passed() + counts.flagged()
        );
        (counts, ok.0, review.0)
    }

    fn reason(column: &str, fault: CellFault) -> String {
        alloc::format!(
            "{column}: {}",
            ColumnCheck::reason(Language::Japanese, Err(fault))
        )
    }

    const HEAD: &str = "\u{FEFF}source_row,table_row,violations,reasons,id,amount,memo\r\n";

    #[test]
    fn several_violations_stay_on_one_row_and_extra_or_missing_cells_are_kept() {
        let input = "id,amount,memo\n1,10,a\n2,,\n3,,b,extra\n4\n5,20,c\n";
        let query = ":check 2 required; check 3 required; filter 1 text not = 5";
        let (counts, ok, review) = split(input, &Table::whole(), query);
        assert_eq!(
            (
                counts.total(),
                counts.outside(),
                counts.passed(),
                counts.flagged()
            ),
            (5, 1, 1, 3)
        );
        assert_eq!(ok, "id,amount,memo\n1,10,a\n");
        let blank = |column| reason(column, CellFault::Blank);
        let missing = |column| reason(column, CellFault::Missing);
        let expected = [
            String::from(HEAD),
            alloc::format!("3,3,2,{}; {},2,,\r\n", blank("amount"), blank("memo")),
            alloc::format!("4,4,1,{},3,,b,extra\r\n", blank("amount")),
            alloc::format!("5,5,2,{}; {},4\r\n", missing("amount"), missing("memo")),
        ]
        .concat();
        assert_eq!(review, expected);
    }

    #[test]
    fn added_and_edited_rows_are_judged_by_their_current_values() {
        let input = "id,amount,memo\n1,10,a\n2,20,b\n";
        let mut table = Table::whole();
        table.edits.set(
            RowId::Source(1),
            ColumnId::Source(1),
            CellValue::Text(String::new()),
        );
        table.edits.set(
            RowId::Source(2),
            ColumnId::Source(2),
            CellValue::Text(String::from("fixed")),
        );
        let added = table.rows.insert(1, 1)[0];
        for (column, value) in ["9", "90", "new"].into_iter().enumerate() {
            table.edits.set(
                added,
                ColumnId::Source(column),
                CellValue::Text(String::from(value)),
            );
        }
        let (counts, ok, review) = split(input, &table, ":check 2 required");
        assert_eq!((counts.passed(), counts.flagged()), (2, 1));
        assert_eq!(ok, "id,amount,memo\n9,90,new\n2,20,fixed\n");
        let line = alloc::format!("2,3,1,{},1,,a\r\n", reason("amount", CellFault::Blank));
        assert_eq!(review, [HEAD, &line].concat());
        // 足した行は原本の行番号を持たない。
        let (_, _, patterned) = split(input, &table, ":check 3 required; check 1 regex=^1");
        let unmatched = reason("id", CellFault::Pattern);
        assert!(
            patterned.contains(&alloc::format!(",2,1,{unmatched},9,90,new\r\n")),
            "{patterned}"
        );
    }

    const UNIQUE: &str = "id,amount,memo\n1,10,a\n2,20,b\n1,30,c\n";

    #[test]
    fn unique_rules_see_every_row() {
        let (counts, ok, review) = split(UNIQUE, &Table::whole(), ":check 1 unique");
        assert_eq!((counts.passed(), counts.flagged()), (1, 2));
        assert_eq!(ok, "id,amount,memo\n2,20,b\n");
        let duplicate = reason("id", CellFault::Duplicate);
        assert_eq!(
            review,
            alloc::format!("{HEAD}2,2,1,{duplicate},1,10,a\r\n4,4,1,{duplicate},1,30,c\r\n")
        );
    }

    #[test]
    fn an_empty_review_class_still_gets_its_header() {
        let (counts, ok, review) = split(UNIQUE, &Table::whole(), ":check 2 required");
        assert_eq!(
            (counts.total(), counts.passed(), counts.flagged()),
            (3, 3, 0)
        );
        assert_eq!(ok, UNIQUE);
        assert_eq!(review, HEAD);
    }

    #[test]
    fn an_empty_ok_class_still_gets_its_header() {
        let (counts, ok, _) = split(UNIQUE, &Table::whole(), ":check 2 digits=3");
        assert_eq!((counts.passed(), counts.flagged()), (0, 3));
        assert_eq!(ok, "id,amount,memo\n");
    }

    #[test]
    fn undecodable_and_unevaluable_rows_are_refused() {
        let bad = "id,amount,memo\n1,10,a\n2,\u{1}\n";
        let mut bytes = bad.as_bytes().to_vec();
        let at = bytes.iter().position(|&byte| byte == 1).unwrap();
        bytes[at] = 0xFF;
        let parsed = RowQuery::parse(":check 2 required", 3).unwrap();
        let undecodable = split_rows(
            Table::whole().changes(),
            (&mut InMemory(&bytes), Dialect::rfc4180(), decode),
            (&parsed, &form(false)),
            (None, &|| false),
        );
        assert_eq!(undecodable, Err(CheckSplitFailure::Undecodable(3)));
        let unfinished = RowQuery::parse(":check 1 unique", 3).unwrap();
        let unevaluable = split_rows(
            Table::whole().changes(),
            (&mut InMemory(b"id\n1\n"), Dialect::rfc4180(), decode),
            (&unfinished, &form(false)),
            (None, &|| false),
        );
        assert_eq!(unevaluable, Err(CheckSplitFailure::Unevaluable));
        let stopped = split_rows(
            Table::whole().changes(),
            (&mut InMemory(b"id\n1\n"), Dialect::rfc4180(), decode),
            (&parsed, &form(false)),
            (None, &|| true),
        );
        assert_eq!(
            stopped,
            Err(CheckSplitFailure::Plan(SavePlanFailure::Stopped))
        );
    }

    #[test]
    fn the_ok_file_keeps_the_bom_and_the_last_line_ending_as_written() {
        let input = "id,amount,memo\n1,10,a\n2,20,\"b,c\"";
        let parsed = RowQuery::parse(":check 1 required", 3).unwrap();
        let (mut ok, mut review) = (Collected(String::new()), Collected(String::new()));
        let counts = split_rows(
            Table::whole().changes(),
            (&mut InMemory(input.as_bytes()), Dialect::rfc4180(), decode),
            (&parsed, &form(true)),
            (Some([&mut ok, &mut review]), &|| false),
        )
        .unwrap();
        assert_eq!(counts.passed(), 2);
        assert_eq!(ok.0, ["\u{FEFF}", input].concat());
    }

    /// 集計の指定を付けても 2 つのファイルは変わらず、件数・集計の行を返す。
    fn summed(input: &str, table: &Table, (query, sums): (&str, &str)) -> CheckSplitCounts {
        let (counts, ok, review) = split_with(input, table, (query, sums));
        let (plain, plain_ok, plain_review) = split(input, table, query);
        assert_eq!((ok, review), (plain_ok, plain_review));
        assert_eq!(
            [counts.outside(), counts.passed(), counts.flagged()],
            [plain.outside(), plain.passed(), plain.flagged()]
        );
        // どの集計の列でも、区分ごとに集計した件数と除外した件数の和は、その区分の行数。
        for totals in counts.totals() {
            for (class, rows) in [counts.passed(), counts.flagged()].into_iter().enumerate() {
                let counted: u64 = totals
                    .groups()
                    .iter()
                    .map(|(_, classes)| crate::column_totals::class_rows(classes[class]))
                    .sum();
                assert_eq!(counted, rows);
            }
        }
        counts
    }

    fn sum_lines(counts: &CheckSplitCounts) -> Vec<String> {
        counts
            .totals()
            .iter()
            .flat_map(|totals| totals.lines(Language::Japanese))
            .collect()
    }

    #[test]
    fn sums_are_kept_per_class_and_left_out_values_are_counted() {
        // 2 行目は違反が 2 つでも 1 行。空・数でない・セルが無いは除外。
        let input = "id,amount,memo\n1,100,a\n2,,\n3,x,b\n4\n5,\"1,250\",c\n";
        let counts = summed(
            input,
            &Table::whole(),
            (":check 2 required; check 3 required", "sum 2"),
        );
        assert_eq!((counts.passed(), counts.flagged()), (3, 2));
        assert_eq!(
            sum_lines(&counts),
            ["amount  正常 1,350（2 件・除外 1）· 要確認 0（0 件・除外 2）"]
        );
        let lines = counts.lines(
            Language::Japanese,
            PaletteSplitWord::Confirm,
            ["a.ok.csv", "a.review.csv"],
        );
        assert_eq!(lines[2], sum_lines(&counts)[0]);
        assert_eq!(lines[3], "正常な行 → a.ok.csv");
    }

    #[test]
    fn signs_scales_and_overflow_are_summed_exactly() {
        let input = "id,amount,memo\n1,▲100,a\n2,(2.5),a\n3,1.25,a\n4,-0.125,a\n";
        let counts = summed(input, &Table::whole(), (":check 3 required", "sum 2"));
        assert_eq!(sum_lines(&counts), ["amount  正常 -101.375（4 件）"]);
        let nines = "9".repeat(38);
        let huge = alloc::format!("id,amount,memo\n1,{nines},a\n2,{nines},a\n3,1,\n");
        let overflowed = summed(&huge, &Table::whole(), (":check 3 required", "sum 2"));
        assert_eq!(
            sum_lines(&overflowed),
            ["amount  正常 計算できない（2 件）· 要確認 1（1 件）"]
        );
    }

    #[test]
    fn currency_marks_are_never_mixed() {
        let input = "id,amount,memo\n1,¥100,a\n2,200円,a\n3,$3.5,a\n4,4,a\n5,￥1,\n";
        let counts = summed(input, &Table::whole(), (":check 3 required", "sum 2"));
        assert_eq!(
            sum_lines(&counts),
            [
                "amount [¥]  正常 300（2 件）· 要確認 1（1 件）",
                "amount [$]  正常 3.5（1 件）",
                "amount  正常 4（1 件）",
            ]
        );
    }

    #[test]
    fn units_come_from_the_by_column_in_order_of_appearance() {
        let input = "id,amount,memo\n1,10,JPY\n2,20, JPY \n3,30,\n4,40\n5,¥50,JPY\n6,6,USD\n";
        let counts = summed(input, &Table::whole(), (":check 1 required", "sum 2 by 3"));
        assert_eq!(
            sum_lines(&counts),
            [
                "amount [JPY]  正常 30（2 件）",
                "amount [単位なし]  正常 70（2 件）",
                "amount [JPY ¥]  正常 50（1 件）",
                "amount [USD]  正常 6（1 件）",
            ]
        );
        // 同じ列を単位なしでも集計できる。
        let both = summed(
            input,
            &Table::whole(),
            (":check 1 required", "sum 2; sum 1 by 3"),
        );
        assert_eq!(both.totals().len(), 2);
        assert_eq!(
            sum_lines(&both)[..3],
            [
                "amount  正常 106（5 件）",
                "amount [¥]  正常 50（1 件）",
                "id [JPY]  正常 8（3 件）",
            ]
        );
    }

    #[test]
    fn twenty_units_are_summed_and_a_twenty_first_refuses() {
        let rows = |count: u32| {
            let body: String = (1..=count)
                .flat_map(|unit| {
                    let number = unit.to_string();
                    [
                        number.clone(),
                        String::from(",1,u"),
                        number,
                        String::from("\n"),
                    ]
                })
                .collect();
            alloc::format!("id,amount,memo\n{body}")
        };
        let twenty = rows(20);
        let counts = summed(
            &twenty,
            &Table::whole(),
            (":check 1 required", "sum 2 by 3"),
        );
        assert_eq!(sum_lines(&counts).len(), 20);
        let many = rows(21);
        let parsed = prepared(&many, &Table::whole(), ":check 1 required");
        let columns = CheckSplitCommand::parse(":check-split sum 2 by 3", 3)
            .unwrap()
            .unwrap()
            .sums()
            .to_vec();
        let refused = split_rows(
            Table::whole().changes(),
            (&mut InMemory(many.as_bytes()), Dialect::rfc4180(), decode),
            (&parsed, &form(false).with_sums(columns)),
            (None, &|| false),
        );
        assert_eq!(
            refused,
            Err(CheckSplitFailure::TooManyUnits(String::from("amount")))
        );
    }

    #[test]
    fn out_of_scope_rows_are_not_summed_and_edits_change_the_totals() {
        let input = "id,amount,memo\n1,100,a\n2,200,\n5,999,a\n";
        let query = ":check 3 required; filter 1 text not = 5";
        let counts = summed(input, &Table::whole(), (query, "sum 2"));
        assert_eq!(counts.outside(), 1);
        assert_eq!(
            sum_lines(&counts),
            ["amount  正常 100（1 件）· 要確認 200（1 件）"]
        );
        // 金額だけを直すと、件数は同じでも等しくない（書く時点で確認し直す）。
        let mut table = Table::whole();
        table.edits.set(
            RowId::Source(1),
            ColumnId::Source(1),
            CellValue::Text(String::from("150")),
        );
        let edited = summed(input, &table, (query, "sum 2"));
        assert_eq!(
            [edited.outside(), edited.passed(), edited.flagged()],
            [counts.outside(), counts.passed(), counts.flagged()]
        );
        assert_ne!(edited, counts);
    }
}
