//! CP932 の拡張（JIS の `Shift_JIS` に無いバイト列）の見分け（JP-01・ADR 0015 の決定 5）。
//!
//! JIS の `Shift_JIS` は 1 バイトの JIS X 0201 と、2 バイトの JIS X 0208（1〜8 区と 16〜84 区）だけを持つ。Windows の
//! CP932 はそこへ NEC 特殊文字（13 区）・NEC 選定 IBM 拡張（89〜92 区）・IBM 拡張（115〜119 区）を足し、95〜114 区を
//! 外字に充てる。ここは区の範囲だけを見る。区の中の空いた点は、どちらの表でも復号できないので、復号の側が拾う。

/// CP932 の拡張の種類。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShiftJisExtension {
    /// 1 バイトの `0x80`（JIS X 0201 に無い）。
    SingleByte,
    /// NEC 特殊文字（13 区・`0x8740`〜`0x879E`。丸数字・単位・`㈱` など）。
    NecRow13,
    /// NEC 選定 IBM 拡張（89〜92 区・先頭が `0xED`〜`0xEE`）。
    NecSelectedIbm,
    /// 外字（95〜114 区・先頭が `0xF0`〜`0xF9`）。
    UserDefined,
    /// IBM 拡張（115〜119 区・先頭が `0xFA`〜`0xFC`）。
    Ibm,
}

impl ShiftJisExtension {
    /// `bytes`（`Shift_JIS` のバイト列）の中の、最初の拡張の位置と種類。無ければ `None`。
    ///
    /// 2 バイト目になれないバイトが続く先頭バイトは 1 バイトとして読み飛ばす（復号の側が誤りとして拾う）。
    #[must_use]
    pub fn first_in(bytes: &[u8]) -> Option<(usize, Self)> {
        let mut position = 0_usize;
        while let Some(lead) = bytes.get(position).copied() {
            let next = bytes.get(position.saturating_add(1)).copied();
            let (width, found) = Self::read(lead, next);
            if let Some(kind) = found {
                return Some((position, kind));
            }
            position = position.saturating_add(width);
        }
        None
    }

    /// 先頭 `lead` と、その次のバイト `next` から、1 字のバイト数と、拡張ならその種類。
    const fn read(lead: u8, next: Option<u8>) -> (usize, Option<Self>) {
        match next {
            Some(trail) if is_lead(lead) && is_trail(trail) => {
                (2_usize, Self::of_pair(lead, trail))
            }
            Some(_) | None if lead == 0x80_u8 => (1_usize, Some(Self::SingleByte)),
            Some(_) | None => (1_usize, None),
        }
    }

    /// 2 バイトの組（先頭 `lead`・2 バイト目 `trail`）が拡張なら、その種類。JIS X 0208 の区か、どちらの表にも無い区なら
    /// `None`。
    #[must_use]
    pub const fn of_pair(lead: u8, trail: u8) -> Option<Self> {
        match lead {
            // 0x87 の前半が 13 区（後半の 14 区は空き）。
            0x87 if trail < 0x9F => Some(Self::NecRow13),
            0xED | 0xEE => Some(Self::NecSelectedIbm),
            0xF0..=0xF9 => Some(Self::UserDefined),
            0xFA..=0xFC => Some(Self::Ibm),
            0x00..=0xEC | 0xEF | 0xFD..=0xFF => None,
        }
    }
}

/// 2 バイトの字の先頭になれるか。
const fn is_lead(byte: u8) -> bool {
    matches!(byte, 0x81..=0x9F | 0xE0..=0xFC)
}

/// 2 バイトの字の 2 バイト目になれるか。
const fn is_trail(byte: u8) -> bool {
    matches!(byte, 0x40..=0x7E | 0x80..=0xFC)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_jis_text_has_no_extension() {
        // 「亜」(16 区の最初)・「熙」(84 区の最後)・「～」の位置の 0x8160・半角カナ・ASCII。
        let bytes = [
            0x88, 0x9F, 0xEA, 0xA4, 0x81, 0x60, 0xB1, 0xDF, b'A', b',', b'\n',
        ];
        assert_eq!(ShiftJisExtension::first_in(&bytes), None);
        assert_eq!(ShiftJisExtension::first_in(&[]), None);
    }

    #[test]
    fn each_kind_of_extension_is_found_with_its_position() {
        let cases: [(&[u8], usize, ShiftJisExtension); 6] = [
            // 「①」
            (&[b'a', 0x87, 0x40], 1, ShiftJisExtension::NecRow13),
            // 「㈱」
            (&[0x88, 0x9F, 0x87, 0x8A], 2, ShiftJisExtension::NecRow13),
            // 「髙」の NEC 選定 IBM 拡張の側
            (&[0xEE, 0xE0], 0, ShiftJisExtension::NecSelectedIbm),
            // 「髙」の IBM 拡張の側
            (&[b'x', b'y', 0xFB, 0xFC], 2, ShiftJisExtension::Ibm),
            (&[0xF0, 0x40], 0, ShiftJisExtension::UserDefined),
            (&[b'a', 0x80, b'b'], 1, ShiftJisExtension::SingleByte),
        ];
        for (bytes, position, kind) in cases {
            assert_eq!(
                ShiftJisExtension::first_in(bytes),
                Some((position, kind)),
                "{bytes:02X?}"
            );
        }
    }

    #[test]
    fn the_second_byte_of_a_character_is_not_read_as_a_lead() {
        // 「申」は 0x90 0x5C。2 バイト目の 0x5C の次の 0x87 0x40 は「①」。
        assert_eq!(
            ShiftJisExtension::first_in(&[0x90, 0x5C, 0x87, 0x40]),
            Some((2, ShiftJisExtension::NecRow13))
        );
        // 2 バイト目が 0x87 の字（0x88 0x87 は 15 区で空き）は、拡張の先頭として読まない。
        assert_eq!(ShiftJisExtension::first_in(&[0x89, 0x87, 0x40]), None);
        // 2 バイト目になれないバイトが続く先頭は 1 バイトとして飛ばし、次から読み直す。
        assert_eq!(
            ShiftJisExtension::first_in(&[0x81, 0x30, 0xFA, 0x40]),
            Some((2, ShiftJisExtension::Ibm))
        );
        // 先頭で終わる。
        assert_eq!(ShiftJisExtension::first_in(&[0x87]), None);
    }

    #[test]
    fn the_rows_around_the_extensions_are_not_extensions() {
        // 14 区（0x87 の後半）・85〜88 区（0xEB・0xEC）・93〜94 区（0xEF）は、どちらの表にも無い。
        assert_eq!(ShiftJisExtension::of_pair(0x87, 0x9F), None);
        assert_eq!(
            ShiftJisExtension::of_pair(0x87, 0x9E),
            Some(ShiftJisExtension::NecRow13)
        );
        for lead in [
            0x81_u8, 0x84, 0x86, 0x88, 0x9F, 0xE0, 0xEA, 0xEB, 0xEC, 0xEF,
        ] {
            assert_eq!(ShiftJisExtension::of_pair(lead, 0x40), None, "{lead:02X}");
        }
    }
}
