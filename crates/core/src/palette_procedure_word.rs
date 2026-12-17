//! パレットの語：版付きの手順（レシピ）を確かめ・当て・保存する段の文（ADR 0052・ADR 0011 の決定 2）。`{0}`・`{1}`・`{2}` は
//! `wording::fill` が引数で埋める穴。断る理由は [`crate::palette_procedure_fault_word`] にある。

/// 手順の段の文（確かめた結果・当てた結果・保存した結果）。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteProcedureWord {
    /// 読み替えを確かめた。表はまだ変えていない。もう一度 Enter で当てる。
    LoadReady,
    /// 今の絞り込み・並べ替え・隠した行・列の順は外してから当てる。
    ResetDisplay,
    /// 次の手順を新しいファイルに書く。もう一度 Enter で書く。
    SaveReady,
    /// `段階 {0}: {1}`（段階の番号・読み替えた命令か理由）。
    Step,
    /// `「{0}」→ {1} 列目`（見出し・今の表の列番号）。
    Column,
    /// `全 {0} 行に列を足します`。
    AddColumns,
    /// 件数を数えている。
    Counting,
    /// `表示 {0} 行・除外 {1} 行（全 {2} 行）`。
    Shown,
    /// `検査 {0} 行のうち要確認 {1} 行`。
    Checked,
    /// 式の列を使うので、件数は当てるときに数える。
    CountLater,
    /// 隣の表と照合する。件数は当てるときに数える。
    MatchLater,
    /// `出力の予定: {0}`。
    Output,
    /// 出力の段を書いていない（この表でまだ書き出していない）。
    NoOutput,
    /// 手順を保存した。
    Saved,
    /// 手順を当てた。式の列は Ctrl+Z 1 回で戻せる。
    Applied,
    /// 欄の書き出しの命令を Enter で始める。
    OutputReady,
    /// やめた。表は当てる前のまま。
    Cancelled,
    /// `段階 {0} で止めました: {1}`。表は当てる前のまま。
    Stopped,
    /// 表が外で変わった。
    Changed,
    /// 表に当てられなかった。
    Unapplied,
}

impl PaletteProcedureWord {
    /// 全部の語。
    pub const ALL: [Self; 20] = [
        Self::LoadReady,
        Self::ResetDisplay,
        Self::SaveReady,
        Self::Step,
        Self::Column,
        Self::AddColumns,
        Self::Counting,
        Self::Shown,
        Self::Checked,
        Self::CountLater,
        Self::MatchLater,
        Self::Output,
        Self::NoOutput,
        Self::Saved,
        Self::Applied,
        Self::OutputReady,
        Self::Cancelled,
        Self::Stopped,
        Self::Changed,
        Self::Unapplied,
    ];
}
