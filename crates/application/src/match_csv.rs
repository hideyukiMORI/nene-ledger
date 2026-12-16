//! 例外のCSV出力。一意な変更は対で、重複と欠損は一行ずつ書く。

use crate::{
    match_detail::MatchDetail, match_entry::MatchEntry, match_record::MatchRecord,
    match_report::name, match_spec::MatchSpec,
};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use nene_ledger_core::{
    dialect::Dialect, language::Language, line_ending::LineEnding, plan_sink::PlanSink,
    quote_policy::QuotePolicy, row_export::exported_row_checked, row_id::RowId,
};

/// 既存の保存用の書き先に一行ずつ渡す。中止時に false を返す。
pub fn write(
    entries: &[MatchEntry],
    (spec, labels): (&MatchSpec, &[[String; 2]]),
    language: Language,
    (sink, stop): (&mut dyn PlanSink, &dyn Fn() -> bool),
) -> bool {
    let mut header = [
        "reason",
        "left_source_row",
        "right_source_row",
        "left_table_row",
        "right_table_row",
    ]
    .map(String::from)
    .to_vec();
    for (index, [left, right]) in labels.iter().enumerate() {
        let n = index.saturating_add(1);
        if index < spec.keys() {
            header.push(format!("key{n}:{left}={right}"));
            header.push(format!("key{n}_present"));
        } else {
            header.push(format!("left{n}:{left}"));
            header.push(format!("right{n}:{right}"));
            header.push(format!("left{n}_present"));
            header.push(format!("right{n}_present"));
            header.push(format!("changed{n}"));
        }
    }
    if !emit(&header, sink, stop) {
        return false;
    }
    for detail in MatchDetail::exceptions(entries) {
        if stop() {
            return false;
        }
        let Some((entry, records)) = detail.resolve(entries) else {
            return false;
        };
        let mut values = fields(entry, records, language);
        append_values(
            &mut values,
            records,
            spec.columns().len().saturating_sub(spec.keys()),
        );
        if !emit(&values, sink, stop) {
            return false;
        }
    }
    !stop()
}

fn fields(
    entry: &MatchEntry,
    records: [Option<&MatchRecord>; 2],
    language: Language,
) -> Vec<String> {
    let mut fields = alloc::vec![String::from(name(language, entry.kind.label()))];
    for record in records {
        fields.push(match record.map(|r| r.row) {
            Some(RowId::Source(n)) => n.saturating_add(1).to_string(),
            Some(RowId::Added(_)) | None => String::new(),
        });
    }
    for record in records {
        fields.push(
            record
                .map(|r| r.line.saturating_add(1).to_string())
                .unwrap_or_default(),
        );
    }
    for key in &entry.key {
        fields.push(key.clone().unwrap_or_default());
        fields.push(key.is_some().to_string());
    }
    fields
}

fn append_values(out: &mut Vec<String>, records: [Option<&MatchRecord>; 2], count: usize) {
    for index in 0..count {
        let pair = records.map(|record| {
            record
                .and_then(|r| r.values.get(index))
                .and_then(Option::as_deref)
        });
        out.extend(pair.map(|s| String::from(s.unwrap_or_default())));
        out.extend(pair.map(|s| s.is_some().to_string()));
        let [left, right] = pair;
        out.push(if records.iter().all(Option::is_some) {
            (left != right).to_string()
        } else {
            String::new()
        });
    }
}

fn emit(fields: &[String], sink: &mut dyn PlanSink, stop: &dyn Fn() -> bool) -> bool {
    let Ok(line) = exported_row_checked(
        fields,
        (&Dialect::rfc4180(), QuotePolicy::AsNeeded),
        LineEnding::CrLf,
        stop,
    ) else {
        return false;
    };
    sink.text(&line);
    sink.text("\r\n");
    !sink.stopped()
}
