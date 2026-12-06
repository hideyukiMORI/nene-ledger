//! XIM の伝言を組み立てる（ADR 0026・GitHub Issue #749）。X を呼ばない。

use crate::xim_reader::pad;

/// XIM の伝言の書き手。数はリトルエンディアン。`finish` で頭（種類と、4 バイト単位の長さ）を付ける。
#[derive(Debug)]
pub(crate) struct XimWriter {
    body: Vec<u8>,
}

impl XimWriter {
    /// 空の本体。
    pub(crate) const fn new() -> Self {
        Self { body: Vec::new() }
    }

    /// 8 ビットの数。
    pub(crate) fn card8(mut self, value: u8) -> Self {
        self.body.push(value);
        self
    }

    /// 16 ビットの数。
    pub(crate) fn card16(mut self, value: u16) -> Self {
        self.body.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// 32 ビットの数。
    pub(crate) fn card32(mut self, value: u32) -> Self {
        self.body.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// 符号つきの 16 ビットの数。
    pub(crate) fn int16(mut self, value: i16) -> Self {
        self.body.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// 符号つきの 32 ビットの数。
    pub(crate) fn int32(mut self, value: i32) -> Self {
        self.body.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// バイト列をそのまま。
    pub(crate) fn bytes(mut self, bytes: &[u8]) -> Self {
        self.body.extend_from_slice(bytes);
        self
    }

    /// 16 ビットの長さと、その長さのバイト列。長さが 16 ビットに収まらなければ空として書く。
    pub(crate) fn counted(self, bytes: &[u8]) -> Self {
        match u16::try_from(bytes.len()) {
            Ok(length) => self.card16(length).bytes(bytes),
            Err(_) => self.card16(0),
        }
    }

    /// `counted` バイトを 4 の倍数に揃える詰め物。
    pub(crate) fn pad(mut self, counted: usize) -> Self {
        self.body
            .resize(self.body.len().saturating_add(pad(counted)), 0);
        self
    }

    /// 今までに書いた本体の長さ。
    pub(crate) fn len(&self) -> usize {
        self.body.len()
    }

    /// 本体だけを取り出す（入れ子の属性の中身に使う）。
    pub(crate) fn into_body(self) -> Vec<u8> {
        self.body
    }

    /// 種類 `major` の頭を付けた伝言。本体は 4 の倍数に揃える。
    pub(crate) fn finish(self, major: u8) -> Vec<u8> {
        let padded = self.len();
        let body = self.pad(padded).into_body();
        let units = u16::try_from(body.len() / 4).unwrap_or(u16::MAX);
        let mut message = vec![major, 0];
        message.extend_from_slice(&units.to_le_bytes());
        message.extend_from_slice(&body);
        message
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_counts_the_body_in_four_byte_units() {
        let message = XimWriter::new().card16(7).card8(1).finish(58);
        assert_eq!(message, [58, 0, 1, 0, 7, 0, 1, 0]);
        assert_eq!(XimWriter::new().finish(3), [3, 0, 0, 0]);
    }

    #[test]
    fn counted_bytes_and_padding() {
        let body = XimWriter::new().counted(b"abc").pad(2 + 3).into_body();
        assert_eq!(body, [3, 0, b'a', b'b', b'c', 0, 0, 0]);
        let numbers = XimWriter::new().int16(-2).int32(-1).card32(5).into_body();
        assert_eq!(numbers, [0xfe, 0xff, 0xff, 0xff, 0xff, 0xff, 5, 0, 0, 0]);
    }
}
