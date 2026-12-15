//! 同じコピー範囲を、全セル文字列書式のHTML表にする（CLIP-01）。

use alloc::string::String;
use core::ops::RangeInclusive;

use crate::bounded_text::append;

/// 値を変えずにHTMLへ逃がす。生成中に上限で止め、部分表を返さない。
pub(crate) fn table_html<'rows, Row, Cell, Text>(
    rows: &'rows [Row],
    columns: &[RangeInclusive<usize>],
    limit: usize,
    cell: Cell,
) -> Option<String>
where
    Cell: Fn(&'rows Row, usize) -> Text,
    Text: AsRef<str>,
{
    let mut html = String::new();
    append(
        &mut html,
        "<table xmlns:x=\"urn:schemas-microsoft-com:office:excel\">",
        limit,
    )?;
    for row in rows {
        append(&mut html, "<tr>", limit)?;
        for column in columns.iter().cloned().flatten() {
            append(
                &mut html,
                "<td style=\"mso-number-format:'\\@';white-space:pre-wrap\" x:str=\"",
                limit,
            )?;
            let cell = cell(row, column);
            // Excelは表示用HTMLの空白を畳む。値属性にも同じ文字列を置き、タブ・改行・前後空白を保つ。
            escape(&mut html, cell.as_ref(), limit)?;
            append(&mut html, "\">", limit)?;
            escape(&mut html, cell.as_ref(), limit)?;
            append(&mut html, "</td>", limit)?;
        }
        append(&mut html, "</tr>", limit)?;
    }
    append(&mut html, "</table>", limit)?;
    Some(html)
}

fn escape(html: &mut String, cell: &str, limit: usize) -> Option<()> {
    for character in cell.chars() {
        let mut encoded = [0_u8; 4];
        let escaped = match character {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' => "&gt;",
            '"' => "&quot;",
            '\'' => "&#39;",
            '\t' => "&#9;",
            '\r' => "&#13;",
            '\n' => "&#10;",
            _ => character.encode_utf8(&mut encoded),
        };
        append(html, escaped, limit)?;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table_html(
        rows: &[&[String]],
        columns: &[RangeInclusive<usize>],
        limit: usize,
    ) -> Option<String> {
        super::table_html(rows, columns, limit, |row, column| {
            row.get(column).map_or("", String::as_str)
        })
    }
    use alloc::vec;
    use alloc::vec::Vec;

    #[test]
    fn html_copy_preserves_values_and_escapes_markup_without_guessing_types() {
        let cells: Vec<String> = [
            "0012",
            "12345678901234567890",
            "2026-12-03",
            "=1+1",
            "<>&\"'\t\r\n日本語",
        ]
        .map(String::from)
        .into();
        let html = table_html(&[&cells], core::slice::from_ref(&(0..=5)), 4096).unwrap();
        assert_eq!(html.matches("mso-number-format:'\\@'").count(), 6);
        for value in &cells[..4] {
            assert!(html.contains(value));
        }
        assert!(html.contains("x:str=\"&lt;&gt;&amp;&quot;&#39;&#9;&#13;&#10;日本語\""));
        assert_eq!(
            html.matches("&lt;&gt;&amp;&quot;&#39;&#9;&#13;&#10;日本語")
                .count(),
            2
        );
        assert!(html.ends_with(
            "<td style=\"mso-number-format:'\\@';white-space:pre-wrap\" x:str=\"\"></td></tr></table>"
        ));
    }

    #[test]
    fn html_copy_uses_the_given_column_order_and_has_an_exact_byte_limit() {
        let cells = vec![String::from("零"), String::from("one"), String::from("two")];
        let html = table_html(&[&cells, &[]], &[2..=2, 0..=0], 4096).unwrap();
        assert!(html.find("two").unwrap() < html.find('零').unwrap());
        assert_eq!(html.matches("<td ").count(), 4);
        assert_eq!(
            table_html(&[&cells, &[]], &[2..=2, 0..=0], html.len()),
            Some(html.clone())
        );
        assert_eq!(
            table_html(&[&cells, &[]], &[2..=2, 0..=0], html.len() - 1),
            None
        );
        assert_eq!(
            table_html(&[&cells], core::slice::from_ref(&(0..=0)), 0),
            None
        );
    }
}
