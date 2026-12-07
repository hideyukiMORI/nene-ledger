//! 表の語のうち、状態の行の右側・窓の飾り・行へ飛ぶ段の案内（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 状態の行の右側・窓の飾り・行へ飛ぶ段の案内の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableHintWord {
    /// 操作の一覧の開き方（状態の行の右端・押せる）。
    PaletteHint,
    /// セルに打ち込んでいる間のキーの案内。
    Entering,
    /// セルの中を直している間のキーの案内。
    Editing,
    /// タイトルバーの左端の、操作の一覧を開くボタン（ボタンの幅は言語に依らないので、日本語の字の幅に収める）。
    MenuLabel,
    /// 読み取り専用の印を付けた題名（{0} はファイルの名前）。
    ReadOnly,
    /// 列を引いて移している間。
    MoveColumns,
    /// 行を引いて移している間。
    MoveRows,
    /// 引いて選んでいる範囲の行の数（{0}）と列の数（{1}）。
    DragSize,
    /// 保存を終えたら閉じる。
    SaveThenClose,
    /// 構造の問題の件数（{0}）。括弧の中は操作の名前。
    StructureProblems,
    /// 構造の問題の件数（{0}）。全部は検査できなかった。
    StructureProblemsPartial,
    /// 保存している。
    Saving,
    /// 保存している（{0} は百分率）。
    SavingPercent,
    /// 書き出している。
    Exporting,
    /// 書き出している（{0} は百分率）。
    ExportingPercent,
    /// 行へ飛ぶ段: 行の数がまだ分からない。
    CountingRows,
    /// 行へ飛ぶ段: 行の番号の範囲（{0} は最後の行）。
    RowRange,
    /// 行へ飛ぶ段: 行の範囲（{0}）と列の範囲（{1} は最後の列）。
    GoToRange,
    /// 行へ飛ぶ段: 行の番号が大きすぎる（{0} は最後の行）。
    RowsUpTo,
    /// 行へ飛ぶ段: 列の番号が大きすぎる（{0} は最後の列）。
    ColumnsUpTo,
}

impl TableHintWord {
    /// 全部の語。
    pub const ALL: [Self; 20] = [
        Self::PaletteHint,
        Self::Entering,
        Self::Editing,
        Self::MenuLabel,
        Self::ReadOnly,
        Self::MoveColumns,
        Self::MoveRows,
        Self::DragSize,
        Self::SaveThenClose,
        Self::StructureProblems,
        Self::StructureProblemsPartial,
        Self::Saving,
        Self::SavingPercent,
        Self::Exporting,
        Self::ExportingPercent,
        Self::CountingRows,
        Self::RowRange,
        Self::GoToRange,
        Self::RowsUpTo,
        Self::ColumnsUpTo,
    ];
}
