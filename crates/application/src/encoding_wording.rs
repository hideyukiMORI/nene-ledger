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

pub(crate) fn target_name(listing: &EncodingListing) -> String {
    let scope = match listing.target().kind() {
        WriteKind::Save => "保存する編集セル",
        WriteKind::Export => "書き出す表全体",
    };
    let encoding = encoding_name(listing.target().encoding());
    format!("{scope} · {encoding}")
}

pub(crate) fn message(listing: &EncodingListing) -> String {
    match listing.state() {
        EncodingListState::Counting(checked) => {
            format!("検査中 · {} セル確認 · Esc で中止", group_digits(*checked))
        }
        EncodingListState::Failed(reason) => reason.clone(),
        EncodingListState::Ready(page) => page_message(page),
    }
}

fn page_message(page: &crate::encoding_page::EncodingPage) -> String {
    if page.total() == 0 {
        return String::from("文字コードの問題は見つかりませんでした");
    }
    let shown = page
        .issues()
        .iter()
        .fold(0_u64, |count, _| count.saturating_add(1));
    format!(
        "{}–{} / {} セル · 書けない {} · 字が変わる {}",
        group_digits(page.before().saturating_add(1)),
        group_digits(page.before().saturating_add(shown)),
        group_digits(page.total()),
        group_digits(page.findings().count()),
        group_digits(page.findings().roundtrip_count())
    )
}

pub(crate) fn issue_name(issue: EncodingIssue) -> String {
    let (kind, character) = match issue.kind() {
        EncodingIssueKind::Unrepresentable(character) => ("書けない", character),
        EncodingIssueKind::Roundtrip(character) => ("字が変わる", character),
    };
    let (row, column) = issue.position();
    format!(
        "{} 行 · {} 列 · {kind}「{character}」U+{:04X}",
        u128::from(row) + 1,
        column.saturating_add(1),
        u32::from(character)
    )
}

pub(crate) const fn page_name(request: EncodingPageRequest) -> &'static str {
    match request {
        EncodingPageRequest::First => "最初の100件へ",
        EncodingPageRequest::Before(_) => "前の100件へ",
        EncodingPageRequest::After(_) => "次の100件へ",
        EncodingPageRequest::Last => "最後の100件へ",
    }
}
