//! 検査規則のテキストを選ばれた場所で読み書きする（ADR 0008、ARC-007）。
use nene_ledger_application::check_file::LIMIT;
use std::fs;
use std::io::{self, ErrorKind, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

/// 実行ファイルと同じ場所にある検査規則の一覧。
///
/// # Errors
/// 実行ファイルの位置が不明か規則のディレクトリを開けない。
pub fn presets() -> io::Result<fs::ReadDir> {
    fs::read_dir(std::env::current_exe()?.with_file_name("checks"))
}

/// 通常ファイルだけを上限付きで読む。
///
/// # Errors
/// 読めない・UTF-8 以外・上限超過。
pub fn read(path: &Path) -> io::Result<String> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(ErrorKind::InvalidInput.into());
    }
    let limit = u64::try_from(LIMIT).map_err(|_error| ErrorKind::InvalidInput)?;
    if metadata.len() > limit {
        return Err(ErrorKind::FileTooLarge.into());
    }
    let mut text = String::new();
    fs::File::open(path)?
        .take(limit.saturating_add(1))
        .read_to_string(&mut text)?;
    if text.len() > LIMIT {
        return Err(ErrorKind::FileTooLarge.into());
    }
    Ok(text)
}

/// 同じフォルダの同期済み一時ファイルに、存在しない名前を付ける。
///
/// # Errors
/// 上限超過、既存の名前、書き込み・同期・リンク作成の失敗。
pub fn create(path: &Path, text: &str) -> io::Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    if text.len() > LIMIT {
        return Err(ErrorKind::FileTooLarge.into());
    }
    let mut name = path
        .file_name()
        .ok_or(ErrorKind::InvalidInput)?
        .to_os_string();
    name.push(format!(
        ".ledger-{}-{}.tmp",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    let temporary = path.with_file_name(name);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(&temporary)?;
    let written = file
        .write_all(text.as_bytes())
        .and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| fs::hard_link(&temporary, path));
    drop(fs::remove_file(temporary));
    result
}
