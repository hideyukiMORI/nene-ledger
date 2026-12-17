//! 文言の表: 英語の失敗の文と OS の画面の語（ADR 0011 の決定 2）。

use crate::desktop_word::DesktopWord;
use crate::failure_check_word::FailureCheckWord;
use crate::failure_save_word::FailureSaveWord;
use crate::failure_start_word::FailureStartWord;
use crate::failure_word::FailureWord;

/// 失敗の文の語 `word` の英語の型紙。
pub(crate) const fn text(word: FailureWord) -> &'static str {
    match word {
        FailureWord::Save(word) => save(word),
        FailureWord::Start(word) => start(word),
        FailureWord::Check(word) => check(word),
    }
}

/// 保存と書き出しができなかった理由の文（Windows はメッセージの窓・X11 は端末）。
const fn save(word: FailureSaveWord) -> &'static str {
    match word {
        FailureSaveWord::SourceUnreadable => {
            "Couldn't read the file. The file hasn't been changed (details: {0})"
        }
        FailureSaveWord::WriteFailed => "Couldn't write the output (details: {0})",
        FailureSaveWord::PlanFailed => {
            "Couldn't prepare the save. The file is unchanged (details: {0})"
        }
        FailureSaveWord::NoFileYet => {
            "The new table has no file yet. Press Ctrl+Shift+S to save it with a name"
        }
        FailureSaveWord::Unrepresentable => {
            "“{0}” can't be represented in the file's encoding, so the file couldn't be saved. The file is unchanged"
        }
        FailureSaveWord::ReplaceInterrupted => {
            "Saving was interrupted while the file was being swapped in. The new content is kept in {0}"
        }
        FailureSaveWord::ReplaceFailed => {
            "Couldn't swap in the new file. The file is unchanged (details: {0})"
        }
        FailureSaveWord::ChangedOutside => {
            "Another app changed the file after it was opened, so it wasn't overwritten"
        }
        FailureSaveWord::Blocked => {
            "Another app has the file open, so it wasn't saved. The file is unchanged"
        }
        FailureSaveWord::Cancelled => "Save canceled. The file is unchanged",
        FailureSaveWord::NoSpace => {
            "There isn't enough free space at the destination, so the file wasn't saved (needed {0} bytes · free {1} bytes). The file is unchanged"
        }
        FailureSaveWord::UnrepresentableCells => {
            "{0} cells contain characters that can't be represented in the chosen encoding, so nothing was exported (first: row {1}, column {2})"
        }
        FailureSaveWord::SameAsSource => {
            "The export destination is the current file, so nothing was exported"
        }
        FailureSaveWord::Other => "Couldn't save (details: {0})",
    }
}

/// 開く・窓を出すことができなかった理由の文と、開く前の問い（Windows はメッセージの窓・X11 は端末）。
const fn start(word: FailureStartWord) -> &'static str {
    match word {
        FailureStartWord::FileUnreadable => {
            "Couldn't open the file. The file hasn't been changed (details: {0})"
        }
        FailureStartWord::NoSuchTheme => {
            "There is no theme named “{0}” (choose one of the 125 built-in names)"
        }
        FailureStartWord::WindowFailed => {
            "Couldn't start (the window couldn't be opened). The file hasn't been changed (details: {0})"
        }
        FailureStartWord::IndexFailed => {
            "Couldn't start reading the file. The file hasn't been changed (details: {0})"
        }
        FailureStartWord::TickerFailed => {
            "Couldn't start (the internal timer couldn't be started). The file hasn't been changed (details: {0})"
        }
        FailureStartWord::WindowStopped => {
            "The app is closing because the window stopped responding (details: {0})"
        }
        FailureStartWord::LooksBinary => {
            "{0} doesn't look like a text file (it contains NUL bytes · it may be an Excel workbook or an image).\nOpen it as a table anyway? (The file won't be changed.)"
        }
        FailureStartWord::SettingsUnreadable => {
            "Couldn't read the settings, so the defaults are used (the settings file is left untouched · details: {0})"
        }
        FailureStartWord::NoSettingsPlace => {
            "There is no place to keep the settings, so changes made in this session won't be saved (details: {0})"
        }
        FailureStartWord::NewWindowFailed => "Couldn't open a window for the new table: {0}",
        FailureStartWord::ReopenAfterSaveAsFailed => {
            "Couldn't open the file after saving it with a new name: {0}"
        }
        FailureStartWord::ReopenAfterSaveFailed => "Couldn't reopen the file after saving: {0}",
        FailureStartWord::DroppedWindowFailed => {
            "Couldn't open a window for the dropped file: {0}: {1}"
        }
    }
}

/// 文字コードの問題の一覧の検査ができなかった理由の文（一覧の段に出す）。
const fn check(word: FailureCheckWord) -> &'static str {
    match word {
        FailureCheckWord::NumberExhausted => "Couldn't start the check. Please restart the app",
        FailureCheckWord::Cancelled => "Check canceled",
        FailureCheckWord::SourceChanged => {
            "The file was changed outside the app. Press F5 to reload it, then check again"
        }
        FailureCheckWord::NotStarted => "Couldn't start the check. Reopen the list (details: {0})",
        FailureCheckWord::Incomplete => "Couldn't finish the check. Reopen the list",
        FailureCheckWord::SourceUnreadableReopen => "Couldn't read the file. Reopen the list",
        FailureCheckWord::RowTooLong => {
            "Row {0} is too long to read, so the whole file couldn't be checked"
        }
        FailureCheckWord::SourceUnreadableReload => {
            "Couldn't read the file. Press F5 to reload it, then check again"
        }
        FailureCheckWord::ValuesFailed => "Couldn't check the values in the table. Reopen the list",
        FailureCheckWord::TableChanged => "The table changed during the check. Reopen the list",
        FailureCheckWord::RowUnreadable => {
            "Couldn't read the row. Press F5 to reload the file, then check again (details: {0})"
        }
    }
}

/// OS の画面（ファイルを選ぶ画面）に渡す語と、まだファイルの無い表の名前。
pub(crate) const fn desktop(word: DesktopWord) -> &'static str {
    match word {
        DesktopWord::ChecksSaveTitle => "Save checks to a new file",
        DesktopWord::ChecksOpenTitle => "Open checks",
        DesktopWord::FilterChecks => "Check files",
        DesktopWord::RunRecordOpenTitle => "Choose a run record to compare",
        DesktopWord::RecipeOpenTitle => "Choose a procedure to apply",
        DesktopWord::RecipeSaveTitle => "Save the procedure to a new file",
        DesktopWord::FilterRecipes => "Procedures",
        DesktopWord::FilterRunRecords => "Run records",
        DesktopWord::OpenTitle => "Open — NeNe Ledger",
        DesktopWord::SaveAsTitle => "Save As — NeNe Ledger",
        DesktopWord::ExportTitle => "Export To — NeNe Ledger",
        DesktopWord::FilterTables => "CSV, TSV, and text",
        DesktopWord::FilterTsvText => "TSV and text",
        DesktopWord::FilterAll => "All files",
        DesktopWord::Untitled => "Untitled",
        DesktopWord::ExportSuffix => "export",
        DesktopWord::FormulaExportTitle => "Export Formulas To — NeNe Ledger",
        DesktopWord::FormulaImportTitle => "Import Formulas — NeNe Ledger",
        DesktopWord::FilterFormulas => "Formula files",
    }
}
