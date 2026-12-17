//! 詳細ペインの見出しに出す、カーソルのセルの場所。

/// 詳細ペインの見出しに出す、カーソルのセルの場所。ファイルの中のレコードの番号と列の番号（どちらも 0 始まり）と、
/// 見出しがあればその列の名前（表示の文字列）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DetailPlace<'header> {
    record: u64,
    column: usize,
    name: Option<&'header str>,
    /// 行のセルの数が見出しと違えば（この行のセルの数・見出しのセルの数）（GitHub Issue #317）。
    shape: Option<(usize, usize)>,
    record_preview: Option<crate::record_preview::RecordPreview>,
    /// 直している原本の行が始まり終わるファイルの物理的な行（行の番号と違うときだけ・GitHub Issue #1446）。
    file_lines: Option<(u64, u64)>,
}

impl<'header> DetailPlace<'header> {
    pub(crate) fn new(record: u64, column: usize, name: Option<&'header str>) -> Self {
        Self {
            record,
            column,
            name,
            shape: None,
            record_preview: None,
            file_lines: None,
        }
    }

    /// 行のセルの数 `cells` が見出しのセルの数 `expected` と違うことを添える。
    pub(crate) fn with_shape(self, shape: Option<(usize, usize)>) -> Self {
        Self { shape, ..self }
    }

    pub(crate) fn with_record_preview(
        self,
        record_preview: Option<crate::record_preview::RecordPreview>,
    ) -> Self {
        Self {
            record_preview,
            ..self
        }
    }

    /// 直している原本の行のファイルの物理的な行の始まりと終わり `file_lines` を添える。
    pub(crate) fn with_file_lines(self, file_lines: Option<(u64, u64)>) -> Self {
        Self { file_lines, ..self }
    }

    pub(crate) fn file_lines(self) -> Option<(u64, u64)> {
        self.file_lines
    }

    pub(crate) fn record_preview(self) -> Option<crate::record_preview::RecordPreview> {
        self.record_preview
    }

    pub(crate) fn shape(self) -> Option<(usize, usize)> {
        self.shape
    }

    pub(crate) fn record(self) -> u64 {
        self.record
    }

    pub(crate) fn column(self) -> usize {
        self.column
    }

    pub(crate) fn name(self) -> Option<&'header str> {
        self.name
    }
}
