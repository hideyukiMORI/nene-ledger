//! 文字コード問題一覧の表示状態。新しい要求中は前のページを選べない。

use crate::encoding_list_state::EncodingListState;
use crate::encoding_page::EncodingPage;
use crate::encoding_page_request::EncodingPageRequest;
use crate::encoding_target::EncodingTarget;
use alloc::string::String;
use alloc::vec::Vec;

/// 検査対象と要求の識別子を伴う一覧。保存先や続行許可は持たない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodingListing {
    target: EncodingTarget,
    key: (u64, u64),
    state: EncodingListState,
}

impl EncodingListing {
    /// 新しい検査を待つ一覧。
    #[must_use]
    pub const fn new(target: EncodingTarget, key: (u64, u64)) -> Self {
        Self {
            target,
            key,
            state: EncodingListState::Counting(0),
        }
    }

    /// 表示している検査対象。
    #[must_use]
    pub const fn target(&self) -> EncodingTarget {
        self.target
    }

    /// 現在の表示状態。
    #[must_use]
    pub const fn state(&self) -> &EncodingListState {
        &self.state
    }

    /// 次の要求へ移り、前のページを選べなくする。
    pub fn begin(&mut self, key: (u64, u64)) {
        self.key = key;
        self.state = EncodingListState::Counting(0);
    }

    /// 同じ要求の進捗だけを受け取る。完了後の遅れた進捗は捨てる。
    pub fn progress(&mut self, key: (u64, u64), checked: u64) {
        if self.key == key && matches!(self.state, EncodingListState::Counting(_)) {
            self.state = EncodingListState::Counting(checked);
        }
    }

    /// 同じ要求の完了結果だけを受け取る。
    pub fn complete(&mut self, key: (u64, u64), result: Result<EncodingPage, String>) -> bool {
        if self.key != key || !matches!(self.state, EncodingListState::Counting(_)) {
            return false;
        }
        self.state = match result {
            Ok(page) => EncodingListState::Ready(page),
            Err(message) => EncodingListState::Failed(message),
        };
        true
    }

    /// 表が変わったので完了済みの結果も無効にする。
    pub fn invalidate(&mut self, reason: String) {
        self.state = EncodingListState::Failed(reason);
    }

    /// 現在のページから到達できる区間。先頭・末尾も100件を超えて保持しない。
    #[must_use]
    pub fn pages(&self) -> Vec<EncodingPageRequest> {
        let mut pages = Vec::new();
        let EncodingListState::Ready(page) = &self.state else {
            return pages;
        };
        if let Some(first) = page.issues().first().filter(|_| page.before() > 0) {
            pages.push(EncodingPageRequest::First);
            pages.push(EncodingPageRequest::Before(first.position()));
        }
        let shown = page
            .issues()
            .iter()
            .fold(0_u64, |count, _| count.saturating_add(1));
        if let Some(last) = page
            .issues()
            .last()
            .filter(|_| page.before().saturating_add(shown) < page.total())
        {
            pages.push(EncodingPageRequest::After(last.position()));
            pages.push(EncodingPageRequest::Last);
        }
        pages
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoding_issue::EncodingIssue;
    use crate::encoding_issue_kind::EncodingIssueKind;
    use crate::encoding_page_collector::EncodingPageCollector;
    use crate::write_kind::WriteKind;
    use nene_ledger_core::text_encoding::TextEncoding;

    fn page(request: EncodingPageRequest) -> EncodingPage {
        let mut collector = EncodingPageCollector::new(request);
        for row in 0..257 {
            collector.add(EncodingIssue::new(
                (row, 0),
                EncodingIssueKind::Roundtrip('¥'),
            ));
        }
        collector.finish()
    }

    fn listing() -> EncodingListing {
        EncodingListing::new(
            EncodingTarget::new(WriteKind::Save, TextEncoding::ShiftJis),
            (1, 1),
        )
    }

    #[test]
    fn encoding_listing_discards_stale_results_and_hides_previous_pages() {
        let mut listing = listing();
        listing.complete((1, 1), Ok(page(EncodingPageRequest::First)));
        assert_eq!(
            listing.pages(),
            [
                EncodingPageRequest::After((99, 0)),
                EncodingPageRequest::Last
            ]
        );
        listing.begin((2, 1));
        listing.complete((1, 1), Ok(page(EncodingPageRequest::Last)));
        listing.progress((1, 1), 900);
        assert_eq!(listing.state(), &EncodingListState::Counting(0));
        assert!(listing.pages().is_empty());
        listing.begin((2, 2));
        listing.complete((2, 1), Err(String::from("old")));
        assert_eq!(listing.state(), &EncodingListState::Counting(0));
        listing.complete((2, 2), Ok(page(EncodingPageRequest::Last)));
        listing.progress((2, 2), 1000);
        assert_eq!(
            listing.pages(),
            [
                EncodingPageRequest::First,
                EncodingPageRequest::Before((157, 0))
            ]
        );
    }

    #[test]
    fn encoding_listing_failure_does_not_offer_navigation_or_accept_a_late_result() {
        let mut listing = listing();
        listing.complete((1, 1), Err(String::from("changed")));
        listing.complete((1, 1), Ok(page(EncodingPageRequest::First)));
        assert_eq!(
            listing.state(),
            &EncodingListState::Failed(String::from("changed"))
        );
        assert!(listing.pages().is_empty());
    }
}
