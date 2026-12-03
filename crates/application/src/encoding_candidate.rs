//! 問題の1文字への参考候補。選択だけでは編集しない（SAVE-04・JP-03）。

/// 対象文字コードで書け、読み戻しが同じになる1文字。意味の同一性は保証しない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingCandidate {
    /// 問題文字を実際に書いて読み戻した結果。
    Readback(char),
    /// JISとCP932の写像差の相方。
    Mapping(char),
}

impl EncodingCandidate {
    /// コピーできる候補の1文字。元のセル値は含めない。
    #[must_use]
    pub const fn character(self) -> char {
        match self {
            Self::Readback(character) | Self::Mapping(character) => character,
        }
    }
}
