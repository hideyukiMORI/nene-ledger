//! 正規化したOSパスの可逆な鍵（ADR0042）。非Unicodeの名前を置換しない。

use crate::reading_failure::ReadingFailure;
use std::fmt::Write;
use std::path::Path;

pub(crate) fn key(path: &Path) -> Result<String, ReadingFailure> {
    let canonical =
        std::fs::canonicalize(path).map_err(|error| ReadingFailure::Io(error.kind()))?;
    Ok(native_key(&canonical))
}

#[cfg(unix)]
fn native_key(path: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut key = String::from("unix:");
    for byte in path.as_os_str().as_bytes() {
        let _written = write!(key, "{byte:02x}");
    }
    key
}

#[cfg(windows)]
fn native_key(path: &Path) -> String {
    use std::os::windows::ffi::OsStrExt;
    let mut key = String::from("windows:");
    for unit in path.as_os_str().encode_wide() {
        let _written = write!(key, "{unit:04x}");
    }
    key
}

pub(crate) fn valid(key: &str) -> bool {
    let (hex, width) = if let Some(hex) = key.strip_prefix("unix:") {
        (hex, 2_usize)
    } else if let Some(hex) = key.strip_prefix("windows:") {
        (hex, 4_usize)
    } else {
        return false;
    };
    !hex.is_empty()
        && hex.len().is_multiple_of(width)
        && hex
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
