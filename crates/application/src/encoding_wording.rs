//! 文字コードの検査範囲、絶対件数、移動先の文言。

use crate::encoding_issue::EncodingIssue;
use crate::encoding_issue_kind::EncodingIssueKind;
use crate::encoding_list_state::EncodingListState;
use crate::encoding_listing::EncodingListing;
use crate::encoding_page_request::EncodingPageRequest;
use crate::palette_item::PaletteItem;
use crate::status_line::{encoding_name, group_digits};
use crate::write_kind::WriteKind;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_encoding_word::PaletteEncodingWord;
use nene_ledger_core::palette_repair_word::PaletteRepairWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 文字コードの問題の一覧の語 `word` を、文言の表の語にする。
const fn word(word: PaletteEncodingWord) -> Word {
    Word::Palette(PaletteWord::Encoding(word))
}

/// 置き換えの候補の案内の語 `word` を、文言の表の語にする。
const fn repair(word: PaletteRepairWord) -> Word {
    Word::Palette(PaletteWord::Repair(word))
}

pub(crate) fn items(listing: &EncodingListing) -> Vec<PaletteItem> {
    let EncodingListState::Ready(page) = listing.state() else {
        return Vec::new();
    };
    listing
        .pages()
        .into_iter()
        .map(PaletteItem::EncodingPage)
        .chain(
            page.issues()
                .iter()
                .copied()
                .map(PaletteItem::EncodingIssue),
        )
        .collect()
}

pub(crate) fn target_name(language: Language, listing: &EncodingListing) -> String {
    let scope = wording::text(
        language,
        match listing.target().kind() {
            WriteKind::Save => word(PaletteEncodingWord::ScopeSave),
            WriteKind::Export
                if listing.target().scope() == crate::export_scope::ExportScope::Selection =>
            {
                Word::Palette(PaletteWord::Export(
                    nene_ledger_core::palette_export_word::PaletteExportWord::Selection,
                ))
            }
            WriteKind::Export
                if listing.target().scope() == crate::export_scope::ExportScope::Visible =>
            {
                Word::Palette(PaletteWord::Export(
                    nene_ledger_core::palette_export_word::PaletteExportWord::VisibleRows,
                ))
            }
            WriteKind::Export => word(PaletteEncodingWord::ScopeExport),
        },
    );
    let encoding = encoding_name(listing.target().encoding());
    format!("{scope} · {encoding}")
}

pub(crate) fn message(language: Language, listing: &EncodingListing) -> String {
    match listing.state() {
        EncodingListState::Counting(checked) => wording::fill(
            language,
            word(PaletteEncodingWord::Counting),
            &[&group_digits(*checked)],
        ),
        EncodingListState::Failed(reason) => reason.clone(),
        EncodingListState::Ready(page) => page_message(language, page),
    }
}

fn page_message(language: Language, page: &crate::encoding_page::EncodingPage) -> String {
    if page.total() == 0 {
        return String::from(wording::text(language, word(PaletteEncodingWord::NoIssues)));
    }
    let shown = page
        .issues()
        .iter()
        .fold(0_u64, |count, _| count.saturating_add(1));
    wording::fill(
        language,
        word(PaletteEncodingWord::PageSummary),
        &[
            &group_digits(page.before().saturating_add(1)),
            &group_digits(page.before().saturating_add(shown)),
            &group_digits(page.total()),
            &group_digits(page.findings().count()),
            &group_digits(page.findings().roundtrip_count()),
        ],
    )
}

pub(crate) fn issue_name(language: Language, issue: EncodingIssue) -> String {
    let (kind, character) = match issue.kind() {
        EncodingIssueKind::Unrepresentable(character) => {
            (PaletteEncodingWord::IssueUnrepresentable, character)
        }
        EncodingIssueKind::Roundtrip(character) => (PaletteEncodingWord::IssueRoundtrip, character),
    };
    let (row, column) = issue.position();
    wording::fill(
        language,
        word(kind),
        &[
            &format!("{}", u128::from(row) + 1),
            &format!("{}", column.saturating_add(1)),
            &format!("{character}"),
            &format!("{:04X}", u32::from(character)),
        ],
    )
}

/// 選択した最初の問題文字の参考情報。候補の閲覧を編集と混同しない。
pub(crate) fn candidate_lines(language: Language, issue: EncodingIssue) -> [String; 4] {
    use crate::encoding_candidate::EncodingCandidate;
    let candidate = match issue.candidate() {
        Some(EncodingCandidate::Readback(character)) => {
            Some((PaletteRepairWord::Readback, character))
        }
        Some(EncodingCandidate::Mapping(character)) => {
            Some((PaletteRepairWord::Mapping, character))
        }
        None => None,
    };
    let fixed = |shown| String::from(wording::text(language, repair(shown)));
    let first = candidate.map_or_else(
        || fixed(PaletteRepairWord::NoCandidate),
        |(shown, character)| {
            wording::fill(
                language,
                repair(shown),
                &[
                    &format!("{character}"),
                    &format!("{:04X}", u32::from(character)),
                ],
            )
        },
    );
    let second = if candidate.is_some() {
        PaletteRepairWord::DifferentCharacter
    } else {
        match issue.kind() {
            EncodingIssueKind::Unrepresentable(_) => PaletteRepairWord::KeepWithUtf8,
            EncodingIssueKind::Roundtrip(_) => PaletteRepairWord::ReceiverDiffers,
        }
    };
    [
        first,
        fixed(second),
        fixed(PaletteRepairWord::FirstOnly),
        fixed(if candidate.is_some() {
            PaletteRepairWord::CopyCandidate
        } else {
            PaletteRepairWord::MoveOnly
        }),
    ]
}

pub(crate) const fn page_name(language: Language, request: EncodingPageRequest) -> &'static str {
    wording::text(
        language,
        word(match request {
            EncodingPageRequest::First => PaletteEncodingWord::FirstPage,
            EncodingPageRequest::Before(_) => PaletteEncodingWord::PreviousPage,
            EncodingPageRequest::After(_) => PaletteEncodingWord::NextPage,
            EncodingPageRequest::Last => PaletteEncodingWord::LastPage,
        }),
    )
}
