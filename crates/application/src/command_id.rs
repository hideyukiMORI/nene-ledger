//! パレットから実行できる操作。

use crate::column_place::ColumnPlace;
use crate::column_shift::ColumnShift;
use crate::column_task::ColumnTask;
use crate::cursor_step::CursorStep;
use crate::detail_key::DetailKey;
use crate::detail_pane::DetailPane;
use crate::edit_target::EditTarget;
use crate::intent::Intent;
use crate::palette_heading::PaletteHeading;
use crate::reading_aspect::ReadingAspect;
use crate::root_command::RootCommand;
use crate::row_place::RowPlace;
use crate::selection_mode::SelectionMode;
use crate::zoom_step::ZoomStep;
use nene_ledger_core::command_word::CommandWord;
use nene_ledger_core::edit_command_word::EditCommandWord;
use nene_ledger_core::file_command_word::FileCommandWord;
use nene_ledger_core::find_command_word::FindCommandWord;
use nene_ledger_core::help_command_word::HelpCommandWord;
use nene_ledger_core::language::Language;
use nene_ledger_core::move_command_word::MoveCommandWord;
use nene_ledger_core::reading_command_word::ReadingCommandWord;
use nene_ledger_core::rows_columns_command_word::RowsColumnsCommandWord;
use nene_ledger_core::split_kind::SplitKind;
use nene_ledger_core::view_command_word::ViewCommandWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// パレットから実行できる操作。閉じた集合で、言語に依らない識別子（表示名は言語ごとの表から引く・ADR 0011）。
/// 並びは分類（移動・表示・コピー）の固定の順で、何も打たないときの候補の順（Issue #41）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommandId {
    /// 表の先頭に移る。
    Top,
    /// 表の末尾に移る。
    Bottom,
    /// 行の番号を打って飛ぶ（2 段目で打つ・Issue #54）。
    GoTo,
    /// 見えている行と列に印を出して跳ぶ（行番号と列見出しの印・ADR 0044）。
    JumpByLabels,
    /// すべてのセルを選ぶ。
    SelectAll,
    /// 選択が掛かる行の全体を選ぶ（Issue #62）。
    SelectRows,
    /// 選択が掛かる列の全体を選ぶ。
    SelectColumns,
    /// 詳細ペインを開く / 閉じる。
    ToggleDetail,
    /// 読み取り専用にする / 外す（EDIT-13・GitHub Issue #238）。
    ToggleReadOnly,
    /// 文字を大きくする。
    ZoomIn,
    /// 文字を小さくする。
    ZoomOut,
    /// 文字の大きさを戻す。
    ZoomReset,
    /// カーソルの枠の動きを見せるかを切り替える（ADR 0045）。
    ToggleFocusMotion,
    /// 全画面を切り替える（F11・WIN-10）。
    ToggleFullscreen,
    /// 表の分割とペインの操作（ADR 0050）。
    Pane(nene_ledger_core::pane_command::PaneCommand),
    /// 配色を選ぶ（2 段目で試して選ぶ）。
    ChooseTheme,
    /// 表示言語を選ぶ（言語の段へ入る・ADR 0011）。
    ChooseLanguage,
    /// 判別の候補から選んで開き直す（2 段目に点数の順で並べ、試して選ぶ・Issue #3）。
    ChooseDialect,
    /// 文字コードを選んで開き直す（2 段目で試して選ぶ・Issue #52）。
    ChooseEncoding,
    /// 区切りを選んで開き直す。
    ChooseDelimiter,
    /// 引用符の扱いを選んで開き直す。
    ChooseQuoting,
    /// 閉じていない引用符の読み方を選んで開き直す（ADR 0018 の決定 3・OPEN-15・GitHub Issue #511）。
    ChooseUnclosedQuote,
    /// 見出しの行を選ぶ。
    ChooseHeader,
    /// 選んだ列を左へ移す（表示だけ・Issue #62）。
    MoveColumnsLeft,
    /// 選んだ列を右へ移す。
    MoveColumnsRight,
    /// 列の並びを元に戻す。
    ResetColumns,
    /// 列の幅を元に戻す（Issue #64）。
    ResetWidths,
    /// カーソルの列まで左に固定する（表示だけ・Issue #4）。
    FreezeColumns,
    /// 列の固定を外す。
    UnfreezeColumns,
    /// 選んだ範囲をコピーする。
    Copy,
    /// 選んだ範囲を切り取る（Ctrl+X・ADR 0029 の決定 5）。
    Cut,
    /// 探す（Ctrl+F・ADR 0030 の決定 1）。
    Find,
    /// 次を探す（F3）。
    FindNext,
    /// 前を探す（Shift+F3）。
    FindPrevious,
    /// 置き換える（Ctrl+H・ADR 0030 の決定 6）。
    Replace,
    /// 列の数が見出しと違う次の行へ（GitHub Issue #338）。
    NextRaggedRow,
    /// 閉じなかった引用符のある行へ飛ぶ（ADR 0018 の決定 2・GitHub Issue #519）。
    GoToUnclosedQuote,
    /// 列の数が見出しと違う前の行へ（GitHub Issue #340）。
    PreviousRaggedRow,
    /// ファイルを選んで新しい窓で開く（Ctrl+O・GitHub Issue #344）。
    OpenFile,
    /// 原本を同じ読み方のまま読み直す（F5・ADR 0039 の決定 2）。
    Reload,
    /// 書き換えを保存する（ADR 0026 の決定 6）。
    Save,
    /// 名前を付けて保存する。
    SaveAs,
    /// 文字コード・区切り・改行・引用符を変えて、別のファイルへ書き出す（ADR 0036）。
    ExportAs,
    /// 新しい表を新しい窓で作る（ADR 0028 の決定 1）。
    NewTable,
    /// 1 手元に戻す（UNDO-01）。
    Undo,
    /// 戻した 1 手をやり直す。
    Redo,
    /// カーソルの行（選んだ行）の上に空の行を足す（ADR 0027）。
    InsertRowsAbove,
    /// 選んだ行の下に空の行を足す。
    InsertRowsBelow,
    /// 表の末尾に空の行を足す。
    AppendRow,
    /// 選択がかかる行を、すぐ下に同じ値で足す（GitHub Issue #486）。
    DuplicateRows,
    /// 選んだ列を、すぐ右に同じ値で足す（GitHub Issue #488）。
    DuplicateColumns,
    /// カーソルの列の見出しを、その場で直し始める（EDIT-04・GitHub Issue #496）。
    RenameColumn,
    /// カーソルの列を、区切り・正規表現・固定幅で分けて右に足す（ADR 0037）。
    SplitColumn,
    /// 選んだ続いた列をつないで、右に 1 列を足す（ADR 0037）。
    JoinColumns,
    /// 式の結果を、カーソルの列のすぐ右の新しい列に書く（ADR 0046）。
    FormulaColumn,
    /// 式で作った列の名前と式を、テキストのファイルに書き出す（ADR 0046 の補足 3）。
    ExportFormulas,
    /// 式のファイルを読み、右の端に式の列を足す（ADR 0046 の補足 3）。
    ImportFormulas,
    /// 選んだ範囲にかかる行を消す。
    RemoveRows,
    /// カーソルの列（選んだ列）の左に空の列を足す（ADR 0027）。
    InsertColumnsLeft,
    /// 選んだ列の右に空の列を足す。
    InsertColumnsRight,
    /// 選んだ範囲にかかる列を消す。
    RemoveColumns,
    /// カーソルの行の、見出しより後ろの余計なセルを消す（GitHub Issue #413）。
    TrimExtraCells,
    /// キーの一覧を見る（2 段目・Issue #63）。
    ShowKeys,
    /// Vim 操作ガイド・練習。
    VimHelp,
    /// このアプリについて（版・著作権・ライセンス・2 段目・ADR 0032）。
    ShowAbout,
    /// 構造上の問題を種類ごとに一覧する（ADR 0038）。
    Problems,
    /// 保存・書き出しで問題になる文字の一覧。
    EncodingIssues,
    /// 元の1レコードを詳細ペインで直す。
    EditRecord,
    /// 画面の検査の結果を、正常な行と要確認の行の 2 つのファイルに書き出す（ADR 0053）。
    SplitCheckResult,
    /// 前の実行の記録と、今の表を同じ条件で数え直した結果を比べる（ADR 0054 の決定 7）。
    CompareRunRecord,
    /// 版付きの手順を選んで読み、確かめてから当てる（ADR 0052 の決定 9）。
    LoadRecipe,
    /// 今の手順を確かめてから新しいファイルに保存する（ADR 0052 の決定 9・AUTO-01）。
    SaveRecipe,
    /// 複数の列でまとめて集計する。欄に `:group by ` を入れる（ADR 0055 の決定 2）。
    GroupRows,
}

/// カーソルを `step` で動かす意図（選択は畳む）。
const fn moving(step: CursorStep) -> Intent {
    Intent::Move {
        step,
        mode: SelectionMode::Collapse,
    }
}

/// 「判別の候補から選ぶ…」の英語の検索語。
const DIALECT_KEYWORDS: &[&str] = &[
    "candidates",
    "dialect",
    "detect",
    "guess",
    "confidence",
    "reopen",
];

