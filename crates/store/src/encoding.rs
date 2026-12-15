//! 書き換えた値を、原本の文字コードで符号化する（ADR 0025 の決定 1）。

use core::ops::ControlFlow;
use encoding_rs::{EUC_JP, EncoderResult, Encoding, SHIFT_JIS, WINDOWS_1252};
use nene_ledger_core::text_encoding::TextEncoding;
use std::borrow::Cow;

/// `text` を `encoding` で符号化したバイト列（BOM を除く）。表せない字があれば `None`（SAVE-04・JP-03）。
///
/// UTF-16 は `encoding_rs` が符号化しないので、ここで書く。
#[must_use]
pub fn encoded(text: &str, encoding: TextEncoding) -> Option<Vec<u8>> {
    encoded_bytes(text, encoding).map(Cow::into_owned)
}

/// 書き込み中だけ必要なバイト列。符号化で変わらない場合は元の文字列を借りる。
pub(crate) fn encoded_bytes(text: &str, encoding: TextEncoding) -> Option<Cow<'_, [u8]>> {
    match encoding {
        TextEncoding::Utf8 | TextEncoding::Utf8WithBom => {
            return Some(Cow::Borrowed(text.as_bytes()));
        }
        TextEncoding::Utf16LeWithBom | TextEncoding::Utf16Le => {
            return Some(Cow::Owned(
                text.encode_utf16().flat_map(u16::to_le_bytes).collect(),
            ));
        }
        TextEncoding::Utf16BeWithBom | TextEncoding::Utf16Be => {
            return Some(Cow::Owned(
                text.encode_utf16().flat_map(u16::to_be_bytes).collect(),
            ));
        }
        TextEncoding::JisShift => {
            if jis_ascii(text) {
                return Some(Cow::Borrowed(text.as_bytes()));
            }
            let mut out = Vec::with_capacity(text.len());
            for ch in text.chars() {
                write_jis(ch, |bytes| out.extend_from_slice(bytes))?;
            }
            return Some(Cow::Owned(out));
        }
        TextEncoding::ShiftJis | TextEncoding::EucJp | TextEncoding::Windows1252 => {}
    }
    let (bytes, _, unmappable) = legacy(encoding)?.encode(text);
    (!unmappable).then_some(bytes)
}

// JIS X 0201 の 5C・7E は ASCII と異なる。
fn jis_ascii(text: &str) -> bool {
    text.bytes()
        .all(|b| b.is_ascii() && !matches!(b, b'\\' | b'~'))
}

fn write_jis(ch: char, write: impl FnOnce(&[u8])) -> Option<()> {
    use nene_ledger_core::{jis_shift, shift_jis_extension::ShiftJisExtension};
    let cp = jis_shift::to_cp932(ch)?;
    let mut temp = [0_u8; 4];
    let text = cp.encode_utf8(&mut temp);
    if cp.is_ascii() {
        write(text.as_bytes());
        return Some(());
    }
    let mut buffer = [0_u8; 16];
    let (status, _, used) = SHIFT_JIS
        .new_encoder()
        .encode_from_utf8_without_replacement(text, &mut buffer, true);
    let bytes = buffer.get(..used)?;
    if !matches!(status, EncoderResult::InputEmpty) || ShiftJisExtension::first_in(bytes).is_some()
    {
        return None;
    }
    write(bytes);
    Some(())
}

fn check_jis(mut text: &str, stopped: impl Fn() -> bool) -> ControlFlow<(), Option<char>> {
    while !text.is_empty() {
        if stopped() {
            return ControlFlow::Break(());
        }
        let Some((chunk, rest)) = text.split_at_checked(text.len().min(1024)) else {
            break;
        };
        if !jis_ascii(chunk) {
            break;
        }
        text = rest;
    }
    for (index, ch) in text.chars().enumerate() {
        if index.is_multiple_of(1024) && stopped() {
            return ControlFlow::Break(());
        }
        if write_jis(ch, |_| {}).is_none() {
            return ControlFlow::Continue(Some(ch));
        }
    }
    ControlFlow::Continue(None)
}

