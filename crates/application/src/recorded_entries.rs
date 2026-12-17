//! 前の実行の記録のファイル `名前.run.csv` を読んだ項目と値（ADR 0054 の決定 2・7）。
//!
//! 書くときと同じ RFC 4180 の切り出し（core の [`Records`]）で読み、項目の名前は英小文字のまま持つ。形が決まりと違えば、
//! 推し量らずに断る。版 1 の記録で、このアプリの知らない項目は持ったままにし、比べる側が「知らない項目」として並べる。

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::record::Record;
use nene_ledger_core::records::Records;
use nene_ledger_core::row_shape::RowShape;
use nene_ledger_core::value::value;

use crate::record_refusal::RecordRefusal;
use crate::run_record::{Entry, MADE_RECORD_VERSION, RECORD_VERSION, RULES_RECORD_VERSION};

/// 版の項目。記録の 1 行目。
const VERSION_KEY: &str = "record_version";

/// 版 1・2・3 の記録に必ずある項目（出力のファイルの項目は、比べないので求めない）。
const REQUIRED: [&str; 12] = [
    "app_version",
    "source_name",
    "source_bytes",
    "source_sha256",
    "unsaved_edits",
    "conditions",
    "scope",
    "totals",
    "rows_total",
    "rows_out_of_scope",
    "rows_ok",
    "rows_review",
];

/// 記録の項目と値（ファイルの順）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedEntries {
    entries: Vec<Entry>,
}

impl RecordedEntries {
    /// 記録の全文 `text`（先頭の BOM はあってもなくてもよい）を読む。
    ///
    /// # Errors
    ///
    /// 1 行目が版の項目でない・知らない版・2 列でない行・同じ項目が 2 度・必ずある項目が無い・決まった形でない値。
    pub fn parse(text: &str) -> Result<Self, RecordRefusal> {
        let body = text.strip_prefix('\u{FEFF}').unwrap_or(text);
        let dialect = Dialect::rfc4180();
        let mut entries: Vec<Entry> = Vec::new();
        let mut seen = BTreeSet::new();
        for (index, record) in Records::new(body.as_bytes(), dialect).enumerate() {
            let pair = pair(body, &record, dialect);
            if index == 0 {
                check_version(pair.as_ref())?;
            }
            let (key, item) = pair.ok_or(RecordRefusal::BadRow(index.saturating_add(1)))?;
            if !seen.insert(key.clone()) {
                return Err(RecordRefusal::RepeatedKey(key));
            }
            entries.push((key, item));
        }
        if entries.is_empty() {
            return Err(RecordRefusal::NotRecord);
        }
        let recorded = Self { entries };
        recorded.check_required()?;
        Ok(recorded)
    }

    /// 必ずある項目がそろい、版と未保存の編集の値が決まった形か。
    fn check_required(&self) -> Result<(), RecordRefusal> {
        if let Some(missing) = REQUIRED.into_iter().find(|key| self.get(key).is_none()) {
            return Err(RecordRefusal::MissingKey(missing));
        }
        if self.unsaved().is_none() {
            return Err(RecordRefusal::BadValue("unsaved_edits"));
        }
        Ok(())
    }

    /// 項目 `key` の値。無ければ `None`。
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(known, _)| known == key)
            .map(|(_, item)| item.as_str())
    }

    /// 全部の項目と値（ファイルの順）。
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// 記録した時に保存していない編集があったか（読めたときは必ず `Some`）。
    #[must_use]
    pub fn unsaved(&self) -> Option<bool> {
        match self.get("unsaved_edits") {
            Some("yes") => Some(true),
            Some("no") => Some(false),
            Some(_) | None => None,
        }
    }

    /// 記録した検査の条件の文。
    #[must_use]
    pub fn conditions(&self) -> &str {
        self.get("conditions").unwrap_or_default()
    }

    /// 記録した集計の指定（`sum 4 by 3; sum 5`。無ければ空）。
    #[must_use]
    pub fn totals(&self) -> &str {
        self.get("totals").unwrap_or_default()
    }

    /// 記録した集計の指定で、同じ集計をやり直す書き出しの命令（`:check-split sum 4 by 3`）。
    #[must_use]
    pub fn split_command(&self) -> String {
        let totals = self.totals();
        if totals.is_empty() {
            String::from(crate::check_split::COMMAND)
        } else {
            alloc::format!("{} {totals}", crate::check_split::COMMAND)
        }
    }
}

