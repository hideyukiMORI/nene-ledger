//! `rename` による置き換え（Linux・ADR 0025 の決定 4）。

use std::io::ErrorKind;
use std::path::Path;

use nene_ledger_application::replace_failure::ReplaceFailure;
use nene_ledger_application::replacing::Replacing;

/// `rename` で置き換え、Unix ではフォルダも同期する。同じフォルダの中の `rename` は原子的で、途中で落ちても
/// 元の名前には原本か新しい内容のどちらかがある。🔴 Windows では使わない（ACL と名前つきストリームを引き継がない・
/// 施主の判断 1。合成ルートが adapters-windows の `ReplaceFileW` を選ぶ）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenameReplacing;

impl Replacing for RenameReplacing {
    type Location = Path;

    fn replace(&self, replacement: &Path, target: &Path) -> Result<(), ReplaceFailure> {
        std::fs::rename(replacement, target).map_err(|error| failure_of(error.kind()))?;
        sync_folder(target);
        Ok(())
    }

    fn free_space(&self, folder: &Path) -> Option<u64> {
        free_bytes(folder)
    }
}

/// フォルダ `folder` のあるファイルシステムの、今の利用者が使える空きのバイト数（`statvfs` の `f_bavail` × `f_frsize`。
/// 管理者のための予約分は入らない・SAVE-02・ADR 0043）。読めない・掛け算があふれるなら `None`（確かめずに書く）。
#[cfg(unix)]
fn free_bytes(folder: &Path) -> Option<u64> {
    let volume = rustix::fs::statvfs(folder).ok()?;
    volume.f_bavail.checked_mul(volume.f_frsize)
}

/// Unix の外では読む口を持たない（この経路は Windows では使わない。Windows は adapters-windows の `GetDiskFreeSpaceExW`）。
#[cfg(not(unix))]
const fn free_bytes(_folder: &Path) -> Option<u64> {
    None
}

/// `rename` の失敗の種類。
fn failure_of(kind: ErrorKind) -> ReplaceFailure {
    if kind == ErrorKind::PermissionDenied || kind == ErrorKind::ReadOnlyFilesystem {
        ReplaceFailure::Denied
    } else if kind == ErrorKind::ResourceBusy {
        ReplaceFailure::Locked
    } else {
        ReplaceFailure::Other
    }
}

/// 名前の変更を記憶装置に届ける（Unix）。失敗しても、置き換えそのものは済んでいるので知らせない。
#[cfg(unix)]
fn sync_folder(target: &Path) {
    if let Some(folder) = target.parent()
        && let Ok(handle) = std::fs::File::open(folder)
    {
        drop(handle.sync_all());
    }
}

/// Unix の外ではフォルダを開いて同期できない（この経路は Windows では使わない）。
#[cfg(not(unix))]
fn sync_folder(_target: &Path) {}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// 一時フォルダのあるファイルシステムの空きを読める。無いフォルダは読めない（確かめずに書く側に倒れる・SAVE-02）。
    #[test]
    fn the_free_space_of_a_folder_is_read() {
        let folder = std::env::temp_dir();
        assert!(
            RenameReplacing
                .free_space(&folder)
                .is_some_and(|free| free > 0)
        );
        assert_eq!(
            RenameReplacing.free_space(&folder.join("nene-ledger-no-such-folder")),
            None
        );
    }
}
