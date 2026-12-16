//! 状態の行に一度だけ出す知らせ。

use crate::columns_notice::ColumnsNotice;
use crate::export_notice::ExportNotice;
use crate::find_notice::FindNotice;
use crate::format_summary::FormatSummary;
use crate::outside_notice::OutsideNotice;
use crate::paste_notice::PasteNotice;
use crate::read_only_notice::ReadOnlyNotice;
use crate::reading_doubt::ReadingDoubt;
use crate::replace_notice::ReplaceNotice;
use crate::rows_notice::RowsNotice;
use crate::save_problem::SaveProblem;
use crate::unrepresentable_notice::UnrepresentableNotice;
use crate::zoom_level::ZoomLevel;

/// 状態の行に一度だけ出す知らせ。次の操作で消える。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// `rows` 行 × `columns` 列をコピーした。
    Copied {
        /// 行の数。
        rows: u64,
        /// 列の数。
        columns: usize,
        /// そのうち、上限で切り詰めた値の行の数（GitHub Issue #36）。
        cut: u64,
    },
    /// 開いたファイルが文字のファイルでないようだ（NUL のバイトがある・Issue #57）。
    LooksBinary,
    /// OSのクリップボードへコピーできなかった。
    CopyFailed,
    /// 選択が大きすぎてコピーしなかった。
    TooLargeToCopy,
    /// 離れた範囲の行も列も揃っていないのでコピーしなかった（Issue #46）。
    RangesNotAligned,
    /// ファイルの終わりまでの選択を、索引を作り終える前なのでコピーしなかった（行の数がまだ決まらない・GitHub Issue #39）。
    CopyAwaitsIndex,
    /// コピーする行が無いのでコピーしなかった（クリップボードを替えない・GitHub Issue #39）。
    NothingToCopy,
    /// 設定を書けなかった（変えた見た目はこの起動の間だけ）。
    SettingsUnsaved,
    /// 読み方の記憶・復元の知らせ。
    ReadingMemory(crate::reading_memory_notice::ReadingMemoryNotice),
    /// 文字の大きさを変えた。
    Zoom(ZoomLevel),
    /// カーソルの枠の動きを見せるかを切り替えた（`true` は見せる・ADR 0045）。
    FocusMotion(bool),
    /// 表示言語を替えた（ADR 0011）。文は替えた後の言語 `shown` で出す。
    Language {
        /// 替えた後の表示言語。
        shown: nene_ledger_core::language::Language,
        /// 決めた希望。
        choice: nene_ledger_core::language_choice::LanguageChoice,
    },
    /// 配色を替えた。
    Theme {
        /// 配色の名前。
        name: &'static str,
        /// 表の中の位置（0 始まり）。
        position: usize,
    },
    /// 左の `columns` 列を固定した（0 なら外した・VIEW-01・Issue #4）。
    Frozen {
        /// 固定した列の数。
        columns: usize,
    },
    /// 保存した。書き換えたセルの数 `cells`、行か列の並びも変えたか `arranged`、書いた読み方 `format`（文字コード・区切り・
    /// 改行は開いたときのまま）を言う。取り込み先へ上げる前に、形が変わっていないと確かめられる（EC のペルソナの相談・
    /// GitHub Issue #397）。
    Saved {
        /// 書き換えたセルの数。
        cells: u64,
        /// 行か列を足し消し・並べ替えたか。
        arranged: bool,
        /// 書いた読み方。
        format: FormatSummary,
    },
    /// 1 手元に戻した（書き換えたセルの数）。
    Undone(usize),
    /// 1 手やり直した（書き換えたセルの数）。
    Redone(usize),
    /// 戻すものが無い。
    NothingToUndo,
    /// やり直すものが無い。
    NothingToRedo,
    /// 書き換えが無いので保存しなかった。
    NothingToSave,
    /// 保存の途中なので、直すことと保存を受けない。
    StillSaving,
    /// 保存できなかった（書き換えは残っている）。
    SaveFailed(SaveProblem),
    /// 保存したが、置き換えた後のファイルを開き直せなかった（表示は保存の前のまま）。
    ReopenFailed,
    /// 表への貼り付け（ADR 0029）。
    Paste(PasteNotice),
    /// 検索（ADR 0030）。
    Find(FindNotice),
    /// 置換（ADR 0030 の決定 6）。
    Replace(ReplaceNotice),
    /// 外からの変更と読み直し（ADR 0039）。
    Outside(OutsideNotice),
    /// 方言を変えた書き出し（ADR 0036）。
    Export(ExportNotice),
    /// 新しい表の窓を開けなかった（自分の exe を起こせない・ADR 0028 の決定 1）。
    NewWindowFailed,
    /// ファイルを選ぶ画面が無い（X11）。開くファイルは引数で渡すか、窓に落とす（GitHub Issue #344）。
    NoFileChooser,
    /// ファイルを窓に落として隣のペインで開く。
    DropInPane,
    /// 読み取り専用（EDIT-13・GitHub Issue #238）。
    ReadOnly(ReadOnlyNotice),
    /// 新しい表は、読み方を変えられない（名前を付けて保存してから・ADR 0028 の決定 3）。
    ReadingNeedsFile,
    /// 書き換えがある間は、読み方を変えられない（先に保存する）。
    ReadingNeedsSave,
    /// 1 MiB で切り詰めたレコードのセルは直せない（保存の計画と同じ・ADR 0026 の決定 1）。
    EditCut,
    /// 元の行の編集（ADR 0038）。
    Record(crate::record_notice::RecordNotice),
    /// 行の足し消し（ADR 0027）。
    Rows(RowsNotice),
    /// 列の足し消し（ADR 0027）。
    Columns(ColumnsNotice),
    /// このセルは差分で消した（`Absent`・KEEP-05）ので直せない。列の数が足りない行のセルは足して直せる（GitHub Issue #83）。
    EditMissingCell,
    /// 見出しの行が無い表では、列の名前を直せない（EDIT-04・GitHub Issue #496）。
    NoHeaderToRename,
    /// 書き換えた値に、ファイルの文字コードで表せない字があり、保存できなかった。どのセルかを言う（GitHub Issue #393）。
    Unrepresentable(UnrepresentableNotice),
    /// 行の後ろの余計なセルを消した数（GitHub Issue #413）。`Some(0)` は消すセルが無い、`None` は見出しが無いか列を
    /// 足し消ししたので比べられない。
    Trim(Option<usize>),
    /// 文字コードや方言の判別に確信が無い（FR-023）。開いた読み方と選び直す入口を知らせる。
    ReadingUnsure(ReadingDoubt),
}
