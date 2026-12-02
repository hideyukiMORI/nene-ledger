//! WindowsのHTMLクリップボード包み。位置はUTF-8のバイト数（CLIP-01）。

const PREFIX: &str = "<html xmlns:x=\"urn:schemas-microsoft-com:office:excel\"><head><meta charset=\"utf-8\"></head><body><!--StartFragment-->";
const SUFFIX: &str = "<!--EndFragment--></body></html>";

/// HTML表を `CF_HTML` へ包む。終端NULはOSへ置く側が付ける。
pub(crate) fn encode(fragment: &str) -> String {
    let start_html = header(0, 0, 0, 0).len();
    let start_fragment = start_html + PREFIX.len();
    let end_fragment = start_fragment + fragment.len();
    let end_html = end_fragment + SUFFIX.len();
    let mut text = header(start_html, end_html, start_fragment, end_fragment);
    text.push_str(PREFIX);
    text.push_str(fragment);
    text.push_str(SUFFIX);
    text
}

fn header(start: usize, end: usize, first: usize, last: usize) -> String {
    format!(
        "Version:1.0\r\nStartHTML:{start:010}\r\nEndHTML:{end:010}\r\nStartFragment:{first:010}\r\nEndFragment:{last:010}\r\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_clipboard_offsets_are_utf8_bytes_and_exclude_the_terminator() {
        let fragment = "<table><tr><td>日本語 &amp; 😀</td></tr></table>";
        let text = encode(fragment);
        let offset = |name: &str| -> usize {
            text.lines()
                .find_map(|line| line.strip_prefix(name))
                .unwrap()
                .parse()
                .unwrap()
        };
        let (start, end) = (offset("StartHTML:"), offset("EndHTML:"));
        let (first, last) = (offset("StartFragment:"), offset("EndFragment:"));
        assert_eq!(&text[first..last], fragment);
        assert!(
            text[start..end]
                .starts_with("<html xmlns:x=\"urn:schemas-microsoft-com:office:excel\">")
        );
        assert!(text[start..end].ends_with("</html>"));
        assert_eq!(end, text.len());
        assert!(text[..first].ends_with("<!--StartFragment-->"));
        assert!(text[last..].starts_with("<!--EndFragment-->"));
        assert!(!text.contains('\0'));
    }
}
