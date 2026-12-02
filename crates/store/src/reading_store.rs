//! 明示的に確定した読み方だけを、同じ原本に記憶する（ADR0042）。

use crate::reading_failure::ReadingFailure;
use crate::reading_file::{self, Readings};
use crate::reading_lookup::ReadingLookup;
use crate::reading_profile::ReadingProfile;
use crate::reading_record::ReadingRecord;
use nene_ledger_application::file_stamp::FileStamp;
use nene_ledger_application::replacing::Replacing;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// 他の窓の記録を更新のたびに読み直す。読み込み失敗を空の設定に置き換えない。
#[derive(Debug, Clone)]
pub struct ReadingStore {
    path: PathBuf,
}

impl ReadingStore {
    /// 設定ファイルの場所。合成ルートが既存の設定ディレクトリから渡す。
    #[must_use]
    pub fn at(path: PathBuf) -> Self {
        Self { path }
    }

    /// 同じ場所・同じ原本の記録だけを返す。
    ///
    /// # Errors
    /// 設定が壊れている、読めない、または開いた原本が既に変わったとき。
    pub fn lookup(&self, path: &Path, stamp: FileStamp) -> Result<ReadingLookup, ReadingFailure> {
        let key = self.source_key(path, stamp)?;
        Ok(match self.load()?.remove(&key) {
            None => ReadingLookup::Missing,
            Some(record) if record.stamp() == stamp => ReadingLookup::Found(record),
            Some(_) => ReadingLookup::Changed,
        })
    }

    /// 明示的な読み直しの成功を記憶する。同じ鍵は最後に確定した窓が更新する。
    ///
    /// # Errors
    /// 原本の変化、設定の破損・上限・競合・I/O失敗。既存の記録は保持する。
    pub fn remember<R: Replacing<Location = Path>>(
        &self,
        source: (&Path, FileStamp, ReadingProfile),
        replacing: &R,
    ) -> Result<ReadingRecord, ReadingFailure> {
        self.update((None, source), replacing)
    }

    /// 自身の保存後に原本の印を継ぐ。別窓が元の記録を変更した場合は更新しない。
    ///
    /// # Errors
    /// `remember` の失敗に加え、復元・記憶した元の記録が既に変わったとき。
    pub fn advance<R: Replacing<Location = Path>>(
        &self,
        previous: &ReadingRecord,
        source: (&Path, FileStamp, ReadingProfile),
        replacing: &R,
    ) -> Result<ReadingRecord, ReadingFailure> {
        self.update((Some(previous), source), replacing)
    }

    fn update<R: Replacing<Location = Path>>(
        &self,
        (previous, source): (Option<&ReadingRecord>, (&Path, FileStamp, ReadingProfile)),
        replacing: &R,
    ) -> Result<ReadingRecord, ReadingFailure> {
        let (path, stamp, profile) = source;
        let key = self.source_key(path, stamp)?;
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| io_failure(&error))?;
        }
        let _lock = self.lock()?;
        let mut records = self.load()?;
        let record = ReadingRecord::new(key, stamp, profile);
        if let Some(previous) = previous {
            check_previous(&records, previous, &record)?;
        }
        records.insert(record.key().to_owned(), record.clone());
        let encoded = reading_file::encode(&records)?;
        if self.source_key(path, stamp)? != record.key() {
            return Err(ReadingFailure::Changed);
        }
        self.write(&encoded, replacing)?;
        Ok(record)
    }

    fn source_key(&self, path: &Path, stamp: FileStamp) -> Result<String, ReadingFailure> {
        if stamp.modified().is_none()
            || crate::stamping::stamp_of(path).map_err(ReadingFailure::Io)? != stamp
        {
            return Err(ReadingFailure::Changed);
        }
        let key = crate::reading_path::key(path)?;
        // 設定自身を開いた場合も、保存以外の道筋で原本を書き換えない。
        if self.path.exists() && crate::reading_path::key(&self.path)? == key {
            return Err(ReadingFailure::OwnSettings);
        }
        Ok(key)
    }

    fn load(&self) -> Result<Readings, ReadingFailure> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Readings::new());
            }
            Err(error) => return Err(io_failure(&error)),
        };
        let mut bytes = Vec::new();
        file.take(u64::try_from(reading_file::MAX_BYTES).unwrap_or(u64::MAX - 1) + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| io_failure(&error))?;
        if bytes.len() > reading_file::MAX_BYTES {
            return Err(ReadingFailure::TooLarge);
        }
        let text = std::str::from_utf8(&bytes).map_err(|_error| ReadingFailure::Invalid)?;
        reading_file::parse(text)
    }

    fn lock(&self) -> Result<File, ReadingFailure> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.path.with_extension("lock"))
            .map_err(|error| io_failure(&error))?;
        file.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => ReadingFailure::Busy,
            TryLockError::Error(error) => io_failure(&error),
        })?;
        Ok(file)
    }

    fn write<R: Replacing<Location = Path>>(
        &self,
        text: &str,
        replacing: &R,
    ) -> Result<(), ReadingFailure> {
        let (mut file, temporary) =
            crate::temporary_file::create_beside(&self.path).map_err(ReadingFailure::Io)?;
        let result = file
            .write_all(text.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|error| io_failure(&error));
        drop(file);
        let result = result.and_then(|()| {
            if self.path.exists() {
                replacing
                    .replace(&temporary, &self.path)
                    .map_err(ReadingFailure::Replace)
            } else {
                std::fs::rename(&temporary, &self.path).map_err(|error| io_failure(&error))
            }
        });
        if result.is_err() {
            drop(std::fs::remove_file(&temporary));
        }
        result
    }
}

