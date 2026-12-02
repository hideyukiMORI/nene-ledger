//! 元の行の文字列を、現在の方言の参照実装で再分割する（ADR 0038）。

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::records::Records;
use nene_ledger_core::text_units::TextUnits;
use nene_ledger_core::value::value;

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

/// 元の行の編集で知らせる文言。
#[must_use]
pub fn record_message(notice: crate::record_notice::RecordNotice) -> String {
    use crate::record_notice::RecordNotice;
    match notice {
        RecordNotice::NoSource => {
            String::from("足した行には元の文字列がありません。保存してから直してください")
        }
        RecordNotice::NeedsSave => {
            String::from("この行か列の並びに変更があります。保存してから元の行を直してください")
        }
        RecordNotice::Unread => String::from("元の行を読めませんでした"),
        RecordNotice::Cut => String::from(
            "長い行は全体を直せません。引用符が閉じない場合は「文字として読む」で開き直してください",
        ),
        RecordNotice::Malformed => {
            String::from("読めないバイトがあります。文字コードを選び直してから直してください")
        }
        RecordNotice::Applied(rows) => {
            alloc::format!("元の行を読み直しました（{rows} 行） · Ctrl+Z で戻せます")
        }
    }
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
}
