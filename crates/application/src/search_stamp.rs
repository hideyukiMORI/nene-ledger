//! 検索・全部置換の要求と、その要求が読んだ表の版。

/// 同じ表に対する再要求も区別する。古い結果で新しい要求を終わらせない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchStamp {
    request: u64,
    revision: u64,
}

impl SearchStamp {
    /// 要求番号 `request` と編集履歴の版 `revision`。
    #[must_use]
    pub const fn new(request: u64, revision: u64) -> Self {
        Self { request, revision }
    }

    /// 読んだ表の版。
    #[must_use]
    pub const fn revision(self) -> u64 {
        self.revision
    }
}