/// 「形式を変えて書き出す…」の英語の検索語（文字コード・区切り・改行・引用符の名前でも引ける）。
const EXPORT_KEYWORDS: &[&str] = &[
    "export", "convert", "utf8", "utf-8", "shiftjis", "sjis", "bom", "tsv", "crlf", "quote",
];

use crate::palette_heading::PaletteHeading::{Edit, File, MoveSelect as Moves};
use CommandId::{EditRecord, GroupRows, SplitCheckResult, TrimExtraCells};
/// 操作と、その名前の語（開閉で語が変わる「詳細ペイン」は `CommandId::word` が別に扱う）。
use nene_ledger_core::pane_command::PaneCommand;
const WORDS: [(CommandId, CommandWord); 80] = [
    (
        CommandId::OpenFile,
        CommandWord::File(FileCommandWord::OpenFile),
    ),
    (CommandId::Save, CommandWord::File(FileCommandWord::Save)),
    (
        CommandId::Reload,
        CommandWord::File(FileCommandWord::Reload),
    ),
    (
        CommandId::SaveAs,
        CommandWord::File(FileCommandWord::SaveAs),
    ),
    (
        CommandId::ExportAs,
        CommandWord::File(FileCommandWord::ExportAs),
    ),
    (
        CommandId::NewTable,
        CommandWord::File(FileCommandWord::NewTable),
    ),
    (CommandId::Find, CommandWord::Find(FindCommandWord::Find)),
    (
        CommandId::FindNext,
        CommandWord::Find(FindCommandWord::FindNext),
    ),
    (
        CommandId::FindPrevious,
        CommandWord::Find(FindCommandWord::FindPrevious),
    ),
    (
        CommandId::Replace,
        CommandWord::Find(FindCommandWord::Replace),
    ),
    (
        CommandId::NextRaggedRow,
        CommandWord::Find(FindCommandWord::NextRaggedRow),
    ),
    (
        CommandId::PreviousRaggedRow,
        CommandWord::Find(FindCommandWord::PreviousRaggedRow),
    ),
    (
        CommandId::EncodingIssues,
        CommandWord::Find(FindCommandWord::EncodingIssues),
    ),
    (
        CommandId::Problems,
        CommandWord::Find(FindCommandWord::Problems),
    ),
    (
        CommandId::GoToUnclosedQuote,
        CommandWord::Find(FindCommandWord::GoToUnclosedQuote),
    ),
    (CommandId::Undo, CommandWord::Edit(EditCommandWord::Undo)),
    (CommandId::Redo, CommandWord::Edit(EditCommandWord::Redo)),
    (CommandId::Copy, CommandWord::Edit(EditCommandWord::Copy)),
    (CommandId::Cut, CommandWord::Edit(EditCommandWord::Cut)),
    (
        CommandId::ToggleReadOnly,
        CommandWord::Edit(EditCommandWord::ToggleReadOnly),
    ),
    (
        CommandId::InsertRowsAbove,
        CommandWord::RowsColumns(RowsColumnsCommandWord::InsertRowsAbove),
    ),
    (
        CommandId::InsertRowsBelow,
        CommandWord::RowsColumns(RowsColumnsCommandWord::InsertRowsBelow),
    ),
    (
        CommandId::AppendRow,
        CommandWord::RowsColumns(RowsColumnsCommandWord::AppendRow),
    ),
    (
        CommandId::DuplicateRows,
        CommandWord::RowsColumns(RowsColumnsCommandWord::DuplicateRows),
    ),
    (
        CommandId::DuplicateColumns,
        CommandWord::RowsColumns(RowsColumnsCommandWord::DuplicateColumns),
    ),
    (
        CommandId::RenameColumn,
        CommandWord::RowsColumns(RowsColumnsCommandWord::RenameColumn),
    ),
    (
        CommandId::SplitColumn,
        CommandWord::RowsColumns(RowsColumnsCommandWord::SplitColumn),
    ),
    (
        CommandId::JoinColumns,
        CommandWord::RowsColumns(RowsColumnsCommandWord::JoinColumns),
    ),
    (
        CommandId::FormulaColumn,
        CommandWord::RowsColumns(RowsColumnsCommandWord::FormulaColumn),
    ),
    (
        CommandId::ExportFormulas,
        CommandWord::RowsColumns(RowsColumnsCommandWord::ExportFormulas),
    ),
    (
        CommandId::ImportFormulas,
        CommandWord::RowsColumns(RowsColumnsCommandWord::ImportFormulas),
    ),
    (
        CommandId::RemoveRows,
        CommandWord::RowsColumns(RowsColumnsCommandWord::RemoveRows),
    ),
    (
        CommandId::InsertColumnsLeft,
        CommandWord::RowsColumns(RowsColumnsCommandWord::InsertColumnsLeft),
    ),
    (
        CommandId::InsertColumnsRight,
        CommandWord::RowsColumns(RowsColumnsCommandWord::InsertColumnsRight),
    ),
    (
        CommandId::RemoveColumns,
        CommandWord::RowsColumns(RowsColumnsCommandWord::RemoveColumns),
    ),
    (
        CommandId::EditRecord,
        CommandWord::RowsColumns(RowsColumnsCommandWord::EditRecord),
    ),
    (
        CommandId::TrimExtraCells,
        CommandWord::RowsColumns(RowsColumnsCommandWord::TrimExtraCells),
    ),
    (
        CommandId::SplitCheckResult,
        CommandWord::RowsColumns(RowsColumnsCommandWord::SplitCheckResult),
    ),
    (
        CommandId::CompareRunRecord,
        CommandWord::RowsColumns(RowsColumnsCommandWord::CompareRunRecord),
    ),
    (
        CommandId::LoadRecipe,
        CommandWord::RowsColumns(RowsColumnsCommandWord::LoadRecipe),
    ),
    (
        CommandId::SaveRecipe,
        CommandWord::RowsColumns(RowsColumnsCommandWord::SaveRecipe),
    ),
    (
        CommandId::GroupRows,
        CommandWord::RowsColumns(RowsColumnsCommandWord::GroupRows),
    ),
    (
        CommandId::MoveColumnsLeft,
        CommandWord::RowsColumns(RowsColumnsCommandWord::MoveColumnsLeft),
    ),
    (
        CommandId::MoveColumnsRight,
        CommandWord::RowsColumns(RowsColumnsCommandWord::MoveColumnsRight),
    ),
    (
        CommandId::ResetColumns,
        CommandWord::RowsColumns(RowsColumnsCommandWord::ResetColumns),
    ),
    (
        CommandId::ResetWidths,
        CommandWord::RowsColumns(RowsColumnsCommandWord::ResetWidths),
    ),
    (
        CommandId::FreezeColumns,
        CommandWord::RowsColumns(RowsColumnsCommandWord::FreezeColumns),
    ),
    (
        CommandId::UnfreezeColumns,
        CommandWord::RowsColumns(RowsColumnsCommandWord::UnfreezeColumns),
    ),
    (
        CommandId::Top,
        CommandWord::MoveSelect(MoveCommandWord::Top),
    ),
    (
        CommandId::Bottom,
        CommandWord::MoveSelect(MoveCommandWord::Bottom),
    ),
    (
        CommandId::GoTo,
        CommandWord::MoveSelect(MoveCommandWord::GoTo),
    ),
    (
        CommandId::JumpByLabels,
        CommandWord::MoveSelect(MoveCommandWord::JumpByLabels),
    ),
    (
        CommandId::SelectAll,
        CommandWord::MoveSelect(MoveCommandWord::SelectAll),
    ),
    (
        CommandId::SelectRows,
        CommandWord::MoveSelect(MoveCommandWord::SelectRows),
    ),
    (
        CommandId::SelectColumns,
        CommandWord::MoveSelect(MoveCommandWord::SelectColumns),
    ),
    (
        CommandId::ChooseDialect,
        CommandWord::Reading(ReadingCommandWord::ChooseDialect),
    ),
    (
        CommandId::ChooseEncoding,
        CommandWord::Reading(ReadingCommandWord::ChooseEncoding),
    ),
    (
        CommandId::ChooseDelimiter,
        CommandWord::Reading(ReadingCommandWord::ChooseDelimiter),
    ),
    (
        CommandId::ChooseQuoting,
        CommandWord::Reading(ReadingCommandWord::ChooseQuoting),
    ),
    (
        CommandId::ChooseUnclosedQuote,
        CommandWord::Reading(ReadingCommandWord::ChooseUnclosedQuote),
    ),
    (
        CommandId::ChooseHeader,
        CommandWord::Reading(ReadingCommandWord::ChooseHeader),
    ),
    (
        CommandId::ZoomIn,
        CommandWord::View(ViewCommandWord::ZoomIn),
    ),
    (
        CommandId::ZoomOut,
        CommandWord::View(ViewCommandWord::ZoomOut),
    ),
    (
        CommandId::ZoomReset,
        CommandWord::View(ViewCommandWord::ZoomReset),
    ),
    (
        CommandId::ToggleFullscreen,
        CommandWord::View(ViewCommandWord::ToggleFullscreen),
    ),
    (
        CommandId::Pane(PaneCommand::SideBySide),
        CommandWord::View(ViewCommandWord::Pane(PaneCommand::SideBySide)),
    ),
    (
        CommandId::Pane(PaneCommand::Stacked),
        CommandWord::View(ViewCommandWord::Pane(PaneCommand::Stacked)),
    ),
    (
        CommandId::Pane(PaneCommand::OpenOther),
        CommandWord::View(ViewCommandWord::Pane(PaneCommand::OpenOther)),
    ),
    (
        CommandId::Pane(PaneCommand::Switch),
        CommandWord::View(ViewCommandWord::Pane(PaneCommand::Switch)),
    ),
    (
        CommandId::Pane(PaneCommand::ToggleSync),
        CommandWord::View(ViewCommandWord::Pane(PaneCommand::ToggleSync)),
    ),
    (
        CommandId::Pane(PaneCommand::Close),
        CommandWord::View(ViewCommandWord::Pane(PaneCommand::Close)),
    ),
    (
        CommandId::Pane(PaneCommand::Enlarge),
        CommandWord::View(ViewCommandWord::Pane(PaneCommand::Enlarge)),
    ),
    (
        CommandId::Pane(PaneCommand::Shrink),
        CommandWord::View(ViewCommandWord::Pane(PaneCommand::Shrink)),
    ),
    (
        CommandId::Pane(PaneCommand::Equalize),
        CommandWord::View(ViewCommandWord::Pane(PaneCommand::Equalize)),
    ),
    (
        CommandId::ToggleFocusMotion,
        CommandWord::View(ViewCommandWord::ToggleFocusMotion),
    ),
    (
        CommandId::ChooseTheme,
        CommandWord::View(ViewCommandWord::ChooseTheme),
    ),
    (
        CommandId::ChooseLanguage,
        CommandWord::View(ViewCommandWord::ChooseLanguage),
    ),
    (
        CommandId::VimHelp,
        CommandWord::Help(HelpCommandWord::VimHelp),
    ),
    (
        CommandId::ShowKeys,
        CommandWord::Help(HelpCommandWord::ShowKeys),
    ),
    (
        CommandId::ShowAbout,
        CommandWord::Help(HelpCommandWord::ShowAbout),
    ),
];

