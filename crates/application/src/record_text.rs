//! 元の行の文字列を、現在の方言の参照実装で再分割する（ADR 0038）。

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::language::Language;
use nene_ledger_core::records::Records;
use nene_ledger_core::table_record_word::TableRecordWord;
use nene_ledger_core::table_word::TableWord;
use nene_ledger_core::text_units::TextUnits;
use nene_ledger_core::value::value;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 復号済みの文字列を行とセルへ分ける。空の欄は空のセル1つで、行を黙って消さない。
#[must_use]
pub fn record_cells(text: &str, dialect: Dialect) -> Vec<Vec<String>> {
    if text.is_empty() {
        return vec![vec![String::new()]];
    }
    let dialect = dialect.with_units(TextUnits::SingleByte);
    Records::new(text.as_bytes(), dialect)
        .map(|record| {
            record
                .fields()
                .iter()
                .map(|&field| {
                    String::from_utf8_lossy(&value(text.as_bytes(), field, &dialect)).into_owned()
                })
                .collect()
        })
        .collect()
}

/// 元の行の編集で知らせる、言語 `language` での文言。
#[must_use]
pub fn record_message_in(language: Language, notice: crate::record_notice::RecordNotice) -> String {
    use crate::record_notice::RecordNotice;
    let rows = match notice {
        RecordNotice::Applied(rows) => alloc::format!("{rows}"),
        RecordNotice::NoSource
        | RecordNotice::NeedsSave
        | RecordNotice::Unread
        | RecordNotice::Cut
        | RecordNotice::Malformed => String::new(),
    };
    let word = match notice {
        RecordNotice::NoSource => TableRecordWord::NoSource,
        RecordNotice::NeedsSave => TableRecordWord::NeedsSave,
        RecordNotice::Unread => TableRecordWord::Unread,
        RecordNotice::Cut => TableRecordWord::TooLong,
        RecordNotice::Malformed => TableRecordWord::Malformed,
        RecordNotice::Applied(_) => TableRecordWord::Applied,
    };
    wording::fill(language, Word::Table(TableWord::Record(word)), &[&rows])
}

#[cfg(test)]
mod tests {
    use super::*;
    use nene_ledger_core::delimiter::Delimiter;
    use nene_ledger_core::quoting::Quoting;

    #[test]
    fn raw_record_parser_preserves_values_and_empty_records() {
        assert_eq!(
            record_cells("\"a\r\nb\",001\n\n", Dialect::rfc4180()),
            vec![vec!["a\r\nb", "001"], vec![""]]
        );
        assert_eq!(record_cells("", Dialect::rfc4180()), vec![vec![""]]);
    }

    #[test]
    fn raw_record_parser_uses_current_delimiter_and_quoting_on_decoded_text() {
        let dialect = Dialect::new(Delimiter::TAB, Quoting::Plain, b'"')
            .unwrap()
            .with_units(TextUnits::Utf16Le);
        assert_eq!(
            record_cells("\"あ\"\t001", dialect),
            vec![vec!["\"あ\"", "001"]]
        );
    }

    #[test]
    fn the_message_is_said_in_the_display_language() {
        use crate::record_notice::RecordNotice;
        assert_eq!(
            record_message_in(Language::Japanese, RecordNotice::Applied(2)),
            "元の行を切り分け直しました（2 行 · Ctrl+Z で戻す）"
        );
        assert_eq!(
            record_message_in(Language::Japanese, RecordNotice::Unread),
            "元の行を読めませんでした"
        );
        assert_eq!(
            record_message_in(Language::English, RecordNotice::Applied(2)),
            "Re-read the original row (rows: 2) · Ctrl+Z to undo"
        );
        assert_eq!(
            record_message_in(Language::Spanish, RecordNotice::Unread),
            "No se pudo leer la fila original"
        );
    }
}
