//! 読み方の記憶と、GUI の確定・保存成功を結ぶ（ADR0042）。

use crate::reader::Reader;
#[cfg(windows)]
use nene_ledger_adapters_windows::saved_settings::SettingsStore;
#[cfg(not(windows))]
use nene_ledger_adapters_x11::saved_settings::SettingsStore;
use nene_ledger_application::document::Document;
use nene_ledger_application::file_stamp::FileStamp;
use nene_ledger_application::notice::Notice;
use nene_ledger_application::reading_memory_notice::ReadingMemoryNotice;
use nene_ledger_scan::source::Source;
use nene_ledger_store::reading_failure::ReadingFailure;
use nene_ledger_store::reading_lookup::ReadingLookup;
use nene_ledger_store::reading_profile::ReadingProfile;
use nene_ledger_store::reading_record::ReadingRecord;
use nene_ledger_store::reading_store::ReadingStore;
use nene_ledger_store::stamping::stamp_of_metadata;

/// 復元・明示確定が成功した記録だけが、保存後に新しい印を引き継げる。
#[derive(Debug)]
pub(crate) struct ReadingMemory {
    store: Option<ReadingStore>,
    record: Option<ReadingRecord>,
    notice: Option<Notice>,
}

impl ReadingMemory {
    pub(crate) fn without_store() -> Self {
        Self::new(None, None)
    }

    fn new(store: Option<ReadingStore>, notice: Option<Notice>) -> Self {
        Self {
            store,
            record: None,
            notice,
        }
    }

    #[cfg(test)]
    pub(crate) fn at(path: std::path::PathBuf) -> Self {
        Self::new(Some(ReadingStore::at(path)), None)
    }

    pub(crate) fn load() -> Self {
        match SettingsStore::in_config_directory() {
            Ok(settings) => Self::new(
                Some(ReadingStore::at(
                    settings.path().with_file_name("readings.v1.txt"),
                )),
                None,
            ),
            Err(_failure) => Self::new(
                None,
                Some(Notice::ReadingMemory(ReadingMemoryNotice::Unavailable)),
            ),
        }
    }

    pub(crate) fn restore(
        &mut self,
        path: &std::path::Path,
        source: &Source,
        stamp: Option<FileStamp>,
    ) -> Option<ReadingProfile> {
        let result = stamp.ok_or(ReadingFailure::Changed).and_then(|stamp| {
            same_source(source, stamp)?;
            self.store
                .as_ref()
                .ok_or(ReadingFailure::Invalid)?
                .lookup(path, stamp)
        });
        match result {
            Ok(ReadingLookup::Found(record)) => {
                let profile = record.profile();
                self.record = Some(record);
                Some(profile)
            }
            Ok(ReadingLookup::Missing) => None,
            Ok(ReadingLookup::Changed) | Err(ReadingFailure::Changed) => {
                self.notice = Some(Notice::ReadingMemory(ReadingMemoryNotice::Changed));
                None
            }
            Err(_failure) => {
                self.notice = Some(Notice::ReadingMemory(ReadingMemoryNotice::Unavailable));
                None
            }
        }
    }

    pub(crate) fn notice(&self) -> Option<Notice> {
        self.notice
    }

    pub(crate) fn forget_qualification(&mut self) {
        self.record = None;
    }

    /// 明示確定または保存成功。設定の失敗は表の読み書きの成功を取り消さない。
    pub(crate) fn remember(
        &mut self,
        reader: &Reader,
        document: &Document,
        explicit: bool,
    ) -> Option<Notice> {
        if reader.path().is_none() || (!explicit && self.record.is_none()) {
            return None;
        }
        let result = self.update(reader, document, explicit);
        match result {
            Ok(record) => {
                self.record = Some(record);
                None
            }
            Err(_failure) => {
                self.record = None;
                Some(Notice::ReadingMemory(ReadingMemoryNotice::Unsaved))
            }
        }
    }

    fn update(
        &self,
        reader: &Reader,
        document: &Document,
        explicit: bool,
    ) -> Result<ReadingRecord, ReadingFailure> {
        let store = self.store.as_ref().ok_or(ReadingFailure::Invalid)?;
        let path = reader.path().ok_or(ReadingFailure::Changed)?;
        let stamp = reader.opened().ok_or(ReadingFailure::Changed)?;
        same_source(
            &reader
                .source_copy()
                .map_err(|_failure| ReadingFailure::Changed)?,
            stamp,
        )?;
        let profile =
            ReadingProfile::new(document.format_summary().format(), document.header_record());
        #[cfg(windows)]
        let replacing = nene_ledger_adapters_windows::file_replacing::FileReplacing;
        #[cfg(not(windows))]
        let replacing = nene_ledger_store::rename_replacing::RenameReplacing;
        if explicit {
            store.remember((path, stamp, profile), &replacing)
        } else {
            store.advance(
                self.record.as_ref().ok_or(ReadingFailure::Changed)?,
                (path, stamp, profile),
                &replacing,
            )
        }
    }
}

fn same_source(source: &Source, expected: FileStamp) -> Result<(), ReadingFailure> {
    let actual = source
        .metadata()
        .map_err(|_failure| ReadingFailure::Changed)?
        .map(|metadata| stamp_of_metadata(&metadata));
    if actual == Some(expected) {
        Ok(())
    } else {
        Err(ReadingFailure::Changed)
    }
}
