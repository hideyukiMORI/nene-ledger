//! パレットの語：書き出しの段の文（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 書き出しの段の文。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteExportWord {
    /// `タブ`。
    Tab,
    /// `セミコロン`。
    Semicolon,
    /// `縦棒`。
    Pipe,
    /// `カンマ`。
    Comma,
    /// `必要なときだけ`。
    AsNeeded,
    /// `すべてのセル`。
    AllCells,
    /// `{0} · {1} · {2} · 引用符 {3}`（{0} は文字コード・{1} は区切り・{2} は改行・{3} は引用符の付け方）。
    Describe,
    /// `文字コード`。
    Encoding,
    /// `区切り`。
    Delimiter,
    /// `改行`。
    LineBreak,
    /// `引用符`。
    Quotes,
    /// `この形式で書き出す…`。
    Write,
    /// 書き出し対象。
    Rows,
    /// 全行・保存順。
    AllRows,
    /// 表示行・表示順。
    VisibleRows,
    /// 本文の選択範囲。
    Selection,
    /// 見出しを含めた選択列。
    SelectedColumns,
    /// 列を左に並べて選択し、書き出し設定へ（表示のみ）。
    Template,
    /// 指定 {0} が重複しています。
    TemplateRepeated,
    /// 指定 {0} と同名の列が複数あります。
    TemplateAmbiguous,
    /// 指定 {0} の列がありません。
    TemplateMissing,
    /// 見出し・表示行・索引の完了を確認してください。
    TemplateWait,
    /// 出力 {0}行   追加 {1}   削除 {2}。
    SaveCount,
    /// 原本行の順序を変更。
    SaveOrder,
    /// 列構成を変更。
    SaveSchema,
    /// 変更 {0}行（非表示 {1}行）  {2}セル。
    SaveCells,
    /// 原本の行・列  {0}。
    SaveExamples,
    /// 原本の改行 {0}   追加行 {1}。
    SaveBreaks,
    /// 全行・未保存の編集を含む   左 / 右。
    MatchScope,
    /// 一致。
    MatchEqual,
    /// 変更。
    MatchChanged,
    /// 左のみ。
    MatchLeft,
    /// 右のみ。
    MatchRight,
    /// 重複・候補を確認。
    MatchDuplicate,
    /// キー欠損。
    MatchMissing,
    /// 照合の上限を超えました。
    MatchLimit,
    /// 別の表を開き、保存順の列番号を指定してください。
    MatchHelp,
    /// 入力行数。
    MatchTotal,
    /// ↓ 例外   Ctrl+Shift+S 例外CSV。
    MatchKeys,
    /// ↑↓ 例外   ← 左の行   → 右の行   Tab 列。
    MatchJump,
    /// 例外CSVを新規作成   Enter / Esc。
    MatchSave,
    /// 出力完了。
    MatchSaved,
    /// 出力できません。既存ファイルは変更しません。
    MatchFailed,
    /// 追加行。
    MatchAdded,
    /// セルなし。
    MatchAbsent,
}

impl PaletteExportWord {
    /// 全部の語。
    pub const ALL: [Self; 45] = [
        Self::Tab,
        Self::Semicolon,
        Self::Pipe,
        Self::Comma,
        Self::AsNeeded,
        Self::AllCells,
        Self::Describe,
        Self::Encoding,
        Self::Delimiter,
        Self::LineBreak,
        Self::Quotes,
        Self::Write,
        Self::Rows,
        Self::AllRows,
        Self::VisibleRows,
        Self::Selection,
        Self::SelectedColumns,
        Self::Template,
        Self::TemplateRepeated,
        Self::TemplateAmbiguous,
        Self::TemplateMissing,
        Self::TemplateWait,
        Self::SaveCount,
        Self::SaveOrder,
        Self::SaveSchema,
        Self::SaveCells,
        Self::SaveExamples,
        Self::SaveBreaks,
        Self::MatchScope,
        Self::MatchEqual,
        Self::MatchChanged,
        Self::MatchLeft,
        Self::MatchRight,
        Self::MatchDuplicate,
        Self::MatchMissing,
        Self::MatchLimit,
        Self::MatchHelp,
        Self::MatchTotal,
        Self::MatchKeys,
        Self::MatchJump,
        Self::MatchSave,
        Self::MatchSaved,
        Self::MatchFailed,
        Self::MatchAdded,
        Self::MatchAbsent,
    ];
}
