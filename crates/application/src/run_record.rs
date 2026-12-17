//! 実行の記録のファイル `名前.run.csv` の中身（ADR 0054）。
//!
//! 項目と値の 2 列で、RFC 4180・CRLF・UTF-8（BOM 付き）。項目の名前は英小文字で固定し、画面の言語で変えない。
//! 書くのは、ファイルの名前（フォルダの道筋は書かない）・大きさ・SHA-256、件数、列と理由ごとの違反の数、集計と、
//! 利用者が打った検査の条件の文と集計の単位の値だけ。セルの値は書かない（ADR 0054 の決定 4）。

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use nene_ledger_core::cell_writing::CellWriteFailure;
use nene_ledger_core::decimal::Decimal;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::display_width::display_columns;
use nene_ledger_core::language::Language;
use nene_ledger_core::line_ending::LineEnding;
use nene_ledger_core::palette_split_word::PaletteSplitWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::quote_policy::QuotePolicy;
use nene_ledger_core::row_export::exported_row;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::check_split_counts::CheckSplitCounts;
use crate::check_split_form::CheckSplitForm;
use crate::column_totals::ColumnTotals;
use crate::recorded_file::RecordedFile;
use crate::selection_stats::SelectionStats;

/// 記録の形の版（1 行目）。項目を足したり意味を変えたりしたら上げる。
pub const RECORD_VERSION: &str = "1";

/// 項目と値の 1 行。
pub type Entry = (String, String);

/// 1 回の書き出しの、出力より前に決まる事実（元のファイル・未保存の編集の有無・検査の条件の文・対象の範囲）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRecord {
    source: RecordedFile,
    unsaved: bool,
    conditions: String,
    filtered: bool,
}

impl RunRecord {
    /// 元のファイル `source`（ハッシュは開いているファイルの元のバイト列・ADR 0054 の決定 5）、未保存の編集があるか
    /// `unsaved`、検査の条件の文 `conditions` と、検査のほかに絞り込みの条件があるか `filtered`。
    #[must_use]
    pub fn new(
        source: RecordedFile,
        unsaved: bool,
        (conditions, filtered): (String, bool),
    ) -> Self {
        Self {
            source,
            unsaved,
            conditions,
            filtered,
        }
    }

    /// 記録の全文（先頭の BOM と、各行の CRLF を含む）。件数・違反・集計は `counts`、列の名前は `form` から、
    /// 出力は書いたファイルの実際のバイト列から求めた `[ok, review]`。
    ///
    /// # Errors
    ///
    /// 1 行を CSV の形にできない（RFC 4180 では起きない）。
    pub fn text(
        &self,
        (counts, form): (&CheckSplitCounts, &CheckSplitForm),
        [ok, review]: [&RecordedFile; 2],
    ) -> Result<String, CellWriteFailure> {
        let mut entries = self.entries(counts, form);
        entries.extend(file_entries("ok", ok));
        entries.extend(file_entries("review", review));
        let mut text = String::from("\u{FEFF}");
        for (key, value) in entries {
            let line = exported_row(
                &[key, value],
                (&Dialect::rfc4180(), QuotePolicy::AsNeeded),
                LineEnding::CrLf,
            )?;
            text.push_str(&line);
            text.push_str("\r\n");
        }
        Ok(text)
    }

    /// 出力のファイルより前の全部の項目と値（版・アプリ・元のファイル・条件・範囲・件数・違反・集計）。記録を書くときと、
    /// 前の記録と比べるときに今の表の側を作るときの、ただ 1 つの道（ADR 0054 の決定 7）。
    #[must_use]
    pub fn entries(&self, counts: &CheckSplitCounts, form: &CheckSplitForm) -> Vec<Entry> {
        let mut entries = self.head(counts);
        entries.extend(fault_entries(counts, form));
        for totals in counts.totals() {
            entries.extend(total_entries(totals));
        }
        entries
    }

    /// 版・アプリ・元のファイル・条件・範囲・件数の行。
    fn head(&self, counts: &CheckSplitCounts) -> Vec<Entry> {
        let scope = if self.filtered { "filtered" } else { "all" };
        let unsaved = if self.unsaved { "yes" } else { "no" };
        let sums: Vec<String> = counts
            .totals()
            .iter()
            .map(|totals| totals.sum().text())
            .collect();
        let mut entries = alloc::vec![
            entry("record_version", RECORD_VERSION),
            entry("app_version", crate::about_line::VERSION),
        ];
        entries.extend(file_entries("source", &self.source));
        entries.extend([
            entry("unsaved_edits", unsaved),
            entry("conditions", &self.conditions),
            entry("scope", scope),
            entry("totals", &sums.join("; ")),
            entry("rows_total", &counts.total().to_string()),
            entry("rows_out_of_scope", &counts.outside().to_string()),
            entry("rows_ok", &counts.passed().to_string()),
            entry("rows_review", &counts.flagged().to_string()),
        ]);
        entries
    }
}

