//! 既存の符号化と復号で、問題の1文字への参考候補だけを確かめる。

use nene_ledger_application::encoding_candidate::EncodingCandidate;
use nene_ledger_application::encoding_issue::EncodingIssue;
use nene_ledger_application::encoding_issue_kind::EncodingIssueKind;
use nene_ledger_core::shift_jis_roundtrip::mapping_partner;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_scan::decoding::decode;
use nene_ledger_store::encoding::encoded;

pub(crate) fn candidate(issue: EncodingIssue, encoding: TextEncoding) -> Option<EncodingCandidate> {
    let character = match issue.kind() {
        EncodingIssueKind::Unrepresentable(character) | EncodingIssueKind::Roundtrip(character) => {
            character
        }
    };
    match readback(character, encoding) {
        Some(written) if written != character && readback(written, encoding) == Some(written) => {
            Some(EncodingCandidate::Readback(written))
        }
        Some(_) => None,
        None => mapping_partner(character)
            .filter(|&partner| readback(partner, encoding) == Some(partner))
            .map(EncodingCandidate::Mapping),
    }
}

fn readback(character: char, encoding: TextEncoding) -> Option<char> {
    let bytes = encoded(&character.to_string(), encoding)?;
    let decoded = decode(encoding, &bytes);
    let mut characters = decoded.text().chars();
    let first = characters.next()?;
    characters.next().is_none().then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn suggestion(character: char, encoding: TextEncoding) -> Option<EncodingCandidate> {
        candidate(
            EncodingIssue::new((0, 0), EncodingIssueKind::Unrepresentable(character)),
            encoding,
        )
    }

    #[test]
    fn encoding_candidates_use_the_actual_mapping_and_stable_readback() {
        for encoding in [TextEncoding::ShiftJis, TextEncoding::EucJp] {
            for (original, replacement) in [
                ('〜', '～'),
                ('‖', '∥'),
                ('¢', '￠'),
                ('£', '￡'),
                ('¬', '￢'),
            ] {
                assert_eq!(
                    suggestion(original, encoding),
                    Some(EncodingCandidate::Mapping(replacement))
                );
                assert_eq!(suggestion(replacement, encoding), None);
            }
            for (original, replacement) in [('¥', '\\'), ('‾', '~'), ('−', '－')] {
                assert_eq!(
                    suggestion(original, encoding),
                    Some(EncodingCandidate::Readback(replacement))
                );
                assert_eq!(suggestion(replacement, encoding), None);
            }
        }
        assert_eq!(
            suggestion('￠', TextEncoding::Windows1252),
            Some(EncodingCandidate::Mapping('¢'))
        );
        assert_eq!(suggestion('〜', TextEncoding::Windows1252), None);
    }

    #[test]
    fn encoding_candidates_do_not_guess_names_emoji_or_already_stable_text() {
        for encoding in [
            TextEncoding::ShiftJis,
            TextEncoding::EucJp,
            TextEncoding::Windows1252,
            TextEncoding::Utf8,
            TextEncoding::Utf8WithBom,
            TextEncoding::Utf16Le,
            TextEncoding::Utf16LeWithBom,
            TextEncoding::Utf16Be,
            TextEncoding::Utf16BeWithBom,
        ] {
            for character in "😀𠮷髙﨑\\~?A".chars() {
                assert_eq!(suggestion(character, encoding), None);
            }
        }
        for character in "〜～‖∥−－¢￠£￡¬￢¥‾".chars() {
            assert_eq!(suggestion(character, TextEncoding::Utf8), None);
        }
    }
}
