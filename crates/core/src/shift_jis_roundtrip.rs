//! CP932とJISの写像差・符号化時の写しによる往復の注意（JP-02・ADR 0036）。
//!
//! 根拠: Unicode の Microsoft CP932 対応表と WHATWG Encoding Standard の `Shift_JIS` encoder。
//! <https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP932.TXT>
//! <https://encoding.spec.whatwg.org/#shift_jis-encoder>

/// `Shift_JIS` へ書くと、読み戻す側の写像によって別の字になりうる文字を含むか。
/// 表せない文字の検査が先。ここに含まれることは、その文字を符号化できるという意味ではない。
#[must_use]
pub fn has_risk(text: &str) -> bool {
    first_risk(text).is_some()
}

/// 往復に注意する最初の文字。件数と一覧は同じ閉じた集合を使う。
#[must_use]
pub fn first_risk(text: &str) -> Option<char> {
    first_risk_checked(text, || false)
        .continue_value()
        .flatten()
}

/// 大きい値は1024文字ごとに中止を確認する。判定する文字の集合は通常の検査と共通。
pub fn first_risk_checked<P: Fn() -> bool>(
    text: &str,
    stopped: P,
) -> core::ops::ControlFlow<(), Option<char>> {
    for (index, character) in text.chars().enumerate() {
        if index.is_multiple_of(1024) && stopped() {
            return core::ops::ControlFlow::Break(());
        }
        if risk(character) {
            return core::ops::ControlFlow::Continue(Some(character));
        }
    }
    core::ops::ControlFlow::Continue(None)
}

const fn risk(character: char) -> bool {
    matches!(
        character,
        '\u{301C}' | '\u{FF5E}' // 波ダッシュ・全角チルダ（8160）
        | '\u{2016}' | '\u{2225}' // 二重縦線（8161）
        | '\u{2212}' | '\u{FF0D}' // マイナス（817C）
        | '\u{00A2}' | '\u{FFE0}' // セント（8191）
        | '\u{00A3}' | '\u{FFE1}' // ポンド（8192）
        | '\u{00AC}' | '\u{FFE2}' // 否定（81CA）
        | '\u{00A5}' | '\u{203E}' // 円記号・上線は5C・7Eへ符号化される
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_check_can_stop_inside_a_large_value() {
        let text = alloc::format!("{}¥", "漢".repeat(8192));
        let calls = core::cell::Cell::new(0_u32);
        let stopped = || {
            calls.set(calls.get() + 1);
            calls.get() >= 2
        };
        assert_eq!(
            first_risk_checked(&text, stopped),
            core::ops::ControlFlow::Break(())
        );
        assert_eq!(calls.get(), 2);
        assert_eq!(
            first_risk_checked(&text, || false),
            core::ops::ControlFlow::Continue(Some('¥'))
        );
    }

    #[test]
    fn shift_jis_roundtrip_risks_are_a_closed_set() {
        for character in "〜～‖∥−－¢￠£￡¬￢¥‾".chars() {
            assert!(has_risk(&alloc::format!("a{character}b")));
        }
        assert!(!has_risk("日本語 ABC 001 \\ ~ 😀 ?"));
        assert!(!has_risk(""));
    }
}
