//! 解決済みの保存先を、OS の名前の比較へつなぐ。

use std::path::Path;

/// 二つの保存先が同じか。道筋の解決は store の一つの経路で行う。
pub(crate) fn same_file(current: Option<&Path>, target: &Path) -> bool {
    #[cfg(windows)]
    let compare = nene_ledger_adapters_windows::path_names::same_name;
    #[cfg(not(windows))]
    let compare = Path::eq;
    nene_ledger_store::locating::same_file(current, target, compare)
}
