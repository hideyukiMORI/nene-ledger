//! 列見出しの操作と要約に使う語（ADR 0011）。

/// 列メニューの語。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColumnMenuWord {
    /// 文字順。
    Text,
    /// 数値順。
    Number,
    /// 空欄のみ。
    Empty,
    /// 並べ替え・絞り込みを解除。
    Clear,
    /// 絞り込む値を入力。
    Prompt,
    /// 値を選択。
    Select,
    /// 値を検索。
    Search,
    /// すべて選択。
    SelectAll,
    /// 適用。
    Apply,
    /// キャンセル。
    Cancel,
    /// 含む。
    Contains,
    /// 完全一致。
    Equal,
    /// この列の絞り込みを解除。
    ClearColumn,
    /// 空欄。
    Blank,
    /// 候補が多いか長すぎます。条件を入力。
    Limit,
    /// 全行の件数。
    Scope,
    /// 列の要約。
    Summary,
    /// 表示行。
    Visible,
    /// 全行。
    All,
    /// 重複行。
    DuplicateRows,
    /// 空欄を除き一度だけ現れる値の行。
    Singletons,
    /// 表示行で読み取れる割合を比べて並べ替える。
    CompareSort,
    /// 表示順を未保存の変更にする。
    ApplySort,
    /// 保存順に適用できる条件。{0} は本文行数の上限。
    ApplySortLimit,
    /// 表示中の抽出行の削除に進む。
    DeleteFiltered,
    /// 件数の再入力。
    DeleteCount,
    /// 条件や件数が対象外。
    DeleteLimit,
    /// 見出しと表示行を元形式で別ファイルに残す。
    SaveVisible,
    /// 表示条件と対象件数。
    SaveVisibleLimit,
    /// 方法を省略した比較の既定を選ぶ。
    ColumnView,
    /// 日付順。
    Date,
    /// 並べ替え時の読めない行の位置。
    UnreadableLast,
    /// 比率の分母。
    Nonempty,
    /// 空欄。
    BlankRows,
    /// 欠落。
    Missing,
    /// 種類。
    Distinct,
    /// 重複の種類。
    Repeated,
    /// 文字数。
    Length,
    /// 種類の集計上限。
    SummaryLimit,
    /// 数として見る。
    AsNumbers,
    /// 年が先の日付として読み取れなかった値。
    InvalidDates,
    /// 最小。
    Minimum,
    /// 最大。
    Maximum,
    /// 上位5件、空欄と欠落を除いた分母。
    Top,
    /// 変換予定 / 全データ行（非表示を含む）· 未適用。
    TransformPreview,
    /// 後からの入力にも適用 · 保存すると履歴を消去。
    TransformEffect,
    /// Enter で列に適用 · Esc で中止。
    TransformConfirm,
    /// 読めない日付（変更なし）。
    UnreadDates,
    /// 1 `MiB` 超過のため適用不可。
    ReplaceLimit,
    /// 後の編集で置換結果が1 `MiB`を超えたセルは置換しません。
    ReplaceSkipped,
    /// 最初を残し、後の重複行を表示。
    KeepFirst,
    /// 最後を残し、前の重複行を表示。
    KeepLast,
    /// 編集後は :duplicates を再実行してください。
    RecheckDuplicates,
    /// 種類（概算）。
    EstimatedDistinct,
}

impl ColumnMenuWord {
    /// 全部の語。
    pub const ALL: [Self; 54] = [
        Self::Text,
        Self::Number,
        Self::Empty,
        Self::Clear,
        Self::Prompt,
        Self::Select,
        Self::Search,
        Self::SelectAll,
        Self::Apply,
        Self::Cancel,
        Self::Contains,
        Self::Equal,
        Self::ClearColumn,
        Self::Blank,
        Self::Limit,
        Self::Scope,
        Self::Summary,
        Self::Visible,
        Self::All,
        Self::DuplicateRows,
        Self::Singletons,
        Self::CompareSort,
        Self::ApplySort,
        Self::ApplySortLimit,
        Self::DeleteFiltered,
        Self::DeleteCount,
        Self::DeleteLimit,
        Self::SaveVisible,
        Self::SaveVisibleLimit,
        Self::ColumnView,
        Self::Date,
        Self::UnreadableLast,
        Self::Nonempty,
        Self::BlankRows,
        Self::Missing,
        Self::Distinct,
        Self::Repeated,
        Self::Length,
        Self::SummaryLimit,
        Self::AsNumbers,
        Self::InvalidDates,
        Self::Minimum,
        Self::Maximum,
        Self::Top,
        Self::TransformPreview,
        Self::TransformEffect,
        Self::TransformConfirm,
        Self::UnreadDates,
        Self::ReplaceLimit,
        Self::ReplaceSkipped,
        Self::KeepFirst,
        Self::KeepLast,
        Self::RecheckDuplicates,
        Self::EstimatedDistinct,
    ];
}
