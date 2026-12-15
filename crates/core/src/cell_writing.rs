//! 編集したセルを、保存で原本の方言どおりに書く規則（ADR 0024 の決定 4）。

use alloc::string::String;

use crate::dialect::Dialect;
use crate::line_ending::LineEnding;
use crate::quoting::Quoting;

/// 出力の先頭セルの値を、読み直しでファイルの BOM として落とさないために引用するか。
#[must_use]
pub fn needs_bom_quote(first_cell: bool, text: &str) -> bool {
    first_cell && text.starts_with('\u{feff}')
}

/// 編集したセルを書けない理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellWriteFailure {
    /// 引用符も \\ も特別に扱わない方言（`Quoting::Plain`）で、値が区切りか改行を含む。
    NeedsQuoting,
    /// 処理の途中で中止を求められた。
    Stopped,
}

/// 値 `value` を、方言 `dialect` のセルとして書いた文字列（符号化の前）。
///
/// - 引用の方言（`Doubled` / `QuotedBackslash`）では、原本のセルが引用されていたら（`was_quoted`）引用のまま書く。
///   引用されていなければ、区切り・引用符・改行を含むときだけ引用する（施主の判断 1）
/// - セルの中の改行（`\r\n`・`\r`・`\n`）は、その行の終わり方 `line_break` に揃える（施主の判断 2）。
///   終わり方の無い最後の行では `\n`
/// - `Backslash` の方言では、`\`・タブ・改行・区切りをバックスラッシュで逃がす（読み方の `value` の逆）
///
/// # Errors
///
/// `Plain` の方言で、値が区切りか改行を含むとき [`CellWriteFailure::NeedsQuoting`]。
pub fn written_cell(
    input: &str,
    was_quoted: bool,
    dialect: &Dialect,
    line_break: LineEnding,
) -> Result<String, CellWriteFailure> {
    written_cell_checked(input, was_quoted, (dialect, line_break), &|| false)
}

/// 同じ引用規則を使い、長いセルの処理中にも中止を確かめる。
///
/// # Errors
/// 引用不能または中止。中止時は部分的な文字列を返さない。
pub fn written_cell_checked(
    input: &str,
    was_quoted: bool,
    (dialect, line_break): (&Dialect, LineEnding),
    stopped: &dyn Fn() -> bool,
) -> Result<String, CellWriteFailure> {
    let normalized = normalized_value_checked(input, dialect, line_break, stopped)?;
    let value = normalized.as_ref();
    let delimiter = dialect.units().syntax(dialect.delimiter().byte());
    let quote = dialect.units().syntax(dialect.quote());
    let mut needs_quote = was_quoted;
    for part in crate::text_chunks::chunks(value) {
        check(stopped)?;
        let has_break = part.contains(['\r', '\n']);
        if dialect.quoting() == Quoting::Plain && (has_break || part.contains(delimiter)) {
            return Err(CellWriteFailure::NeedsQuoting);
        }
        needs_quote |= has_break || part.contains([delimiter, quote]);
    }
    let quoted = needs_quote
        && matches!(
            dialect.quoting(),
            Quoting::Doubled | Quoting::QuotedBackslash
        );
    let mut out = String::with_capacity(value.len().saturating_add(2));
    check(stopped)?;
    if quoted {
        out.push(quote);
    }
    for part in crate::text_chunks::chunks(value) {
        check(stopped)?;
        if !quoted && dialect.quoting() != Quoting::Backslash {
            out.push_str(part);
            continue;
        }
        append_part(&mut out, part, *dialect);
    }
    if quoted {
        out.push(quote);
    }
    check(stopped)?;
    Ok(out)
}

/// 保存のセル値。引用の前に改行を方言と行終端へ揃える（書込みと成功後の基準が共有する）。
#[must_use]
pub fn normalized_value<'a>(
    value: &'a str,
    dialect: &Dialect,
    line_break: LineEnding,
) -> alloc::borrow::Cow<'a, str> {
    // 中止を要求しない呼出しで失敗する経路は無い。
    normalized_value_checked(value, dialect, line_break, &|| false)
        .unwrap_or(alloc::borrow::Cow::Borrowed(value))
}