fn check_previous(
    records: &Readings,
    previous: &ReadingRecord,
    next: &ReadingRecord,
) -> Result<(), ReadingFailure> {
    if records.get(previous.key()) != Some(previous) {
        return Err(ReadingFailure::Changed);
    }
    if next.key() != previous.key()
        && records
            .get(next.key())
            .is_some_and(|record| record.stamp() == next.stamp() && record != next)
    {
        return Err(ReadingFailure::Changed);
    }
    Ok(())
}

fn io_failure(error: &std::io::Error) -> ReadingFailure {
    ReadingFailure::Io(error.kind())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rename_replacing::RenameReplacing;
    use crate::stamping::stamp_of;
    use nene_ledger_core::dialect::Dialect;
    use nene_ledger_core::text_encoding::TextEncoding;
    use nene_ledger_core::text_format::TextFormat;

    fn setup(name: &str) -> (PathBuf, ReadingStore, PathBuf) {
        let directory =
            std::env::temp_dir().join(format!("ledger-reading-{name}-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&directory));
        std::fs::create_dir_all(&directory).unwrap();
        let source = directory.join("日本語.csv");
        std::fs::write(&source, b"a,b\n1,2\n").unwrap();
        let store = ReadingStore::at(directory.join("readings.v1.txt"));
        (directory, store, source)
    }

    fn profile(encoding: TextEncoding) -> ReadingProfile {
        ReadingProfile::new(TextFormat::new(encoding, Dialect::rfc4180()), None)
    }

    #[test]
    fn reading_store_remembers_only_the_same_location_and_stamp() {
        let (directory, store, source) = setup("same");
        let stamp = stamp_of(&source).unwrap();
        assert_eq!(store.lookup(&source, stamp), Ok(ReadingLookup::Missing));
        let remembered = store
            .remember(
                (&source, stamp, profile(TextEncoding::Utf8)),
                &RenameReplacing,
            )
            .unwrap();
        assert_eq!(
            store.lookup(&source, stamp),
            Ok(ReadingLookup::Found(remembered))
        );
        std::fs::write(&source, b"different contents\n").unwrap();
        assert_eq!(store.lookup(&source, stamp), Err(ReadingFailure::Changed));
        assert_eq!(
            store.lookup(&source, stamp_of(&source).unwrap()),
            Ok(ReadingLookup::Changed)
        );
        let other = directory.join("other.csv");
        std::fs::copy(&source, &other).unwrap();
        assert_eq!(
            store.lookup(&other, stamp_of(&other).unwrap()),
            Ok(ReadingLookup::Missing)
        );
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reading_store_merges_other_paths_and_rejects_stale_automatic_updates() {
        let (directory, store, source) = setup("merge");
        let stamp = stamp_of(&source).unwrap();
        let first = store
            .remember(
                (&source, stamp, profile(TextEncoding::Utf8)),
                &RenameReplacing,
            )
            .unwrap();
        let other = directory.join("other.csv");
        std::fs::write(&other, b"other\n").unwrap();
        let second = ReadingStore::at(store.path.clone());
        let other_record = second
            .remember(
                (
                    &other,
                    stamp_of(&other).unwrap(),
                    profile(TextEncoding::ShiftJis),
                ),
                &RenameReplacing,
            )
            .unwrap();
        let latest = second
            .remember(
                (&source, stamp, profile(TextEncoding::Windows1252)),
                &RenameReplacing,
            )
            .unwrap();
        assert_eq!(
            store.advance(&first, (&source, stamp, first.profile()), &RenameReplacing),
            Err(ReadingFailure::Changed)
        );
        assert_eq!(
            store.lookup(&source, stamp),
            Ok(ReadingLookup::Found(latest))
        );
        assert_eq!(
            store.lookup(&other, stamp_of(&other).unwrap()),
            Ok(ReadingLookup::Found(other_record))
        );
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reading_store_save_and_save_as_inherit_only_the_latest_record() {
        let (directory, store, source) = setup("inherit");
        let first = store
            .remember(
                (
                    &source,
                    stamp_of(&source).unwrap(),
                    profile(TextEncoding::Utf8),
                ),
                &RenameReplacing,
            )
            .unwrap();
        std::fs::write(&source, b"saved version\n").unwrap();
        let saved = store
            .advance(
                &first,
                (&source, stamp_of(&source).unwrap(), first.profile()),
                &RenameReplacing,
            )
            .unwrap();
        let other = directory.join("saved-as.csv");
        std::fs::write(&other, b"saved as\n").unwrap();
        let next = store
            .advance(
                &saved,
                (&other, stamp_of(&other).unwrap(), saved.profile()),
                &RenameReplacing,
            )
            .unwrap();
        assert_eq!(
            store.lookup(&source, stamp_of(&source).unwrap()),
            Ok(ReadingLookup::Found(saved.clone()))
        );
        assert_eq!(
            store.lookup(&other, stamp_of(&other).unwrap()),
            Ok(ReadingLookup::Found(next))
        );
        store
            .remember(
                (
                    &other,
                    stamp_of(&other).unwrap(),
                    profile(TextEncoding::ShiftJis),
                ),
                &RenameReplacing,
            )
            .unwrap();
        assert_eq!(
            store.advance(
                &saved,
                (&other, stamp_of(&other).unwrap(), saved.profile()),
                &RenameReplacing
            ),
            Err(ReadingFailure::Changed)
        );
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reading_store_preserves_corrupt_settings_and_refuses_its_own_source() {
        let (directory, store, source) = setup("corrupt");
        let stamp = stamp_of(&source).unwrap();
        for bytes in [
            &b"version = 99\n"[..],
            b"version = 1\nreading = broken\n",
            b"\xff",
        ] {
            std::fs::write(&store.path, bytes).unwrap();
            assert_eq!(
                store.remember(
                    (&source, stamp, profile(TextEncoding::Utf8)),
                    &RenameReplacing
                ),
                Err(ReadingFailure::Invalid)
            );
            assert_eq!(std::fs::read(&store.path).unwrap(), bytes);
        }
        assert_eq!(
            store.remember(
                (
                    &store.path,
                    stamp_of(&store.path).unwrap(),
                    profile(TextEncoding::Utf8)
                ),
                &RenameReplacing
            ),
            Err(ReadingFailure::OwnSettings)
        );
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reading_store_lock_contention_preserves_settings_and_releases_on_drop() {
        let (directory, store, source) = setup("lock");
        let stamp = stamp_of(&source).unwrap();
        let lock = store.lock().unwrap();
        assert_eq!(
            store.remember(
                (&source, stamp, profile(TextEncoding::Utf8)),
                &RenameReplacing
            ),
            Err(ReadingFailure::Busy)
        );
        assert!(!store.path.exists());
        drop(lock);
        store
            .remember(
                (&source, stamp, profile(TextEncoding::Utf8)),
                &RenameReplacing,
            )
            .unwrap();
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[derive(Debug)]
    struct Denied;
    impl Replacing for Denied {
        type Location = Path;
        fn replace(
            &self,
            _replacement: &Path,
            _target: &Path,
        ) -> Result<(), nene_ledger_application::replace_failure::ReplaceFailure> {
            Err(nene_ledger_application::replace_failure::ReplaceFailure::Denied)
        }
    }

    #[test]
    fn reading_store_failed_replace_preserves_records_and_cleans_temporary() {
        let (directory, store, source) = setup("denied");
        let stamp = stamp_of(&source).unwrap();
        store
            .remember(
                (&source, stamp, profile(TextEncoding::Utf8)),
                &RenameReplacing,
            )
            .unwrap();
        let before = std::fs::read(&store.path).unwrap();
        let count = std::fs::read_dir(&directory).unwrap().count();
        assert_eq!(
            store.remember((&source, stamp, profile(TextEncoding::ShiftJis)), &Denied),
            Err(ReadingFailure::Replace(
                nene_ledger_application::replace_failure::ReplaceFailure::Denied
            ))
        );
        assert_eq!(std::fs::read(&store.path).unwrap(), before);
        assert_eq!(std::fs::read_dir(&directory).unwrap().count(), count);
        assert_eq!(std::fs::read(&source).unwrap(), b"a,b\n1,2\n");
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn reading_store_non_unicode_names_do_not_collide() {
        use std::os::unix::ffi::OsStringExt;
        let (directory, store, source) = setup("native-name");
        let mut records = Vec::new();
        for byte in [0xfe, 0xff] {
            let path = directory.join(std::ffi::OsString::from_vec(vec![b'a', byte, b'.', b'c']));
            std::fs::write(&path, b"a,b\n").unwrap();
            let record = store
                .remember(
                    (&path, stamp_of(&path).unwrap(), profile(TextEncoding::Utf8)),
                    &RenameReplacing,
                )
                .unwrap();
            records.push((path, record));
        }
        assert_ne!(records[0].1.key(), records[1].1.key());
        for (path, record) in records {
            assert_eq!(
                store.lookup(&path, stamp_of(&path).unwrap()),
                Ok(ReadingLookup::Found(record))
            );
        }
        assert!(source.exists());
        std::fs::remove_dir_all(directory).unwrap();
    }
}
