//! CP932とJISの写像差・符号化時の写しによる往復の注意（JP-02・ADR 0036）。
//!
//! 根拠: Unicode の Microsoft CP932 対応表と WHATWG Encoding Standard の `Shift_JIS` encoder。
//! <https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP932.TXT>
//! <https://encoding.spec.whatwg.org/#shift_jis-encoder>

/// `Shift_JIS` へ書くと、読み戻す側の写像によって別の字になりうる文字を含むか。
/// 表せない文字の検査が先。ここに含まれることは、その文字を符号化できるという意味ではない。
#[must_use]
pub fn has_risk(text: &str) -> bool {
    text.chars().any(|character| {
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
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_jis_roundtrip_risks_are_a_closed_set() {
        for character in "〜～‖∥−－¢￠£￡¬￢¥‾".chars() {
            assert!(has_risk(&alloc::format!("a{character}b")));
        }
        assert!(!has_risk("日本語 ABC 001 \\ ~ 😀 ?"));
        assert!(!has_risk(""));
    }
}
