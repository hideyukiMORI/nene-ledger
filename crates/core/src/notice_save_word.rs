//! 知らせの語：保存の知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 保存の知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeSaveWord {
    /// 変えた所が無いので保存しなかった。
    NothingToSave,
    /// 保存している間は直せない。
    StillSaving,
    /// 保存したが、開き直せなかった。
    ReopenFailed,
    /// 保存した（{0} はセルの数・{1} は書いた読み方）。
    Saved,
    /// 行と列の並びも保存した（{0} はセルの数・{1} は書いた読み方）。
    SavedArranged,
    /// 保存した（内訳なし）。
    SavedPlain,
    /// 文字コードで表せない字があって保存できなかった（{0} はセルの位置・{1} は字・{2} は符号位置・{3} は文字コード）。
    Unrepresentable,
    /// 同じ字のセルがほかにもある（{0}〜{3} は上と同じ・{4} はその字のセルの数）。
    UnrepresentableMany,
}

impl NoticeSaveWord {
    /// 全部の語。
    pub const ALL: [Self; 8] = [
        Self::NothingToSave,
        Self::StillSaving,
        Self::ReopenFailed,
        Self::Saved,
        Self::SavedArranged,
        Self::SavedPlain,
        Self::Unrepresentable,
        Self::UnrepresentableMany,
    ];
}
