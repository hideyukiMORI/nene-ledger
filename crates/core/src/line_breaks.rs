//! バイト列の物理的な改行の数え（GitHub Issue #1446）。

use crate::text_units::TextUnits;

/// 物理的な改行を、塊に分けて渡されても同じ数に数える。CRLF は 1 つ、LF だけ・CR だけもそれぞれ 1 つ（行の終わりの
/// 規則と同じ）。UTF-16 は 2 バイトの単位で見る。塊の境で CR と LF が分かれても 2 つにしない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineBreaks {
    units: TextUnits,
    count: u64,
    after_cr: bool,
}

impl LineBreaks {
    /// 文字の単位 `units` で数え始める。
    #[must_use]
    pub const fn new(units: TextUnits) -> Self {
        Self {
            units,
            count: 0,
            after_cr: false,
        }
    }

    /// 続きのバイト列 `bytes` を数える。UTF-16 では、塊の長さを単位の倍数にして渡す。
    pub fn feed(&mut self, bytes: &[u8]) {
        let step = self.units.unit_len();
        let mut position = 0_usize;
        while let Some(unit) = self.units.unit_at(bytes, position) {
            let lf = unit == u16::from(b'\n');
            let cr = unit == u16::from(b'\r');
            if cr || (lf && !self.after_cr) {
                self.count = self.count.saturating_add(1);
            }
            self.after_cr = cr;
            position = position.saturating_add(step);
        }
    }

    /// ここまでの改行の数。
    #[must_use]
    pub const fn count(self) -> u64 {
        self.count
    }
}

/// `bytes` の中の物理的な改行の数（[`LineBreaks`] を 1 度に）。
#[must_use]
pub fn count_line_breaks(bytes: &[u8], units: TextUnits) -> u64 {
    let mut breaks = LineBreaks::new(units);
    breaks.feed(bytes);
    breaks.count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    fn utf16(text: &str) -> Vec<u8> {
        text.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }

    #[test]
    fn raw_record_context_counts_lf_crlf_and_lone_cr() {
        assert_eq!(count_line_breaks(b"a\nb\r\nc\rd", TextUnits::SingleByte), 3);
        assert_eq!(count_line_breaks(b"\r\n\r\n", TextUnits::SingleByte), 2);
        assert_eq!(count_line_breaks(b"", TextUnits::SingleByte), 0);
    }

    #[test]
    fn raw_record_context_counts_utf16_units_and_split_blocks() {
        let bytes = utf16("あ\r\n\"い\nう\"\r\n");
        assert_eq!(count_line_breaks(&bytes, TextUnits::Utf16Le), 3);
        // U+0A0D の単位は改行ではない。
        assert_eq!(count_line_breaks(&[0x0D, 0x0A], TextUnits::Utf16Le), 0);
        let (head, tail) = bytes.split_at(4);
        let mut breaks = LineBreaks::new(TextUnits::Utf16Le);
        breaks.feed(head);
        breaks.feed(tail);
        assert_eq!(breaks.count(), 3);
        let mut single = LineBreaks::new(TextUnits::SingleByte);
        single.feed(b"a\r");
        single.feed(b"\nb");
        assert_eq!(single.count(), 1);
    }
}
