//! 文字コードの問題一覧が調べる範囲と文字コード。保存先や続行許可は持たない。

use crate::write_kind::WriteKind;
use nene_ledger_core::text_encoding::TextEncoding;

/// 保存は現在表に残る編集、書き出しは現在表の全セル。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodingTarget {
    kind: WriteKind,
    encoding: TextEncoding,
}

impl EncodingTarget {
    /// 調べる操作と文字コードだけを覚える。
    #[must_use]
    pub const fn new(kind: WriteKind, encoding: TextEncoding) -> Self {
        Self { kind, encoding }
    }

    /// 元の操作。これ自体は実行の許可を与えない。
    #[must_use]
    pub const fn kind(self) -> WriteKind {
        self.kind
    }

    /// 検査する文字コード。
    #[must_use]
    pub const fn encoding(self) -> TextEncoding {
        self.encoding
    }
}
