//! 1 つのレコード。

use alloc::vec::Vec;

use crate::byte_range::ByteRange;
use crate::field::Field;
use crate::line_ending::LineEnding;
use crate::row_shape::RowShape;

/// 1 つのレコード（行）。原本の区間・終わり方・セルの位置・壊れているか。
///
/// `raw` と `terminator` を順につなげると、原本のバイト列にそのまま戻る（KEEP-02 の土台）。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Record {
    raw: ByteRange,
    end: usize,
    terminator: LineEnding,
    fields: Vec<Field>,
    shape: RowShape,
}

impl Record {
    /// 改行の1文字が1バイトのレコードを作る。`raw` は改行を含まない区間。
    #[must_use]
    pub fn new(
        raw: ByteRange,
        terminator: LineEnding,
        fields: Vec<Field>,
        shape: RowShape,
    ) -> Self {
        let end = raw.end().saturating_add(terminator.len());
        Self::from_scan(raw, (terminator, end), fields, shape)
    }

    /// 切り出しで確定した次のバイト位置を保持する。UTF-16 の改行は1文字2バイト。
    pub(crate) fn from_scan(
        raw: ByteRange,
        (terminator, end): (LineEnding, usize),
        fields: Vec<Field>,
        shape: RowShape,
    ) -> Self {
        Self {
            raw,
            end,
            terminator,
            fields,
            shape,
        }
    }

    /// 改行を含まない、原本の区間。
    #[must_use]
    pub fn raw(&self) -> ByteRange {
        self.raw
    }

    /// 改行を含むレコードの直後のバイト位置。`raw` と同じ入力の先頭から数える。
    #[must_use]
    pub fn end_with_terminator(&self) -> usize {
        self.end
    }

    /// 終わり方（原本の改行）。
    #[must_use]
    pub fn terminator(&self) -> LineEnding {
        self.terminator
    }

    /// セルの位置。列の数は行ごとに違ってよい（OPEN-14）。
    #[must_use]
    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    /// 方言どおりに切れたか。
    #[must_use]
    pub fn shape(&self) -> RowShape {
        self.shape
    }
}
