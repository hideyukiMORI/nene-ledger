//! 文言の表: Englishの知らせ（操作の結果・状態の行の右側）（ADR 0011 の決定 2）。

use crate::notice_columns_word::NoticeColumnsWord;
use crate::notice_copy_word::NoticeCopyWord;
use crate::notice_edit_word::NoticeEditWord;
use crate::notice_export_word::NoticeExportWord;
use crate::notice_find_word::NoticeFindWord;
use crate::notice_outside_word::NoticeOutsideWord;
use crate::notice_paste_word::NoticePasteWord;
use crate::notice_reading_word::NoticeReadingWord;
use crate::notice_replace_word::NoticeReplaceWord;
use crate::notice_rows_word::NoticeRowsWord;
use crate::notice_save_problem_word::NoticeSaveProblemWord;
use crate::notice_save_word::NoticeSaveWord;
use crate::notice_sheet_word::NoticeSheetWord;
use crate::notice_totals_word::NoticeTotalsWord;
use crate::notice_view_word::NoticeViewWord;
use crate::notice_word::NoticeWord;

/// 語 `word` のEnglishの型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => {
            "Couldn't save the settings (they apply to this session only)"
        }
        NoticeWord::Find(word) => find(word),
        NoticeWord::Replace(word) => replace(word),
        NoticeWord::Paste(word) => paste(word),
        NoticeWord::Copy(word) => copy(word),
        NoticeWord::View(word) => view(word),
        NoticeWord::Edit(word) => edit(word),
        NoticeWord::Save(word) => save(word),
        NoticeWord::SaveProblem(word) => save_problem(word),
        NoticeWord::Reading(word) => reading(word),
        NoticeWord::Rows(word) => rows(word),
        NoticeWord::Columns(word) => columns(word),
        NoticeWord::Outside(word) => outside(word),
        NoticeWord::Export(word) => export(word),
        NoticeWord::Totals(word) => totals(word),
        NoticeWord::Sheet(word) => sheet(word),
    }
}

/// 探した結果の知らせ。
const fn find(word: NoticeFindWord) -> &'static str {
    match word {
        NoticeFindWord::HeaderProblemAt => "There is a problem in header row {0} (F8 for the next)",
        NoticeFindWord::Wrapped => {
            "Reached the end of the table, continued from the other end, and found a match"
        }
        NoticeFindWord::NotFound => "Not found",
        NoticeFindWord::Stopped => "Search stopped",
        NoticeFindWord::Failed => "Couldn't read the file, so the search stopped",
        NoticeFindWord::NothingToRepeat => "No previous search to repeat (Ctrl+F to find)",
        NoticeFindWord::BrokenPattern => {
            "The regular expression isn't valid, so nothing was searched (Alt+R for literal text)"
        }
        NoticeFindWord::EditedStructure => {
            "There are unsaved changes. The check will run again after you save"
        }
        NoticeFindWord::NoRagged => "No matching rows found",
        NoticeFindWord::NoShape => {
            "The header's column count can't be determined, so column counts can't be compared"
        }
        NoticeFindWord::NoUnclosedQuote => {
            "No unclosed quotes found so far (this is final once the index is built)"
        }
    }
}

/// 置き換えた結果の知らせ。
const fn replace(word: NoticeReplaceWord) -> &'static str {
    match word {
        NoticeReplaceWord::Replaced => "Cells replaced: {0}{1} (Ctrl+Z to undo)",
        NoticeReplaceWord::NothingToReplace => "There were no cells to replace{0}",
        NoticeReplaceWord::TooMany => {
            "More than 1,000,000 cells would change, so nothing was replaced (narrow the range or the conditions)"
        }
        NoticeReplaceWord::Changed => {
            "The table changed while counting, so nothing was replaced (count again)"
        }
        NoticeReplaceWord::Stopped => "Replacing stopped",
        NoticeReplaceWord::Failed => "Couldn't read the file, so replacing stopped",
        NoticeReplaceWord::SkippedNote => {
            "; skipped rows cut off at 1 MiB, whose full values can't be seen: {0}"
        }
    }
}

