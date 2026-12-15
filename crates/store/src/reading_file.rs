//! 読み方設定の版1・2。知らない版・破損・重複を黙って落とさない（ADR0042）。

use crate::reading_failure::ReadingFailure;
use crate::reading_profile::ReadingProfile;
use crate::reading_record::ReadingRecord;
use nene_ledger_application::file_stamp::FileStamp;
use nene_ledger_core::delimiter::Delimiter;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::quoting::Quoting;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_core::unclosed_quote::UnclosedQuote;
use std::collections::BTreeMap;

pub(crate) const MAX_BYTES: usize = 8 * 1024 * 1024;
pub(crate) const MAX_RECORDS: usize = 1024;
pub(crate) type Readings = BTreeMap<String, ReadingRecord>;

pub(crate) fn parse(text: &str) -> Result<Readings, ReadingFailure> {
    if text.len() > MAX_BYTES {
        return Err(ReadingFailure::TooLarge);
    }
    let mut records = Readings::new();
    let mut version = None;
    for line in text.lines().filter(|line| !line.is_empty()) {
        let (key, value) = line.split_once(" = ").ok_or(ReadingFailure::Invalid)?;
        match key {
            "version" if version.is_none() && matches!(value, "1" | "2") => version = Some(value),
            "reading" if version.is_some() => {
                let record = parse_record(value)?;
                if records.insert(record.key().to_owned(), record).is_some() {
                    return Err(ReadingFailure::Invalid);
                }
                if records.len() > MAX_RECORDS {
                    return Err(ReadingFailure::TooLarge);
                }
            }
            _ => return Err(ReadingFailure::Invalid),
        }
    }
    if version.is_none() || (version == Some("1") && needs_second(&records)) {
        return Err(ReadingFailure::Invalid);
    }
    Ok(records)
}

fn needs_second(records: &Readings) -> bool {
    records
        .values()
        .any(|record| record.profile().format().encoding() == TextEncoding::JisShift)
}

pub(crate) fn encode(records: &Readings) -> Result<String, ReadingFailure> {
    if records.len() > MAX_RECORDS {
        return Err(ReadingFailure::TooLarge);
    }
    let mut text = String::from(if needs_second(records) {
        "version = 2\n"
    } else {
        "version = 1\n"
    });
    for record in records.values() {
        text.push_str(&encode_record(record)?);
        if text.len() > MAX_BYTES {
            return Err(ReadingFailure::TooLarge);
        }
    }
    Ok(text)
}

fn parse_record(text: &str) -> Result<ReadingRecord, ReadingFailure> {
    let fields: Vec<&str> = text.split('\t').collect();
    let [
        key,
        stamp,
        encoding,
        delimiter,
        quoting,
        quote,
        unclosed,
        header,
    ] = fields.as_slice()
    else {
        return Err(ReadingFailure::Invalid);
    };
    if !crate::reading_path::valid(key) {
        return Err(ReadingFailure::Invalid);
    }
    let stamp = parse_stamp(stamp)?;
    let encoding = ENCODINGS
        .iter()
        .find(|(name, _)| name == encoding)
        .map(|(_, value)| *value)
        .ok_or(ReadingFailure::Invalid)?;
    let quoting = QUOTINGS
        .iter()
        .find(|(name, _)| name == quoting)
        .map(|(_, value)| *value)
        .ok_or(ReadingFailure::Invalid)?;
    let unclosed = match *unclosed {
        "to-end" => UnclosedQuote::ToEnd,
        "literal" => UnclosedQuote::Literal,
        _ => return Err(ReadingFailure::Invalid),
    };
    let delimiter =
        Delimiter::new(number(delimiter)?).map_err(|_failure| ReadingFailure::Invalid)?;
    let dialect = Dialect::new(delimiter, quoting, number(quote)?)
        .map_err(|_failure| ReadingFailure::Invalid)?
        .with_unclosed_quote(unclosed);
    Ok(ReadingRecord::new(
        (*key).to_owned(),
        stamp,
        ReadingProfile::new(TextFormat::new(encoding, dialect), parse_header(header)?),
    ))
}

fn parse_stamp(text: &str) -> Result<FileStamp, ReadingFailure> {
    let fields: Vec<&str> = text.split(',').collect();
    let [length, seconds, nanos, device, inode] = fields.as_slice() else {
        return Err(ReadingFailure::Invalid);
    };
    let nanos: u32 = number(nanos)?;
    if nanos >= 1_000_000_000 {
        return Err(ReadingFailure::Invalid);
    }
    let identity = match (*device, *inode) {
        ("-", "-") => None,
        _ => Some((number(device)?, number(inode)?)),
    };
    Ok(FileStamp::new(
        number(length)?,
        Some((number(seconds)?, nanos)),
        identity,
    ))
}

fn parse_header(text: &str) -> Result<Option<HeaderRows>, ReadingFailure> {
    if text == "-" {
        return Ok(None);
    }
    let (first, count) = text.split_once(',').ok_or(ReadingFailure::Invalid)?;
    HeaderRows::new(number(first)?, number(count)?)
        .map(Some)
        .ok_or(ReadingFailure::Invalid)
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T, ReadingFailure> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ReadingFailure::Invalid);
    }
    text.parse().map_err(|_failure| ReadingFailure::Invalid)
}