/// 改行の正規化中にも中止を確かめる。
///
/// # Errors
/// 中止時は部分値を返さない。
pub fn normalized_value_checked<'a>(
    value: &'a str,
    dialect: &Dialect,
    line_break: LineEnding,
    stopped: &dyn Fn() -> bool,
) -> Result<alloc::borrow::Cow<'a, str>, CellWriteFailure> {
    check(stopped)?;
    if dialect.quoting() == Quoting::Plain {
        return Ok(alloc::borrow::Cow::Borrowed(value));
    }
    let mut has_break = false;
    for part in crate::text_chunks::chunks(value) {
        check(stopped)?;
        has_break |= part.contains(['\r', '\n']);
    }
    if !has_break {
        return Ok(alloc::borrow::Cow::Borrowed(value));
    }
    let ending = if dialect.quoting() == Quoting::Backslash {
        LineEnding::Lf
    } else {
        line_break
    };
    broken(value, ending, stopped).map(alloc::borrow::Cow::Owned)
}

fn check(stopped: &dyn Fn() -> bool) -> Result<(), CellWriteFailure> {
    if stopped() {
        Err(CellWriteFailure::Stopped)
    } else {
        Ok(())
    }
}

/// 改行を`line_break`へ揃える。CRLFは1個と数え、改行以外の文字を保持する。
/// 保存と入力欄コピーで同じ正規化を使う。
#[must_use]
pub fn normalized_line_breaks(value: &str, line_break: LineEnding) -> String {
    // 中止を要求しない呼出しで失敗する経路は無い。
    broken(value, line_break, &|| false).unwrap_or_else(|_stopped| String::from(value))
}

/// CRLFを区間境界で分断しても1個の改行として数える。
fn broken(
    value: &str,
    line_break: LineEnding,
    stopped: &dyn Fn() -> bool,
) -> Result<String, CellWriteFailure> {
    let wanted = match line_break {
        LineEnding::CrLf => "\r\n",
        LineEnding::Cr => "\r",
        LineEnding::Lf | LineEnding::EndOfInput => "\n",
    };
    let mut out = String::with_capacity(value.len());
    let mut after_cr = false;
    for part in crate::text_chunks::chunks(value) {
        check(stopped)?;
        for character in part.chars() {
            if character == '\n' && after_cr {
                after_cr = false;
                continue;
            }
            after_cr = character == '\r';
            if matches!(character, '\r' | '\n') {
                out.push_str(wanted);
            } else {
                out.push(character);
            }
        }
    }
    check(stopped)?;
    Ok(out)
}

fn append_part(out: &mut String, part: &str, dialect: Dialect) {
    let quote = dialect.units().syntax(dialect.quote());
    let escape = dialect.units().syntax(b'\\');
    match dialect.quoting() {
        Quoting::Doubled => {
            for piece in part.split_inclusive(quote) {
                out.push_str(piece);
                if piece.ends_with(quote) {
                    out.push(quote);
                }
            }
        }
        Quoting::QuotedBackslash => {
            for character in part.chars() {
                if character == quote || character == escape {
                    out.push(escape);
                }
                out.push(character);
            }
        }
        Quoting::Backslash => {
            for character in part.chars() {
                append_backslashed(
                    out,
                    character,
                    dialect.units().syntax(dialect.delimiter().byte()),
                    escape,
                );
            }
        }
        Quoting::Plain => out.push_str(part),
    }
}

