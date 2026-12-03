//! 走査順に依らず現在表の順で問題を集める。全件は数え、値や全位置は保存しない。

use crate::encoding_issue::EncodingIssue;
use crate::encoding_issue_kind::EncodingIssueKind;
use crate::encoding_page::EncodingPage;
use crate::encoding_page_request::EncodingPageRequest;
use crate::export_findings::ExportFindings;
use alloc::collections::BTreeMap;

/// 1ページの上限。後の問題もページ送りで到達できる。
pub const PAGE_SIZE: usize = 100;

/// 同じ表内位置は走査から1回だけ渡す。
#[derive(Debug)]
pub struct EncodingPageCollector {
    request: EncodingPageRequest,
    findings: ExportFindings,
    issues: BTreeMap<(u64, usize), EncodingIssueKind>,
    eligible: u64,
    before: u64,
}

impl EncodingPageCollector {
    /// 指定範囲のページを集め始める。
    #[must_use]
    pub const fn new(request: EncodingPageRequest) -> Self {
        Self {
            request,
            findings: ExportFindings::none(),
            issues: BTreeMap::new(),
            eligible: 0,
            before: 0,
        }
    }

    /// 全件の計数と、ページに入る位置の収集を行う。
    pub fn add(&mut self, issue: EncodingIssue) {
        let (row, column) = issue.position();
        match issue.kind() {
            EncodingIssueKind::Unrepresentable(_) => self.findings.add(row, column),
            EncodingIssueKind::Roundtrip(_) => self.findings.add_roundtrip(row, column),
        }
        if !self.request.includes(issue.position()) {
            if matches!(self.request, EncodingPageRequest::After(_)) {
                self.before = self.before.saturating_add(1);
            }
            return;
        }
        self.eligible = self.eligible.saturating_add(1);
        self.issues.insert(issue.position(), issue.kind());
        if self.issues.len() > PAGE_SIZE {
            if self.request.from_end() {
                let _removed = self.issues.pop_first();
            } else {
                let _removed = self.issues.pop_last();
            }
        }
    }

    /// 全件を調べ終えた時だけ呼ぶ。
    #[must_use]
    pub fn finish(self) -> EncodingPage {
        let retained = self
            .issues
            .values()
            .fold(0_u64, |count, _| count.saturating_add(1));
        let before = if self.request.from_end() {
            self.eligible.saturating_sub(retained)
        } else {
            self.before
        };
        let issues = self
            .issues
            .into_iter()
            .map(|(position, kind)| EncodingIssue::new(position, kind))
            .collect();
        EncodingPage::new(self.findings, issues, before)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    fn page(request: EncodingPageRequest, total: u64) -> EncodingPage {
        let mut collector = EncodingPageCollector::new(request);
        for row in (0..total).rev() {
            let kind = if row % 2 == 0 {
                EncodingIssueKind::Unrepresentable('😀')
            } else {
                EncodingIssueKind::Roundtrip('¥')
            };
            collector.add(EncodingIssue::new((row, 0), kind));
            assert!(collector.issues.len() <= PAGE_SIZE);
        }
        collector.finish()
    }

    fn visit_pages(total: u64) -> Vec<u64> {
        let mut request = EncodingPageRequest::First;
        let mut visited = Vec::new();
        loop {
            let result = page(request, total);
            assert_eq!(result.total(), total);
            assert_eq!(result.before(), u64::try_from(visited.len()).unwrap());
            assert_eq!(result.findings().count(), total.div_ceil(2));
            assert_eq!(result.findings().roundtrip_count(), total / 2);
            visited.extend(result.issues().iter().map(|issue| issue.position().0));
            if u64::try_from(visited.len()).unwrap() == total {
                return visited;
            }
            request = EncodingPageRequest::After(result.issues().last().unwrap().position());
        }
    }

    #[test]
    fn encoding_pages_reach_every_issue_in_table_order_with_bounded_storage() {
        for total in [0, 1, 99, 100, 101, 257, 1001] {
            assert_eq!(visit_pages(total), (0..total).collect::<Vec<_>>());
        }
    }

    fn rows(page: &EncodingPage) -> Vec<u64> {
        page.issues()
            .iter()
            .map(|issue| issue.position().0)
            .collect()
    }

    #[test]
    fn encoding_pages_before_and_last_use_absolute_ranks_without_overlap() {
        let last = page(EncodingPageRequest::Last, 257);
        assert_eq!(last.before(), 157);
        assert_eq!(rows(&last), (157..257).collect::<Vec<_>>());
        let previous = page(EncodingPageRequest::Before((157, 0)), 257);
        assert_eq!(previous.before(), 57);
        assert_eq!(rows(&previous), (57..157).collect::<Vec<_>>());
        let first = page(EncodingPageRequest::Before((57, 0)), 257);
        assert_eq!(first.before(), 0);
        assert_eq!(rows(&first), (0..57).collect::<Vec<_>>());
        assert_eq!(first.findings().first(), Some((0, 0)));
        assert_eq!(first.findings().roundtrip_first(), Some((1, 0)));
    }

    #[test]
    fn encoding_pages_compare_columns_and_extreme_positions_without_incrementing() {
        for (request, expected) in [
            (
                EncodingPageRequest::After((u64::MAX, 0)),
                alloc::vec![(u64::MAX, usize::MAX)],
            ),
            (
                EncodingPageRequest::Before((u64::MAX, usize::MAX)),
                alloc::vec![(u64::MAX, 0)],
            ),
            (
                EncodingPageRequest::After((u64::MAX, usize::MAX)),
                Vec::new(),
            ),
        ] {
            let mut collector = EncodingPageCollector::new(request);
            for column in [usize::MAX, 0] {
                collector.add(EncodingIssue::new(
                    (u64::MAX, column),
                    EncodingIssueKind::Unrepresentable('😀'),
                ));
            }
            let result = collector.finish();
            assert_eq!(
                result
                    .issues()
                    .iter()
                    .map(|issue| issue.position())
                    .collect::<Vec<_>>(),
                expected
            );
            assert_eq!(result.total(), 2);
            assert_eq!(result.findings().first(), Some((u64::MAX, 0)));
        }
    }
}
