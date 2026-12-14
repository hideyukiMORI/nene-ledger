//! `ReplaceFileW` による置き換えと、保存先の空き（ADR 0025 の決定 2・3・4・施主の判断 1・3）。

use std::path::Path;
use std::time::Duration;

use nene_ledger_application::replace_failure::ReplaceFailure;
use nene_ledger_application::replacing::Replacing;
use windows::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_LOCK_VIOLATION, ERROR_SHARING_VIOLATION,
    ERROR_UNABLE_TO_MOVE_REPLACEMENT, ERROR_UNABLE_TO_MOVE_REPLACEMENT_2,
    ERROR_UNABLE_TO_REMOVE_REPLACED, WIN32_ERROR,
};
use windows::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, REPLACEFILE_IGNORE_MERGE_ERRORS, ReplaceFileW,
};
use windows::core::{HRESULT, HSTRING, PCWSTR};

/// 最初の再試行までの待ち。倍にしながら `RETRIES` 回まで試す（合わせて約 1.6 秒・施主の判断 3）。
const FIRST_WAIT: Duration = Duration::from_millis(50);
/// 再試行の回数。
const RETRIES: u32 = 5;

/// `ReplaceFileW` で置き換える。原本の ACL・属性・名前つきストリームを引き継ぐ（`WRITE_DAC` が無ければ ACL は
/// 引き継がずに成功する）。共有違反・ロックの違反・アクセスの拒否・1175 は、ウイルス対策や検索の索引付けが一時的に
/// 掴んでいることが多いので、待って再試行する。🔴 Windows の実機での確かめはまだ（QLT-013）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileReplacing;

impl Replacing for FileReplacing {
    type Location = Path;

    fn replace(&self, replacement: &Path, target: &Path) -> Result<(), ReplaceFailure> {
        self.replace_with_retry_check(replacement, target, &|| true)
    }

    fn replace_with_retry_check(
        &self,
        replacement: &Path,
        target: &Path,
        unchanged: &dyn Fn() -> bool,
    ) -> Result<(), ReplaceFailure> {
        self.replace_waiting((replacement, target), unchanged, std::thread::sleep)
    }

    fn check_links(&self, target: &Path) -> Result<(), ReplaceFailure> {
        use std::os::windows::fs::OpenOptionsExt;
        // 内容の読み書き権限は要求せず、属性を照会する間も他の読み書き・削除を妨げない。
        let file = std::fs::OpenOptions::new()
            .access_mode(0)
            .open(target)
            .map_err(|_open_error| ReplaceFailure::Other)?;
        nene_ledger_application::replacing::check_link_count(links_of(&file)?)
    }

    fn free_space(&self, folder: &Path) -> Option<u64> {
        free_bytes(&HSTRING::from(folder))
    }
}

impl FileReplacing {
    fn replace_waiting(
        self,
        (replacement, target): (&Path, &Path),
        unchanged: &dyn Fn() -> bool,
        mut pause: impl FnMut(Duration),
    ) -> Result<(), ReplaceFailure> {
        let replaced = HSTRING::from(target);
        let replacing = HSTRING::from(replacement);
        let mut wait = FIRST_WAIT;
        let mut attempt = 0_u32;
        loop {
            let Err(code) = replace_once(&replaced, &replacing) else {
                return Ok(());
            };
            let failure = failure_of(code);
            if failure != ReplaceFailure::Locked || attempt == RETRIES {
                return Err(failure);
            }
            pause(wait);
            self.check_links(target)?;
            if !unchanged() {
                return Err(ReplaceFailure::ChangedOutside);
            }
            wait = wait.saturating_mul(2);
            attempt = attempt.saturating_add(1);
        }
    }
}

/// ハンドルが指すファイルのハードリンク数。
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 の GetFileInformationByHandle でリンク数を読む（ADR 0002 の 4・ADR 0025 の決定 5）"
)]
pub(crate) fn links_of(file: &std::fs::File) -> Result<u64, ReplaceFailure> {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };

    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: file は呼び出し中借用しているためハンドルは有効。info は書き込み可能な構造体で、
    // 関数はポインターを保持しない。失敗時は出力を使わない。
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &raw mut info) }
        .map_err(|error| failure_of(error.code()))?;
    Ok(u64::from(info.nNumberOfLinks))
}

/// フォルダ `folder` のあるボリュームの、今の利用者が使える空きのバイト数（割り当ての上限があればその内・SAVE-02・
/// GitHub Issue #515）。読めなければ `None`。
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 の GetDiskFreeSpaceExW を呼ぶ（ADR 0002 の 4・ADR 0025 の決定 2）"
)]
fn free_bytes(folder: &HSTRING) -> Option<u64> {
    let mut available = 0_u64;
    // SAFETY: フォルダの名前は呼び出しの間生きている HSTRING（ヌルで終わる UTF-16）。受け取る先は、呼び出しの間
    // 生きている u64 への書き込める参照 1 つだけで、ほかの 2 つは受け取らない（NULL）。
    unsafe { GetDiskFreeSpaceExW(folder, Some(&raw mut available), None, None) }.ok()?;
    Some(available)
}

