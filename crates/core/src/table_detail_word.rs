//! 表の語のうち、詳細ペイン（案内・断り書き・見出しの行の補助の情報）（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 詳細ペイン（案内・断り書き・見出しの行の補助の情報）の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableDetailWord {
    /// 閉じ方。
    CloseHint,
    /// ペインで直している間のキーの案内。
    EditingHint,
    /// 元の行を直している間の、見出しの行の名前。
    OriginalRow,
    /// カーソルの行が見えていない。
    OutOfView,
    /// この行にはこの列のセルが無い。
    Missing,
    /// 表に行が無い。
    NoRows,
    /// 表示条件に合う本文の行がない。
    NoVisibleRows,
    /// 空のセル。
    EmptyCell,
    /// 下に続く折り返した行の数（{0}）。
    MoreLines,
    /// 行（{0}）のセルが見出しより多い（{1} 列・見出しは {2} 列）。消し方を添える。
    RowTooWide,
    /// 行（{0}）の列の数が見出しと違う（{1} 列・見出しは {2} 列）。
    RowWidthDiffers,
    /// 値の文字の数（{0}）。
    Characters,
    /// 文字コード（{0}）でのバイト数（{1}）。
    BytesIn,
    /// 文字コード（{0}）で表せない字（{1}・符号の位置は {2}）がある。
    Unrepresentable,
    /// 全角を2とする検査用の桁数（{0}）。
    CheckWidth,
    /// 短い文字数（{0}）・バイト数（{1}）・全角2換算（{2}）。
    CompactCounts,
    /// JSON を整形して見せている印。
    JsonPretty,
}

impl TableDetailWord {
    /// 全部の語。
    pub const ALL: [Self; 17] = [
        Self::CloseHint,
        Self::EditingHint,
        Self::OriginalRow,
        Self::OutOfView,
        Self::Missing,
        Self::NoRows,
        Self::NoVisibleRows,
        Self::EmptyCell,
        Self::MoreLines,
        Self::RowTooWide,
        Self::RowWidthDiffers,
        Self::Characters,
        Self::BytesIn,
        Self::Unrepresentable,
        Self::CheckWidth,
        Self::CompactCounts,
        Self::JsonPretty,
    ];
}
