//! `COMPOUND_TEXT` を読む（ADR 0026・GitHub Issue #749）。X を呼ばない。
//!
//! UTF-8 を話さない XIM サーバの文字列。ここで読めるのは、表の要らない範囲だけ：ASCII・ISO 8859-1・JIS X 0201 の
//! 片仮名・UTF-8 の区間（`ESC % G`）。JIS X 0208 などの表が要る集合の字が来たら `None`（化けた字を欄に入れない）。

use crate::ct_charset::CtCharset;

/// エスケープ。
const ESCAPE: u8 = 0x1b;
/// UTF-8 の区間の終わり（`ESC % @`）。
const UTF8_END: [u8; 3] = [ESCAPE, b'%', b'@'];

/// 読んでいる途中の状態。左半分（GL）と右半分（GR）の集合と、読めた字。
#[derive(Debug)]
struct Reading {
    left: CtCharset,
    right: CtCharset,
    text: String,
}

impl Reading {
    /// 字 1 バイトを読む。制御の字（空白・改行など）はそのまま。
    fn byte(&mut self, byte: u8) -> Option<()> {
        let character = if byte < 0x20 || byte == 0x7f {
            Some(char::from(byte))
        } else if byte < 0x80 {
            self.left.character(byte, false)
        } else if byte < 0xa0 {
            // C1 の制御（0x80〜0x9F）は字ではない。
            None
        } else {
            self.right.character(byte & 0x7f, true)
        };
        self.text.push(character?);
        Some(())
    }

    /// エスケープの後ろ `rest` を読み、使ったバイト数を返す。
    fn escape(&mut self, rest: &[u8]) -> Option<usize> {
        match (rest.first()?, rest.get(1)?) {
            (b'%', b'G') => self
                .utf8(rest.get(2..)?)
                .and_then(|used| used.checked_add(2)),
            (b'(', last) => {
                self.left = CtCharset::of_94(*last);
                Some(2)
            }
            (b')', last) => {
                self.right = CtCharset::of_94(*last);
                Some(2)
            }
            (b'-', last) => {
                self.right = CtCharset::of_96(*last);
                Some(2)
            }
            (b'$', side) => self.multibyte(*side, rest.get(2).is_some()),
            _ => None,
        }
    }

    /// 2 バイト以上の集合の呼び出し（`ESC $ ( F`・`ESC $ ) F`）。表が無いので、その側を読めない集合にする。
    fn multibyte(&mut self, side: u8, complete: bool) -> Option<usize> {
        match (side, complete) {
            (b'(', true) => self.left = CtCharset::Unsupported,
            (b')', true) => self.right = CtCharset::Unsupported,
            _ => return None,
        }
        Some(3)
    }

    /// UTF-8 の区間。終わりの印までを読み、印も含めて使ったバイト数を返す。印が無ければ最後まで。
    fn utf8(&mut self, rest: &[u8]) -> Option<usize> {
        let end = rest
            .windows(UTF8_END.len())
            .position(|window| window == UTF8_END);
        let body = rest.get(..end.unwrap_or(rest.len()))?;
        self.text.push_str(core::str::from_utf8(body).ok()?);
        Some(end.map_or(rest.len(), |end| end.saturating_add(UTF8_END.len())))
    }
}

/// `COMPOUND_TEXT` の `bytes` を読む。読めない並びがあれば `None`。
pub(crate) fn decode(bytes: &[u8]) -> Option<String> {
    let mut reading = Reading {
        left: CtCharset::Ascii,
        right: CtCharset::Latin1,
        text: String::new(),
    };
    let mut rest = bytes;
    while let Some((&byte, tail)) = rest.split_first() {
        rest = if byte == ESCAPE {
            tail.get(reading.escape(tail)?..)?
        } else {
            reading.byte(byte)?;
            tail
        };
    }
    Some(reading.text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_latin1_and_controls_are_read_without_escapes() {
        assert_eq!(decode(b"a b\tc\n").as_deref(), Some("a b\tc\n"));
        assert_eq!(decode(&[b'c', 0xe9]).as_deref(), Some("cé"));
        assert_eq!(decode(b"").as_deref(), Some(""));
        // C1 の制御は右半分の字ではない。
        assert_eq!(decode(&[0x85]), None);
    }

    #[test]
    fn a_utf8_segment_is_read_until_its_end_mark() {
        let mut bytes = b"a\x1b%G".to_vec();
        bytes.extend_from_slice("日本語😀".as_bytes());
        bytes.extend_from_slice(b"\x1b%@b");
        assert_eq!(decode(&bytes).as_deref(), Some("a日本語😀b"));
        // 終わりの印が無ければ最後まで。壊れた UTF-8 は読めない。
        assert_eq!(decode(b"\x1b%Gabc").as_deref(), Some("abc"));
        assert_eq!(decode(b"\x1b%G\xff\x1b%@"), None);
    }

    #[test]
    fn halfwidth_kana_is_read_on_either_side() {
        assert_eq!(decode(b"\x1b)I\xb1\xb2").as_deref(), Some("ｱｲ"));
        assert_eq!(decode(b"\x1b(I12\x1b(Ba").as_deref(), Some("ｱｲa"));
        assert_eq!(decode(b"\x1b(I\x60"), None);
    }

    #[test]
    fn charsets_that_need_a_table_are_refused() {
        // JIS X 0208 の「あ」（GL と GR）。
        assert_eq!(decode(b"\x1b$(B\x24\x22"), None);
        assert_eq!(decode(b"\x1b$)B\xa4\xa2"), None);
        // ISO 8859-2 の右半分。
        assert_eq!(decode(b"\x1b-B\xa1"), None);
        // 表の要る集合を呼び出しても、ASCII に戻した後は読める。右半分だけなら左半分は読める。
        assert_eq!(decode(b"\x1b$(B\x1b(Bok").as_deref(), Some("ok"));
        assert_eq!(decode(b"\x1b$)Bok").as_deref(), Some("ok"));
        // 途中で切れたエスケープ・知らないエスケープ。
        assert_eq!(decode(b"\x1b"), None);
        assert_eq!(decode(b"\x1b$("), None);
        assert_eq!(decode(b"\x1b%/1"), None);
    }
}
