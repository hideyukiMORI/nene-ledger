//! 全件の数と、有界な文字コード問題の1ページ。

use crate::encoding_issue::EncodingIssue;
use crate::export_findings::ExportFindings;
use alloc::vec::Vec;

/// 全件を調べ終えた結果。途中の結果を完成扱いで表示しない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodingPage {
    findings: ExportFindings,
    issues: Vec<EncodingIssue>,
    before: u64,
}

impl EncodingPage {
    pub(crate) const fn new(
        findings: ExportFindings,
        issues: Vec<EncodingIssue>,
        before: u64,
    ) -> Self {
        Self {
            findings,
            issues,
            before,
        }
    }

    /// 保持したページだけに候補を付ける。全件の計数・並び・位置は変えない。
    #[must_use]
    pub fn with_candidates<F>(mut self, mut candidate: F) -> Self
    where
        F: FnMut(EncodingIssue) -> Option<crate::encoding_candidate::EncodingCandidate>,
    {
        for issue in &mut self.issues {
            *issue = issue.with_candidate(candidate(*issue));
        }
        self
    }

    /// 全件の種類別件数。
    #[must_use]
    pub const fn findings(&self) -> ExportFindings {
        self.findings
    }

    /// 表内位置で昇順の問題。
    #[must_use]
    pub fn issues(&self) -> &[EncodingIssue] {
        &self.issues
    }

    /// このページより前にある問題セルの数。
    #[must_use]
    pub const fn before(&self) -> u64 {
        self.before
    }

    /// 問題セルの総数。
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.findings
            .count()
            .saturating_add(self.findings.roundtrip_count())
    }
}