/// 確認の画面に足す行：記録のファイルの名前 `name`、記録にそのまま書く条件の文 `conditions`、未保存の編集が
/// あれば（`unsaved`）元のファイルのハッシュが編集の前の中身であること（ADR 0054 の決定 4・5）。
#[must_use]
pub fn confirm_lines(
    language: Language,
    name: &str,
    (conditions, unsaved): (&str, bool),
) -> Vec<String> {
    let fill = |word, arguments: &[&str]| {
        wording::fill(language, Word::Palette(PaletteWord::Split(word)), arguments)
    };
    let mut lines = alloc::vec![fill(PaletteSplitWord::RecordFile, &[name])];
    for (index, piece) in folded(conditions).into_iter().enumerate() {
        lines.push(if index == 0 {
            fill(PaletteSplitWord::RecordConditions, &[piece])
        } else {
            alloc::format!("{CONTINUED}{piece}")
        });
    }
    if unsaved {
        lines.push(fill(PaletteSplitWord::RecordUnsaved, &[]));
    }
    lines
}

/// 条件の文の 1 行に出す幅（半角の桁）。操作の一覧の箱のいちばん狭い幅で、頭の言葉を付けても切れない長さ。
const CONDITION_COLUMNS: u32 = 44;

/// 条件の文の 2 行目からの頭の空き。
pub(crate) const CONTINUED: &str = "    ";

/// 条件の文 `text` を、全文が読めるように折り返す。つなげると元の文に戻る（1 文字も省かない）。節の区切り（`; `）で
/// 折り、1 つの節が長ければ途中で折る。
pub(crate) fn folded(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (line, after) = rest.split_at(fold_point(rest));
        lines.push(line);
        rest = after;
    }
    lines
}

/// `text` の 1 行目が終わるバイトの位置（1 文字以上進む）。
fn fold_point(text: &str) -> usize {
    let mut fits = 0_usize;
    let mut clause = None;
    for (start, character) in text.char_indices() {
        let end = start.saturating_add(character.len_utf8());
        let line = text.get(..end).unwrap_or_default();
        if fits > 0 && display_columns(line) > CONDITION_COLUMNS {
            return clause.unwrap_or(fits);
        }
        fits = end;
        if line.ends_with("; ") {
            clause = Some(end);
        }
    }
    text.len()
}

/// 項目 `key` と値 `value` の 1 行。
fn entry(key: &str, value: &str) -> Entry {
    (String::from(key), String::from(value))
}

/// ファイル `file` の名前・大きさ・SHA-256 の 3 行（項目の頭 `prefix`）。
fn file_entries(prefix: &str, file: &RecordedFile) -> [Entry; 3] {
    [
        (alloc::format!("{prefix}_name"), String::from(file.name())),
        (alloc::format!("{prefix}_bytes"), file.bytes().to_string()),
        (
            alloc::format!("{prefix}_sha256"),
            String::from(file.sha256()),
        ),
    ]
}

/// 列と理由ごとの違反の数（`faults[列の番号:列の名前:理由]`）。足しても要確認の行数にならない（ADR 0054 の決定 6）。
fn fault_entries(counts: &CheckSplitCounts, form: &CheckSplitForm) -> Vec<Entry> {
    counts
        .faults()
        .into_iter()
        .map(|((column, reason), count)| {
            let number = column.saturating_add(1);
            let label = form.label(column);
            (
                alloc::format!("faults[{number}:{label}:{reason}]"),
                count.to_string(),
            )
        })
        .collect()
}