/// 貼り付けと切り取りの知らせ。
const fn paste(word: NoticePasteWord) -> &'static str {
    match word {
        NoticePasteWord::Cut => {
            "Cut rows × columns: {0} × {1} (the original stays until you paste · Esc to cancel)"
        }
        NoticePasteWord::Unread => {
            "The rows at the paste position couldn't be read from the file, so nothing was pasted"
        }
        NoticePasteWord::CutManyRanges => "Multiple ranges can't be cut (select a single range)",
        NoticePasteWord::TooLarge => {
            "Too much to paste, so nothing was pasted (limit: 1,000,000 cells · 64 MiB)"
        }
        NoticePasteWord::AwaitIndex => {
            "This paste may extend past the end of the table. Try again once the rows have been counted (only the visible part is counted so far)"
        }
        NoticePasteWord::Pasted => "Pasted rows × columns: {0} × {1}",
        NoticePasteWord::Moved => "Moved rows × columns: {0} × {1}",
        NoticePasteWord::AddedColumns => "{0} (columns added: {1})",
        NoticePasteWord::AddedRows => "{0} (rows added: {1})",
        NoticePasteWord::AddedBoth => "{0} (rows added: {1} · columns added: {2})",
    }
}

/// コピーの知らせ。
const fn copy(word: NoticeCopyWord) -> &'static str {
    match word {
        NoticeCopyWord::Copied => "Copied rows × columns: {0} × {1}",
        NoticeCopyWord::CopiedCut => {
            "Copied rows × columns: {0} × {1} (rows with values cut off at 1 MiB: {2})"
        }
        NoticeCopyWord::TooLarge => "The selection is too large, so nothing was copied",
        NoticeCopyWord::LooksBinary => "This doesn't look like a text file (it contains NUL bytes)",
        NoticeCopyWord::RangesNotAligned => {
            "Multiple ranges can be copied only when their rows or columns line up"
        }
        NoticeCopyWord::AwaitsIndex => {
            "Try copying again once all rows have been counted (the index is still being built)"
        }
        NoticeCopyWord::Failed => "Couldn't copy to the clipboard",
        NoticeCopyWord::Nothing => "There are no rows to copy",
    }
}

/// 表示と窓の知らせ。
const fn view(word: NoticeViewWord) -> &'static str {
    match word {
        NoticeViewWord::Zoom => "Text size {0}%",
        NoticeViewWord::FocusMotionOn => "Cursor animation: on",
        NoticeViewWord::FocusMotionOff => "Cursor animation: off",
        NoticeViewWord::Theme => "Theme {0} ({1} / {2})",
        NoticeViewWord::FrozenOff => "Columns unfrozen",
        NoticeViewWord::Frozen => {
            "Columns frozen on the left: {0} (they stay when you scroll sideways)"
        }
        NoticeViewWord::NewWindowFailed => "Couldn't open a window for the new table",
        NoticeViewWord::DropInPane => "Drop a file here to open it in the other pane",
        NoticeViewWord::NoFileChooser => {
            "A file picker isn't available here. Drop a file onto the window, or pass its path when starting the app"
        }
    }
}

/// 編集と読み取り専用の知らせ。
const fn edit(word: NoticeEditWord) -> &'static str {
    match word {
        NoticeEditWord::Undone => "Undone (cells: {0})",
        NoticeEditWord::Redone => "Redone (cells: {0})",
        NoticeEditWord::NothingToUndo => "Nothing to undo",
        NoticeEditWord::NothingToRedo => "Nothing to redo",
        NoticeEditWord::CutRecord => {
            "Cells in a row cut off at 1 MiB can't be edited (the whole row can't be read, so saving couldn't restore it)"
        }
        NoticeEditWord::MissingCell => "This row has no cell in this column",
        NoticeEditWord::NoHeaderToRename => {
            "There is no header row, so column names can't be edited (set one with “Choose header rows…” in the palette)"
        }
        NoticeEditWord::TrimNoShape => {
            "The header's column count can't be determined, so extra cells can't be compared"
        }
        NoticeEditWord::TrimNone => "This row has no cells beyond the header",
        NoticeEditWord::Trimmed => {
            "Cells removed beyond the header: {0} (Ctrl+Z to undo · saving makes the row shorter)"
        }
        NoticeEditWord::ReadOnlyOn => "Read-only is on (the table can't be changed)",
        NoticeEditWord::ReadOnlyOff => "Read-only is off",
        NoticeEditWord::ReadOnlyRefused => {
            "Read-only. To edit, press Ctrl+Shift+P and choose “Toggle read-only”"
        }
        NoticeEditWord::OpenedLocked => {
            "Another app (such as Excel) has the file open, so it was opened read-only"
        }
        NoticeEditWord::OpenedDenied => {
            "You don't have permission to change this file, so it was opened read-only"
        }
    }
}

