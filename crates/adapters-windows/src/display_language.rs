//! OS の表示言語の観測（ADR 0011 の決定 4・LANG-02）。
//!
//! Windows は利用者の既定の地域名（`GetUserDefaultLocaleName`・`ja-JP`・`zh-Hant-TW` など）を読む。起動時に 1 度だけ。
//! 言語にするのは core の `Language::from_locale`。読めない・知らない言語なら `None`（表示は English）。

use nene_ledger_core::language::Language;
use windows::Win32::Globalization::GetUserDefaultLocaleName;

/// 地域名の最大の長さ（終わりの 0 を含む・`LOCALE_NAME_MAX_LENGTH`）。
const NAME_LENGTH: usize = 85;

/// OS の表示言語。分からなければ `None`。
#[must_use]
pub fn read() -> Option<Language> {
    of(&locale_name()?)
}

/// 地域名の UTF-16 の列 `name`（終わりの 0 があれば、その手前まで）から言語へ。
#[must_use]
pub fn of(name: &[u16]) -> Option<Language> {
    let end = name
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(name.len());
    let text = String::from_utf16(name.get(..end)?).ok()?;
    Language::from_locale(&text)
}

/// 利用者の既定の地域名（終わりの 0 を除く）。読めなければ `None`。
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 の GetUserDefaultLocaleName を呼ぶ（ADR 0002 の 4）"
)]
fn locale_name() -> Option<Vec<u16>> {
    let mut buffer = [0_u16; NAME_LENGTH];
    // SAFETY: buffer はこの関数の局所で、関数はその長さまでしか書かない（スライスの長さを渡す）。
    let written = unsafe { GetUserDefaultLocaleName(&mut buffer) };
    let length = usize::try_from(written).ok()?.checked_sub(1)?;
    buffer.get(..length).map(<[u16]>::to_vec)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn locale_names_resolve_to_a_language() {
        assert_eq!(of(&wide("ja-JP")), Some(Language::Japanese));
        assert_eq!(of(&wide("zh-Hant-TW")), Some(Language::TraditionalChinese));
        assert_eq!(of(&wide("zh-CN")), Some(Language::SimplifiedChinese));
        assert_eq!(of(&wide("es-MX")), Some(Language::Spanish));
        assert_eq!(of(&wide("fr-FR")), None);
        assert_eq!(of(&[]), None);
        // 終わりの 0 より後ろは読まない。
        let mut padded = wide("ko-KR");
        padded.extend([0_u16, u16::from(b'x')]);
        assert_eq!(of(&padded), Some(Language::Korean));
        // 対にならない代用符号は読めない名前。
        assert_eq!(of(&[0xD800_u16]), None);
    }

    #[test]
    fn this_machine_reports_a_locale_name() {
        // 実機の観測: 名前が読め、6 言語のどれか、または知らない言語（`None`）になる。落ちないことを確かめる。
        let name = locale_name();
        assert!(name.as_ref().is_some_and(|units| !units.is_empty()));
        let shown = name.and_then(|units| String::from_utf16(&units).ok());
        assert_eq!(shown.as_deref().and_then(Language::from_locale), read());
    }
}