/// 検索語の並び。
type Words = &'static [&'static str];

/// 行を足す 3 つの操作の日本語の別名。
const INSERT_ROWS: Words = &["行の挿入", "追加"];

impl CommandId {
    /// 飛ぶ操作（表の先頭と末尾・行へ飛ぶ・印を出して飛ぶ）の、読み・英語の検索語・日本語の別名・キー。
    fn jump(self) -> (&'static str, Words, Words, Option<&'static str>) {
        if self == Self::Top {
            (
                "ひょうのせんとうにうつる",
                &["top", "first", "start", "home"],
                &["移動", "ジャンプ"],
                Some(self.edge_key()),
            )
        } else if self == Self::Bottom {
            (
                "ひょうのまつびにうつる",
                &["bottom", "last", "end"],
                &["移動", "ジャンプ"],
                Some(self.edge_key()),
            )
        } else if self == Self::JumpByLabels {
            (
                "しるしをだしてとぶ",
                &["easymotion", "easy motion", "label", "hint", "jump"],
                &["イージーモーション", "ラベル", "ジャンプ", "ヒント"],
                None,
            )
        } else {
            (
                "ぎょうへとぶ",
                &["go to", "goto", "jump", "row", "line"],
                &["移動", "ジャンプ"],
                Some("Ctrl+G"),
            )
        }
    }

    /// 列の段を開く操作（分割・結合・式で列を作る）の、読み・英語の検索語・日本語の別名。
    fn stage(self) -> (&'static str, Words, Words) {
        if self == Self::SplitColumn {
            (
                "れつをぶんかつする",
                &["split column", "text to columns", "divide"],
                &["区切り位置", "分ける", "姓名を分ける"],
            )
        } else if self == Self::JoinColumns {
            (
                "れつをけつごうする",
                &["join columns", "merge columns", "concatenate"],
                &["つなぐ", "連結", "まとめる"],
            )
        } else {
            (
                "しきでれつをつくる",
                &["formula", "calculate", "computed column", "calc"],
                &["計算", "数式", "計算列", "掛け算", "税込"],
            )
        }
    }

    /// ファイルを選ばせる操作（式を書き出す・式を読み込む・ADR 0046 の補足 3、前の実行の記録と比べる・ADR 0054 の決定 7）の、
    /// 読み・英語の検索語・日本語の別名。
    fn sheet(self) -> (&'static str, Words, Words) {
        if self == Self::CompareRunRecord {
            (
                "まえのじっこうのきろくとくらべる",
                &[
                    "compare",
                    "run record",
                    "previous run",
                    "diff",
                    "reproduce",
                    "audit",
                ],
                &["比較", "前回と比べる", "再現", "差分", "監査"],
            )
        } else if self == Self::ExportFormulas {
            (
                "しきをかきだす",
                &["export formulas", "save formulas", "formula file"],
                &["式の保存", "式のファイル", "数式を書き出す", "式を残す"],
            )
        } else {
            (
                "しきをよみこむ",
                &["import formulas", "load formulas", "apply formulas"],
                &["式の適用", "式のファイル", "数式を読み込む", "式を使い回す"],
            )
        }
    }

    /// 元の行を直す・余計なセルを消す・検査の結果を書き出す（行の中身を見て直すか分ける操作）の読み・英語の検索語・
    /// 日本語の言い換え。
    /// キーの案内はどれも無い。
    fn row_words(self) -> (&'static str, Words, Words, Option<&'static str>) {
        if self == Self::EditRecord {
            (
                "このぎょうをもとのもじのままなおす",
                &["raw", "record", "repair", "source row"],
                &["元の行", "引用符を直す", "区切りを直す"],
                None,
            )
        } else if self == Self::GroupRows {
            (
                "ふくすうのれつでまとめてしゅうけいする",
                &["group by", "pivot", "subtotal", "aggregate", "summary"],
                &["グループ集計", "小計", "ピボット", "クロス集計"],
                None,
            )
        } else if self == Self::TrimExtraCells {
            (
                "このぎょうのみだしよりうしろのせるをけす",
                &["trim", "extra cell", "ragged", "broken row"],
                &["余計なセル", "壊れた行", "列の数", "はみ出し"],
                None,
            )
        } else {
            (
                "けんさのけっかを2つのふぁいるにかきだす",
                &[
                    "split",
                    "validation",
                    "check",
                    "ok rows",
                    "needs review",
                    "export",
                ],
                &["正常な行", "要確認", "分ける", "振り分け", "エクスポート"],
                None,
            )
        }
    }

    /// 行の中身を見て直すか分ける操作の意図。検査の結果の書き出しは、件数を数えて確認を見せる段を開くので `None`。
    fn row_intent(self) -> Option<Intent> {
        if self == Self::EditRecord {
            Some(Intent::Root(RootCommand::EditRecord))
        } else if self == Self::TrimExtraCells {
            Some(Intent::TrimExtraCells)
        } else {
            None
        }
    }

    /// 手順の操作（読んで当てる・保存する・ADR 0052）の、読み・英語の検索語・日本語の別名。
    fn recipe(self) -> (&'static str, Words, Words) {
        if self == Self::SaveRecipe {
            (
                "いまのてじゅんをほぞんする",
                &["save recipe", "save procedure", "record steps", "recipe"],
                &["レシピ", "手順の保存", "定例"],
            )
        } else {
            (
                "てじゅんをよみこんであてる",
                &[
                    "load recipe",
                    "apply recipe",
                    "procedure",
                    "monthly",
                    "recipe",
                ],
                &["レシピ", "毎月", "繰り返し", "定例"],
            )
        }
    }

    /// 選ぶ操作（すべてのセル・行全体・列全体）のキーと意図。
    fn select(self) -> (&'static str, Intent) {
        if self == Self::SelectAll {
            ("Ctrl+A", Intent::SelectAll)
        } else if self == Self::SelectRows {
            ("Shift+Space", Intent::SelectRows)
        } else {
            ("Ctrl+Space", Intent::SelectColumns)
        }
    }

    /// 式のファイルの操作の意図（合成ルートがファイルを選ばせて読み書きする）。
    fn sheet_intent(self) -> Intent {
        Intent::Root(if self == Self::ExportFormulas {
            RootCommand::ExportFormulas
        } else {
            RootCommand::ImportFormulas
        })
    }

