//! 知らせの語：列の足し消しの知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 列の足し消しの知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeColumnsWord {
    /// 列を足した（{0} は列の数）。
    Inserted,
    /// 列を消した（{0} は列の数）。
    Removed,
    /// 列の操作を元に戻した（{0} は列の数）。
    Undone,
    /// 列の操作をやり直した（{0} は列の数）。
    Redone,
    /// 入れ替えた列が離れているので足し消しできない。
    Reordered,
    /// すべての列は消せない。
    KeepOne,
    /// 列を移した（{0} は列の数）。
    Moved,
    /// 列を複製した（{0} は列の数）。
    Duplicated,
    /// 列の複製・分割・結合は、行の数が分かるまでできない。
    AwaitIndex,
    /// 計算列は索引の完成後に使える。
    FormulaAwaitIndex,
    /// 計算列は元の行の表示で使える。
    FormulaView,
    /// 式の対象が上限を超えた（{0} は見出し込みの行数、{1} は上限）。
    FormulaLimit,
    /// 列を分けて右に列を足した（{0} は足した列の数）。
    Split,
    /// 列をつないで右に 1 列を足した（{0} はつないだ列の数）。
    Joined,
    /// 分けるのは 1 列だけ。
    SplitNeedsOne,
    /// つなぐ列を続けて 2 列以上選ぶ。
    JoinNeedsTwo,
    /// 分け方を読めない。
    UnreadableSplit,
    /// その分け方では、どの行の値も分かれない。
    NothingSplits,
    /// 式の結果を右の新しい列に書いた（{0} は行の数・ADR 0046）。
    FormulaWritten,
    /// 式の結果が空になった行（{0} は行の数・{1} は理由ごとの内訳）。
    FormulaBlank,
    /// 式の中で列の値の `%` を数に読み替えた行（{0} は行の数）。
    FormulaPercent,
    /// 打った式を読めない。段は開いたまま。
    UnreadableFormula,
    /// 書いた式（{0} は式・書いた直後の知らせの終わりに添える）。
    FormulaText,
    /// 式で作った列を書き直した（{0} は値を書いた行の数）。
    FormulaRewritten,
    /// 結果が空になった理由 1 つと、その行の数（{0} は理由・{1} は数。語順は言語ごと）。
    FormulaReason,
    /// 式に付けた名前の列が既にある。
    FormulaNameTaken,
}

impl NoticeColumnsWord {
    /// 全部の語。
    pub const ALL: [Self; 26] = [
        Self::Inserted,
        Self::Removed,
        Self::Undone,
        Self::Redone,
        Self::Reordered,
        Self::KeepOne,
        Self::Moved,
        Self::Duplicated,
        Self::AwaitIndex,
        Self::FormulaAwaitIndex,
        Self::FormulaView,
        Self::FormulaLimit,
        Self::Split,
        Self::Joined,
        Self::SplitNeedsOne,
        Self::JoinNeedsTwo,
        Self::UnreadableSplit,
        Self::NothingSplits,
        Self::FormulaWritten,
        Self::FormulaBlank,
        Self::FormulaPercent,
        Self::UnreadableFormula,
        Self::FormulaText,
        Self::FormulaRewritten,
        Self::FormulaReason,
        Self::FormulaNameTaken,
    ];
}
