//! 入力メソッド（XIM サーバ）に名乗るロケール（FR-020・ADR 0026・GitHub Issue #749）。

use std::env;

/// 環境が何も言わないときのロケール。
const NEUTRAL: &str = "en_US.UTF-8";

/// 文字の種類のロケール。POSIX の順（`LC_ALL` → `LC_CTYPE` → `LANG`）で最初の空でない値。無ければ、また `C` /
/// `POSIX` なら中立の UTF-8 のロケール。画面の文字列は UTF-8 で受けるので、名乗るのは言語と地域のためだけ。
#[must_use]
pub fn input_locale() -> String {
    let named = ["LC_ALL", "LC_CTYPE", "LANG"]
        .iter()
        .filter_map(|name| env::var(name).ok())
        .find(|value| !value.is_empty());
    chosen(named.as_deref())
}

/// 環境の値 `named` から名乗るロケールを決める。
fn chosen(named: Option<&str>) -> String {
    match named {
        Some(value) if value != "C" && value != "POSIX" => String::from(value),
        Some(_) | None => String::from(NEUTRAL),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_named_locale_is_used_unless_it_is_missing_or_plain_c() {
        assert_eq!(chosen(Some("ja_JP.UTF-8")), "ja_JP.UTF-8");
        assert_eq!(chosen(Some("C")), NEUTRAL);
        assert_eq!(chosen(Some("POSIX")), NEUTRAL);
        assert_eq!(chosen(None), NEUTRAL);
    }
}
