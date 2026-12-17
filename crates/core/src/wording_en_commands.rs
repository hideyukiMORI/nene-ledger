//! 文言の表: Englishの操作の名前（ADR 0011 の決定 2）。

use crate::command_word::CommandWord;
use crate::edit_command_word::EditCommandWord;
use crate::file_command_word::FileCommandWord;
use crate::find_command_word::FindCommandWord;
use crate::help_command_word::HelpCommandWord;
use crate::move_command_word::MoveCommandWord;
use crate::reading_command_word::ReadingCommandWord;
use crate::rows_columns_command_word::RowsColumnsCommandWord;
use crate::view_command_word::ViewCommandWord;

/// 操作の語 `word` のEnglishの名前。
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
        FileCommandWord::OpenFile => "Open file…",
        FileCommandWord::Save => "Save changes",
        FileCommandWord::Reload => "Reload file",
        FileCommandWord::SaveAs => "Save as",
        FileCommandWord::ExportAs => "Export in another format…",
        FileCommandWord::NewTable => "New table",
    }
}

/// 「探す・置き換える」の区分の操作の名前。
const fn find(word: FindCommandWord) -> &'static str {
    match word {
        FindCommandWord::Find => "Find (in displayed values)",
        FindCommandWord::FindNext => "Find next",
        FindCommandWord::FindPrevious => "Find previous",
        FindCommandWord::Replace => "Find and replace",
        FindCommandWord::NextRaggedRow => "Go to next problem row",
        FindCommandWord::PreviousRaggedRow => "Go to previous problem row",
        FindCommandWord::EncodingIssues => "Encoding problems…",
        FindCommandWord::Problems => "Problems…",
        FindCommandWord::GoToUnclosedQuote => "Go to row with unclosed quote",
    }
}

/// 「編集」の区分の操作の名前。
const fn edit(word: EditCommandWord) -> &'static str {
    match word {
        EditCommandWord::Undo => "Undo",
        EditCommandWord::Redo => "Redo",
        EditCommandWord::Copy => "Copy selection",
        EditCommandWord::Cut => "Cut selection (kept until pasted)",
        EditCommandWord::ToggleReadOnly => "Toggle read-only",
    }
}

/// 「行と列」の区分の操作の名前。
const fn rows_columns(word: RowsColumnsCommandWord) -> &'static str {
    match word {
        RowsColumnsCommandWord::InsertRowsAbove => "Insert row above",
        RowsColumnsCommandWord::InsertRowsBelow => "Insert row below",
        RowsColumnsCommandWord::AppendRow => "Add row at end",
        RowsColumnsCommandWord::DuplicateRows => "Duplicate rows (adds copies just below)",
        RowsColumnsCommandWord::DuplicateColumns => {
            "Duplicate columns (adds copies just to the right)"
        }
        RowsColumnsCommandWord::RenameColumn => "Rename column (edit the header in place)",
        RowsColumnsCommandWord::SplitColumn => "Split column…",
        RowsColumnsCommandWord::JoinColumns => "Join columns…",
        RowsColumnsCommandWord::FormulaColumn => "New column from formula…",
        RowsColumnsCommandWord::ExportFormulas => "Export formulas…",
        RowsColumnsCommandWord::ImportFormulas => "Import formulas…",
        RowsColumnsCommandWord::RemoveRows => "Delete rows",
        RowsColumnsCommandWord::InsertColumnsLeft => "Insert column to the left",
        RowsColumnsCommandWord::InsertColumnsRight => "Insert column to the right",
        RowsColumnsCommandWord::RemoveColumns => "Delete columns",
        RowsColumnsCommandWord::EditRecord => "Edit this row as raw text",
        RowsColumnsCommandWord::SplitCheckResult => "Write check results to two files…",
        RowsColumnsCommandWord::LoadRecipe => "Load and apply a procedure…",
        RowsColumnsCommandWord::SaveRecipe => "Save the current procedure…",
        RowsColumnsCommandWord::GroupRows => "Group rows by columns and total…",
        RowsColumnsCommandWord::CompareRunRecord => "Compare with a previous run record…",
        RowsColumnsCommandWord::TrimExtraCells => {
            "Delete this row's extra cells (beyond the header)"
        }
        RowsColumnsCommandWord::MoveColumnsLeft => "Move selected columns left",
        RowsColumnsCommandWord::MoveColumnsRight => "Move selected columns right",
        RowsColumnsCommandWord::ResetColumns => "Reset column order",
        RowsColumnsCommandWord::ResetWidths => "Reset column widths",
        RowsColumnsCommandWord::FreezeColumns => "Freeze columns up to the cursor",
        RowsColumnsCommandWord::UnfreezeColumns => "Unfreeze columns",
    }
}

/// 「移動と選択」の区分の操作の名前。
const fn moving(word: MoveCommandWord) -> &'static str {
    match word {
        MoveCommandWord::Top => "Go to top of table",
        MoveCommandWord::Bottom => "Go to end of table",
        MoveCommandWord::GoTo => "Go to row…",
        MoveCommandWord::JumpByLabels => "Jump by labels",
        MoveCommandWord::SelectAll => "Select all cells",
        MoveCommandWord::SelectRows => "Select entire rows",
        MoveCommandWord::SelectColumns => "Select entire columns",
    }
}

/// 「読み方・文字コード」の区分の操作の名前。
const fn reading(word: ReadingCommandWord) -> &'static str {
    match word {
        ReadingCommandWord::ChooseDialect => "Reopen with a detected format…",
        ReadingCommandWord::ChooseEncoding => "Reopen with a different encoding…",
        ReadingCommandWord::ChooseDelimiter => "Reopen with a different delimiter…",
        ReadingCommandWord::ChooseQuoting => "Reopen with a different quoting rule…",
        ReadingCommandWord::ChooseUnclosedQuote => "Reopen with different unclosed-quote handling…",
        ReadingCommandWord::ChooseHeader => "Choose header rows…",
    }
}

/// 「表示」の区分の操作の名前。
const fn view(word: ViewCommandWord) -> &'static str {
    match word {
        ViewCommandWord::CloseDetail => "Close detail pane",
        ViewCommandWord::OpenDetail => "Open detail pane",
        ViewCommandWord::ZoomIn => "Make text larger",
        ViewCommandWord::ZoomOut => "Make text smaller",
        ViewCommandWord::ZoomReset => "Reset text size",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::SideBySide) => "Split side by side",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Stacked) => "Split top and bottom",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::OpenOther) => {
            "Open another file in the other pane…"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Switch) => "Switch panes",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::ToggleSync) => {
            "Toggle synchronized scrolling"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Close) => "Close this pane",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Enlarge) => "Enlarge this pane",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Shrink) => "Shrink this pane",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Equalize) => {
            "Make panes the same size"
        }
        ViewCommandWord::ToggleFullscreen => "Toggle full screen",
        ViewCommandWord::ToggleFocusMotion => "Toggle cursor animation",
        ViewCommandWord::ChooseTheme => "Choose color theme…",
        ViewCommandWord::ChooseLanguage => "Choose display language…",
    }
}

/// 「ヘルプ」の区分の操作の名前。
const fn help(word: HelpCommandWord) -> &'static str {
    match word {
        HelpCommandWord::VimHelp => "Vim guide and tutorial…",
        HelpCommandWord::ShowKeys => "Keyboard shortcuts…",
        HelpCommandWord::ShowAbout => "About NeNe Ledger…",
    }
}
