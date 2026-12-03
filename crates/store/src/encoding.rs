//! 書き換えた値を、原本の文字コードで符号化する（ADR 0025 の決定 1）。

use core::ops::ControlFlow;
use encoding_rs::{EUC_JP, EncoderResult, Encoding, SHIFT_JIS, WINDOWS_1252};
use nene_ledger_core::text_encoding::TextEncoding;

/// `text` を `encoding` で符号化したバイト列（BOM を除く）。表せない字があれば `None`（SAVE-04・JP-03）。
///
/// UTF-16 は `encoding_rs` が符号化しないので、ここで書く。
#[must_use]
pub fn encoded(text: &str, encoding: TextEncoding) -> Option<Vec<u8>> {
    match encoding {
        TextEncoding::Utf8 | TextEncoding::Utf8WithBom => return Some(text.as_bytes().to_vec()),
        TextEncoding::Utf16LeWithBom | TextEncoding::Utf16Le => {
            return Some(text.encode_utf16().flat_map(u16::to_le_bytes).collect());
        }
        TextEncoding::Utf16BeWithBom | TextEncoding::Utf16Be => {
            return Some(text.encode_utf16().flat_map(u16::to_be_bytes).collect());
        }
        TextEncoding::ShiftJis | TextEncoding::EucJp | TextEncoding::Windows1252 => {}
    }
    let (bytes, _, unmappable) = legacy(encoding)?.encode(text);
    (!unmappable).then(|| bytes.into_owned())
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
        | TextEncoding::Utf16BeWithBom => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
