//! パレットの語：前の実行の記録と比べる段に出す、記録の項目の呼び名と値（ADR 0054 の決定 7・ADR 0011 の決定 2）。
//! 記録のファイルの項目の名前は英小文字で固定し、画面ではこの語で呼ぶ。`{0}`・`{1}`・`{2}` は `wording::fill` が埋める穴。

/// 記録の項目の呼び名と値。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteRunItemWord {
    /// `元のファイルの名前`。
    SourceName,
    /// `元のファイルの大きさ（バイト）`。
    SourceBytes,
    /// `保存していない編集`。
    Unsaved,
    /// `検査の条件`。
    Conditions,
    /// `対象の範囲`。
    Scope,
    /// `集計の指定`。
    Totals,
    /// `全体の行`。
    RowsTotal,
    /// `対象外の行`。
    RowsOutside,
    /// `正常な行`。
    RowsOk,
    /// `要確認の行`。
    RowsReview,
    /// `{0}の違反（{1}）`（列・理由）。
    Fault,
    /// `{0} 列目「{1}」`（列の番号・列の名前）。
    Column,
    /// `{0} [{1}]`（列・単位）。
    ColumnUnit,
    /// `{0} の{1}の合計`（列・区分）。
    SumTotal,
    /// `{0} の{1}の集計した件数`。
    SumRows,
    /// `{0} の{1}の除外した件数`。
    SumExcluded,
    /// `正常`。
    ClassOk,
    /// `要確認`。
    ClassReview,
    /// `あり`。
    Yes,
    /// `なし`。
    No,
    /// `全部の行`。
    ScopeAll,
    /// `絞り込んだ中`。
    ScopeFiltered,
    /// `（無し）`（片方に無い項目）。
    Absent,
    /// 理由 `digits`：桁数が違う。
    ReasonDigits,
    /// 理由 `characters`：文字数の上限を超える。
    ReasonCharacters,
    /// 理由 `width`：幅の上限を超える。
    ReasonWidth,
    /// 理由 `outside_jis0201`：JIS X 0201 に無い字。
    ReasonJis0201,
    /// 理由 `outside_cp932`：CP932 で表せない字。
    ReasonCp932,
    /// `{0} の{1}のゼロの件数`（規則のある集計だけ・ADR 0055）。
    SumZero,
    /// `{0} の{1}の空欄の件数`。
    SumBlank,
    /// `{0} の{1}の空欄を 0 とみなした件数`。
    SumBlankZero,
    /// `{0} の{1}の測定不能の件数`。
    SumUnmeasured,
    /// `{0} の{1}の数と読めない件数`。
    SumUnreadable,
    /// `{0}（{1} 番目の sum）`（規則のある集計の項目・集計の指定の何番目か）。
    SumClause,
    /// `当てた手順の名前`（ADR 0054 の追記 #1410）。
    RecipeName,
    /// `当てた手順の形の版`。
    RecipeVersion,
    /// `当てた手順の SHA-256`。
    RecipeSha256,
    /// `手順を当てた後の変更`。
    RecipeChanged,
    /// `{0} 番目の式の列「{1}」の式`（作った順の番号・列の名前）。
    Formula,
}

impl PaletteRunItemWord {
    /// 全部の語。
    pub const ALL: [Self; 39] = [
        Self::SourceName,
        Self::SourceBytes,
        Self::Unsaved,
        Self::Conditions,
        Self::Scope,
        Self::Totals,
        Self::RowsTotal,
        Self::RowsOutside,
        Self::RowsOk,
        Self::RowsReview,
        Self::Fault,
        Self::Column,
        Self::ColumnUnit,
        Self::SumTotal,
        Self::SumRows,
        Self::SumExcluded,
        Self::ClassOk,
        Self::ClassReview,
        Self::Yes,
        Self::No,
        Self::ScopeAll,
        Self::ScopeFiltered,
        Self::Absent,
        Self::ReasonDigits,
        Self::ReasonCharacters,
        Self::ReasonWidth,
        Self::ReasonJis0201,
        Self::ReasonCp932,
        Self::SumZero,
        Self::SumBlank,
        Self::SumBlankZero,
        Self::SumUnmeasured,
        Self::SumUnreadable,
        Self::SumClause,
        Self::RecipeName,
        Self::RecipeVersion,
        Self::RecipeSha256,
        Self::RecipeChanged,
        Self::Formula,
    ];
}
