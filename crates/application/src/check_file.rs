//! 列の検査規則だけを交換する版付きテキスト（FR-027、ADR 0008）。
use crate::row_query::RowQuery;
use alloc::string::String;

const HEADER: &str = "NeNe Ledger checks 1";
/// UTF-8 のファイル全体の上限（BOM・改行を含む）。
pub const LIMIT: usize = 1024 * 1024;

/// 規則の変換を拒んだ理由。表の検査状態はそのまま保つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckFile {
    /// 未対応の版または識別行がない。
    Version,
    /// ファイル全体の上限を超える。
    TooLarge,
    /// 検査規則または列の指定が不正。
    Invalid,
}

/// 検査欄の規則を 1 列 1 行にする。保存しても読み戻せない入力を拒む。
///
/// # Errors
/// 規則が不正、列が範囲外、または上限を超えるときは書き出さない。
pub fn encode(
    editor: &str,
    width: usize,
    encoder: Option<&crate::cp932::Cp932>,
) -> Result<String, CheckFile> {
    let body = editor.strip_prefix(":checks ").ok_or(CheckFile::Invalid)?;
    let mut text = alloc::format!("{HEADER}\n");
    for (i, part) in body.split(';').enumerate() {
        let field = if i == 0 {
            part
        } else {
            part.trim_start()
                .strip_prefix("check ")
                .ok_or(CheckFile::Invalid)?
        };
        text.push_str("field ");
        text.push_str(field);
        text.push('\n');
    }
    if body.chars().any(char::is_control) {
        return Err(CheckFile::Invalid);
    }
    decode(&text, width, encoder)?;
    Ok(text)
}

/// 読んだ規則を編集欄に戻す。検査の実行・表の変更はしない。
///
/// # Errors
/// 版違い、サイズ超過、対象表に適用できない規則を区別して返す。
pub fn decode(
    text: &str,
    width: usize,
    encoder: Option<&crate::cp932::Cp932>,
) -> Result<String, CheckFile> {
    if text.len() > LIMIT {
        return Err(CheckFile::TooLarge);
    }
    let mut lines = text.strip_prefix('\u{feff}').unwrap_or(text).lines();
    if lines.next() != Some(HEADER) {
        return Err(CheckFile::Version);
    }
    let mut editor = String::from(":checks ");
    for (i, line) in lines.enumerate() {
        let field = line.strip_prefix("field ").ok_or(CheckFile::Invalid)?;
        if i >= 32 || field.contains(';') || field.chars().any(char::is_control) {
            return Err(CheckFile::Invalid);
        }
        if i != 0 {
            editor.push_str("; check ");
        }
        editor.push_str(field);
    }
    let command = editor.replacen(":checks ", ":check ", 1);
    RowQuery::parse_with_cp932(&command, width, encoder).ok_or(CheckFile::Invalid)?;
    Ok(editor)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_file_unique_is_per_column() {
        let editor = ":checks 1 name=id required unique; check 2 unique";
        let text = encode(editor, 2, None).unwrap();
        assert_eq!(decode(&text, 2, None).unwrap(), editor);
        assert_eq!(
            encode(":checks 1 unique unique", 1, None),
            Err(CheckFile::Invalid)
        );
    }

    #[test]
    fn check_file_keeps_quoted_names_and_refuses_missing_names() {
        let editor = r#":checks 2 name="Unit ""Price""" num; check 1 name=番号; check 3 name=code one-of=A,B"#;
        let file = encode(editor, 3, None).unwrap();
        assert_eq!(decode(&file, 3, None).unwrap(), editor);
        for arg in [
            "name=",
            "name= other",
            "name=a name=b",
            "name=\"a\"b",
            "name=\"\"",
            "name=\"a",
            "name=a\"",
        ] {
            assert_eq!(
                encode(&alloc::format!(":checks 1 {arg}"), 1, None),
                Err(CheckFile::Invalid),
                "{arg}"
            );
        }
    }

    #[test]
    fn check_file_round_trip_preserves_choices_and_trailing_space() {
        let editor = ":checks 1 required regex=^A[0-9]+$; check 2 one-of=001,\"東京,大阪\",A B ";
        let file = encode(editor, 2, None).unwrap();
        assert_eq!(
            file,
            "NeNe Ledger checks 1\nfield 1 required regex=^A[0-9]+$\nfield 2 one-of=001,\"東京,大阪\",A B \n"
        );
        assert_eq!(decode(&file, 2, None).unwrap(), editor);
        let windows = alloc::format!(
            "\u{feff}{}",
            file.trim_end_matches('\n').replace('\n', "\r\n")
        );
        assert_eq!(decode(&windows, 2, None).unwrap(), editor);
        assert_eq!(decode(&file, 1, None), Err(CheckFile::Invalid));
    }

    #[test]
    fn check_file_rejects_other_commands_and_invalid_documents_as_a_whole() {
        assert_eq!(
            decode("NeNe Ledger checks 2\nfield 1 required", 1, None),
            Err(CheckFile::Version)
        );
        for tail in [
            "",
            "field 1 required\nfield 1 trim",
            "field 1 regex=[",
            "field 1 date; sort 1",
            "field 1 date\n:save",
            "field 1 required\0",
            "field 2 num\n\n",
            "field 1 one-of=A; check 2 date",
            "field 0 trim",
        ] {
            assert_eq!(
                decode(&alloc::format!("{HEADER}\n{tail}"), 2, None),
                Err(CheckFile::Invalid),
                "{tail:?}"
            );
        }
        for bad in [
            ":check 1 num",
            ":checks 1 num; filter 1 text empty",
            ":checks 1 num\nfield 2 date",
            ":checks 1 trim\r",
        ] {
            assert_eq!(encode(bad, 2, None), Err(CheckFile::Invalid));
        }
    }

    #[test]
    fn check_file_limits() {
        use core::fmt::Write;
        let mut file = alloc::format!("{HEADER}\n");
        for i in 1_usize..=32 {
            writeln!(file, "field {i} required").unwrap();
        }
        assert!(decode(&file, 33, None).is_ok());
        file.push_str("field 33 required\n");
        assert_eq!(decode(&file, 33, None), Err(CheckFile::Invalid));
        let mut exact = alloc::format!("{HEADER}\nfield 1 required");
        exact.push_str(&" ".repeat(LIMIT - exact.len() - 1));
        exact.push('\n');
        assert_eq!(
            encode(&decode(&exact, 1, None).unwrap(), 1, None).unwrap(),
            exact
        );
        exact.push('\n');
        assert_eq!(decode(&exact, 1, None), Err(CheckFile::TooLarge));
    }
}
