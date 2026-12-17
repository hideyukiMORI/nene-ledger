//! 列検査の操作と理由（FR-027・034）。

/// 操作名、検査結果、状態欄の語。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValidationWord {
    /// 列を検査。
    Check,
    /// 必須。
    Required,
    /// 半角数字3桁。
    Digits,
    /// 前後の空白を検査。
    Trim,
    /// 必須・半角数字3桁・前後空白。
    Combined,
    /// 必須列が欠落。
    Missing,
    /// 必須欄が空。
    Blank,
    /// 前後に空白。
    Space,
    /// 半角数字以外を含む。
    Number,
    /// 半角数字{0}桁が必要。
    Length,
    /// 文字数の上限。
    Characters,
    /// 全角2の長さ上限。
    Width,
    /// 半角カナを含む。
    HalfKana,
    /// JIS X 0201 の範囲外の字（符号位置 {0}）。
    OutsideJis0201,
    /// 正規表現に一致しない。
    Pattern,
    /// 数値として読めない。
    UnreadableNumber,
    /// 日付として読めない。
    UnreadableDate,
    /// 選択肢にない値。
    NotListed,
    /// 半角カナの検査を開く。
    CheckKana,
    /// 修正済み。
    Corrected,
    /// 前回の検査。
    Previous,
    /// 非表示。
    Hidden,
    /// 未適用 · Enter で検査 · Esc で取消。
    Review,
    /// 検査規則を保存しました。
    Saved,
    /// 同名のファイルがあります。別の名前で保存してください。
    Exists,
    /// 先に :check で検査してください。
    NoRules,
    /// 規則または列番号が不正です。
    BadFile,
    /// 未対応の規則ファイルです。
    BadVersion,
    /// 規則ファイルの上限は 1 MiB です。
    FileLimit,
    /// 規則を読み込めません。
    ReadFailed,
    /// 規則を保存できません。
    WriteFailed,
    /// 未判定。
    Unchecked,
    /// 検査結果の行を選んでください。
    NoCheckRow,
    /// 絵文字を含みます。
    Emoji,
    /// CP932 で表せません U+{0}。
    OutsideCp932,
    /// 列 {0} で必要な見出し。
    HeaderExpected,
    /// 現在の見出し。
    HeaderActual,
    /// 同じ値が複数の行にあります。
    Duplicate,
    /// 規則に記載の確認日。
    Verified,
    /// 同梱規則。
    Preset,
    /// {0} 行を検査・正常 {1}（GitHub #1406・#1449）。
    CheckedAll,
    /// 全 {2} 行のうち {0} 行を検査・正常 {1}。
    CheckedFiltered,
    /// 見出し「{0}」の列がありません（規則を見出しで当てる・GitHub #1406）。
    NameMissing,
    /// 見出し「{0}」の列が複数あります。
    NameAmbiguous,
    /// 列 {0} → 列 {1}（見出しで読み替えた規則）。
    Moved,
}
impl ValidationWord {
    /// 列検査の全語。
    pub const ALL: [Self; 45] = [
        Self::Check,
        Self::Required,
        Self::Digits,
        Self::Trim,
        Self::Combined,
        Self::Missing,
        Self::Blank,
        Self::Space,
        Self::Number,
        Self::Length,
        Self::Characters,
        Self::Width,
        Self::HalfKana,
        Self::OutsideJis0201,
        Self::Pattern,
        Self::UnreadableNumber,
        Self::UnreadableDate,
        Self::NotListed,
        Self::CheckKana,
        Self::Corrected,
        Self::Previous,
        Self::Hidden,
        Self::Review,
        Self::Saved,
        Self::Exists,
        Self::NoRules,
        Self::BadFile,
        Self::BadVersion,
        Self::FileLimit,
        Self::ReadFailed,
        Self::WriteFailed,
        Self::Unchecked,
        Self::NoCheckRow,
        Self::Emoji,
        Self::OutsideCp932,
        Self::HeaderExpected,
        Self::HeaderActual,
        Self::Duplicate,
        Self::Verified,
        Self::Preset,
        Self::CheckedAll,
        Self::CheckedFiltered,
        Self::NameMissing,
        Self::NameAmbiguous,
        Self::Moved,
    ];
}