fn append_backslashed(out: &mut String, character: char, delimiter: char, escape: char) {
    let code = match character {
        '\t' => 't',
        '\n' => 'n',
        '\r' => 'r',
        other if other == delimiter || other == escape => other,
        other => {
            out.push(other);
            return;
        }
    };
    out.push(escape);
    out.push(code);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delimiter::Delimiter;

    fn dialect(quoting: Quoting, delimiter: u8) -> Dialect {
        Dialect::new(Delimiter::new(delimiter).unwrap(), quoting, b'"').unwrap()
    }

    fn written(
        value: &str,
        was_quoted: bool,
        quoting: Quoting,
    ) -> Result<String, CellWriteFailure> {
        written_cell(value, was_quoted, &dialect(quoting, b','), LineEnding::CrLf)
    }

    #[test]
    fn doubled_quotes_only_when_needed_or_when_the_original_was_quoted() {
        assert_eq!(written("abc", false, Quoting::Doubled).unwrap(), "abc");
        assert_eq!(written("abc", true, Quoting::Doubled).unwrap(), "\"abc\"");
        assert_eq!(written("a,b", false, Quoting::Doubled).unwrap(), "\"a,b\"");
        assert_eq!(
            written("say \"hi\"", false, Quoting::Doubled).unwrap(),
            "\"say \"\"hi\"\"\""
        );
        assert_eq!(written("", true, Quoting::Doubled).unwrap(), "\"\"");
        assert_eq!(written("", false, Quoting::Doubled).unwrap(), "");
        assert_eq!(
            written(" 0012 ", false, Quoting::Doubled).unwrap(),
            " 0012 "
        );
    }

    #[test]
    fn line_breaks_follow_the_row() {
        assert_eq!(
            written("a\nb\r\nc\rd", false, Quoting::Doubled).unwrap(),
            "\"a\r\nb\r\nc\r\nd\""
        );
        let lf = written_cell(
            "a\r\nb",
            false,
            &dialect(Quoting::Doubled, b','),
            LineEnding::Lf,
        );
        assert_eq!(lf.unwrap(), "\"a\nb\"");
        let last = written_cell(
            "a\nb",
            false,
            &dialect(Quoting::Doubled, b','),
            LineEnding::EndOfInput,
        );
        assert_eq!(last.unwrap(), "\"a\nb\"");
    }

    #[test]
    fn quoted_backslash_escapes_quotes_and_backslashes() {
        assert_eq!(
            written("a\\b", false, Quoting::QuotedBackslash).unwrap(),
            "a\\b"
        );
        assert_eq!(
            written("a\"b\\", false, Quoting::QuotedBackslash).unwrap(),
            "\"a\\\"b\\\\\""
        );
    }

    #[test]
    fn backslash_and_plain_dialects() {
        let tsv = dialect(Quoting::Backslash, b'\t');
        let escaped = written_cell("a\tb\\c\r\nd", false, &tsv, LineEnding::CrLf);
        assert_eq!(escaped.unwrap(), "a\\tb\\\\c\\nd");
        let plain = dialect(Quoting::Plain, b'\t');
        assert_eq!(
            written_cell("a b", false, &plain, LineEnding::Lf).unwrap(),
            "a b"
        );
        assert_eq!(
            written_cell("a\tb", false, &plain, LineEnding::Lf),
            Err(CellWriteFailure::NeedsQuoting)
        );
        assert_eq!(
            written_cell("a\nb", false, &plain, LineEnding::Lf),
            Err(CellWriteFailure::NeedsQuoting)
        );
    }
    #[test]
    fn a_crlf_across_a_chunk_boundary_is_one_break_before_quoting() {
        let prefix = "a".repeat(16 * 1024 - 1);
        let value = alloc::format!("{prefix}\r\n漢\rZ\n\"\\");
        let format = dialect(Quoting::Doubled, b',');
        let expected = alloc::format!("\"{prefix}\n漢\nZ\n\"\"\\\"");
        assert_eq!(
            written_cell_checked(&value, false, (&format, LineEnding::Lf), &|| false),
            Ok(expected)
        );
        let chunks: alloc::vec::Vec<_> = crate::text_chunks::chunks(&value).collect();
        assert_eq!(chunks.concat(), value);
        assert!(chunks.iter().all(|part| part.len() <= 16 * 1024));
    }

    #[test]
    fn large_quoted_unquoted_and_normalized_values_can_stop_inside_the_value() {
        for (value, quoting) in [
            ("a".repeat(128 * 1024), Quoting::Doubled),
            ("a\"".repeat(64 * 1024), Quoting::Doubled),
            ("a\r\n".repeat(64 * 1024), Quoting::Backslash),
        ] {
            // 20回目は事前走査を通過し、前2例では出力、改行例ではbrokenの途中。
            let calls = core::cell::Cell::new(0_u32);
            let stopped = || {
                calls.set(calls.get() + 1);
                calls.get() >= 20
            };
            assert_eq!(
                written_cell_checked(
                    &value,
                    false,
                    (&dialect(quoting, b','), LineEnding::CrLf),
                    &stopped
                ),
                Err(CellWriteFailure::Stopped)
            );
            assert_eq!(calls.get(), 20);
        }
    }
}
