//! 元の行の文字列を、現在の方言の参照実装で再分割する（ADR 0038）。

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::language::Language;
use nene_ledger_core::records::Records;
use nene_ledger_core::row_shape::RowShape;
use nene_ledger_core::scanning::trails_closing_quote;
use nene_ledger_core::structure_problem::StructureProblem;
use nene_ledger_core::table_record_word::TableRecordWord;
use nene_ledger_core::table_word::TableWord;
use nene_ledger_core::text_units::TextUnits;
use nene_ledger_core::value::value;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

// UTF-8 で切り直す間だけ、JIS の構文文字と同じ番号の ASCII を交換する。
// 逆の交換も同じ処理。入力に現れ得るすべての文字を退避用の予約文字なしで保つ。
fn swap_syntax(text: &str) -> String {
    let yen = TextUnits::JisShift.syntax(b'\\');
    let overline = TextUnits::JisShift.syntax(b'~');
    text.chars()
        .map(|ch| match ch {
            '\\' => yen,
            '~' => overline,
            c if c == yen => '\\',
            c if c == overline => '~',
            other => other,
        })
        .collect()
}

/// 切り直す字と方言。JIS の構文文字は交換した字で、方言は 1 バイト単位に替える。
fn prepared(text: &str, dialect: Dialect) -> (Option<String>, Dialect) {
    let jis = dialect.units() == TextUnits::JisShift;
    (
        jis.then(|| swap_syntax(text)),
        dialect.with_units(TextUnits::SingleByte),
    )
}

/// 直した字の引用符の誤り。問題の一覧（ADR 0038）と同じ規則で、閉じない引用符（文字として読んだものを含む）を
/// 閉じた引用符の後ろの字より先に言う。誤りが無ければ `None`。
#[must_use]
pub(crate) fn quote_problem(text: &str, dialect: Dialect) -> Option<StructureProblem> {
    let (swapped, dialect) = prepared(text, dialect);
    let input = swapped.as_deref().unwrap_or(text).as_bytes();
    let mut trailing = false;
    for record in Records::new(input, dialect) {
        match record.shape() {
            RowShape::UnclosedQuote | RowShape::LiteralQuote => {
                return Some(StructureProblem::UnclosedQuote);
            }
            RowShape::Complete => {}
        }
        trailing = trailing
            || record
                .fields()
                .iter()
                .any(|&field| trails_closing_quote(input, field, &dialect));
    }
    trailing.then_some(StructureProblem::TrailingQuote)
}

/// 復号済みの文字列を行とセルへ分ける。空の欄は空のセル1つで、行を黙って消さない。
#[must_use]
pub fn record_cells(text: &str, dialect: Dialect) -> Vec<Vec<String>> {
    if text.is_empty() {
        return vec![vec![String::new()]];
    }
    let jis = dialect.units() == TextUnits::JisShift;
    let (swapped, dialect) = prepared(text, dialect);
    let input = swapped.as_deref().unwrap_or(text).as_bytes();
    Records::new(input, dialect)
        .map(|record| {
            record
                .fields()
                .iter()
                .map(|&field| {
                    let bytes = value(input, field, &dialect);
                    let decoded = String::from_utf8_lossy(&bytes);
                    if jis {
                        swap_syntax(&decoded)
                    } else {
                        decoded.into_owned()
                    }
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
    #[test]
    fn raw_record_parser_distinguishes_jis_syntax_from_literal_text() {
        let escaped = Dialect::new(Delimiter::TAB, Quoting::Backslash, b'"').unwrap();
        let text = "¥n\t\\n\t¥¥\t‾~";
        assert_eq!(
            record_cells(text, escaped.with_units(TextUnits::JisShift)),
            vec![vec!["\n", "\\n", "¥", "‾~"]]
        );
        assert_eq!(
            record_cells(text, escaped.with_units(TextUnits::ShiftJis)),
            vec![vec!["¥n", "\n", "¥¥", "‾~"]]
        );
        let quoted = Dialect::new(Delimiter::new(b'~').unwrap(), Quoting::Doubled, b'\\').unwrap();
        assert_eq!(
            record_cells("¥a‾b¥¥c¥‾\\~", quoted.with_units(TextUnits::JisShift)),
            vec![vec!["a‾b¥c", "\\~"]]
        );
    }
}