/// 保存の知らせ。
const fn save(word: NoticeSaveWord) -> &'static str {
    match word {
        NoticeSaveWord::NothingToSave => "No changes to save",
        NoticeSaveWord::StillSaving => "Still saving. You can edit again when it finishes",
        NoticeSaveWord::ReopenFailed => {
            "Saved, but the file couldn't be reopened, so the table is shown as it was before saving"
        }
        NoticeSaveWord::Saved => "Saved (cells: {0} · kept as {1})",
        NoticeSaveWord::SavedArranged => {
            "Saved (cells: {0} · row and column order too · kept as {1})"
        }
        NoticeSaveWord::SavedPlain => "Saved",
        NoticeSaveWord::Unrepresentable => {
            "“{1}” U+{2} at {0} can't be represented in {3}, so the file couldn't be saved (fix it, then Ctrl+S · your edits are kept)"
        }
        NoticeSaveWord::UnrepresentableMany => {
            "“{1}” U+{2} at {0} can't be represented in {3}, so the file couldn't be saved (cells with this character: {4} · fix them, then Ctrl+S · your edits are kept)"
        }
    }
}

/// 保存できなかった理由の知らせ。
const fn save_problem(word: NoticeSaveProblemWord) -> &'static str {
    match word {
        NoticeSaveProblemWord::ChangedOutside => {
            "Another app changed the file after it was opened, so it wasn't overwritten"
        }
        NoticeSaveProblemWord::Locked => "Another app has the file open, so it couldn't be saved",
        NoticeSaveProblemWord::Unrepresentable => {
            "“{0}” can't be represented in the file's encoding, so the file couldn't be saved"
        }
        NoticeSaveProblemWord::HardLinked => "The file has hard links, so it wasn't saved",
        NoticeSaveProblemWord::NoSpace => {
            "There isn't enough free space at the destination, so the file wasn't saved (needed {0} · free {1})"
        }
        NoticeSaveProblemWord::Interrupted => {
            "Replacing the file was interrupted. The new content is in .nene-ledger-*.tmp in the same folder"
        }
        NoticeSaveProblemWord::Unplannable => {
            "The edited rows couldn't be read, so the file couldn't be saved"
        }
        NoticeSaveProblemWord::Cancelled => "Save canceled. The file is unchanged",
        NoticeSaveProblemWord::Untitled => {
            "The new table has no file yet. Press Ctrl+Shift+S to save it with a name"
        }
        NoticeSaveProblemWord::Other => "Couldn't save",
        NoticeSaveProblemWord::Kept => "{0} (your edits are kept)",
        NoticeSaveProblemWord::KeptLocked => {
            "{0} (your edits are kept · close it, then Ctrl+S · Ctrl+Shift+S to save under another name)"
        }
        NoticeSaveProblemWord::Bytes => "{0} B",
    }
}

/// 読み方と判別の知らせ。
const fn reading(word: NoticeReadingWord) -> &'static str {
    match word {
        NoticeReadingWord::NeedsFile => {
            "You can't change how a new table is read (save it with a name first)"
        }
        NoticeReadingWord::NeedsSave => {
            "You can't change how the file is read while there are unsaved changes (press Ctrl+S to save first)"
        }
        NoticeReadingWord::MemoryChanged => {
            "The file has changed since last time, so the remembered reading wasn't used and the format was detected again"
        }
        NoticeReadingWord::MemoryUnavailable => {
            "The remembered readings couldn't be loaded, so the format was detected automatically (your settings are unchanged)"
        }
        NoticeReadingWord::MemoryUnsaved => {
            "Couldn't remember how this file is read (your change to the table was applied)"
        }
        NoticeReadingWord::BothUnsure => {
            "Not sure about the encoding or the format (opened as {0}) · Ctrl+Shift+P → “encoding” / “detect”"
        }
        NoticeReadingWord::EncodingUnsure => {
            "Not sure about the encoding (opened as {0}) · Ctrl+Shift+P → “encoding” to choose again"
        }
        NoticeReadingWord::QuotingUnsure => {
            "{0} is certain, but the quoting isn't (opened as {1} · {2} is also possible) · Ctrl+Shift+P → “detect” to choose again"
        }
        NoticeReadingWord::DialectUnsureRival => {
            "Not sure about the format (opened as {0} · {1} is also possible) · Ctrl+Shift+P → “detect” to choose again"
        }
        NoticeReadingWord::DialectUnsure => {
            "Not sure about the format (opened as {0}) · Ctrl+Shift+P → “detect” to choose again"
        }
        NoticeReadingWord::DialectName => "{0}, {1}",
    }
}