#[expect(
    unsafe_code,
    reason = "RS-010: Win32 の ReplaceFileW を呼ぶ（ADR 0002 の 4・ADR 0025 の決定 4）"
)]
fn replace_once(replaced: &HSTRING, replacing: &HSTRING) -> Result<(), HRESULT> {
    // SAFETY: 2 つの名前は呼び出しの間生きている HSTRING（ヌルで終わる UTF-16）。backup は渡さない（NULL）。
    // lpexclude と lpreserved は文書どおり NULL。
    unsafe {
        ReplaceFileW(
            replaced,
            replacing,
            PCWSTR::null(),
            REPLACEFILE_IGNORE_MERGE_ERRORS,
            None,
            None,
        )
    }
    .map_err(|error| error.code())
}

/// 失敗の種類。再試行する価値のあるもの（一時的なロック）は `Locked`。
fn failure_of(code: HRESULT) -> ReplaceFailure {
    let is = |error: WIN32_ERROR| code == HRESULT::from_win32(error.0);
    if is(ERROR_SHARING_VIOLATION)
        || is(ERROR_LOCK_VIOLATION)
        || is(ERROR_ACCESS_DENIED)
        || is(ERROR_UNABLE_TO_REMOVE_REPLACED)
    {
        ReplaceFailure::Locked
    } else if is(ERROR_UNABLE_TO_MOVE_REPLACEMENT) || is(ERROR_UNABLE_TO_MOVE_REPLACEMENT_2) {
        ReplaceFailure::Interrupted
    } else {
        ReplaceFailure::Other
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::PathBuf;

    /// テストごとの一時のフォルダ（Windows の一時フォルダの中・テストの名前で分ける）。
    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir()
            .join("nene-ledger-replacing")
            .join(name);
        let _cleared = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// 一時フォルダのあるボリュームの空きを読める。無いフォルダは読めない（確かめずに書く側に倒れる・SAVE-02）。
    #[test]
    fn the_free_space_of_a_folder_is_read() {
        let folder = folder("space");
        assert!(
            FileReplacing
                .free_space(&folder)
                .is_some_and(|free| free > 0)
        );
        assert_eq!(
            FileReplacing.free_space(&folder.join("no-such-folder")),
            None
        );
    }

    #[test]
    fn a_change_during_retry_preserves_the_other_writers_bytes() {
        let folder = folder("change-during-retry");
        let target = folder.join("t.csv");
        let replacement = folder.join("t.tmp");
        fs::write(&target, b"old").unwrap();
        fs::write(&replacement, b"new").unwrap();
        let mut held = Some(
            fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(&target)
                .unwrap(),
        );
        let result = FileReplacing.replace_waiting(
            (&replacement, &target),
            &|| fs::read(&target).is_ok_and(|bytes| bytes == b"old"),
            |_delay| {
                drop(held.take());
                fs::write(&target, b"another writer").unwrap();
            },
        );
        assert_eq!(result, Err(ReplaceFailure::ChangedOutside));
        assert_eq!(fs::read(&target).unwrap(), b"another writer");
        assert_eq!(fs::read(&replacement).unwrap(), b"new");
    }

    #[test]
    fn a_hard_link_added_during_retry_prevents_replacement() {
        let folder = folder("link-during-retry");
        let target = folder.join("t.csv");
        let replacement = folder.join("t.tmp");
        let alias = folder.join("alias.csv");
        fs::write(&target, b"old").unwrap();
        fs::write(&replacement, b"new").unwrap();
        let mut held = Some(
            fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(&target)
                .unwrap(),
        );
        let result = FileReplacing.replace_waiting((&replacement, &target), &|| true, |_delay| {
            drop(held.take());
            fs::hard_link(&target, &alias).unwrap();
        });
        assert_eq!(result, Err(ReplaceFailure::HardLinked(2)));
        assert_eq!(fs::read(&target).unwrap(), b"old");
        assert_eq!(fs::read(&alias).unwrap(), b"old");
        assert_eq!(fs::read(&replacement).unwrap(), b"new");
    }

    /// 掴まれていない原本は、一時ファイルの中身に置き換わり、一時ファイルは無くなる（ADR 0025 の決定 4）。
    #[test]
    fn an_unheld_file_is_replaced() {
        let folder = folder("unheld");
        let (target, replacement) = (folder.join("t.csv"), folder.join("t.tmp"));
        fs::write(&target, b"old\n").unwrap();
        fs::write(&replacement, b"new\n").unwrap();
        assert_eq!(FileReplacing.replace(&replacement, &target), Ok(()));
        assert_eq!(fs::read(&target).unwrap(), b"new\n");
        assert!(!replacement.exists());
    }

    /// ほかのアプリが共有の指定なしで掴んでいる原本（Excel が開いているのと同じ共有違反）は、再試行の後で `Locked`
    /// になり、原本は元のまま、一時ファイルも残る（ADR 0025 の施主の判断 3・FILE-04 の後半）。
    #[test]
    fn a_file_held_without_sharing_stays_and_is_reported_locked() {
        let folder = folder("held");
        let (target, replacement) = (folder.join("t.csv"), folder.join("t.tmp"));
        fs::write(&target, b"old\n").unwrap();
        fs::write(&replacement, b"new\n").unwrap();
        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&target)
            .unwrap();
        assert_eq!(
            FileReplacing.replace(&replacement, &target),
            Err(ReplaceFailure::Locked)
        );
        drop(held);
        assert_eq!(fs::read(&target).unwrap(), b"old\n");
        assert_eq!(fs::read(&replacement).unwrap(), b"new\n");
        // 放せば、もう一度の保存で置き換わる（再試行）。
        assert_eq!(FileReplacing.replace(&replacement, &target), Ok(()));
        assert_eq!(fs::read(&target).unwrap(), b"new\n");
    }
}
