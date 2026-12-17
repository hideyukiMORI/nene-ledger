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
use crate::made_by::MadeBy;
use crate::recorded_file::RecordedFile;
use crate::sum_tally::SumTally;

/// 記録の形の版（1 行目）。項目を足したり意味を変えたりしたら上げる。
pub const RECORD_VERSION: &str = "1";

/// 計算の規則のある集計を含む記録の版（規則の項目を足した形・ADR 0055 の追記）。規則が無ければ版 1 のまま書く。
pub const RULES_RECORD_VERSION: &str = "2";

/// 当てた手順か式で作った列の項目を含む記録の版（ADR 0054 の追記 #1410）。どちらも無ければ版 1 か 2 のまま書く。
pub const MADE_RECORD_VERSION: &str = "3";

/// 項目と値の 1 行。
pub type Entry = (String, String);

/// 1 回の書き出しの、出力より前に決まる事実（元のファイル・未保存の編集の有無・検査の条件の文・対象の範囲）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRecord {
    source: RecordedFile,
    unsaved: bool,
    conditions: String,
    filtered: bool,
    made: MadeBy,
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
            made: MadeBy::none(),
        }
    }

    /// 結果の作り方（当てた手順と式で作った列）を足す。無ければ記録の版と項目は今までと同じ。
    #[must_use]
    pub fn with_made(self, made: MadeBy) -> Self {
        Self { made, ..self }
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

    /// 出力のファイルより前の全部の項目と値（版・アプリ・元のファイル・条件・範囲・集計の指定・作り方・件数・違反・集計）。記録を書くときと、
    /// 前の記録と比べるときに今の表の側を作るときの、ただ 1 つの道（ADR 0054 の決定 7）。
    #[must_use]
    pub fn entries(&self, counts: &CheckSplitCounts, form: &CheckSplitForm) -> Vec<Entry> {
        let mut entries = self.head(counts);
        entries.extend(fault_entries(counts, form));
        for (position, totals) in counts.totals().iter().enumerate() {
            entries.extend(total_entries(totals, position.saturating_add(1)));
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
        let ruled = counts
            .totals()
            .iter()
            .any(|totals| !totals.sum().rules().is_empty());
        let version = if !self.made.is_empty() {
            MADE_RECORD_VERSION
        } else if ruled {
            RULES_RECORD_VERSION
        } else {
            RECORD_VERSION
        };
        let mut entries = alloc::vec![
            entry("record_version", version),
            entry("app_version", crate::about_line::VERSION),
        ];
        entries.extend(file_entries("source", &self.source));
        entries.extend([
            entry("unsaved_edits", unsaved),
            entry("conditions", &self.conditions),
            entry("scope", scope),
            entry("totals", &sums.join("; ")),
        ]);
        entries.extend(self.made.entries());
        entries.extend([
            entry("rows_total", &counts.total().to_string()),
            entry("rows_out_of_scope", &counts.outside().to_string()),
            entry("rows_ok", &counts.passed().to_string()),
            entry("rows_review", &counts.flagged().to_string()),
        ]);
        entries
    }
}

/// 確認の画面に足す行：記録のファイルの名前 `name`、記録にそのまま書く条件の文 `conditions`、当てた手順の名前と
/// 式の列（`made`・利用者が打った値を含みうる・ADR 0054 の追記 #1410）、未保存の編集があれば（`unsaved`）元の
/// ファイルのハッシュが編集の前の中身であること（ADR 0054 の決定 4・5）。どの行も折り返し、1 文字も省かない。
#[must_use]
pub fn confirm_lines(
    language: Language,
    name: &str,
    (conditions, unsaved): (&str, bool),
    made: &MadeBy,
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
    for line in made.confirm_lines(language) {
        lines.extend(crate::run_comparison::wrapped(&line));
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
/// `3=`）。合計は区切りの無い十進で、桁があふれたら `overflow`。規則のある列は、項目の尻に集計の指定の何番目か
/// `position` を `:rule=2` と付け、ゼロ・空欄・0 とみなした空欄・測定不能・数と読めない件数を足す（ADR 0055 の追記）。
fn total_entries(totals: &ColumnTotals, position: usize) -> Vec<Entry> {
    let number = totals.column().column().saturating_add(1);
    let by = totals
        .column()
        .unit()
        .map(|column| column.saturating_add(1));
    let ruled = !totals.sum().rules().is_empty();
    let rule = if ruled {
        alloc::format!(":rule={position}")
    } else {
        String::new()
    };
    let label = totals.label();
    let mut entries = Vec::new();
    for (key, classes) in totals.groups() {
        // `by` の無い集計は単位を空に、ある集計は `単位の列の番号=値` にする（同じ列を両方で集計しても項目が重ならない）。
        let unit = by.map_or_else(String::new, |by| {
            alloc::format!("{by}={}", key.unit().unwrap_or_default())
        });
        let mark = key.mark().key();
        for (class, tally) in ["ok", "review"].into_iter().zip(classes) {
            let id = alloc::format!("{number}:{label}:{unit}:{mark}:{class}{rule}");
            entries.extend(class_entries(&id, tally));
            if ruled {
                entries.extend(rule_entries(&id, tally));
            }
        }
    }
    entries
}

/// 1 つの区分 `id` の合計・集計した件数・除外した件数。
fn class_entries(id: &str, tally: &SumTally) -> [Entry; 3] {
    let total = tally
        .total()
        .map_or_else(|| String::from("overflow"), Decimal::to_plain);
    [
        (alloc::format!("sum[{id}]"), total),
        (alloc::format!("sum_rows[{id}]"), tally.used().to_string()),
        (
            alloc::format!("sum_excluded[{id}]"),
            tally.excluded().to_string(),
        ),
    ]
}

/// 規則のある区分 `id` の、件数の内訳。
fn rule_entries(id: &str, tally: &SumTally) -> [Entry; 5] {
    [
        ("sum_zero", tally.zeros()),
        ("sum_blank", tally.blanks()),
        ("sum_blank_zero", tally.blank_zeros()),
        ("sum_unmeasured", tally.unmeasured()),
        ("sum_unreadable", tally.not_numbers()),
    ]
    .map(|(head, count)| (alloc::format!("{head}[{id}]"), count.to_string()))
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
        let shown = confirm_lines(
            Language::Japanese,
            "a.run.csv",
            (texts[1], false),
            &MadeBy::none(),
        );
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

    /// 手順も式の列も無い記録は、作り方を足しても版 1 と版 2 のバイト列が今までと同じ（ADR 0054 の追記 #1410）。
    #[test]
    fn a_record_without_recipe_or_formulas_keeps_its_bytes() {
        let form = form();
        let counts = CheckSplitCounts::with_totals(form.totals()).with_faults();
        let run = RunRecord::new(
            RecordedFile::new(String::from("a.csv"), 1, "a".repeat(64)),
            false,
            (String::from(":check 1 required"), false),
        );
        let file = RecordedFile::new(String::from("o.csv"), 1, "b".repeat(64));
        let plain = run.text((&counts, &form), [&file, &file]).unwrap();
        let made = run.clone().with_made(MadeBy::none());
        assert_eq!(made.text((&counts, &form), [&file, &file]).unwrap(), plain);
        assert!(plain.starts_with("\u{FEFF}record_version,1\r\n"));
        let (_, ruled_form, ruled) = ruled_counts();
        let before = run.entries(&ruled, &ruled_form);
        assert_eq!(
            run.clone()
                .with_made(MadeBy::none())
                .entries(&ruled, &ruled_form),
            before
        );
        assert_eq!(before.first().map(|(_, v)| v.as_str()), Some("2"));
    }

    /// 手順と式の列は版 3 の記録に、集計の指定の後・件数の前に書く。列の名前に `:`・`]`・`=`・カンマがあっても、同じ
    /// 名前が 2 つあっても項目は重ならず、読み戻すと同じ項目で、画面の呼び名も名前を崩さない。
    #[test]
    fn recipe_and_formula_entries_are_unambiguous_for_awkward_names() {
        let form = form();
        let counts = CheckSplitCounts::with_totals(form.totals()).with_faults();
        let recipe = crate::applied_recipe::AppliedRecipe::read(
            String::from("月次,A.nlrecipe"),
            "NeNe Ledger procedure 1\n",
        );
        let formulas = [
            ("a:b]", "[x]*2"),
            ("税込=合計,\"円\"", "ROUNDDOWN([金額]*110%, 0)"),
            ("a:b]", "[y]"),
        ]
        .map(|(name, text)| (String::from(name), String::from(text)))
        .to_vec();
        let run = RunRecord::new(
            RecordedFile::new(String::from("a.csv"), 1, "a".repeat(64)),
            true,
            (String::from(":check 1 required"), false),
        )
        .with_made(MadeBy::new(Some((recipe.clone(), true)), formulas));
        let entries = run.entries(&counts, &form);
        let keys: Vec<&str> = entries.iter().map(|(key, _)| key.as_str()).collect();
        let start = keys.iter().position(|key| *key == "totals").unwrap() + 1;
        assert_eq!(
            keys.get(start..start + 8).unwrap(),
            [
                "recipe_name",
                "recipe_version",
                "recipe_sha256",
                "recipe_changed_after",
                "formula[1:a:b]]",
                "formula[2:税込=合計,\"円\"]",
                "formula[3:a:b]]",
                "rows_total",
            ]
        );
        assert_eq!(
            entries.first().map(|(_, v)| v.as_str()),
            Some(MADE_RECORD_VERSION)
        );
        let file = RecordedFile::new(String::from("o.csv"), 1, "b".repeat(64));
        let text = run.text((&counts, &form), [&file, &file]).unwrap();
        let read = crate::recorded_entries::RecordedEntries::parse(&text).unwrap();
        assert_eq!(
            read.entries().get(..entries.len()).unwrap(),
            entries.as_slice()
        );
        assert_eq!(read.get("recipe_sha256"), Some(recipe.sha256()));
        assert_eq!(read.get("recipe_changed_after"), Some("yes"));
        assert_eq!(
            read.get("formula[2:税込=合計,\"円\"]"),
            Some("ROUNDDOWN([金額]*110%, 0)")
        );
        let item = crate::run_item::RunItem::of("formula[3:a:b]]");
        assert_eq!(
            item.label(Language::Japanese, ""),
            "3 番目の式の列「a:b]」の式"
        );
    }

    /// 確認の画面には手順の名前と式を、折り返して全文で出す（利用者が打った値を含みうる）。
    #[test]
    fn the_confirm_page_shows_the_recipe_and_whole_formulas() {
        let recipe = crate::applied_recipe::AppliedRecipe::read(
            String::from("月次,A.nlrecipe"),
            "NeNe Ledger procedure 1\n",
        );
        let made = MadeBy::new(
            Some((recipe, false)),
            alloc::vec![(String::from("税込"), "1".repeat(120))],
        );
        let shown = confirm_lines(
            Language::Japanese,
            "a.run.csv",
            (":check 1 required", false),
            &made,
        );
        assert!(
            shown.contains(&String::from("記録する手順: 月次,A.nlrecipe")),
            "{shown:?}"
        );
        let formula: String = shown
            .iter()
            .skip_while(|line| !line.starts_with("記録する式"))
            .map(|line| line.strip_prefix(CONTINUED).unwrap_or(line))
            .collect();
        assert_eq!(
            formula,
            alloc::format!("記録する式: 「税込」= {}", "1".repeat(120))
        );
        for line in &shown {
            assert!(display_columns(line) <= 58, "{line}");
        }
    }

    /// 規則の無い節と規則のある節で同じ列を集計した形と件数（0.1 箱 = 1.2 個、3 個、空欄（0 とみなす）、ND、x、0）。
    fn ruled_counts() -> (CheckSplitCommand, CheckSplitForm, CheckSplitCounts) {
        let shape = ExportShape::new(Dialect::rfc4180(), QuotePolicy::AsNeeded, LineEnding::Lf);
        let typed = ":check-split sum 2; sum 2 by 3 rate 箱=12 to 個 unmeasured ND blank zero round 0 half total";
        let command = CheckSplitCommand::parse(typed, 3).unwrap().unwrap();
        let form = CheckSplitForm::new(
            Some(HeaderRows::single(0)),
            ["id", "数量", "単位"].map(String::from).to_vec(),
            Language::Japanese,
            (shape, false),
        )
        .with_sums(command.sums().to_vec())
        .with_record();
        let mut counts = CheckSplitCounts::with_totals(form.totals());
        for cells in [
            ["1", "0.1", "箱"],
            ["2", "3", "個"],
            ["3", "", "箱"],
            ["4", "ND", "個"],
            ["5", "x", "個"],
            ["6", "0", "個"],
        ] {
            counts.add(&CheckVerdict::Passed);
            counts.add_amounts(false, &row(cells)).unwrap();
        }
        (command, form, counts)
    }

    /// 規則のある集計は、版 2 の記録に規則の文と件数の内訳を書く。規則の無い節の項目は今までと同じ（ADR 0055 の追記）。
    #[test]
    fn a_ruled_total_writes_its_rule_and_the_counts_behind_it() {
        let (command, form, counts) = ruled_counts();
        let run = RunRecord::new(
            RecordedFile::new(String::from("在庫.csv"), 1, String::new()),
            false,
            (String::from(":check 1 required"), false),
        );
        let entries = run.entries(&counts, &form);
        let value = |key: &str| {
            entries
                .iter()
                .find(|(known, _)| known == key)
                .map(|(_, item)| item.as_str())
        };
        assert_eq!(value("record_version"), Some(RULES_RECORD_VERSION));
        assert_eq!(
            value("totals"),
            Some("sum 2; sum 2 by 3 round 0 half total rate 箱=12 to 個 unmeasured ND blank zero")
        );
        // 1.2 + 3 + 0 + 0 = 4.2 を 0 桁で四捨五入して 4。
        let id = "2:数量:3=個:none:ok:rule=2";
        for (head, expected) in [
            ("sum", "4"),
            ("sum_rows", "4"),
            ("sum_excluded", "2"),
            ("sum_zero", "1"),
            ("sum_blank", "0"),
            ("sum_blank_zero", "1"),
            ("sum_unmeasured", "1"),
            ("sum_unreadable", "1"),
        ] {
            let key = alloc::format!("{head}[{id}]");
            assert_eq!(value(&key), Some(expected), "{key}");
        }
        // 規則の無い節は、尻の `:rule=` も件数の内訳も付けない。
        assert_eq!(value("sum[2:数量::none:ok]"), Some("3.1"));
        assert_eq!(value("sum_excluded[2:数量::none:ok]"), Some("3"));
        assert!(
            entries
                .iter()
                .all(|(key, _)| !key.starts_with("sum_zero[2:数量::"))
        );
        // 記録の集計の指定は、同じ指定として読み戻せる。
        let replay = alloc::format!(":check-split {}", value("totals").unwrap());
        let again = CheckSplitCommand::parse(&replay, 3).unwrap().unwrap();
        assert_eq!(again.sums(), command.sums());
    }
}
