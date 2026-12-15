//! 既存の切り出し状態機械と復号器で、1レコードの構造だけを有限の記憶で集める。

use encoding_rs::{CoderResult, Decoder};
use nene_ledger_core::structure_summary::StructureSummary;
use nene_ledger_core::text_format::TextFormat;

use crate::decoding::table;
use crate::record_starts::RecordStarts;
use crate::scan_state::ScanState;

/// 原本の1レコードを先頭から受け取る。呼び出し側がレコードの終わりで止める。
pub(crate) struct StructureStream<'index> {
    starts: RecordStarts,
    decoder: Decoder,
    encoding: nene_ledger_core::text_encoding::TextEncoding,
    lead: Option<u8>,
    known_unclosed: &'index [u64],
    columns: usize,
    literal: bool,
    malformed: bool,
    trailing: bool,
}

impl<'index> StructureStream<'index> {
    pub(crate) fn new(format: TextFormat, offset: u64, known_unclosed: &'index [u64]) -> Self {
        Self {
            starts: RecordStarts::new(format.dialect(), offset),
            encoding: format.encoding(),
            lead: None,
            decoder: table(format.encoding()).new_decoder_without_bom_handling(),
            known_unclosed,
            columns: 1,
            literal: false,
            malformed: false,
            trailing: false,
        }
    }

    /// 続く塊。索引が閉じないと確定した引用符だけを、その場で文字として読む。
    pub(crate) fn feed(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            if self.encoding == nene_ledger_core::text_encoding::TextEncoding::JisShift {
                self.check_extension(byte);
            }
            let columns = &mut self.columns;
            let trailing = &mut self.trailing;
            self.starts.step_observed(byte, |before, after| {
                *columns = columns.saturating_add(usize::from(after == ScanState::FieldStart));
                *trailing |= matches!(before, ScanState::QuoteInQuoted | ScanState::AfterClose)
                    && after == ScanState::AfterClose;
            });
            if self
                .starts
                .unclosed_quote()
                .is_some_and(|quote| self.known_unclosed.binary_search(&quote).is_ok())
                && self.starts.resume_literally().is_some()
            {
                self.literal = true;
            }
        }
        self.decode(bytes, false);
    }

    fn check_extension(&mut self, byte: u8) {
        use nene_ledger_core::{shift_jis_extension::ShiftJisExtension, text_units::TextUnits};
        if let Some(first) = self.lead.take()
            && TextUnits::ShiftJis.is_trail(byte)
        {
            self.malformed |= ShiftJisExtension::of_pair(first, byte).is_some();
        } else if TextUnits::ShiftJis.is_lead(byte) {
            self.lead = Some(byte);
        } else {
            self.malformed |= byte == 0x80;
        }
    }

    /// 最後の半端な文字も復号し、要約を返す。
    pub(crate) fn finish(mut self) -> StructureSummary {
        self.decode(&[], true);
        StructureSummary::new(
            self.columns,
            self.literal || self.starts.unclosed_quote().is_some(),
            self.malformed,
            self.trailing || self.starts.has_trailing_half_unit(),
        )
    }

    /// 復号した文字は保存しない。途中のマルチバイト文字はDecoderに持ち越す。
    fn decode(&mut self, mut bytes: &[u8], last: bool) {
        let mut output = [0_u8; 4_096];
        loop {
            let (result, read, _, malformed) =
                self.decoder.decode_to_utf8(bytes, &mut output, last);
            self.malformed |= malformed;
            bytes = bytes.get(read..).unwrap_or_default();
            if result == CoderResult::InputEmpty {
                break;
            }
        }
    }
}
