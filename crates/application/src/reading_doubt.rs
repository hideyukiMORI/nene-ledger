//! 読み方の判別に確信が無いときの知らせ（FR-023・ADR 0015）。

use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::text_encoding::TextEncoding;

/// 開いた読み方と判別の曖昧さ。文字コードと方言が両方曖昧でも、一方の知らせを失わない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingDoubt {
    /// 文字コードの判別に確信が無い。開いた文字コードを示す。
    Encoding(TextEncoding),
    /// 方言の判別に確信が無い（GitHub Issue #381）。
    Dialect {
        /// 開いた読み方（1 位）。
        top: Dialect,
        /// 1 位と競った読み方（`Detection::rival`）。無ければ `None`。
        rival: Option<Dialect>,
        /// 文字コードも確信が無い場合は、開いた文字コード。
        encoding: Option<TextEncoding>,
    },
}
