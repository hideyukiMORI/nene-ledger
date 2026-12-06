//! XIM サーバと交渉する文字列の符号化（ADR 0026・GitHub Issue #749）。

/// 交渉で望む名前。UTF-8 だけ。🔴 `COMPOUND_TEXT` は望まない。日本語の字（JIS X 0208）を読むには表が要り、
/// 読めない確定は、サーバがキーを使った後なのでこちらで打ち直せず、打鍵が黙って消える。UTF-8 を話さないサーバとは
/// つながず、keysym から打つ従来の経路に残る（表を持つかは別の Issue で決める）。
pub(crate) const NAMES: [&[u8]; 1] = [b"UTF8_STRING"];

/// 交渉の答え（`NAMES` の何番目か）が UTF-8 か。決まらなかった（-1）ときは、サーバは `COMPOUND_TEXT` で寄こす。
pub(crate) const fn is_utf8(index: i16) -> bool {
    index == 0
}

/// サーバの文字列を読む。壊れた UTF-8 は `None`（欄に入れない）。
pub(crate) fn decode(bytes: &[u8]) -> Option<String> {
    String::from_utf8(bytes.to_vec()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_index_zero_is_utf8_and_broken_bytes_are_refused() {
        assert!(is_utf8(0));
        assert!(!is_utf8(1));
        assert!(!is_utf8(-1));
        assert_eq!(decode("日本".as_bytes()).as_deref(), Some("日本"));
        assert_eq!(decode(&[0xff]), None);
    }
}
