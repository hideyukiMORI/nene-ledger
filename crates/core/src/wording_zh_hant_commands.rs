//! 文言の表: 繁體中文の操作の名前（ADR 0011 の決定 2）。

use crate::command_word::CommandWord;
use crate::edit_command_word::EditCommandWord;
use crate::file_command_word::FileCommandWord;
use crate::find_command_word::FindCommandWord;
use crate::help_command_word::HelpCommandWord;
use crate::move_command_word::MoveCommandWord;
use crate::reading_command_word::ReadingCommandWord;
use crate::rows_columns_command_word::RowsColumnsCommandWord;
use crate::view_command_word::ViewCommandWord;

/// 操作の語 `word` の繁體中文の名前。
pub(crate) const fn text(word: CommandWord) -> &'static str {
    match word {
        CommandWord::File(word) => file(word),
        CommandWord::Find(word) => find(word),
        CommandWord::Edit(word) => edit(word),
        CommandWord::RowsColumns(word) => rows_columns(word),
        CommandWord::MoveSelect(word) => moving(word),
        CommandWord::Reading(word) => reading(word),
        CommandWord::View(word) => view(word),
        CommandWord::Help(word) => help(word),
    }
}

/// 「ファイル」の区分の操作の名前。
const fn file(word: FileCommandWord) -> &'static str {
    match word {
        FileCommandWord::OpenFile => "開啟檔案…",
        FileCommandWord::Save => "儲存變更",
        FileCommandWord::Reload => "重新載入檔案",
        FileCommandWord::SaveAs => "另存新檔",
        FileCommandWord::ExportAs => "以其他格式匯出…",
        FileCommandWord::NewTable => "建立新表格",
    }
}

/// 「探す・置き換える」の区分の操作の名前。
const fn find(word: FindCommandWord) -> &'static str {
    match word {
        FindCommandWord::Find => "尋找（依顯示的值）",
        FindCommandWord::FindNext => "尋找下一個",
        FindCommandWord::FindPrevious => "尋找上一個",
        FindCommandWord::Replace => "尋找並取代",
        FindCommandWord::NextRaggedRow => "前往下一個有問題的列",
        FindCommandWord::PreviousRaggedRow => "前往上一個有問題的列",
        FindCommandWord::EncodingIssues => "編碼問題清單…",
        FindCommandWord::Problems => "問題清單…",
        FindCommandWord::GoToUnclosedQuote => "前往引號未閉合的列",
    }
}

/// 「編集」の区分の操作の名前。
const fn edit(word: EditCommandWord) -> &'static str {
    match word {
        EditCommandWord::Undo => "復原",
        EditCommandWord::Redo => "重做",
        EditCommandWord::Copy => "複製選取範圍",
        EditCommandWord::Cut => "剪下選取範圍（貼上前保留原內容）",
        EditCommandWord::ToggleReadOnly => "切換唯讀",
    }
}

