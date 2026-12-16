//! 両方の原本の印を確認してから、新規の例外CSVを確定する。
use crate::encoding_snapshot::EncodingSnapshot;
#[cfg(windows)]
use nene_ledger_adapters_windows::file_replacing::FileReplacing;
use nene_ledger_application::{
    match_entry::MatchEntry, match_spec::MatchSpec, save_target::SaveTarget,
    source_bytes::SourceBytes,
};
#[cfg(not(windows))]
use nene_ledger_store::rename_replacing::RenameReplacing as FileReplacing;
use nene_ledger_store::{
    encoding_check_control::EncodingCheckControl, encoding_check_failure::EncodingCheckFailure,
    save_failure::SaveFailure,
};
use std::{io::ErrorKind, path::Path, sync::Arc};

struct Originals<'a>(&'a [Arc<EncodingSnapshot>; 2], &'a EncodingCheckControl);

impl SourceBytes for Originals<'_> {
    type Failure = ErrorKind;

    fn read_at(&mut self, _offset: u64, _buffer: &mut [u8]) -> Result<usize, ErrorKind> {
        Err(ErrorKind::InvalidInput)
    }

    fn unchanged(&mut self) -> bool {
        !self.1.stopped() && self.0.iter().all(|source| source.check_source().is_ok())
    }
}

pub(crate) fn write(
    path: &Path,
    sources: &[Arc<EncodingSnapshot>; 2],
    (entries, spec, labels): (&[MatchEntry], &MatchSpec, &[[String; 2]]),
    control: &EncodingCheckControl,
) -> Result<(), EncodingCheckFailure> {
    let mut originals = Originals(sources, control);
    if !originals.unchanged() {
        return Err(EncodingCheckFailure::ChangedOutside);
    }
    let language = sources[0].language();
    let result = nene_ledger_store::saving::save_streamed(
        path,
        (
            nene_ledger_core::text_encoding::TextEncoding::Utf8WithBom,
            SaveTarget::Absent,
        ),
        (&mut originals, &FileReplacing),
        |sink| {
            if nene_ledger_application::match_csv::write(
                entries,
                (spec, labels),
                language,
                (sink, &|| control.stopped()),
            ) {
                Ok(())
            } else {
                Err(SaveFailure::Unplannable(String::new()))
            }
        },
    );
    result.map(|_stamp| ()).map_err(|_failure| {
        EncodingCheckFailure::Read(String::from(nene_ledger_application::match_report::name(
            language,
            nene_ledger_core::palette_export_word::PaletteExportWord::MatchFailed,
        )))
    })
}
