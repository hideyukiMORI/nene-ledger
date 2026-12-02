//! 最後に読んだ読み方記録。保存後の自動更新で別窓の変更を見つける。

use crate::reading_profile::ReadingProfile;
use nene_ledger_application::file_stamp::FileStamp;

/// 同じ場所・同じ原本で復元または記憶に成功した記録（ADR0042）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingRecord {
    key: String,
    stamp: FileStamp,
    profile: ReadingProfile,
}

impl ReadingRecord {
    pub(crate) fn new(key: String, stamp: FileStamp, profile: ReadingProfile) -> Self {
        Self {
            key,
            stamp,
            profile,
        }
    }

    pub(crate) fn key(&self) -> &str {
        &self.key
    }
    pub(crate) fn stamp(&self) -> FileStamp {
        self.stamp
    }

    /// 記憶した読み方。
    #[must_use]
    pub fn profile(&self) -> ReadingProfile {
        self.profile
    }
}