/// 「行と列」の区分の操作の名前。
const fn rows_columns(word: RowsColumnsCommandWord) -> &'static str {
    match word {
        RowsColumnsCommandWord::InsertRowsAbove => "在上方插入列",
        RowsColumnsCommandWord::InsertRowsBelow => "在下方插入列",
        RowsColumnsCommandWord::AppendRow => "在結尾新增列",
        RowsColumnsCommandWord::DuplicateRows => "複製列（在下方新增相同的列）",
        RowsColumnsCommandWord::DuplicateColumns => "複製欄（在右側新增相同的欄）",
        RowsColumnsCommandWord::RenameColumn => "重新命名欄（直接編輯標題）",
        RowsColumnsCommandWord::SplitColumn => "分割欄…",
        RowsColumnsCommandWord::JoinColumns => "合併欄…",
        RowsColumnsCommandWord::FormulaColumn => "用公式新增欄…",
        RowsColumnsCommandWord::ExportFormulas => "匯出公式…",
        RowsColumnsCommandWord::ImportFormulas => "匯入公式…",
        RowsColumnsCommandWord::RemoveRows => "刪除列",
        RowsColumnsCommandWord::InsertColumnsLeft => "在左側插入欄",
        RowsColumnsCommandWord::InsertColumnsRight => "在右側插入欄",
        RowsColumnsCommandWord::RemoveColumns => "刪除欄",
        RowsColumnsCommandWord::EditRecord => "以原始文字編輯此列",
        RowsColumnsCommandWord::SplitCheckResult => "將檢查結果寫入兩個檔案…",
        RowsColumnsCommandWord::LoadRecipe => "讀取並套用步驟…",
        RowsColumnsCommandWord::SaveRecipe => "儲存目前步驟…",
        RowsColumnsCommandWord::GroupRows => "依多欄分組彙總…",
        RowsColumnsCommandWord::CompareRunRecord => "與之前的執行記錄比較…",
        RowsColumnsCommandWord::TrimExtraCells => "刪除此列超出標題的儲存格",
        RowsColumnsCommandWord::MoveColumnsLeft => "將選取的欄左移",
        RowsColumnsCommandWord::MoveColumnsRight => "將選取的欄右移",
        RowsColumnsCommandWord::ResetColumns => "還原欄的順序",
        RowsColumnsCommandWord::ResetWidths => "還原欄寬",
        RowsColumnsCommandWord::FreezeColumns => "凍結至游標所在的欄",
        RowsColumnsCommandWord::UnfreezeColumns => "取消凍結欄",
    }
}

/// 「移動と選択」の区分の操作の名前。
const fn moving(word: MoveCommandWord) -> &'static str {
    match word {
        MoveCommandWord::Top => "前往表格開頭",
        MoveCommandWord::Bottom => "前往表格結尾",
        MoveCommandWord::GoTo => "前往指定列…",
        MoveCommandWord::JumpByLabels => "依標籤跳轉",
        MoveCommandWord::SelectAll => "選取所有儲存格",
        MoveCommandWord::SelectRows => "選取整列",
        MoveCommandWord::SelectColumns => "選取整欄",
    }
}

/// 「読み方・文字コード」の区分の操作の名前。
const fn reading(word: ReadingCommandWord) -> &'static str {
    match word {
        ReadingCommandWord::ChooseDialect => "從偵測到的候選格式中選擇並重新開啟…",
        ReadingCommandWord::ChooseEncoding => "選擇編碼並重新開啟…",
        ReadingCommandWord::ChooseDelimiter => "選擇分隔符號並重新開啟…",
        ReadingCommandWord::ChooseQuoting => "選擇引號處理方式並重新開啟…",
        ReadingCommandWord::ChooseUnclosedQuote => "選擇未閉合引號的讀取方式並重新開啟…",
        ReadingCommandWord::ChooseHeader => "選擇標題列…",
    }
}

/// 「表示」の区分の操作の名前。
const fn view(word: ViewCommandWord) -> &'static str {
    match word {
        ViewCommandWord::CloseDetail => "關閉詳細資料窗格",
        ViewCommandWord::OpenDetail => "開啟詳細資料窗格",
        ViewCommandWord::ZoomIn => "放大文字",
        ViewCommandWord::ZoomOut => "縮小文字",
        ViewCommandWord::ZoomReset => "還原文字大小",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::SideBySide) => "左右分割",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Stacked) => "上下分割",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::OpenOther) => {
            "在另一個窗格開啟其他檔案…"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Switch) => "切換窗格",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::ToggleSync) => "切換同步捲動",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Close) => "關閉目前窗格",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Enlarge) => "放大此窗格",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Shrink) => "縮小此窗格",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Equalize) => "使窗格大小相同",
        ViewCommandWord::ToggleFullscreen => "切換全螢幕",
        ViewCommandWord::ToggleFocusMotion => "切換游標動畫",
        ViewCommandWord::ChooseTheme => "選擇配色…",
        ViewCommandWord::ChooseLanguage => "選擇顯示語言 (Language)…",
    }
}

/// 「ヘルプ」の区分の操作の名前。
const fn help(word: HelpCommandWord) -> &'static str {
    match word {
        HelpCommandWord::VimHelp => "Vim 操作指南與練習…",
        HelpCommandWord::ShowKeys => "檢視快速鍵清單…",
        HelpCommandWord::ShowAbout => "關於此應用程式…",
    }
}
