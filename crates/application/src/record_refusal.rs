//! 前の実行の記録を比べずに断る理由（ADR 0054 の決定 2・7）。推し量って比べることはしない。

use alloc::string::{String, ToString};
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_compare_word::PaletteCompareWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 記録のファイルを読めても、比べられない理由。閉じた集合。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordRefusal {
    /// 1 行目が `record_version` の項目でない（実行の記録ではない）。
    NotRecord,
    /// その行（1 始まり）が、項目と値の 2 列になっていない。
    BadRow(usize),
    /// 版 1 の記録に必ずある項目が無い。
    MissingKey(&'static str),
    /// 同じ項目が 2 度ある。
    RepeatedKey(String),
    /// 項目の値が、決まった形でない（`unsaved_edits` が `yes`・`no` でないなど）。
    BadValue(&'static str),
    /// このアプリの知らない記録の形の版。
    Version(String),
}

impl RecordRefusal {
    /// 記録のファイルの名前 `name`（フォルダを含まない）で言う、断る文。
    #[must_use]
    pub fn sentence(&self, language: Language, name: &str) -> String {
        let fill = |word, arguments: &[&str]| {
            wording::fill(
                language,
                Word::Palette(PaletteWord::Compare(word)),
                arguments,
            )
        };
        match self {
            Self::NotRecord => fill(PaletteCompareWord::NotRecord, &[name]),
            Self::BadRow(row) => fill(PaletteCompareWord::BadRow, &[name, &row.to_string()]),
            Self::MissingKey(key) => fill(PaletteCompareWord::MissingKey, &[name, key]),
            Self::RepeatedKey(key) => fill(PaletteCompareWord::RepeatedKey, &[name, key]),
            Self::BadValue(key) => fill(PaletteCompareWord::BadValue, &[name, key]),
            Self::Version(version) => fill(PaletteCompareWord::Version, &[name, version]),
        }
    }
}
