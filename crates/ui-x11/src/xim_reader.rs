//! XIM の伝言を前から順に読む（ADR 0026・GitHub Issue #749）。X を呼ばない。

/// XIM の伝言の読み手。数はリトルエンディアン（接続のときにこちらが名乗る並び）。足りなければ `None`。
#[derive(Debug, Clone, Copy)]
pub(crate) struct XimReader<'a> {
    rest: &'a [u8],
}

/// 長さ `length` の後ろに置く詰め物のバイト数（4 の倍数に揃える）。
pub(crate) const fn pad(length: usize) -> usize {
    (4 - length % 4) % 4
}

impl<'a> XimReader<'a> {
    /// `bytes` を前から読む。
    pub(crate) const fn new(bytes: &'a [u8]) -> Self {
        Self { rest: bytes }
    }

    /// 次の `count` バイト。
    pub(crate) fn bytes(&mut self, count: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.rest.split_at_checked(count)?;
        self.rest = tail;
        Some(head)
    }

    /// 次の `count` バイトと、その後ろの詰め物（`counted` バイトを 4 の倍数に揃える分）。最後の詰め物は欠けていてもよい。
    pub(crate) fn padded(&mut self, count: usize, counted: usize) -> Option<&'a [u8]> {
        let head = self.bytes(count)?;
        let skipped = pad(counted).min(self.rest.len());
        self.rest = self.rest.get(skipped..)?;
        Some(head)
    }

    /// 16 ビットの数。
    pub(crate) fn card16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.bytes(2)?.try_into().ok()?))
    }

    /// 32 ビットの数。
    pub(crate) fn card32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.bytes(4)?.try_into().ok()?))
    }

    /// 符号つきの 32 ビットの数。
    pub(crate) fn int32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.bytes(4)?.try_into().ok()?))
    }

    /// 16 ビットの長さと、その長さのバイト列。
    pub(crate) fn counted(&mut self) -> Option<&'a [u8]> {
        let length = usize::from(self.card16()?);
        self.bytes(length)
    }

    /// 読み終えたか。
    pub(crate) const fn is_empty(&self) -> bool {
        self.rest.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_little_endian_and_short_input_is_none() {
        let mut reader = XimReader::new(&[1, 2, 0, 3, 0, 0, 0, 0xff, 0xff, 0xff, 0xff, 9]);
        assert_eq!(reader.bytes(1), Some(&[1][..]));
        assert_eq!(reader.card16(), Some(2));
        assert_eq!(reader.card32(), Some(3));
        assert_eq!(reader.int32(), Some(-1_i32));
        assert_eq!(reader.card16(), None);
        assert_eq!(reader.bytes(1), Some(&[9][..]));
        assert!(reader.is_empty());
    }

    #[test]
    fn padding_follows_the_counted_length_and_may_be_missing_at_the_end() {
        assert_eq!([pad(0), pad(1), pad(2), pad(3), pad(4)], [0, 3, 2, 1, 0]);
        let mut reader = XimReader::new(&[b'a', b'b', b'c', 0, 7]);
        assert_eq!(reader.padded(3, 3), Some(&b"abc"[..]));
        assert_eq!(reader.bytes(1), Some(&[7][..]));
        let mut short = XimReader::new(b"abc");
        assert_eq!(short.padded(3, 3), Some(&b"abc"[..]));
        let mut list = XimReader::new(&[2, 0, b'h', b'i']);
        assert_eq!(list.counted(), Some(&b"hi"[..]));
    }
}
