//! 明示的に確定した原本の読み方（ADR0042）。

use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::text_format::TextFormat;

/// 文字コード・方言と見出しの組。場所と原本の印は記録側が持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadingProfile {
    format: TextFormat,
    header: Option<HeaderRows>,
}

impl ReadingProfile {
    /// 確定した読み方から作る。
    #[must_use]
    pub fn new(format: TextFormat, header: Option<HeaderRows>) -> Self {
        Self { format, header }
    }

    /// 文字コードと方言。
    #[must_use]
    pub fn format(self) -> TextFormat {
        self.format
    }

    /// 見出しの範囲。
    #[must_use]
    pub fn header(self) -> Option<HeaderRows> {
        self.header
    }
}