/// 検査規則の CP932 用。保存時と同じ符号化器で1字を調べる。
#[must_use]
pub fn cp932_encodable(ch: char) -> bool {
    first_unrepresentable(ch.encode_utf8(&mut [0; 4]), TextEncoding::ShiftJis).is_none()
}

/// 既存の符号化表で表せない最初の文字。Unicodeならすべて表せる。
/// 固定長の出力バッファを使い、長い正常な接頭辞でも値全体の複製は作らない。
#[must_use]
pub fn first_unrepresentable(text: &str, encoding: TextEncoding) -> Option<char> {
    first_unrepresentable_checked(text, encoding, || false)
        .continue_value()
        .flatten()
}

/// 固定長の符号化出力ごとに中止を確認する。同じ写像で検査し、中止と問題なしを区別する。
pub fn first_unrepresentable_checked<P: Fn() -> bool>(
    text: &str,
    encoding: TextEncoding,
    stopped: P,
) -> ControlFlow<(), Option<char>> {
    if stopped() {
        return ControlFlow::Break(());
    }
    if encoding == TextEncoding::JisShift {
        return check_jis(text, stopped);
    }
    let Some(encoding) = legacy(encoding) else {
        return ControlFlow::Continue(None);
    };
    let mut encoder = encoding.new_encoder();
    let mut remaining = text;
    let mut bytes = [0_u8; 1024];
    loop {
        if stopped() {
            return ControlFlow::Break(());
        }
        let (result, read, _written) =
            encoder.encode_from_utf8_without_replacement(remaining, &mut bytes, true);
        match result {
            EncoderResult::InputEmpty => return ControlFlow::Continue(None),
            EncoderResult::Unmappable(character) => return ControlFlow::Continue(Some(character)),
            EncoderResult::OutputFull => remaining = &remaining[read..],
        }
    }
}

