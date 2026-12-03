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

/// 選択した最初の問題文字の参考情報。候補の閲覧を編集と混同しない。
pub(crate) fn candidate_lines(issue: EncodingIssue) -> [String; 4] {
    use crate::encoding_candidate::EncodingCandidate;
    let (candidate, reason) = match issue.candidate() {
        Some(EncodingCandidate::Readback(character)) => (Some(character), "読み戻し"),
        Some(EncodingCandidate::Mapping(character)) => (Some(character), "写像差"),
        None => (None, ""),
    };
    let first = candidate.map_or_else(
        || String::from("置換候補なし"),
        |character| {
            format!(
                "置換候補「{character}」U+{:04X} · {reason}",
                u32::from(character)
            )
        },
    );
    let second = if candidate.is_some() {
        "別の文字です。同じ意味かは確認してください"
    } else {
        match issue.kind() {
            EncodingIssueKind::Unrepresentable(_) => "元の字を保つには UTF-8 で別形式書き出し",
            EncodingIssueKind::Roundtrip(_) => "受け取り側による文字の違いに注意してください",
        }
    };
    [
        first,
        String::from(second),
        String::from("最初の問題文字のみ。直した後も保存前に再検査"),
        String::from(if candidate.is_some() {
            "Ctrl+C は候補コピー · 編集・検索置換は Esc 後"
        } else {
            "Enter は移動のみ。編集・検索置換は Esc 後に"
        }),
    ]
}

pub(crate) const fn page_name(request: EncodingPageRequest) -> &'static str {
    match request {
        EncodingPageRequest::First => "最初の100件へ",
        EncodingPageRequest::Before(_) => "前の100件へ",
        EncodingPageRequest::After(_) => "次の100件へ",
        EncodingPageRequest::Last => "最後の100件へ",
    }
}
