//! 現在表の位置で表す文字コードの問題。原本の行IDや表示専用の列順とは別。

use crate::encoding_issue_kind::EncodingIssueKind;

/// 1セルの問題。値全体は保持しない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodingIssue {
    position: (u64, usize),
    kind: EncodingIssueKind,
}

impl EncodingIssue {
    /// 0始まりの表内位置。前書き・見出しも行として数える。
    #[must_use]
    pub const fn new(position: (u64, usize), kind: EncodingIssueKind) -> Self {
        Self { position, kind }
    }

    /// 現在表の行・列位置。
    #[must_use]
    pub const fn position(self) -> (u64, usize) {
        self.position
    }

    /// 問題の種類と文字。
    #[must_use]
    pub const fn kind(self) -> EncodingIssueKind {
        self.kind
    }
}