/// 書込みと問題文字の案内が共有する旧来文字コードの写像。
const fn legacy(encoding: TextEncoding) -> Option<&'static Encoding> {
    match encoding {
        TextEncoding::ShiftJis => Some(SHIFT_JIS),
        TextEncoding::EucJp => Some(EUC_JP),
        TextEncoding::Windows1252 => Some(WINDOWS_1252),
        TextEncoding::Utf8
        | TextEncoding::Utf8WithBom
        | TextEncoding::Utf16Le
        | TextEncoding::Utf16LeWithBom
        | TextEncoding::Utf16Be
        | TextEncoding::JisShift
        | TextEncoding::Utf16BeWithBom => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn japanese_roundtrip_warns_for_every_changed_scalar() {
        check_roundtrip(TextEncoding::ShiftJis);
        check_roundtrip(TextEncoding::EucJp);
    }

    fn check_roundtrip(encoding: TextEncoding) {
        use nene_ledger_core::shift_jis_roundtrip::first_risk_in_checked;

        let decoder = legacy(encoding).unwrap();
        let mut changed = Vec::new();
        for character in char::MIN..=char::MAX {
            let mut buffer = [0_u8; 4];
            let text: &str = character.encode_utf8(&mut buffer);
            let Some(bytes) = encoded(text, encoding) else {
                continue;
            };
            let (read, replaced) = decoder.decode_without_bom_handling(&bytes);
            assert!(!replaced, "{encoding:?} {character:?}");
            // Shift_JIS は別の写像で読み戻す場合の注意も含む（ADR 0036）。
            if read != text || encoding == TextEncoding::EucJp {
                assert_eq!(
                    first_risk_in_checked(text, encoding, || false),
                    ControlFlow::Continue((read != text).then_some(character)),
                    "{encoding:?} {character:?}"
                );
            }
            if read != text {
                changed.push((character, read.into_owned()));
            }
        }
        assert_eq!(
            changed,
            [
                ('¥', "\\".to_owned()),
                ('‾', "~".to_owned()),
                ('−', "－".to_owned())
            ],
            "{encoding:?}"
        );
    }

    #[test]
    fn encoding_check_can_stop_inside_a_large_representable_value() {
        let text = format!("{}😀", "漢".repeat(8192));
        let calls = core::cell::Cell::new(0_u32);
        let stopped = || {
            calls.set(calls.get() + 1);
            calls.get() >= 4
        };
        assert_eq!(
            first_unrepresentable_checked(&text, TextEncoding::ShiftJis, stopped),
            ControlFlow::Break(())
        );
        assert_eq!(calls.get(), 4);
        assert_eq!(
            first_unrepresentable_checked(&text, TextEncoding::ShiftJis, || false),
            ControlFlow::Continue(Some('😀'))
        );
    }

    #[test]
    fn every_encoding_writes_what_it_can_and_refuses_the_rest() {
        assert_eq!(encoded("aé", TextEncoding::Utf8).unwrap(), "aé".as_bytes());
        assert_eq!(encoded("a", TextEncoding::Utf16LeWithBom).unwrap(), b"a\0");
        assert_eq!(encoded("a", TextEncoding::Utf16Be).unwrap(), b"\0a");
        assert_eq!(
            encoded("日本", TextEncoding::ShiftJis).unwrap(),
            b"\x93\xfa\x96\x7b"
        );
        assert_eq!(encoded("ｱ", TextEncoding::ShiftJis).unwrap(), b"\xb1");
        assert_eq!(encoded("日", TextEncoding::EucJp).unwrap(), b"\xc6\xfc");
        assert_eq!(
            encoded("é€", TextEncoding::Windows1252).unwrap(),
            b"\xe9\x80"
        );
        assert_eq!(encoded("😀", TextEncoding::ShiftJis), None);
        assert_eq!(encoded("日", TextEncoding::Windows1252), None);
    }
    #[test]
    fn unrepresentable_character_follows_the_actual_encoding_after_a_long_prefix() {
        for (encoding, prefix, expected) in [
            (TextEncoding::ShiftJis, "prefix日本髙﨑¥", '😀'),
            (TextEncoding::EucJp, "prefix日本", '😀'),
            (TextEncoding::Windows1252, "prefixé€", '日'),
        ] {
            let writable = prefix.repeat(2048);
            assert_eq!(first_unrepresentable(&writable, encoding), None);
            let text = format!("{writable}{expected}𠮷");
            assert_eq!(encoded(&text, encoding), None);
            assert_eq!(first_unrepresentable(&text, encoding), Some(expected));
        }
        for encoding in [
            TextEncoding::Utf8,
            TextEncoding::Utf8WithBom,
            TextEncoding::Utf16Le,
            TextEncoding::Utf16LeWithBom,
            TextEncoding::Utf16Be,
            TextEncoding::Utf16BeWithBom,
        ] {
            assert_eq!(first_unrepresentable("日本😀𠮷", encoding), None);
            assert!(encoded("日本😀𠮷", encoding).is_some());
        }
    }

    #[test]
    fn jis_shift_writes_only_the_selected_character_set() {
        let jis = TextEncoding::JisShift;
        let symbols = "表¥\\‾〜‖−¢£¬";
        let expected = b"\x95\x5c\x5c\x81\x5f\x7e\x81\x60\x81\x61\x81\x7c\x81\x91\x81\x92\x81\xca";
        assert_eq!(encoded(symbols, jis).unwrap(), expected);
        assert_eq!(
            jis.encoded_length(symbols),
            u64::try_from(expected.len()).unwrap()
        );
        assert_eq!(first_unrepresentable(symbols, jis), None);
        for ch in "～~＼￠￡￢∥－髙①😀\u{80}\u{e000}".chars() {
            let input = format!("表{ch}");
            assert_eq!(first_unrepresentable(&input, jis), Some(ch));
            assert_eq!(encoded(&input, jis), None);
        }
    }

    #[test]
    fn jis_shift_long_values_keep_controls_boundaries_and_first_error() {
        let jis = TextEncoding::JisShift;
        let ascii = "a\0,\r\n".repeat(2048);
        assert!(matches!(encoded_bytes(&ascii, jis), Some(Cow::Borrowed(_))));
        for len in [255, 256, 1023, 1024, 1025] {
            let head = "a".repeat(len);
            let input = format!("{head}表¥\\‾\0表");
            let bytes = encoded(&input, jis).unwrap();
            assert_eq!(&bytes[len..], b"\x95\x5c\x5c\x81\x5f\x7e\x00\x95\x5c");
            assert_eq!(first_unrepresentable(&input, jis), None);
            assert_eq!(first_unrepresentable(&format!("{input}~①"), jis), Some('~'));
        }
        let calls = std::cell::Cell::new(0_usize);
        assert_eq!(
            first_unrepresentable_checked(&ascii, jis, || {
                calls.set(calls.get() + 1);
                calls.get() >= 4
            }),
            ControlFlow::Break(())
        );
    }

    /// 2 バイトの組が `encoding_rs` の `Shift_JIS` で 1 字に復号できるか。
    fn decodes(pair: [u8; 2]) -> bool {
        let (text, replaced) = SHIFT_JIS.decode_without_bom_handling(&pair);
        !replaced && text.chars().count() == 1
    }

    /// `encoding_rs` の `Shift_JIS` が復号する 2 バイトの組を、core の見分け（CP932 の拡張かどうか）で数える（JP-01・ADR 0015 の
    /// 決定 5）。
    #[test]
    fn the_pairs_outside_the_cp932_extensions_are_counted() {
        use nene_ledger_core::shift_jis_extension::ShiftJisExtension;
        let pairs: Vec<[u8; 2]> = (0x81_u8..=0xFC)
            .flat_map(|lead| (0x40_u8..=0xFC).map(move |trail| [lead, trail]))
            .filter(|pair| decodes(*pair))
            .collect();
        let count = |kind: Option<ShiftJisExtension>| {
            pairs
                .iter()
                .filter(|[lead, trail]| ShiftJisExtension::of_pair(*lead, *trail) == kind)
                .count()
        };
        // 拡張でない組の 6,879 は、JIS X 0208 の文字の数（非漢字 524・第 1 水準 2,965・第 2 水準 3,390）と同じ。
        assert_eq!(count(None), 6879_usize);
        assert_eq!(count(Some(ShiftJisExtension::NecRow13)), 83_usize);
        assert_eq!(count(Some(ShiftJisExtension::NecSelectedIbm)), 374_usize);
        assert_eq!(count(Some(ShiftJisExtension::Ibm)), 388_usize);
        assert_eq!(count(Some(ShiftJisExtension::UserDefined)), 1880_usize);
        assert_eq!(pairs.len(), 9604_usize);
    }

    /// 決定 5 の【要確認】: 表の違いで揉める位置が、`encoding_rs` でどの字になるか。
    #[test]
    fn the_disputed_positions_decode_to_these_characters() {
        // Unicode の旧 SHIFTJIS.TXT との差9点と、同じ横線、拡張1点（#1340）。
        for (bytes, expected) in [
            (b"\x5c".as_slice(), '\u{005c}'),
            (b"\x7e", '\u{007e}'),
            (b"\x81\x5f", '\u{ff3c}'),
            (b"\x81\x60", '\u{ff5e}'),
            (b"\x81\x61", '\u{2225}'),
            (b"\x81\x7c", '\u{ff0d}'),
            (b"\x81\x91", '\u{ffe0}'),
            (b"\x81\x92", '\u{ffe1}'),
            (b"\x81\xca", '\u{ffe2}'),
            (b"\x81\x5c", '\u{2015}'),
            (b"\x80", '\u{0080}'),
        ] {
            let (text, replaced) = SHIFT_JIS.decode_without_bom_handling(bytes);
            assert!(!replaced);
            assert!(text.chars().eq([expected]));
            assert_eq!(
                encoded(&text, TextEncoding::ShiftJis).as_deref(),
                Some(bytes)
            );
        }
    }
}
