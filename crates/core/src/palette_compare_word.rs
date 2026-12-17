//! パレットの語：前の実行の記録と今の表を比べる段の文（ADR 0054 の決定 7・ADR 0011 の決定 2）。`{0}`・`{1}`・`{2}` は
//! `wording::fill` が引数で埋める穴。

/// 前の実行の記録と比べる段の文（判定・違いの行・断る理由）。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteCompareWord {
    /// `結果は前と同じです`。
    Same,
    /// `元のファイルが変わっています`。
    SourceChanged,
    /// `件数と集計は同じです`。
    CountsSame,
    /// 今の表にだけ保存していない編集があり、結果が違う。
    UnsavedNow,
    /// 前の記録にだけ保存していない編集があり、結果が違う。
    UnsavedBefore,
    /// 両方に保存していない編集があり、結果が違う。
    UnsavedBoth,
    /// `同じ入力と条件なのに結果が違います`。
    Unexplained,
    /// `結果の作り方（手順か計算式）が前と違います`（ADR 0054 の追記 #1410）。同じ入力と条件なのに、とは言わない。
    MadeDifferently,
    /// `アプリの版: 前 {0} → 今 {1}`。
    Versions,
    /// `画面の検査ではなく、記録の条件で比べました`。
    OtherConditions,
    /// `記録の条件: {0}`（{0} は記録の条件の文）。
    Conditions,
    /// `記録の集計の指定: {0}`。
    Totals,
    /// `{0}: {1} → {2}`（項目・前の値・今の値）。
    Change,
    /// `この版の知らない項目 {0}: {1}`（項目の名前・前の値）。
    Unknown,
    /// ファイルに保存していない表とは比べられない。
    NoFile,
    /// `{0} は実行の記録ではありません`。
    NotRecord,
    /// `{0} の {1} 行目が項目と値の 2 列になっていません`。
    BadRow,
    /// `{0} に項目 {1} がありません`。
    MissingKey,
    /// `{0} に項目 {1} が 2 度あります`。
    RepeatedKey,
    /// `{0} の項目 {1} の値を読めません`。
    BadValue,
    /// `{0} は記録の形の版 {1} で、このアプリでは比べられません`。
    Version,
    /// 記録の条件か集計の指定を今の表に当てられない。
    Inapplicable,
    /// `{0} は 1 MiB を超えるので読みません`。
    TooLarge,
    /// `{0} を読めませんでした`。
    Unreadable,
    /// `比べるのをやめました`。
    Cancelled,
    /// `元のファイルが外で変わりました`。
    Changed,
}

impl PaletteCompareWord {
    /// 全部の語。
    pub const ALL: [Self; 26] = [
        Self::Same,
        Self::SourceChanged,
        Self::CountsSame,
        Self::UnsavedNow,
        Self::UnsavedBefore,
        Self::UnsavedBoth,
        Self::Unexplained,
        Self::MadeDifferently,
        Self::Versions,
        Self::OtherConditions,
        Self::Conditions,
        Self::Totals,
        Self::Change,
        Self::Unknown,
        Self::NoFile,
        Self::NotRecord,
        Self::BadRow,
        Self::MissingKey,
        Self::RepeatedKey,
        Self::BadValue,
        Self::Version,
        Self::Inapplicable,
        Self::TooLarge,
        Self::Unreadable,
        Self::Cancelled,
        Self::Changed,
    ];
}