    /// ファイルの操作（開く・保存・読み直す・名前を付けて保存・新しい表）のキー。
    fn file_key(self) -> &'static str {
        const KEYS: [(CommandId, &str); 5] = [
            (CommandId::OpenFile, "Ctrl+O"),
            (CommandId::Save, "Ctrl+S"),
            (CommandId::Reload, "F5"),
            (CommandId::SaveAs, "Ctrl+Shift+S"),
            (CommandId::NewTable, "Ctrl+N"),
        ];
        KEYS.into_iter()
            .find_map(|(command, key)| (command == self).then_some(key))
            .unwrap_or("")
    }

    /// 元に戻す・やり直すの意図。
    fn history_intent(self) -> Intent {
        if self == Self::Undo {
            Intent::Undo
        } else {
            Intent::Redo
        }
    }

    /// 次・前を探す操作の、キーと意図。
    fn find_again(self) -> (&'static str, Intent) {
        let forward = self == Self::FindNext;
        let key = if forward { "F3" } else { "Shift+F3" };
        (key, Intent::FindAgain { forward })
    }

    /// 飛ぶ操作の意図（行へ飛ぶ・印を出して飛ぶ）。
    fn jump_intent(self) -> Intent {
        if self == Self::JumpByLabels {
            crate::vim_key::jump_by_labels()
        } else {
            Intent::OpenGoTo
        }
    }

    fn history_key(self) -> &'static str {
        if self == Self::Undo {
            "Ctrl+Z"
        } else {
            "Ctrl+Y / Ctrl+Shift+Z"
        }
    }

    fn pane_aliases(action: PaneCommand) -> &'static [&'static str] {
        // 「比較」は 2 つの表を並べて見比べる入口（GitHub Issue #1442）。
        match action {
            PaneCommand::Switch
            | PaneCommand::Enlarge
            | PaneCommand::Shrink
            | PaneCommand::Equalize => &["画面分割"],
            PaneCommand::OpenOther => &["画面分割", "比較"],
            PaneCommand::Close => &["画面分割", "分割解除"],
            PaneCommand::SideBySide => &["ペイン", "画面分割", "比較"],
            PaneCommand::Stacked | PaneCommand::ToggleSync => &["ペイン", "画面分割"],
        }
    }

    fn pane_reading(action: PaneCommand) -> &'static str {
        match action {
            PaneCommand::SideBySide => "さゆうにぶんかつする",
            PaneCommand::Stacked => "じょうげにぶんかつする",
            PaneCommand::OpenOther => "べつのふぁいるをとなりのぺいんでひらく",
            PaneCommand::Switch => "となりのぺいんにうつる",
            PaneCommand::ToggleSync => "すくろーるのどうきをきりかえる",
            PaneCommand::Close => "このぺいんをとじる",
            PaneCommand::Enlarge => "このぺいんをおおきくする",
            PaneCommand::Shrink => "このぺいんをちいさくする",
            PaneCommand::Equalize => "ぺいんのおおきさをそろえる",
        }
    }

    /// 切り替えの操作の意図（全画面・詳細ペインの開閉・カーソルの枠の動き）。
    fn toggle_intent(self) -> Intent {
        if self == Self::ToggleFullscreen {
            Intent::Root(RootCommand::ToggleFullscreen)
        } else if self == Self::ToggleFocusMotion {
            Intent::Root(RootCommand::ToggleFocusMotion)
        } else {
            Intent::Detail(DetailKey::Toggle)
        }
    }

    fn move_column_key(self) -> &'static str {
        if self == Self::MoveColumnsLeft {
            "Ctrl+Shift+PageUp"
        } else {
            "Ctrl+Shift+PageDown"
        }
    }

    fn duplicate_intent(self) -> Intent {
        Intent::Root(if self == Self::DuplicateRows {
            RootCommand::DuplicateRows
        } else {
            RootCommand::DuplicateColumns
        })
    }

    fn edge_intent(self) -> Intent {
        moving(if self == Self::Top {
            CursorStep::Top
        } else {
            CursorStep::Bottom
        })
    }

    fn toggle_key(self) -> &'static str {
        if self == Self::ToggleFullscreen {
            "F11"
        } else {
            "Ctrl+Shift+U"
        }
    }

    fn edge_key(self) -> &'static str {
        if self == Self::Top {
            "Ctrl+Home"
        } else {
            "Ctrl+End"
        }
    }

    fn help_aliases(self) -> &'static [&'static str] {
        if self == Self::VimHelp {
            &["ヘルプ", "チュートリアル", "マニュアル", "使い方", "ビム"]
        } else if self == Self::ShowKeys {
            &["ショートカット", "キーボード", "ヘルプ"]
        } else {
            &["バージョン", "ライセンス", "版"]
        }
    }

    fn help_keywords(self) -> &'static [&'static str] {
        if self == Self::VimHelp {
            &["vim", "tutorial", "guide", "manual", "practice", "help"]
        } else if self == Self::ShowKeys {
            &["keys", "shortcuts", "keyboard", "help"]
        } else {
            &["about", "version", "license", "kono", "apuri"]
        }
    }

    fn help_reading(self) -> &'static str {
        if self == Self::VimHelp {
            "びむそうさがいどれんしゅう"
        } else if self == Self::ShowKeys {
            "きーのいちらんをみる"
        } else {
            "このあぷりについて"
        }
    }

    fn look_reading(self) -> &'static str {
        if self == Self::ChooseLanguage {
            "ひょうじげんごをえらぶ"
        } else {
            "はいしょくをえらぶ"
        }
    }

    fn look_keywords(self) -> &'static [&'static str] {
        if self == Self::ChooseLanguage {
            &["language", "lang", "locale", "idioma"]
        } else {
            &["theme", "color", "colour", "scheme"]
        }
    }

    fn look_aliases(self) -> &'static [&'static str] {
        if self == Self::ChooseLanguage {
            &["ランゲージ", "英語", "日本語", "语言", "語言", "언어"]
        } else {
            &["テーマ", "カラー", "ダーク", "ライト"]
        }
    }

    /// 文字の大きさごとの読み・検索語・別名。
    fn zoom_words(
        self,
    ) -> (
        &'static str,
        &'static [&'static str],
        &'static [&'static str],
    ) {
        match self.zoom_step() {
            ZoomStep::In => (
                "もじをおおきくする",
                &["zoom in", "bigger", "larger", "font"],
                &["拡大", "ズーム"],
            ),
            ZoomStep::Out => (
                "もじをちいさくする",
                &["zoom out", "smaller", "font"],
                &["縮小", "ズーム"],
            ),
            ZoomStep::Reset => (
                "もじのおおきさをもどす",
                &["zoom reset", "actual size", "font"],
                &["ズーム", "等倍"],
            ),
        }
    }

    /// 文字の大きさの操作の向き。
    fn zoom_step(self) -> ZoomStep {
        if self == Self::ZoomIn {
            ZoomStep::In
        } else if self == Self::ZoomOut {
            ZoomStep::Out
        } else {
            ZoomStep::Reset
        }
    }

    fn problem_reading(self) -> &'static str {
        if self == Self::EncodingIssues {
            "もじこーどのもんだいいちらん"
        } else {
            "もんだいのいちらん"
        }
    }

    fn problem_aliases(self) -> &'static [&'static str] {
        if self == Self::EncodingIssues {
            &["書けない", "往復", "円記号", "波ダッシュ"]
        } else {
            &["検査", "不正", "引用符", "列数", "文字化け"]
        }
    }

    /// すべての操作（何も打たないときの順）。
    pub const ALL: [Self; 81] = [
        Self::Top,
        Self::Bottom,
        Self::GoTo,
        Self::JumpByLabels,
        Self::SelectAll,
        Self::SelectRows,
        Self::SelectColumns,
        Self::ToggleDetail,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::ZoomReset,
        Self::ToggleFocusMotion,
        Self::ToggleFullscreen,
        Self::Pane(PaneCommand::SideBySide),
        Self::Pane(PaneCommand::Stacked),
        Self::Pane(PaneCommand::OpenOther),
        Self::Pane(PaneCommand::Switch),
        Self::Pane(PaneCommand::ToggleSync),
        Self::Pane(PaneCommand::Close),
        Self::Pane(PaneCommand::Enlarge),
        Self::Pane(PaneCommand::Shrink),
        Self::Pane(PaneCommand::Equalize),
        Self::ChooseTheme,
        Self::ChooseLanguage,
        Self::ChooseDialect,
        Self::ChooseEncoding,
        Self::ChooseDelimiter,
        Self::ChooseQuoting,
        Self::ChooseUnclosedQuote,
        Self::ChooseHeader,
        Self::MoveColumnsLeft,
        Self::MoveColumnsRight,
        Self::ResetColumns,
        Self::ResetWidths,
        Self::FreezeColumns,
        Self::UnfreezeColumns,
        Self::Copy,
        Self::Cut,
        Self::Find,
        Self::FindNext,
        Self::FindPrevious,
        Self::Replace,
        Self::Problems,
        Self::EncodingIssues,
        Self::EditRecord,
        Self::NextRaggedRow,
        Self::PreviousRaggedRow,
        Self::GoToUnclosedQuote,
        Self::OpenFile,
        Self::Reload,
        Self::Save,
        Self::SaveAs,
        Self::ExportAs,
        Self::NewTable,
        Self::Undo,
        Self::Redo,
        Self::InsertRowsAbove,
        Self::InsertRowsBelow,
        Self::AppendRow,
        Self::DuplicateRows,
        Self::DuplicateColumns,
        Self::RenameColumn,
        Self::SplitColumn,
        Self::JoinColumns,
        Self::FormulaColumn,
        Self::ExportFormulas,
        Self::ImportFormulas,
        Self::RemoveRows,
        Self::InsertColumnsLeft,
        Self::InsertColumnsRight,
        Self::RemoveColumns,
        Self::TrimExtraCells,
        Self::SplitCheckResult,
        Self::CompareRunRecord,
        Self::LoadRecipe,
        Self::SaveRecipe,
        Self::GroupRows,
        Self::ToggleReadOnly,
        Self::VimHelp,
        Self::ShowKeys,
        Self::ShowAbout,
    ];

    /// 何も打っていない一覧の上に、最近使った操作の次に出す、よく使う操作（固定・GitHub Issue #420）。
    pub const FREQUENT: [Self; 7] = [
        Self::OpenFile,
        Self::Save,
        Self::SaveAs,
        Self::Find,
        Self::Replace,
        Self::Undo,
        Self::ChooseEncoding,
    ];

    /// 何も打っていない一覧での分類（GitHub Issue #420）。
    #[must_use]
    pub const fn section(self) -> PaletteHeading {
        use CommandId::{Bottom, GoTo, JumpByLabels, SelectAll, SelectColumns, SelectRows, Top};
        use CommandId::{ExportAs, NewTable, OpenFile, Reload, Save, SaveAs};
        match self {
            OpenFile | Reload | Save | SaveAs | ExportAs | NewTable => File,
            Self::Find
            | Self::FindNext
            | Self::FindPrevious
            | Self::Replace
            | Self::NextRaggedRow
            | Self::PreviousRaggedRow
            | Self::EncodingIssues
            | Self::Problems
            | Self::GoToUnclosedQuote => PaletteHeading::Find,
            Self::Undo | Self::Redo | Self::Copy | Self::Cut | Self::ToggleReadOnly => Edit,
            Self::InsertRowsAbove
            | Self::InsertRowsBelow
            | Self::AppendRow
            | Self::DuplicateRows
            | Self::DuplicateColumns
            | Self::RenameColumn
            | Self::SplitColumn
            | Self::JoinColumns
            | Self::FormulaColumn
            | Self::ExportFormulas
            | Self::ImportFormulas
            | Self::RemoveRows
            | Self::InsertColumnsLeft
            | Self::InsertColumnsRight
            | Self::RemoveColumns
            | Self::EditRecord
            | Self::TrimExtraCells
            | Self::SplitCheckResult
            | Self::CompareRunRecord
            | Self::LoadRecipe
            | Self::SaveRecipe
            | Self::GroupRows
            | Self::MoveColumnsLeft
            | Self::MoveColumnsRight
            | Self::ResetColumns
            | Self::ResetWidths
            | Self::FreezeColumns
            | Self::UnfreezeColumns => PaletteHeading::RowsColumns,
            GoTo | JumpByLabels | Top | Bottom | SelectAll | SelectRows | SelectColumns => Moves,
            Self::ChooseEncoding
            | Self::ChooseDelimiter
            | Self::ChooseQuoting
            | Self::ChooseUnclosedQuote
            | Self::ChooseHeader
            | Self::ChooseDialect => PaletteHeading::Reading,
            Self::ToggleDetail
            | Self::ZoomIn
            | Self::ZoomOut
            | Self::ZoomReset
            | Self::ToggleFocusMotion
            | Self::ToggleFullscreen
            | Self::Pane(_)
            | Self::ChooseTheme
            | Self::ChooseLanguage => PaletteHeading::View,
            Self::VimHelp | Self::ShowKeys | Self::ShowAbout => PaletteHeading::Help,
        }
    }

    /// 表示名の語（「対象を＋動詞」の言い切り。次に選ぶものがあれば「…」）。開閉は今の状態で語が変わる。
    #[must_use]
    pub fn word(self, detail: DetailPane) -> CommandWord {
        if self == Self::ToggleDetail {
            return CommandWord::View(match detail {
                DetailPane::Open => ViewCommandWord::CloseDetail,
                DetailPane::Closed => ViewCommandWord::OpenDetail,
            });
        }
        // 表に無い操作は無い（試験 `every_command_has_exactly_one_word` が固定する）。
        WORDS.iter().find(|(command, _)| *command == self).map_or(
            CommandWord::Help(HelpCommandWord::ShowAbout),
            |(_, word)| *word,
        )
    }

    /// 言語 `language` での表示名（文言の表から・ADR 0011）。
    #[must_use]
    pub fn name_in(self, detail: DetailPane, language: Language) -> &'static str {
        wording::text(language, Word::Command(self.word(detail)))
    }

    /// 日本語の表示名（検索で、日本語の名前に当てるため）。
    #[must_use]
    pub fn name(self, detail: DetailPane) -> &'static str {
        self.name_in(detail, Language::Japanese)
    }

    /// 名前の読み（ひらがな）。ローマ字はここから機械で作る。開閉はどちらの語でも当たるよう両方を持つ。
    #[must_use]
    pub fn reading(self) -> &'static str {
        match self {
            Self::Top | Self::Bottom | Self::GoTo | Self::JumpByLabels => self.jump().0,
            Self::SelectAll => "すべてのせるをえらぶ",
            Self::SelectRows => "ぎょうぜんたいをえらぶ",
            Self::SelectColumns => "れつぜんたいをえらぶ",
            Self::ToggleDetail => "しょうさいぺいんをひらくとじる",
            Self::ToggleReadOnly => "よみとりせんようをきりかえる",
            Self::ZoomIn | Self::ZoomOut | Self::ZoomReset => self.zoom_words().0,
            Self::ToggleFullscreen => "ぜんがめんをきりかえる",
            Self::Pane(action) => Self::pane_reading(action),
            Self::ToggleFocusMotion => "かーそるのわくのうごきをきりかえる",
            Self::ChooseTheme | Self::ChooseLanguage => self.look_reading(),
            Self::ChooseDialect => "はんべつのこうほからえらんでひらきなおす",
            Self::ChooseEncoding => "もじこーどをえらんでひらきなおす",
            Self::ChooseDelimiter => "くぎりをえらんでひらきなおす",
            Self::ChooseQuoting => "いんようふのあつかいをえらんでひらきなおす",
            Self::ChooseUnclosedQuote => "とじないいんようふのよみかたをえらんでひらきなおす",
            Self::ChooseHeader => "みだしのぎょうをえらぶ",
            Self::MoveColumnsLeft => "えらんだれつをひだりへうつす",
            Self::MoveColumnsRight => "えらんだれつをみぎへうつす",
            Self::ResetColumns => "れつのならびをもとにもどす",
            Self::ResetWidths => "れつのはばをもとにもどす",
            Self::FreezeColumns => "かーそるのれつまでひだりにこていする",
            Self::UnfreezeColumns => "れつのこていをはずす",
            Self::Copy => "えらんだはんいをこぴーする",
            Self::Cut => "えらんだはんいをきりとる",
            Self::Find => "さがす",
            Self::FindNext => "つぎをさがす",
            Self::FindPrevious => "まえをさがす",
            Self::NextRaggedRow => "れつのかずがみだしとちがうつぎのぎょうへ",
            Self::PreviousRaggedRow => "れつのかずがみだしとちがうまえのぎょうへ",
            Self::GoToUnclosedQuote => "とじていないいんようふのぎょうへとぶ",
            Self::Replace => "おきかえる",
            Self::OpenFile => "ふぁいるをひらく",
            Self::Save => "かえたところをほぞんする",
            Self::Reload => "ふぁいるをよみなおす",
            Self::SaveAs => "なまえをつけてほぞんする",
            Self::ExportAs => "けいしきをかえてかきだす",
            Self::NewTable => "あたらしいひょうをつくる",
            Self::Undo => "もとにもどす",
            Self::Redo => "やりなおす",
            Self::InsertRowsAbove => "うえにぎょうをたす",
            Self::InsertRowsBelow => "したにぎょうをたす",
            Self::AppendRow => "まつびにぎょうをたす",
            Self::DuplicateRows => "ぎょうをふくせいする",
            Self::DuplicateColumns => "れつをふくせいする",
            Self::RenameColumn => "れつのなまえをかえる",
            Self::SplitColumn | Self::JoinColumns | Self::FormulaColumn => self.stage().0,
            Self::ExportFormulas | Self::ImportFormulas | Self::CompareRunRecord => self.sheet().0,
            Self::LoadRecipe | Self::SaveRecipe => self.recipe().0,
            Self::RemoveRows => "ぎょうをけす",
            Self::InsertColumnsLeft => "ひだりにれつをたす",
            Self::InsertColumnsRight => "みぎにれつをたす",
            Self::RemoveColumns => "れつをけす",
            Self::EditRecord | Self::TrimExtraCells | Self::SplitCheckResult | Self::GroupRows => {
                self.row_words().0
            }
            Self::VimHelp | Self::ShowKeys | Self::ShowAbout => self.help_reading(),
            Self::Problems | Self::EncodingIssues => self.problem_reading(),
        }
    }

    /// 英語の検索語（どの表示言語でも効く）。
    #[must_use]
    pub fn keywords(self) -> &'static [&'static str] {
        match self {
            Self::Top | Self::Bottom | Self::GoTo | Self::JumpByLabels => self.jump().1,
            Self::SelectAll => &["select all", "all"],
            Self::SelectRows => &["select row", "whole row", "entire row"],
            Self::SelectColumns => &["select column", "whole column", "entire column"],
            Self::ToggleDetail => &["detail", "pane", "inspector", "toggle"],
            Self::ToggleReadOnly => &["read only", "readonly", "lock", "protect", "view only"],
            Self::ZoomIn | Self::ZoomOut | Self::ZoomReset => self.zoom_words().1,
            Self::ToggleFullscreen => &["fullscreen", "full screen", "f11"],
            Self::Pane(_) => &["pane", "split"],
            Self::ToggleFocusMotion => &["focus", "cursor", "animation", "motion", "smooth"],
            Self::ChooseTheme | Self::ChooseLanguage => self.look_keywords(),
            Self::ChooseDialect => DIALECT_KEYWORDS,
            Self::ChooseEncoding => &["encoding", "charset", "reopen", "utf", "sjis"],
            Self::ChooseDelimiter => &["delimiter", "separator", "reopen", "tab", "comma"],
            Self::ChooseQuoting => &["quote", "quoting", "escape", "reopen"],
            Self::ChooseUnclosedQuote | Self::GoToUnclosedQuote => &["unclosed", "literal"],
            Self::ChooseHeader => &["header", "heading", "first row"],
            Self::MoveColumnsLeft => &["move column left", "column order"],
            Self::MoveColumnsRight => &["move column right", "column order"],
            Self::ResetColumns => &["reset columns", "column order", "original order"],
            Self::ResetWidths => &["reset widths", "column width", "autofit"],
            Self::FreezeColumns => &["freeze", "pin", "lock columns", "fixed column"],
            Self::UnfreezeColumns => &["unfreeze", "unpin", "unlock columns"],
            Self::Copy => &["copy", "clipboard"],
            Self::Cut => &["cut", "move", "clipboard"],
            Self::Find => &["find", "search", "kensaku"],
            Self::FindNext => &["find", "next", "search"],
            Self::FindPrevious => &["find", "previous", "back", "search"],
            Self::NextRaggedRow => &["ragged", "broken", "columns", "malformed", "next"],
            Self::PreviousRaggedRow => &["ragged", "broken", "columns", "malformed", "previous"],
            Self::Replace => &["replace", "find", "okikae", "chikan"],
            Self::OpenFile => &["open", "file", "load"],
            Self::Save => &["save", "write"],
            Self::Reload => &["reload", "refresh", "revert", "reread"],
            Self::SaveAs => &["saveas", "save as"],
            Self::ExportAs => EXPORT_KEYWORDS,
            Self::NewTable => &["new", "create", "blank"],
            Self::Undo => &["undo"],
            Self::Redo => &["redo"],
            Self::InsertRowsAbove => &["insert row above", "add row", "new row"],
            Self::InsertRowsBelow => &["insert row below", "add row", "new row"],
            Self::AppendRow => &["append row", "add row at end", "new row"],
            Self::DuplicateRows => &["duplicate row", "clone row", "repeat row"],
            Self::DuplicateColumns => &["duplicate column", "clone column", "repeat column"],
            Self::RenameColumn => &["rename column", "rename header", "column title"],
            Self::SplitColumn | Self::JoinColumns | Self::FormulaColumn => self.stage().1,
            Self::ExportFormulas | Self::ImportFormulas | Self::CompareRunRecord => self.sheet().1,
            Self::LoadRecipe | Self::SaveRecipe => self.recipe().1,
            Self::RemoveRows => &["delete row", "remove row"],
            Self::InsertColumnsLeft => &["insert column left", "add column", "new column"],
            Self::InsertColumnsRight => &["insert column right", "add column", "new column"],
            Self::RemoveColumns => &["delete column", "remove column"],
            Self::EditRecord | Self::TrimExtraCells | Self::SplitCheckResult | Self::GroupRows => {
                self.row_words().1
            }
            Self::VimHelp | Self::ShowKeys | Self::ShowAbout => self.help_keywords(),
            Self::Problems => &["problems", "structure", "errors", "check"],
            Self::EncodingIssues => &["encoding", "unrepresentable", "roundtrip"],
        }
    }

    /// 日本語の言い換え（名前に無い語で引く・IME で打った漢字とかなで当てる・GitHub Issue #303）。名前と読みは別に照らす
    /// ので、ここには名前に無い語だけを置く。
    #[must_use]
    pub fn japanese_aliases(self) -> &'static [&'static str] {
        match self {
            Self::Top | Self::Bottom | Self::GoTo | Self::JumpByLabels => self.jump().2,
            Self::SelectAll | Self::SelectRows | Self::SelectColumns => &["選択"],
            Self::ToggleDetail => &["インスペクタ", "プロパティ"],
            Self::ToggleReadOnly => &["ロック", "保護", "閲覧"],
            Self::ZoomIn | Self::ZoomOut | Self::ZoomReset => self.zoom_words().2,
            Self::ToggleFullscreen => &["フルスクリーン"],
            Self::Pane(action) => Self::pane_aliases(action),
            Self::ToggleFocusMotion => &["アニメーション", "キャレット", "なめらか", "フォーカス"],
            Self::ChooseTheme | Self::ChooseLanguage => self.look_aliases(),
            Self::ChooseDialect => &["判定", "自動"],
            Self::ChooseEncoding => &["エンコード", "文字化け", "シフトJIS", "ユニコード"],
            Self::ChooseDelimiter => &["区切り文字", "カンマ", "タブ", "セパレータ"],
            Self::ChooseQuoting => &["ダブルクォート", "クォート", "エスケープ"],
            Self::ChooseUnclosedQuote => &["壊れた行", "引用符が閉じない"],
            Self::ChooseHeader => &["ヘッダー", "列名"],
            // 「並べ替え」は行の並べ替え（ソート・まだ無い）と取り違えるので言い換えにしない（GitHub Issue #426）。
            Self::MoveColumnsLeft | Self::MoveColumnsRight | Self::ResetColumns => &["列の移動"],
            Self::ResetWidths => &["列幅", "自動調整"],
            Self::FreezeColumns | Self::UnfreezeColumns => &["ウィンドウ枠", "ピン留め"],
            Self::Copy => &["複写"],
            Self::Cut => &["カット"],
            Self::Find | Self::FindNext | Self::FindPrevious => &["検索", "サーチ"],
            Self::NextRaggedRow | Self::PreviousRaggedRow => {
                &["壊れた行", "ずれ", "列数", "列の数が見出しと違う"]
            }
            Self::GoToUnclosedQuote => &["壊れた行へ", "閉じ忘れ", "引用符が閉じない行"],
            Self::Replace => &["置換", "検索", "書き換え"],
            Self::OpenFile => &["読み込み", "オープン"],
            Self::Save => &["上書き保存", "書き出し"],
            Self::Reload => &["再読み込み", "リロード", "更新", "外で変わった"],
            Self::SaveAs => &["別名", "名前をつけて"],
            Self::ExportAs => &[
                "エクスポート",
                "書き出し",
                "変換",
                "文字コード",
                "改行",
                "引用符",
                "全項目",
                "囲む",
            ],
            Self::NewTable => &["新規", "作成"],
            Self::Undo => &["取り消し", "アンドゥ"],
            Self::Redo => &["リドゥ"],
            Self::InsertRowsAbove | Self::InsertRowsBelow | Self::AppendRow => INSERT_ROWS,
            Self::DuplicateRows => &["行の複製", "同じ行", "写す"],
            Self::DuplicateColumns => &["列の複製", "同じ列", "写す"],
            Self::RenameColumn => &["列名の変更", "見出しの名前", "項目名", "リネーム"],
            Self::SplitColumn | Self::JoinColumns | Self::FormulaColumn => self.stage().2,
            Self::ExportFormulas | Self::ImportFormulas | Self::CompareRunRecord => self.sheet().2,
            Self::LoadRecipe | Self::SaveRecipe => self.recipe().2,
            Self::RemoveRows => &["行の削除", "削除"],
            Self::InsertColumnsLeft | Self::InsertColumnsRight => &["列の挿入", "追加"],
            Self::RemoveColumns => &["列の削除", "削除"],
            Self::EditRecord | Self::TrimExtraCells | Self::SplitCheckResult | Self::GroupRows => {
                self.row_words().2
            }
            Self::VimHelp | Self::ShowKeys | Self::ShowAbout => self.help_aliases(),
            Self::Problems | Self::EncodingIssues => self.problem_aliases(),
        }
    }

    /// キーの案内（半角・キーの名前は訳さない・`+` が続くと読み違えるので `Plus` と書く）。
    #[must_use]
    pub fn keys(self) -> Option<&'static str> {
        match self {
            Self::Top | Self::Bottom => Some(self.edge_key()),
            Self::GoTo | Self::JumpByLabels => self.jump().3,
            Self::SelectAll | Self::SelectRows | Self::SelectColumns => Some(self.select().0),
            Self::InsertRowsBelow => Some("Ctrl+Shift+Insert"),
            Self::ToggleFullscreen | Self::ToggleDetail => Some(self.toggle_key()),
            Self::ZoomReset => Some("Ctrl+0"),
            Self::MoveColumnsLeft | Self::MoveColumnsRight => Some(self.move_column_key()),
            // 文字の大きさのキーは Ctrl+ホイール（キーの一覧の WheelZoom）と Ctrl+0（ADR 0020 の施主の判断）。
            Self::Pane(_)
            | Self::ToggleReadOnly
            | Self::ExportAs
            | Self::ZoomIn
            | Self::ZoomOut
            | Self::ChooseTheme
            | Self::ChooseLanguage
            | Self::ChooseDialect
            | Self::ChooseEncoding
            | Self::ChooseDelimiter
            | Self::ChooseQuoting
            | Self::ChooseUnclosedQuote
            | Self::ChooseHeader
            | Self::ResetColumns
            | Self::ResetWidths
            | Self::FreezeColumns
            | Self::UnfreezeColumns
            | Self::ToggleFocusMotion
            | Self::VimHelp
            | Self::ShowKeys
            | Self::EncodingIssues
            | Self::Problems
            | Self::ShowAbout
            | Self::AppendRow
            | Self::DuplicateRows
            | Self::DuplicateColumns
            | Self::RenameColumn
            | Self::SplitColumn
            | Self::JoinColumns
            | Self::FormulaColumn
            | Self::ExportFormulas
            | Self::ImportFormulas
            | Self::InsertColumnsRight
            | Self::CompareRunRecord
            | Self::LoadRecipe
            | Self::SaveRecipe
            | Self::GoToUnclosedQuote => None,
            EditRecord | TrimExtraCells | SplitCheckResult | GroupRows => self.row_words().3,
            // Ctrl++ と Ctrl+- は、列全体を選んでいれば列に、そうでなければ行に効く（ADR 0027 の決定 2）。
            Self::InsertRowsAbove | Self::InsertColumnsLeft => Some("Ctrl+Plus"),
            Self::RemoveRows | Self::RemoveColumns => Some("Ctrl+Minus"),
            Self::Copy => Some("Ctrl+C"),
            Self::Cut => Some("Ctrl+X"),
            Self::Find => Some("Ctrl+F"),
            Self::NextRaggedRow => Some("F8"),
            Self::PreviousRaggedRow => Some("Shift+F8"),
            Self::FindNext | Self::FindPrevious => Some(self.find_again().0),
            Self::Replace => Some("Ctrl+H"),
            Self::OpenFile | Self::Save | Self::Reload | Self::SaveAs | Self::NewTable => {
                Some(self.file_key())
            }
            Self::Undo | Self::Redo => Some(self.history_key()),
        }
    }

    /// 列の分割と結合と、式で列を作る段の仕事（その 3 つの操作だけ・ADR 0037・ADR 0046）。分割は文字どおりの区切りから始める。
    #[must_use]
    pub fn column_task(self) -> Option<ColumnTask> {
        if self == Self::SplitColumn {
            Some(ColumnTask::Split(SplitKind::Literal))
        } else if self == Self::JoinColumns {
            Some(ColumnTask::Join)
        } else if self == Self::FormulaColumn {
            Some(ColumnTask::Formula(
                crate::formula_place::FormulaPlace::Right,
            ))
        } else {
            None
        }
    }

    /// 2 段目で選ぶ読み方の面（読み方を選ぶ操作だけ）。
    #[must_use]
    pub fn reading_aspect(self) -> Option<ReadingAspect> {
        const CHOICES: [(CommandId, ReadingAspect); 5] = [
            (CommandId::ChooseEncoding, ReadingAspect::Encoding),
            (CommandId::ChooseDelimiter, ReadingAspect::Delimiter),
            (CommandId::ChooseQuoting, ReadingAspect::Quoting),
            (CommandId::ChooseUnclosedQuote, ReadingAspect::UnclosedQuote),
            (CommandId::ChooseHeader, ReadingAspect::Header),
        ];
        CHOICES
            .into_iter()
            .find_map(|(command, aspect)| (command == self).then_some(aspect))
    }

    fn ragged_intent(self) -> Intent {
        ragged(self == Self::NextRaggedRow)
    }

    /// 実行する意図。配色と読み方を選ぶ操作は 2 段目を開くので `None`。
    #[must_use]
    pub fn intent(self) -> Option<Intent> {
        use CommandId::{ToggleDetail, ToggleFocusMotion, ToggleFullscreen};
        match self {
            Self::Top | Self::Bottom => Some(self.edge_intent()),
            Self::GoTo | Self::JumpByLabels => Some(self.jump_intent()),
            Self::SelectAll | Self::SelectRows | Self::SelectColumns => Some(self.select().1),
            ToggleFullscreen | ToggleDetail | ToggleFocusMotion => Some(self.toggle_intent()),
            Self::ToggleReadOnly => Some(Intent::ToggleReadOnly),
            Self::ZoomIn | Self::ZoomOut | Self::ZoomReset => Some(Intent::Zoom(self.zoom_step())),
            Self::Problems
            | Self::EncodingIssues
            | Self::ChooseTheme
            | Self::ChooseLanguage
            | Self::ChooseDialect
            | Self::ChooseEncoding
            | Self::ChooseDelimiter
            | Self::ChooseQuoting
            | Self::ChooseUnclosedQuote
            | Self::ChooseHeader
            | Self::VimHelp
            | Self::ShowKeys
            | Self::SplitColumn
            | Self::JoinColumns
            | Self::FormulaColumn
            | Self::ExportAs
            | Self::CompareRunRecord
            | Self::LoadRecipe
            | Self::SaveRecipe
            | Self::ShowAbout => None,
            Self::MoveColumnsLeft => Some(Intent::MoveColumns(ColumnShift::Left)),
            Self::MoveColumnsRight => Some(Intent::MoveColumns(ColumnShift::Right)),
            Self::ResetColumns => Some(Intent::ResetColumns),
            Self::ResetWidths => Some(Intent::ResetWidths),
            Self::FreezeColumns => Some(Intent::FreezeColumns),
            Self::UnfreezeColumns => Some(Intent::UnfreezeColumns),
            Self::Copy => Some(Intent::Copy),
            Self::Cut => Some(Intent::Cut),
            Self::Find => Some(Intent::OpenFind { replace: false }),
            Self::FindNext | Self::FindPrevious => Some(self.find_again().1),
            Self::Replace => Some(Intent::OpenFind { replace: true }),
            Self::GoToUnclosedQuote => Some(Intent::Root(RootCommand::GoToUnclosedQuote)),
            Self::NextRaggedRow | Self::PreviousRaggedRow => Some(self.ragged_intent()),
            Self::OpenFile => Some(Intent::Root(RootCommand::OpenFile)),
            Self::Save => Some(Intent::Save),
            Self::Reload => Some(Intent::Root(RootCommand::Reload)),
            Self::SaveAs => Some(Intent::SaveAs),
            Self::NewTable => Some(Intent::Root(RootCommand::NewTable)),
            Self::Undo | Self::Redo => Some(self.history_intent()),
            Self::InsertRowsAbove => Some(Intent::InsertRows(RowPlace::Above)),
            Self::InsertRowsBelow => Some(Intent::InsertRows(RowPlace::Below)),
            Self::AppendRow => Some(Intent::InsertRows(RowPlace::End)),
            Self::DuplicateRows | Self::DuplicateColumns => Some(self.duplicate_intent()),
            Self::ExportFormulas | Self::ImportFormulas => Some(self.sheet_intent()),
            Self::RenameColumn => Some(Intent::Edit(EditTarget::Header)),
            Self::RemoveRows => Some(Intent::RemoveRows),
            Self::InsertColumnsLeft => Some(Intent::InsertColumns(ColumnPlace::Left)),
            Self::InsertColumnsRight => Some(Intent::InsertColumns(ColumnPlace::Right)),
            Self::RemoveColumns => Some(Intent::RemoveColumns),
            EditRecord | TrimExtraCells | SplitCheckResult | GroupRows => self.row_intent(),
            Self::Pane(action) => Some(Intent::Root(RootCommand::Pane(action))),
        }
    }
}