/// 行の足し消しの知らせ。
const fn rows(word: NoticeRowsWord) -> &'static str {
    match word {
        NoticeRowsWord::Inserted => "Rows added: {0}",
        NoticeRowsWord::Duplicated => "Rows duplicated: {0} (Ctrl+Z to undo)",
        NoticeRowsWord::Moved => "Rows moved: {0} (Ctrl+Z to undo)",
        NoticeRowsWord::Removed => "Rows deleted: {0} (Ctrl+Z to undo)",
        NoticeRowsWord::Undone => "Undone (rows: {0})",
        NoticeRowsWord::Redone => "Redone (rows: {0})",
        NoticeRowsWord::Unread => "The rows couldn't be read, so the operation was canceled",
        NoticeRowsWord::TooMany => "Too many rows for this operation (maximum: {0})",
        NoticeRowsWord::AwaitIndex => {
            "You can edit the end of the table once the row count is known (the index is still being built)"
        }
    }
}

/// 列の足し消しの知らせ。
const fn columns(word: NoticeColumnsWord) -> &'static str {
    match word {
        NoticeColumnsWord::FormulaRewritten => {
            "Rewrote the formula column ({0} rows · Ctrl+Z to undo)"
        }
        NoticeColumnsWord::FormulaReason => "{0}: {1}",
        NoticeColumnsWord::FormulaNameTaken => {
            "A column with that name already exists (choose another name)"
        }
        NoticeColumnsWord::FormulaText => "Formula: {0}",
        NoticeColumnsWord::FormulaWritten => "Added a formula column ({0} rows · Ctrl+Z to undo)",
        NoticeColumnsWord::FormulaBlank => "{0} blank results ({1})",
        NoticeColumnsWord::FormulaPercent => "{0} rows with % read as a rate",
        NoticeColumnsWord::UnreadableFormula => {
            "The formula cannot be read (see the note under the field)"
        }
        NoticeColumnsWord::Inserted => "Columns added: {0}",
        NoticeColumnsWord::Removed => "Columns deleted: {0} (Ctrl+Z to undo)",
        NoticeColumnsWord::Undone => "Undone (columns: {0})",
        NoticeColumnsWord::Redone => "Redone (columns: {0})",
        NoticeColumnsWord::Reordered => {
            "The reordered columns aren't next to each other, so columns can't be added or deleted (use “Reset column order” first)"
        }
        NoticeColumnsWord::KeepOne => "At least one column must remain",
        NoticeColumnsWord::Moved => "Columns moved: {0} (Ctrl+Z to undo)",
        NoticeColumnsWord::Duplicated => "Columns duplicated: {0} (Ctrl+Z to undo)",
        NoticeColumnsWord::FormulaAwaitIndex => "Formula columns are available after indexing",
        NoticeColumnsWord::FormulaView => {
            "Clear sorting and filters and unhide rows to use formulas"
        }
        NoticeColumnsWord::FormulaLimit => {
            "Formula limit: {1} rows. Table: {0} including headers and preamble"
        }
        NoticeColumnsWord::AwaitIndex => {
            "Columns can be duplicated, split, or joined once the row count is known (the index is still being built)"
        }
        NoticeColumnsWord::Split => {
            "Split the column; columns added to the right: {0} (the original column is kept · Ctrl+Z to undo)"
        }
        NoticeColumnsWord::Joined => {
            "Columns joined: {0}; one column was added to the right (the original columns are kept · Ctrl+Z to undo)"
        }
        NoticeColumnsWord::SplitNeedsOne => {
            "Only one column can be split at a time (select a single column)"
        }
        NoticeColumnsWord::JoinNeedsTwo => {
            "Select two or more adjacent columns to join (click a column header, then Shift+click the one next to it)"
        }
        NoticeColumnsWord::UnreadableSplit => {
            "Couldn't understand how to split (type the delimiter text · a regular expression must match where to split · write fixed widths like 3,5)"
        }
        NoticeColumnsWord::NothingSplits => {
            "That doesn't split the value in any row (no columns were added)"
        }
    }
}

/// 外からの変更と読み直しの知らせ。
const fn outside(word: NoticeOutsideWord) -> &'static str {
    match word {
        NoticeOutsideWord::Changed => "Another app changed the file · F5 to reload",
        NoticeOutsideWord::ChangedEdited => {
            "Another app changed the file · your edits are kept · F5 to discard them and reload"
        }
        NoticeOutsideWord::Missing => {
            "The file can't be found (it was deleted or moved) · put it back, then F5 to reload"
        }
        NoticeOutsideWord::MissingEdited => {
            "The file can't be found (it was deleted or moved) · your edits are kept"
        }
        NoticeOutsideWord::DiscardToReload => {
            "Press F5 again to discard your edits and reload (any other key cancels)"
        }
        NoticeOutsideWord::Reloaded => "Reloaded (same reading)",
        NoticeOutsideWord::ReloadFailed => {
            "Couldn't reload (the file can't be opened). The table is unchanged"
        }
        NoticeOutsideWord::NothingToReload => "A new table has no file to reload",
    }
}

