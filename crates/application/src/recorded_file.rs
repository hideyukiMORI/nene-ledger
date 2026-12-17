//! 実行の記録に書く 1 つのファイルの名前・大きさ・SHA-256（ADR 0054 の決定 3・4）。

use alloc::string::String;

/// 記録に書く 1 つのファイル（元のファイルか出力）。名前だけを持ち、フォルダの道筋を持たない（ADR 0054 の決定 4）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedFile {
    name: String,
    bytes: u64,
    sha256: String,
}

impl RecordedFile {
    /// 名前 `name`（フォルダを含まない）、大きさ `bytes`（バイト）、SHA-256 の小文字の 16 進 `sha256`。
    #[must_use]
    pub const fn new(name: String, bytes: u64, sha256: String) -> Self {
        Self {
            name,
            bytes,
            sha256,
        }
    }

    /// 名前。
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 大きさ（バイト）。
    #[must_use]
    pub const fn bytes(&self) -> u64 {
        self.bytes
    }

    /// SHA-256（小文字の 16 進 64 桁）。
    #[must_use]
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}
