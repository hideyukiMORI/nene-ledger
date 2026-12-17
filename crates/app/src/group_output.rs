//! グループ集計の書き出し `名前.group.csv` を新しく作る裏の仕事（ADR 0055 の決定 2 の 7）。名前を付けて保存と同じ
//! 手順（store の [`save_streamed`](nene_ledger_store::saving::save_streamed)・置き換えない）で、UTF-8（BOM 付き）に書く。
//! 名前を付ける直前に原本が変わっていないことを確かめる。

use crate::encoding_snapshot::EncodingSnapshot;
#[cfg(windows)]
use nene_ledger_adapters_windows::file_replacing::FileReplacing;
use nene_ledger_application::group_page::{GroupScope, word};
use nene_ledger_application::group_tally::GroupTally;
use nene_ledger_application::save_target::SaveTarget;
use nene_ledger_application::source_bytes::SourceBytes;
use nene_ledger_core::palette_group_word::PaletteGroupWord;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_store::encoding_check_control::EncodingCheckControl;
use nene_ledger_store::encoding_check_failure::EncodingCheckFailure;
#[cfg(not(windows))]
use nene_ledger_store::rename_replacing::RenameReplacing as FileReplacing;
use nene_ledger_store::save_failure::SaveFailure;
use std::io::ErrorKind;
use std::path::Path;

/// 書き出しが確かめる原本。区間を写さず、名前を付ける直前に印を確かめる。
struct Unchanged<'a>(&'a EncodingSnapshot, &'a EncodingCheckControl);

impl SourceBytes for Unchanged<'_> {
    type Failure = ErrorKind;

    fn read_at(&mut self, _offset: u64, _buffer: &mut [u8]) -> Result<usize, ErrorKind> {
        Err(ErrorKind::InvalidInput)
    }

    fn unchanged(&mut self) -> bool {
        !self.1.stopped() && self.0.check_source().is_ok()
    }
}

/// `tally` を `path` に新しく作る。書いた本文の行の数を返す。
pub(crate) fn write(
    path: &Path,
    snapshot: &EncodingSnapshot,
    (tally, scope): (&GroupTally, GroupScope),
    control: &EncodingCheckControl,
) -> Result<u64, EncodingCheckFailure> {
    let mut source = Unchanged(snapshot, control);
    if !source.unchanged() {
        return Err(EncodingCheckFailure::ChangedOutside);
    }
    let result = nene_ledger_store::saving::save_streamed(
        path,
        (TextEncoding::Utf8WithBom, SaveTarget::Absent),
        (&mut source, &FileReplacing),
        |sink| {
            if nene_ledger_application::group_csv::write(
                tally,
                scope,
                (sink, &|| control.stopped()),
            ) {
                Ok(())
            } else {
                Err(SaveFailure::Unplannable(String::new()))
            }
        },
    );
    if control.stopped() {
        return Err(EncodingCheckFailure::Cancelled);
    }
    result
        .map(|_stamp| nene_ledger_application::group_csv::row_count(tally))
        .map_err(|_failure| {
            EncodingCheckFailure::Read(word(
                snapshot.language(),
                PaletteGroupWord::Failed,
                &[&shown(path)],
            ))
        })
}

/// 画面に出す書き出す先の名前（ファイル名だけ）。
pub(crate) fn shown(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}
