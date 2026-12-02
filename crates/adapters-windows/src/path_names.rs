//! Windows の大小文字を区別しない保存先の比較。

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::Win32::Globalization::{CSTR_GREATER_THAN, CSTR_LESS_THAN, CompareStringOrdinal};

/// 解決済みの保存先名を、Windows の序数比較で大小文字を区別せず比べる。
/// 比較できなければ同じと扱い、原本と別名だと証明できない保存を許可しない。
/// 大小文字を区別するフォルダでも保守的に同名と扱う。
#[must_use]
#[expect(
    unsafe_code,
    reason = "RS-010: Windows の序数比較をOS境界の1呼出しに閉じ込める"
)]
pub fn same_name(left: &Path, right: &Path) -> bool {
    let left: Vec<u16> = left.as_os_str().encode_wide().collect();
    let right: Vec<u16> = right.as_os_str().encode_wide().collect();
    if i32::try_from(left.len()).is_err() || i32::try_from(right.len()).is_err() {
        return true;
    }
    // SAFETY: UTF-16 のバッファは呼出し中有効で、両方の長さが i32 に収まる。APIは明示した長さだけを読む。
    let result = unsafe { CompareStringOrdinal(&left, &right, true) };
    result != CSTR_LESS_THAN && result != CSTR_GREATER_THAN
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_names_use_windows_case_comparison_for_ascii_and_unicode() {
        assert!(same_name(Path::new("Report.csv"), Path::new("report.csv")));
        assert!(same_name(Path::new("ÉTÉ.csv"), Path::new("été.csv")));
        assert!(!same_name(Path::new("a.csv"), Path::new("b.csv")));
    }
}