/// 1 行 `record` が項目と値の 2 列なら、その 2 つ。方言どおりに切れない・列の数が違えば `None`。
fn pair(body: &str, record: &Record, dialect: Dialect) -> Option<Entry> {
    if record.shape() != RowShape::Complete {
        return None;
    }
    let &[key, item] = record.fields() else {
        return None;
    };
    let read = |field| String::from_utf8(value(body.as_bytes(), field, &dialect)).ok();
    Some((read(key)?, read(item)?))
}

/// 1 行目 `first` が版の項目で、このアプリの知る版か。
fn check_version(first: Option<&Entry>) -> Result<(), RecordRefusal> {
    let Some((_, version)) = first.filter(|(key, _)| key == VERSION_KEY) else {
        return Err(RecordRefusal::NotRecord);
    };
    if [RECORD_VERSION, RULES_RECORD_VERSION, MADE_RECORD_VERSION].contains(&version.as_str()) {
        Ok(())
    } else {
        Err(RecordRefusal::Version(version.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_split_command::CheckSplitCommand;
    use crate::check_split_counts::CheckSplitCounts;
    use crate::check_split_form::CheckSplitForm;
    use crate::check_verdict::CheckVerdict;
    use crate::export_shape::ExportShape;
    use crate::recorded_file::RecordedFile;
    use crate::run_record::RunRecord;
    use nene_ledger_core::cell_fault::CellFault;
    use nene_ledger_core::header_rows::HeaderRows;
    use nene_ledger_core::language::Language;
    use nene_ledger_core::line_ending::LineEnding;
    use nene_ledger_core::quote_policy::QuotePolicy;

    /// 列の名前と単位の値に `:`・`]`・`=`・カンマ・引用符を含む記録の全文と、出力より前の項目。
    fn tricky() -> (String, Vec<Entry>) {
        let shape = ExportShape::new(Dialect::rfc4180(), QuotePolicy::AsNeeded, LineEnding::Lf);
        let sums = CheckSplitCommand::parse(":check-split sum 2 by 3; record", 3)
            .unwrap()
            .unwrap();
        let labels = ["a:b]", "金額=税込,\"円\"", ""].map(String::from).to_vec();
        let form = CheckSplitForm::new(
            Some(HeaderRows::single(0)),
            labels,
            Language::Japanese,
            (shape, false),
        )
        .with_sums(sums.sums().to_vec())
        .with_record();
        let mut counts = CheckSplitCounts::with_totals(form.totals()).with_faults();
        let row = ["1", "¥1,000", "J:P]Y=,x"].map(|cell| Some(String::from(cell)));
        counts.add(&CheckVerdict::Passed);
        counts.add_amounts(false, &row).unwrap();
        counts.add(&CheckVerdict::Flagged(alloc::vec![(0, CellFault::Blank)]));
        counts.add_faults(&[(0, CellFault::Blank)]);
        let run = RunRecord::new(
            RecordedFile::new(String::from("売上,2026.csv"), 9, "a".repeat(64)),
            false,
            (
                String::from(":check 1 required; filter 2 text = \"x,y\""),
                true,
            ),
        );
        let file = RecordedFile::new(String::from("o.csv"), 1, "b".repeat(64));
        let text = run.text((&counts, &form), [&file, &file]).unwrap();
        (text, run.entries(&counts, &form))
    }

    #[test]
    fn a_written_record_reads_back_key_by_key_with_tricky_labels_and_units() {
        let (text, entries) = tricky();
        let read = RecordedEntries::parse(&text).unwrap();
        assert_eq!(
            read.entries().get(..entries.len()).unwrap(),
            entries.as_slice()
        );
        assert_eq!(read.entries().len(), entries.len() + 6);
        assert_eq!(read.get("faults[1:a:b]:blank]"), Some("1"));
        assert_eq!(
            read.get("sum[2:金額=税込,\"円\":3=J:P]Y=,x:yen:ok]"),
            Some("1000")
        );
        assert_eq!(read.get("source_name"), Some("売上,2026.csv"));
        assert_eq!(
            read.conditions(),
            ":check 1 required; filter 2 text = \"x,y\""
        );
        assert_eq!(read.split_command(), ":check-split sum 2 by 3");
        assert_eq!(read.unsaved(), Some(false));
        // BOM が無くても同じに読む。
        let bare = RecordedEntries::parse(text.trim_start_matches('\u{FEFF}')).unwrap();
        assert_eq!(bare, read);
    }

    /// 版 1 の項目を全部持つ、いちばん短い記録の行（項目と値）。
    fn minimal() -> Vec<(&'static str, &'static str)> {
        alloc::vec![
            ("record_version", "1"),
            ("app_version", "1.6.0"),
            ("source_name", "a.csv"),
            ("source_bytes", "3"),
            ("source_sha256", "ab"),
            ("unsaved_edits", "no"),
            ("conditions", ":check 1 required"),
            ("scope", "all"),
            ("totals", ""),
            ("rows_total", "1"),
            ("rows_out_of_scope", "0"),
            ("rows_ok", "1"),
            ("rows_review", "0"),
        ]
    }

    fn joined(rows: &[(&str, &str)]) -> String {
        rows.iter()
            .flat_map(|(key, item)| [key, ",", item, "\r\n"])
            .collect()
    }

    #[test]
    fn a_file_that_is_not_a_record_of_a_known_form_is_refused_without_guessing() {
        let base = minimal();
        assert_eq!(RecordedEntries::parse(&joined(&base)).map(|_| ()), Ok(()));
        let without = |key: &str| {
            let rows: Vec<_> = base.iter().copied().filter(|(k, _)| *k != key).collect();
            joined(&rows)
        };
        let with = |extra: &str| alloc::format!("{}{extra}", joined(&base));
        let replaced = |key: &str, item: &'static str| {
            let rows: Vec<_> = base
                .iter()
                .map(|&(k, v)| if k == key { (k, item) } else { (k, v) })
                .collect();
            joined(&rows)
        };
        let cases = [
            (String::new(), RecordRefusal::NotRecord),
            (String::from("id,name\r\n1,a\r\n"), RecordRefusal::NotRecord),
            (String::from("record_version\r\n"), RecordRefusal::NotRecord),
            (without("record_version"), RecordRefusal::NotRecord),
            (
                replaced("record_version", "4"),
                RecordRefusal::Version(String::from("4")),
            ),
            (without("rows_ok"), RecordRefusal::MissingKey("rows_ok")),
            (
                with("rows_ok,2\r\n"),
                RecordRefusal::RepeatedKey(String::from("rows_ok")),
            ),
            (with("faults[1:a:blank],1,2\r\n"), RecordRefusal::BadRow(14)),
            (with("\r\n"), RecordRefusal::BadRow(14)),
            (with("\"faults[1:a:blank],1\r\n"), RecordRefusal::BadRow(14)),
            (
                replaced("unsaved_edits", "maybe"),
                RecordRefusal::BadValue("unsaved_edits"),
            ),
        ];
        for (text, refusal) in cases {
            assert_eq!(RecordedEntries::parse(&text), Err(refusal), "{text}");
        }
        // 規則のある集計を含む版 2 の記録も読む（ADR 0055 の追記）。
        let ruled = RecordedEntries::parse(&replaced("record_version", "2")).unwrap();
        assert_eq!(ruled.get("record_version"), Some("2"));
        // 手順と式の列の項目を含む版 3 の記録も読む（ADR 0054 の追記 #1410）。
        let made = RecordedEntries::parse(&replaced("record_version", "3")).unwrap();
        assert_eq!(made.get("record_version"), Some("3"));
        // 版 1 の後の版が足した項目は、知らないまま持つ（比べる側が並べる）。
        let newer = RecordedEntries::parse(&with("formula_version,3\r\n")).unwrap();
        assert_eq!(newer.get("formula_version"), Some("3"));
    }

    #[test]
    fn refusals_name_the_file_and_the_item() {
        let shown = RecordRefusal::MissingKey("rows_ok").sentence(Language::Japanese, "a.run.csv");
        assert_eq!(
            shown,
            "a.run.csv に項目 rows_ok がありません。比べていません"
        );
        let version =
            RecordRefusal::Version(String::from("2")).sentence(Language::English, "a.run.csv");
        assert_eq!(
            version,
            "a.run.csv is record format version 2, which this app cannot compare"
        );
    }
}