/// 指定方向の構造の問題へ進む。
const fn ragged(forward: bool) -> Intent {
    Intent::Root(RootCommand::FindRagged { forward })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_a_name_a_reading_keywords_and_an_action() {
        for command in CommandId::ALL {
            assert!(!command.name(DetailPane::Open).is_empty());
            assert!(!command.reading().is_empty());
            assert!(!command.keywords().is_empty());
            // 2 段目を開く操作（「…」）は意図もキーの案内も持たない（キーの無い操作もある）。
            let opens_a_list = command == CommandId::ChooseTheme
                || command == CommandId::ChooseLanguage
                || command == CommandId::ChooseDialect
                || command == CommandId::VimHelp
                || command == CommandId::ShowKeys
                || command == CommandId::ShowAbout
                || command == CommandId::EncodingIssues
                || command == CommandId::Problems
                || command == CommandId::ExportAs
                || command == CommandId::SplitCheckResult
                || command == CommandId::CompareRunRecord
                || command == CommandId::LoadRecipe
                || command == CommandId::SaveRecipe
                || command == CommandId::GroupRows
                || command.column_task().is_some()
                || command.reading_aspect().is_some();
            assert_eq!(command.intent().is_none(), opens_a_list);
            assert!(!opens_a_list || command.keys().is_none());
            // 「…」は次に選ぶか打つものがある操作。行へ飛ぶは入力欄を開く意図を持つ。
            // 行へ飛ぶは入力欄を、ファイルを開く・式を書き出す・式を読み込むはファイルを選ぶ画面を開く。
            let picks_a_file = command == CommandId::OpenFile
                || command == CommandId::Pane(PaneCommand::OpenOther)
                || command == CommandId::ExportFormulas
                || command == CommandId::ImportFormulas;
            let asks_more = opens_a_list || command == CommandId::GoTo || picks_a_file;
            assert_eq!(command.name(DetailPane::Open).ends_with('…'), asks_more);
        }
    }

    #[test]
    fn the_toggle_is_named_by_what_it_will_do() {
        assert_eq!(
            CommandId::ToggleDetail.name(DetailPane::Open),
            "詳細ペインを閉じる"
        );
        assert_eq!(
            CommandId::ToggleDetail.name(DetailPane::Closed),
            "詳細ペインを開く"
        );
        assert_eq!(
            CommandId::Top.intent(),
            Some(Intent::Move {
                step: CursorStep::Top,
                mode: SelectionMode::Collapse
            })
        );
        assert_eq!(
            CommandId::ZoomReset.intent(),
            Some(Intent::Zoom(ZoomStep::Reset))
        );
        assert_eq!(CommandId::Copy.keys(), Some("Ctrl+C"));
    }

    /// どの操作も、名前の語の表に 1 度だけ載っている（GitHub Issue #786）。
    #[test]
    fn every_command_has_exactly_one_word() {
        for command in CommandId::ALL {
            let listed = WORDS.iter().filter(|(one, _)| *one == command).count();
            let wanted = usize::from(command != CommandId::ToggleDetail);
            assert_eq!(listed, wanted, "{command:?}");
        }
        // 同じ語を 2 つの操作に使っていない。
        for (command, word) in WORDS {
            let same = WORDS.iter().filter(|(_, other)| *other == word).count();
            assert_eq!(same, 1_usize, "{command:?}");
        }
    }

    /// 文言の表へ移す前の日本語の名前（開閉で変わる「詳細ペイン」を除く 59 個）。
    const BEFORE: [(CommandId, &str); 74] = [
        (CommandId::OpenFile, "ファイルを開く…"),
        (CommandId::Save, "変えた所を保存する"),
        (CommandId::Reload, "ファイルを読み直す"),
        (CommandId::SaveAs, "名前を付けて保存する"),
        (CommandId::ExportAs, "形式を変えて書き出す…"),
        (CommandId::NewTable, "新しい表を作る"),
        (CommandId::Find, "探す（見えている値で）"),
        (CommandId::FindNext, "次を探す"),
        (CommandId::FindPrevious, "前を探す"),
        (CommandId::Replace, "置き換える（探して）"),
        (CommandId::NextRaggedRow, "次の問題の行へ"),
        (CommandId::PreviousRaggedRow, "前の問題の行へ"),
        (CommandId::EncodingIssues, "文字コードの問題の一覧…"),
        (CommandId::Problems, "問題の一覧…"),
        (CommandId::GoToUnclosedQuote, "閉じていない引用符の行へ飛ぶ"),
        (CommandId::Undo, "元に戻す"),
        (CommandId::Redo, "やり直す"),
        (CommandId::Copy, "選んだ範囲をコピーする"),
        (
            CommandId::Cut,
            "選んだ範囲を切り取る（貼るまで元は消さない）",
        ),
        (CommandId::ToggleReadOnly, "読み取り専用を切り替える"),
        (CommandId::InsertRowsAbove, "上に行を足す"),
        (CommandId::InsertRowsBelow, "下に行を足す"),
        (CommandId::AppendRow, "末尾に行を足す"),
        (
            CommandId::DuplicateRows,
            "行を複製する（すぐ下に同じ値の行を足す）",
        ),
        (
            CommandId::DuplicateColumns,
            "列を複製する（すぐ右に同じ値の列を足す）",
        ),
        (
            CommandId::RenameColumn,
            "列の名前を変える（見出しをその場で直す）",
        ),
        (CommandId::SplitColumn, "列を分割する…"),
        (CommandId::JoinColumns, "列を結合する…"),
        (CommandId::FormulaColumn, "式で列を作る…"),
        (CommandId::ExportFormulas, "式を書き出す…"),
        (CommandId::ImportFormulas, "式を読み込む…"),
        (CommandId::RemoveRows, "行を消す"),
        (CommandId::InsertColumnsLeft, "左に列を足す"),
        (CommandId::InsertColumnsRight, "右に列を足す"),
        (CommandId::RemoveColumns, "列を消す"),
        (CommandId::EditRecord, "この行を元の文字のまま直す"),
        (
            CommandId::TrimExtraCells,
            "この行の見出しより後ろのセルを消す",
        ),
        (CommandId::MoveColumnsLeft, "選んだ列を左へ移す"),
        (CommandId::MoveColumnsRight, "選んだ列を右へ移す"),
        (CommandId::ResetColumns, "列の並びを元に戻す"),
        (CommandId::ResetWidths, "列の幅を元に戻す"),
        (CommandId::FreezeColumns, "カーソルの列まで左に固定する"),
        (CommandId::UnfreezeColumns, "列の固定を外す"),
        (CommandId::Top, "表の先頭に移る"),
        (CommandId::Bottom, "表の末尾に移る"),
        (CommandId::GoTo, "行へ飛ぶ…"),
        (CommandId::JumpByLabels, "印を出して飛ぶ"),
        (CommandId::SelectAll, "すべてのセルを選ぶ"),
        (CommandId::SelectRows, "行全体を選ぶ"),
        (CommandId::SelectColumns, "列全体を選ぶ"),
        (CommandId::ChooseDialect, "判別の候補から選んで開き直す…"),
        (CommandId::ChooseEncoding, "文字コードを選んで開き直す…"),
        (CommandId::ChooseDelimiter, "区切りを選んで開き直す…"),
        (CommandId::ChooseQuoting, "引用符の扱いを選んで開き直す…"),
        (
            CommandId::ChooseUnclosedQuote,
            "閉じていない引用符の読み方を選んで開き直す…",
        ),
        (CommandId::ChooseHeader, "見出しの行を選ぶ…"),
        (CommandId::ZoomIn, "文字を大きくする"),
        (CommandId::ZoomOut, "文字を小さくする"),
        (CommandId::ZoomReset, "文字の大きさを戻す"),
        (
            CommandId::ToggleFocusMotion,
            "カーソルの枠の動きを切り替える",
        ),
        (CommandId::Pane(PaneCommand::SideBySide), "左右に分割する"),
        (CommandId::Pane(PaneCommand::Stacked), "上下に分割する"),
        (
            CommandId::Pane(PaneCommand::OpenOther),
            "別のファイルを隣のペインで開く…",
        ),
        (CommandId::Pane(PaneCommand::Switch), "隣のペインに移る"),
        (
            CommandId::Pane(PaneCommand::ToggleSync),
            "スクロールの同期を切り替える",
        ),
        (CommandId::Pane(PaneCommand::Close), "このペインを閉じる"),
        (
            CommandId::Pane(PaneCommand::Enlarge),
            "このペインを大きくする",
        ),
        (
            CommandId::Pane(PaneCommand::Shrink),
            "このペインを小さくする",
        ),
        (
            CommandId::Pane(PaneCommand::Equalize),
            "ペインの大きさをそろえる",
        ),
        (CommandId::ToggleFullscreen, "全画面を切り替える"),
        (CommandId::ChooseTheme, "配色を選ぶ…"),
        (CommandId::ChooseLanguage, "表示言語を選ぶ (Language)…"),
        (CommandId::ShowKeys, "キーの一覧を見る…"),
        (CommandId::ShowAbout, "このアプリについて…"),
    ];

    /// 文言の表へ移す前の日本語の名前と、1 字も変わっていない（GitHub Issue #786）。
    #[test]
    fn the_japanese_names_are_the_ones_before_the_table() {
        assert_eq!(BEFORE.len() + 7, CommandId::ALL.len());
        for (command, name) in BEFORE {
            assert_eq!(command.name(DetailPane::Open), name, "{command:?}");
        }
    }

    #[test]
    fn names_follow_the_language() {
        let name = |command: CommandId, language| command.name_in(DetailPane::Closed, language);
        assert_eq!(name(CommandId::Save, Language::English), "Save changes");
        assert_eq!(
            name(CommandId::ToggleDetail, Language::English),
            "Open detail pane"
        );
        assert_eq!(
            name(CommandId::RemoveRows, Language::TraditionalChinese),
            "刪除列"
        );
        assert_eq!(
            name(CommandId::RemoveRows, Language::SimplifiedChinese),
            "删除行"
        );
        assert_eq!(name(CommandId::Undo, Language::Korean), "실행 취소");
        assert_eq!(name(CommandId::Undo, Language::Spanish), "Deshacer");
    }
}
