//! OS の表示言語の観測（ADR 0011 の決定 4・LANG-02）。
//!
//! POSIX の決まりどおり `LC_ALL` → `LC_MESSAGES` → `LANG` の順で、最初の空でない値を読む。起動時に 1 度だけ。
//! 言語にするのは core の `Language::from_locale`。知らない言語・`C`・`POSIX`・どれも無いときは `None`（表示は English）。

use std::env;

use nene_ledger_core::language::Language;

/// 読む環境変数（優先の順）。
const VARIABLES: [&str; 3] = ["LC_ALL", "LC_MESSAGES", "LANG"];

/// OS の表示言語。分からなければ `None`。
#[must_use]
pub fn read() -> Option<Language> {
    let values = VARIABLES.map(|name| env::var(name).ok());
    of(values.each_ref().map(Option::as_deref))
}

/// 環境変数の値 `values`（`LC_ALL`・`LC_MESSAGES`・`LANG` の順）から言語へ。最初の空でない値だけを見る（後ろの値では補わない）。
#[must_use]
pub fn of(values: [Option<&str>; 3]) -> Option<Language> {
    values
        .into_iter()
        .flatten()
        .find(|value| !value.is_empty())
        .and_then(Language::from_locale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_non_empty_variable_decides() {
        assert_eq!(
            of([None, None, Some("ja_JP.UTF-8")]),
            Some(Language::Japanese)
        );
        assert_eq!(
            of([Some("ko_KR.UTF-8"), Some("es_ES"), Some("ja_JP.UTF-8")]),
            Some(Language::Korean)
        );
        // 空の値は「無い」と同じ。
        assert_eq!(
            of([Some(""), Some("zh_TW.UTF-8"), Some("ja_JP.UTF-8")]),
            Some(Language::TraditionalChinese)
        );
        // 優先の高い値が知らない言語なら、後ろの値では補わない（OS の決まりと同じ・表示は English になる）。
        assert_eq!(of([Some("C"), None, Some("ja_JP.UTF-8")]), None);
        assert_eq!(of([None, Some("fr_FR.UTF-8"), Some("ja_JP.UTF-8")]), None);
        assert_eq!(of([None, None, None]), None);
    }
}
