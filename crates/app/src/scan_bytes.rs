//! 保存が原本を読むために、scan の原本を位置を指定して読む（application の `SourceBytes` の実装）。

use std::io::ErrorKind;

use std::path::PathBuf;

use nene_ledger_application::file_stamp::FileStamp;
use nene_ledger_application::source_bytes::SourceBytes;
use nene_ledger_scan::block_size::BlockSize;
use nene_ledger_scan::scan_failure::ScanFailure;
use nene_ledger_scan::source::Source;
use nene_ledger_store::stamping::{stamp_of, stamp_of_metadata};

use crate::source_guard::SourceGuard;

/// 原本を、位置を指定して読む。別名保存は保持した原本、形式を変える書き出しは原本の道筋を、置き換えの直前に確かめる。
pub(crate) struct ScanBytes {
    source: Source,
    guard: SourceGuard,
}

impl ScanBytes {
    /// 原本 `source` を読む。
    pub(crate) fn new(source: Source) -> Self {
        Self {
            source,
            guard: SourceGuard::Unwatched,
        }
    }

    /// 原本 `source` を読み、置き換えの直前に、道筋 `path` の今の印が `opened` のままかを確かめる
    /// （名前を付けて保存・GitHub Issue #126）。
    pub(crate) fn guarded(source: Source, path: PathBuf, opened: FileStamp) -> Self {
        Self {
            source,
            guard: SourceGuard::Path(path, opened),
        }
    }

    /// 開いたままの原本の印を、保存完了直前にもう一度確かめる（ADR 0039・GitHub Issue #552）。
    pub(crate) fn retained(source: Source, opened: FileStamp) -> Self {
        Self {
            source,
            guard: SourceGuard::Retained(opened),
        }
    }
}

impl SourceBytes for ScanBytes {
    type Failure = ErrorKind;

    fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> Result<usize, ErrorKind> {
        let Some(size) = BlockSize::new(buffer.len()) else {
            return Ok(0);
        };
        let block = self
            .source
            .read_block(offset, size)
            .map_err(|failure| match failure {
                ScanFailure::Open(kind)
                | ScanFailure::Read { kind, .. }
                | ScanFailure::Spawn(kind) => kind,
                ScanFailure::OutOfRange(_) | ScanFailure::WorkerPanicked => ErrorKind::InvalidInput,
            })?;
        let count = block.len().min(buffer.len());
        if let (Some(to), Some(from)) = (buffer.get_mut(..count), block.get(..count)) {
            to.copy_from_slice(from);
        }
        Ok(count)
    }

    fn unchanged(&mut self) -> bool {
        match &self.guard {
            SourceGuard::Unwatched => true,
            SourceGuard::Path(path, opened) => stamp_of(path).ok() == Some(*opened),
            SourceGuard::Retained(opened) => self
                .source
                .metadata()
                .ok()
                .flatten()
                .is_some_and(|metadata| stamp_of_metadata(&metadata) == *opened),
        }
    }

    fn size(&self) -> Option<u64> {
        Some(self.source.len())
    }
}