/// 1 つの集計の列の、単位ごと・区分ごとの合計・集計した件数・除外した件数
/// （`sum[列の番号:列の名前:単位:印:ok|review]`）。単位は `by` が無ければ空、あれば `単位の列の番号=値`（空の値は
/// `3=`）。合計は区切りの無い十進で、桁があふれたら `overflow`。
fn total_entries(totals: &ColumnTotals) -> Vec<Entry> {
    let number = totals.column().column().saturating_add(1);
    let by = totals
        .column()
        .unit()
        .map(|column| column.saturating_add(1));
    let label = totals.label();
    let mut entries = Vec::new();
    for (key, classes) in totals.groups() {
        // `by` の無い集計は単位を空に、ある集計は `単位の列の番号=値` にする（同じ列を両方で集計しても項目が重ならない）。
        let unit = by.map_or_else(String::new, |by| {
            alloc::format!("{by}={}", key.unit().unwrap_or_default())
        });
        let mark = key.mark().key();
        for (class, stats) in ["ok", "review"].into_iter().zip(classes) {
            let id = alloc::format!("{number}:{label}:{unit}:{mark}:{class}");
            entries.extend(class_entries(&id, *stats));
        }
    }
    entries
}

/// 1 つの区分 `id` の合計・集計した件数・除外した件数。
fn class_entries(id: &str, stats: SelectionStats) -> [Entry; 3] {
    let total = stats
        .sum()
        .map_or_else(|| String::from("overflow"), Decimal::to_plain);
    let excluded = stats.empties().saturating_add(stats.not_numbers());
    [
        (alloc::format!("sum[{id}]"), total),
        (
            alloc::format!("sum_rows[{id}]"),
            stats.numbers().to_string(),
        ),
        (alloc::format!("sum_excluded[{id}]"), excluded.to_string()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_split_command::CheckSplitCommand;
    use crate::check_verdict::CheckVerdict;
    use crate::export_shape::ExportShape;
    use nene_ledger_core::cell_fault::CellFault;
    use nene_ledger_core::header_rows::HeaderRows;

    fn form() -> CheckSplitForm {
        let shape = ExportShape::new(Dialect::rfc4180(), QuotePolicy::AsNeeded, LineEnding::Lf);
        let sums = CheckSplitCommand::parse(":check-split sum 2 by 3; record; sum 2", 3)
            .unwrap()
            .unwrap();
        CheckSplitForm::new(
            Some(HeaderRows::single(0)),
            ["id", "金額", ""].map(String::from).to_vec(),
            Language::Japanese,
            (shape, false),
        )
        .with_sums(sums.sums().to_vec())
        .with_record()
    }

    fn row(cells: [&str; 3]) -> Vec<Option<String>> {
        cells.map(|cell| Some(String::from(cell))).to_vec()
    }

    /// 記録に書く条件の文は、確認の画面で 1 文字も省かずに読める（ADR 0054 の決定 4）。
    #[test]
    fn run_record_conditions_are_shown_whole_across_lines() {
        let texts = [
            ":check 1 required",
            ":filter 2 text not = H社; check 1 unique; check 4 required num; check 5 digits=3",
            ":filter 2 text = とても長い取引先の名前がここに入っていて一つの節だけで幅を超える; check 1 unique",
        ];
        for text in texts {
            let lines = folded(text);
            assert_eq!(lines.concat(), text);
            for line in &lines {
                assert!(display_columns(line) <= CONDITION_COLUMNS, "{line}");
            }
        }
        assert_eq!(
            folded(texts[1]),
            [
                ":filter 2 text not = H社; check 1 unique; ",
                "check 4 required num; check 5 digits=3"
            ]
        );
        let shown = confirm_lines(Language::Japanese, "a.run.csv", (texts[1], false));
        assert_eq!(shown.len(), 3);
        assert!(shown[2].ends_with("check 5 digits=3"));
    }

    #[test]
    fn the_record_lists_counts_faults_totals_and_files_in_a_fixed_order() {
        let form = form();
        let mut counts = CheckSplitCounts::with_totals(form.totals()).with_faults();
        counts.add(&CheckVerdict::Outside);
        counts.add(&CheckVerdict::Passed);
        counts
            .add_amounts(false, &row(["1", "¥1,000", "JPY"]))
            .unwrap();
        // 1 行に 3 つの違反（列 3 の 2 つと列 1）。足しても要確認の行数にならない。
        let faults = [
            (2, CellFault::Blank),
            (0, CellFault::OutsideCp932('😀')),
            (2, CellFault::Digits(3)),
        ];
        counts.add(&CheckVerdict::Flagged(faults.to_vec()));
        counts.add_faults(&faults);
        counts.add_amounts(true, &row(["2", "x", ""])).unwrap();
        let run = RunRecord::new(
            RecordedFile::new(String::from("売上.csv"), 120, "a".repeat(64)),
            true,
            (
                String::from(":check 3 required; filter 1 text not = 9"),
                true,
            ),
        );
        let ok = RecordedFile::new(String::from("売上.ok.csv"), 30, "b".repeat(64));
        let review = RecordedFile::new(String::from("売上.review.csv"), 40, "c".repeat(64));
        let text = run.text((&counts, &form), [&ok, &review]).unwrap();
        let version = crate::about_line::VERSION;
        let (a, b, c) = ("a".repeat(64), "b".repeat(64), "c".repeat(64));
        let expected = [
            String::from("\u{FEFF}record_version,1\r\n"),
            alloc::format!("app_version,{version}\r\n"),
            alloc::format!("source_name,売上.csv\r\nsource_bytes,120\r\nsource_sha256,{a}\r\n"),
            String::from("unsaved_edits,yes\r\nconditions,:check 3 required; filter 1 text not = 9\r\n"),
            String::from("scope,filtered\r\ntotals,sum 2 by 3; sum 2\r\nrows_total,3\r\nrows_out_of_scope,1\r\nrows_ok,1\r\nrows_review,1\r\n"),
            String::from("faults[1:id:outside_cp932],1\r\nfaults[3:3:blank],1\r\nfaults[3:3:digits],1\r\n"),
            String::from("sum[2:金額:3=JPY:yen:ok],1000\r\nsum_rows[2:金額:3=JPY:yen:ok],1\r\nsum_excluded[2:金額:3=JPY:yen:ok],0\r\n"),
            String::from("sum[2:金額:3=JPY:yen:review],0\r\nsum_rows[2:金額:3=JPY:yen:review],0\r\nsum_excluded[2:金額:3=JPY:yen:review],0\r\n"),
            String::from("sum[2:金額:3=:none:ok],0\r\nsum_rows[2:金額:3=:none:ok],0\r\nsum_excluded[2:金額:3=:none:ok],0\r\n"),
            String::from("sum[2:金額:3=:none:review],0\r\nsum_rows[2:金額:3=:none:review],0\r\nsum_excluded[2:金額:3=:none:review],1\r\n"),
            String::from("sum[2:金額::yen:ok],1000\r\nsum_rows[2:金額::yen:ok],1\r\nsum_excluded[2:金額::yen:ok],0\r\n"),
            String::from("sum[2:金額::yen:review],0\r\nsum_rows[2:金額::yen:review],0\r\nsum_excluded[2:金額::yen:review],0\r\n"),
            String::from("sum[2:金額::none:ok],0\r\nsum_rows[2:金額::none:ok],0\r\nsum_excluded[2:金額::none:ok],0\r\n"),
            String::from("sum[2:金額::none:review],0\r\nsum_rows[2:金額::none:review],0\r\nsum_excluded[2:金額::none:review],1\r\n"),
            alloc::format!("ok_name,売上.ok.csv\r\nok_bytes,30\r\nok_sha256,{b}\r\n"),
            alloc::format!("review_name,売上.review.csv\r\nreview_bytes,40\r\nreview_sha256,{c}\r\n"),
        ]
        .concat();
        assert_eq!(text, expected);
        // 違反の先頭の字（セルの値）は書かない。
        assert!(!text.contains('😀'));
    }

    #[test]
    fn an_overflowing_total_is_written_as_overflow_and_an_unfiltered_check_is_all() {
        let form = form();
        let mut counts = CheckSplitCounts::with_totals(form.totals()).with_faults();
        let nines = "9".repeat(38);
        for _ in 0_u32..2 {
            counts.add(&CheckVerdict::Passed);
            counts
                .add_amounts(false, &row(["1", &nines, "USD"]))
                .unwrap();
        }
        let run = RunRecord::new(
            RecordedFile::new(String::from("a.csv"), 0, String::new()),
            false,
            (String::from(":check 1 required"), false),
        );
        let file = RecordedFile::new(String::new(), 0, String::new());
        let text = run.text((&counts, &form), [&file, &file]).unwrap();
        assert!(text.contains("\r\nunsaved_edits,no\r\n"), "{text}");
        assert!(
            text.contains("\r\nscope,all\r\ntotals,sum 2 by 3; sum 2\r\n"),
            "{text}"
        );
        assert!(
            text.contains(
                "\r\nsum[2:金額:3=USD:none:ok],overflow\r\nsum_rows[2:金額:3=USD:none:ok],2\r\n"
            ),
            "{text}"
        );
        assert!(!text.contains("faults["), "{text}");
    }
}