/// 書き出しの知らせ。
const fn export(word: NoticeExportWord) -> &'static str {
    match word {
        NoticeExportWord::Written => "Exported ({0}) · the current file is unchanged",
        NoticeExportWord::Busy => "Still exporting. You can edit again when it finishes",
        NoticeExportWord::Unrepresentable => {
            "Cells with characters that can't be represented in {0}: {1}. Nothing was exported (moved to the first such cell)"
        }
        NoticeExportWord::SameFile => {
            "The export destination is the same as the current file. Choose another name (nothing was exported)"
        }
        NoticeExportWord::Cancelled => "Export canceled. The destination file wasn't created",
        NoticeExportWord::NoSpace => {
            "There isn't enough free space at the destination, so nothing was exported (needed {0} · free {1})"
        }
        NoticeExportWord::Locked => {
            "Another app has the destination file open, so nothing was exported (close it and try again)"
        }
        NoticeExportWord::ChangedOutside => {
            "Another app changed the file during the export, so the export was stopped"
        }
        NoticeExportWord::Unplannable => {
            "Some rows can't be read or are too long, so nothing was exported"
        }
        NoticeExportWord::Failed => "Couldn't export",
    }
}

/// 選んだ範囲の集計の文。
const fn totals(word: NoticeTotalsWord) -> &'static str {
    match word {
        NoticeTotalsWord::Estimate => "Estimate",
        NoticeTotalsWord::DetailLimit => "Calculation limit exceeded",
        NoticeTotalsWord::Selection => "Selection",
        NoticeTotalsWord::ChooseCells => "Select a range or column",
        NoticeTotalsWord::Counting => "Calculating the totals {0}% (Esc to stop)",
        NoticeTotalsWord::Stopped => "Totals stopped",
        NoticeTotalsWord::Failed => "Couldn't calculate the totals",
        NoticeTotalsWord::Truncated => {
            "A long row can't be read in full, so the totals can't be calculated"
        }
        NoticeTotalsWord::RaggedHead => "Rows with a different column count",
        NoticeTotalsWord::RaggedRows => "Rows with a different column count: {0}",
        NoticeTotalsWord::Count => "Count {0}",
        NoticeTotalsWord::AllRows => "{0} (all rows)",
        NoticeTotalsWord::VisibleRows => "{0} (visible rows)",
        NoticeTotalsWord::Numbers => "Numbers {0}",
        NoticeTotalsWord::NoNumbers => "No numbers",
        NoticeTotalsWord::MixedCurrencies => "⚠ Yen and dollars are mixed",
        NoticeTotalsWord::Sum => "Sum {0}",
        NoticeTotalsWord::Overflow => "overflow",
        NoticeTotalsWord::Median => "Median {0}",
        NoticeTotalsWord::Quartile => "Q{0}  {1}",
        NoticeTotalsWord::Histogram => "Histogram",
        NoticeTotalsWord::QuartileLimit => "Exact quartiles and histogram up to {0} numbers",
        NoticeTotalsWord::Average => "Average {0}",
        NoticeTotalsWord::Range => "Range {0} to {1}",
        NoticeTotalsWord::Rewritten => "Nonstandard number formats {0}",
        NoticeTotalsWord::NotNumbers => "Non-numeric {0}",
        NoticeTotalsWord::Empties => "Empty {0}",
    }
}

/// 式のファイルの知らせ。
const fn sheet(word: NoticeSheetWord) -> &'static str {
    match word {
        NoticeSheetWord::NoFormulas => "No columns were made with a formula",
        NoticeSheetWord::Empty => "The formula file has no formulas",
        NoticeSheetWord::Form => {
            "Cannot read line {0} of the formula file (write it as name = formula)"
        }
        NoticeSheetWord::Name => {
            "Line {0} of the formula file: a column with that name already exists"
        }
        NoticeSheetWord::Formula => "Cannot read the formula on line {0} of the formula file: {1}",
        NoticeSheetWord::Cycle => "Circular reference on line {0} of the formula file",
        NoticeSheetWord::Read => "Columns added from the formula file: {0} (Ctrl+Z to undo)",
        NoticeSheetWord::Written => "Formulas exported: {0}",
        NoticeSheetWord::Unwritable => "Could not write the formula file",
        NoticeSheetWord::TooLarge => "The formula file is too large to export",
        NoticeSheetWord::Unreadable => "Could not read the formula file (UTF-8 text, up to 1 MB)",
        NoticeSheetWord::Source => "Formulas cannot be exported to the open table's file",
    }
}