fn encode_record(record: &ReadingRecord) -> Result<String, ReadingFailure> {
    let stamp = record.stamp();
    let (seconds, nanos) = stamp.modified().ok_or(ReadingFailure::Invalid)?;
    let identity = stamp.identity().map_or_else(
        || String::from("-,-"),
        |(device, inode)| format!("{device},{inode}"),
    );
    let profile = record.profile();
    let format = profile.format();
    let encoding = ENCODINGS
        .iter()
        .find(|(_, value)| *value == format.encoding())
        .map(|(name, _)| *name)
        .ok_or(ReadingFailure::Invalid)?;
    let dialect = format.dialect();
    let quoting = QUOTINGS
        .iter()
        .find(|(_, value)| *value == dialect.quoting())
        .map(|(name, _)| *name)
        .ok_or(ReadingFailure::Invalid)?;
    let unclosed = match dialect.unclosed_quote() {
        UnclosedQuote::ToEnd => "to-end",
        UnclosedQuote::Literal => "literal",
    };
    let header = profile.header().map_or_else(
        || String::from("-"),
        |header| format!("{},{}", header.first(), header.count()),
    );
    Ok(format!(
        "reading = {}\t{},{seconds},{nanos},{identity}\t{encoding}\t{}\t{quoting}\t{}\t{unclosed}\t{header}\n",
        record.key(),
        stamp.length(),
        dialect.delimiter().byte(),
        dialect.quote()
    ))
}

const ENCODINGS: [(&str, TextEncoding); 10] = [
    ("utf8", TextEncoding::Utf8),
    ("utf8-bom", TextEncoding::Utf8WithBom),
    ("utf16le", TextEncoding::Utf16Le),
    ("utf16le-bom", TextEncoding::Utf16LeWithBom),
    ("utf16be", TextEncoding::Utf16Be),
    ("utf16be-bom", TextEncoding::Utf16BeWithBom),
    ("jis-0201-0208", TextEncoding::JisShift),
    ("shift-jis", TextEncoding::ShiftJis),
    ("euc-jp", TextEncoding::EucJp),
    ("windows-1252", TextEncoding::Windows1252),
];
const QUOTINGS: [(&str, Quoting); 4] = [
    ("doubled", Quoting::Doubled),
    ("quoted-backslash", Quoting::QuotedBackslash),
    ("backslash", Quoting::Backslash),
    ("plain", Quoting::Plain),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    #[test]
    fn reading_file_roundtrips_all_encodings_quoting_and_unclosed_modes() {
        for (encoding, quoting) in ENCODINGS.into_iter().flat_map(|(_, encoding)| {
            QUOTINGS
                .into_iter()
                .map(move |(_, quoting)| (encoding, quoting))
        }) {
            for unclosed in [UnclosedQuote::ToEnd, UnclosedQuote::Literal] {
                let dialect = Dialect::new(Delimiter::new(b';').unwrap(), quoting, b'\'')
                    .unwrap()
                    .with_unclosed_quote(unclosed);
                let profile =
                    ReadingProfile::new(TextFormat::new(encoding, dialect), HeaderRows::new(7, 3));
                let record = ReadingRecord::new(
                    String::from("unix:2f61"),
                    FileStamp::new(u64::MAX, Some((123, 456)), Some((12, 34))),
                    profile,
                );
                let records = BTreeMap::from([(record.key().to_owned(), record)]);
                assert_eq!(parse(&encode(&records).unwrap()), Ok(records));
            }
        }
    }

    #[test]
    fn reading_file_rejects_unknown_duplicate_and_out_of_range_fields() {
        let line = "reading = windows:0043\t9,1,2,-,-\tutf8\t44\tdoubled\t34\tto-end\t-\n";
        let good = format!("version = 1\n{line}");
        assert!(parse(&good).is_ok());
        for bad in [
            good.replace("version = 1", "version = 3"),
            good.replace("utf8", "jis-0201-0208"),
            format!("{good}{line}"),
            format!("{good}version = 1\n"),
            good.replace("9,1,2,-,-", "9,1,1000000000,-,-"),
            good.replace("utf8", "unknown"),
            good.replace("0043", "xyz"),
            good.replace("\t-\n", "\t0,4\n"),
            good.replace("\t44\t", "\t256\t"),
            good.replace("to-end", "unknown"),
            String::new(),
        ] {
            assert_eq!(parse(&bad), Err(ReadingFailure::Invalid), "{bad}");
        }
    }

    #[test]
    fn reading_file_limits_bytes_and_records_without_eviction() {
        assert_eq!(
            parse(&" ".repeat(MAX_BYTES + 1)),
            Err(ReadingFailure::TooLarge)
        );
        let mut text = String::from("version = 1\n");
        for index in 0..MAX_RECORDS {
            writeln!(
                text,
                "reading = windows:{index:04x}\t9,1,2,-,-\tutf8\t44\tdoubled\t34\tto-end\t-"
            )
            .unwrap();
        }
        assert_eq!(parse(&text).unwrap().len(), MAX_RECORDS);
        text.push_str("reading = unix:2f61\t9,1,2,-,-\tutf8\t44\tdoubled\t34\tto-end\t-\n");
        assert_eq!(parse(&text), Err(ReadingFailure::TooLarge));
    }
}
