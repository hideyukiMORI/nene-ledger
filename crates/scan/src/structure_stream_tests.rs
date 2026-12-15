//! 長い行の要約と参照実装の一致・塊境界の不変性。

use core::ops::ControlFlow;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::quoting::Quoting;
use nene_ledger_core::records::Records;
use nene_ledger_core::row_shape::RowShape;
use nene_ledger_core::scanning::trails_closing_quote;
use nene_ledger_core::structure_summary::StructureSummary;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_core::unclosed_quote::UnclosedQuote;

use crate::block_size::BlockSize;
use crate::decoding::decode;
use crate::index_outcome::IndexOutcome;
use crate::indexing::build_index;
use crate::source::Source;
use crate::structure_stream::StructureStream;

fn check(input: &[u8], format: TextFormat) {
    let source = Source::from_bytes(input);
    let IndexOutcome::Finished(index) =
        build_index(&source, format, BlockSize::new(7).unwrap(), |_| {
            ControlFlow::Continue(())
        })
        .unwrap()
    else {
        panic!("中止していない");
    };
    let dialect = format.dialect();
    for record in Records::new(input, dialect) {
        let start = record.raw().start();
        let end =
            record.raw().end() + record.terminator().bytes().len() * dialect.units().unit_len();
        let bytes = &input[start..end];
        let expected = StructureSummary::new(
            record.fields().len(),
            matches!(
                record.shape(),
                RowShape::UnclosedQuote | RowShape::LiteralQuote
            ),
            decode(format.encoding(), bytes).malformed(),
            record
                .fields()
                .iter()
                .any(|&field| trails_closing_quote(input, field, &dialect)),
        );
        for size in [1, 2, 3, 7, 64] {
            let mut stream = StructureStream::new(
                format,
                u64::try_from(start).unwrap(),
                index.unclosed_quotes(),
            );
            for chunk in bytes.chunks(size) {
                stream.feed(chunk);
            }
            assert_eq!(
                stream.finish(),
                expected,
                "{format:?} {input:?} start={start} chunk={size}"
            );
        }
    }
}

#[test]
fn structure_stream_matches_the_reference_across_encoding_and_quote_boundaries() {
    let inputs: &[&[u8]] = &[
        b"",
        b"\n",
        b"a,b,\r\n",
        b"\"a\"tail,b\n",
        b"\"\"\"a\"\"\",x\n",
        b"\"open\nnext,x\n",
        b"a,\"open\nnext,\"again\n",
        b"\"a\\\"b\"tail,x\n",
        b"\x81\x5c,\x81\x7c\n",
        b"\xff,\xc3\xa9\n",
        b"a\\,b\\\nnext,c",
    ];
    for format in formats() {
        for input in inputs {
            check(input, format);
            if matches!(
                format.encoding(),
                TextEncoding::Utf16Le | TextEncoding::Utf16Be
            ) {
                check(&utf16(input, format.encoding()), format);
            }
        }
    }
}

fn formats() -> impl Iterator<Item = TextFormat> {
    [
        TextEncoding::Utf8,
        TextEncoding::ShiftJis,
        TextEncoding::EucJp,
        TextEncoding::Windows1252,
        TextEncoding::Utf16Le,
        TextEncoding::Utf16Be,
    ]
    .into_iter()
    .flat_map(|encoding| dialects().map(move |dialect| TextFormat::new(encoding, dialect)))
}

fn dialects() -> impl Iterator<Item = Dialect> {
    [
        Quoting::Plain,
        Quoting::Backslash,
        Quoting::Doubled,
        Quoting::QuotedBackslash,
    ]
    .into_iter()
    .flat_map(|quoting| {
        [UnclosedQuote::ToEnd, UnclosedQuote::Literal]
            .into_iter()
            .map(move |policy| {
                Dialect::new(nene_ledger_core::delimiter::Delimiter::COMMA, quoting, b'"')
                    .unwrap()
                    .with_unclosed_quote(policy)
            })
    })
}

fn utf16(input: &[u8], encoding: TextEncoding) -> Vec<u8> {
    input
        .iter()
        .flat_map(|&byte| {
            if encoding == TextEncoding::Utf16Le {
                [byte, 0]
            } else {
                [0, byte]
            }
        })
        .collect()
}

#[test]
fn structure_stream_matches_the_reference_on_generated_inputs() {
    let alphabet = b"ab,\"\\\r\n\x81\x5c\x7c\xff\x00";
    let mut seed = 3_u64;
    for case in 0_usize..300 {
        let input: Vec<u8> = (0..case % 81)
            .map(|_| {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                alphabet[usize::try_from(seed >> 32_u32).unwrap() % alphabet.len()]
            })
            .collect();
        for format in formats() {
            check(&input, format);
        }
    }
}

#[test]
fn jis_shift_extension_and_second_byte_cross_every_chunk_boundary() {
    let format = TextFormat::new(TextEncoding::JisShift, Dialect::rfc4180());
    for (bytes, expected, bad) in [
        (b"\x95\x5c\x5c\x81\x5f\x7e".as_slice(), "表¥\\‾", false),
        (b"\x81\x80\x81\x60", "÷〜", false),
        (b"\x87\x40\x80\x95\x5c", "��表", true),
        (b"\xfa\x40\xed\x40\xf0\x40", "���", true),
        (b"\x81", "�", true),
    ] {
        let read = decode(format.encoding(), bytes);
        assert_eq!(read.text(), expected);
        assert_eq!(read.malformed(), bad);
        for split in 0..=bytes.len() {
            let mut stream = StructureStream::new(format, 0, &[]);
            stream.feed(&bytes[..split]);
            stream.feed(&bytes[split..]);
            assert_eq!(stream.finish(), StructureSummary::new(1, false, bad, false));
        }
    }
}
