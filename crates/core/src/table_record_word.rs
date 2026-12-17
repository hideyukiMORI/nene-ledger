//! 表の語のうち、元の行の編集（分け直しの見え・知らせ）と切り詰めた行（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 元の行の編集（分け直しの見え・知らせ）と切り詰めた行の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableRecordWord {
    /// 分け直しても 1 行（{0} はセルの数か、その範囲）。
    PreviewOne,
    /// 分け直すと複数の行（{0} は行の数・{1} はセルの数か、その範囲）。
    PreviewSplit,
    /// 分け直しの見え（{0}）に、見出しのセルの数（{1}）を添える。
    PreviewExpected,
    /// セルの数の範囲（{0} から {1}）。
    CellRange,
    /// 直した字の閉じない引用符は、保存でその字の終わりに閉じ、次の行は変わらない（GitHub Issue #1443）。
    ClosedOnSave,
    /// 文字として読む方言では、閉じない引用符は字のまま保存し、次の行は変わらない（GitHub Issue #1443）。
    KeptAsText,
    /// 次の行が無いとき（最後の行・ファイルの終わりまで続く行）の [`Self::ClosedOnSave`]（GitHub Issue #1446）。
    ClosedOnSaveLast,
    /// 次の行が無いときの [`Self::KeptAsText`]（GitHub Issue #1446）。
    KeptAsTextLast,
    /// 直している行の前の原本の行（{0} は行の番号）。
    PreviousRow,
    /// 直している行の次の原本の行（{0} は行の番号）。
    NextRow,
    /// 行の番号（{0}）に、ファイルの物理的な行の番号（{1}）を添える。
    FileLine,
    /// 行の番号（{0}）に、ファイルの物理的な行の範囲（{1} から {2}）を添える。
    FileLines,
    /// 切り詰めた行（{0} は行の全体の大きさ）。
    CutWithTotal,
    /// 切り詰めた行（全体の大きさは分からない）。
    CutUnknown,
    /// 足した行には元の文字列が無い。
    NoSource,
    /// 未保存の変更があるので、元の行は保存の後。
    NeedsSave,
    /// 元の行を読めなかった。
    Unread,
    /// 長い行は全体を直せない。
    TooLong,
    /// 読めないバイトがある。
    Malformed,
    /// 元の行を読み直した（{0} は行の数）。
    Applied,
}

impl TableRecordWord {
    /// 全部の語。
    pub const ALL: [Self; 20] = [
        Self::PreviewOne,
        Self::PreviewSplit,
        Self::PreviewExpected,
        Self::CellRange,
        Self::ClosedOnSave,
        Self::KeptAsText,
        Self::ClosedOnSaveLast,
        Self::KeptAsTextLast,
        Self::PreviousRow,
        Self::NextRow,
        Self::FileLine,
        Self::FileLines,
        Self::CutWithTotal,
        Self::CutUnknown,
        Self::NoSource,
        Self::NeedsSave,
        Self::Unread,
        Self::TooLong,
        Self::Malformed,
        Self::Applied,
    ];
}
