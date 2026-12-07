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
use crate::notice_totals_word::NoticeTotalsWord;
use crate::notice_view_word::NoticeViewWord;
use crate::notice_word::NoticeWord;

/// 語 `word` のEnglishの型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => {
            "Could not save the settings (they apply to this session only)"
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
    }
}

/// 探した結果の知らせ。
const fn find(word: NoticeFindWord) -> &'static str {
    match word {
        NoticeFindWord::HeaderProblemAt => "There is a problem on header row {0} (F8 for the next)",
        NoticeFindWord::Wrapped => {
            "Reached the end of the table and found a match continuing from the other end"
        }
        NoticeFindWord::NotFound => "Not found",
        NoticeFindWord::Stopped => "Stopped finding",
        NoticeFindWord::Failed => "Could not read the file, so finding was stopped",
        NoticeFindWord::NothingToRepeat => "Nothing to find again (Ctrl+F to find)",
        NoticeFindWord::BrokenPattern => {
            "The regular expression could not be read, so nothing was searched (Alt+R for literal text)"
        }
        NoticeFindWord::EditedStructure => {
            "There are unsaved changes. The check will run again after saving"
        }
        NoticeFindWord::NoRagged => "No matching rows were found",
        NoticeFindWord::NoShape => {
            "The header's column count cannot be determined, so column counts cannot be compared"
        }
        NoticeFindWord::NoUnclosedQuote => {
            "No unclosed quote has been found (this is known once the index is finished)"
        }
    }
}

/// 置き換えた結果の知らせ。
const fn replace(word: NoticeReplaceWord) -> &'static str {
    match word {
        NoticeReplaceWord::Replaced => "Cells replaced: {0}{1} (Ctrl+Z to undo)",
        NoticeReplaceWord::NothingToReplace => "There were no cells to replace{0}",
        NoticeReplaceWord::TooMany => {
            "More than 1,000,000 cells would change, so nothing was replaced (narrow the range or the condition)"
        }
        NoticeReplaceWord::Changed => {
            "The table changed while counting, so nothing was replaced (count again)"
        }
        NoticeReplaceWord::Stopped => "Stopped replacing",
        NoticeReplaceWord::Failed => "Could not read the file, so replacing was stopped",
        NoticeReplaceWord::SkippedNote => {
            "; skipped rows cut off at 1 MiB, whose full values cannot be seen: {0}"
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
            "The rows at the paste position could not be read from the file, so nothing was pasted"
        }
        NoticePasteWord::CutManyRanges => "Separate ranges cannot be cut (select a single range)",
        NoticePasteWord::TooLarge => {
            "The paste is too large, so nothing was pasted (up to 1,000,000 cells · 64 MiB)"
        }
        NoticePasteWord::AwaitIndex => {
            "The paste may go past the end of the table, so paste after the rows have been counted (so far only the visible part has been counted)"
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
        NoticeCopyWord::LooksBinary => {
            "This does not look like a text file (it contains NUL bytes)"
        }
        NoticeCopyWord::RangesNotAligned => {
            "Separate ranges can be copied only when their rows or columns line up"
        }
        NoticeCopyWord::AwaitsIndex => {
            "Copy after the rows up to the end of the file have been counted (the index is being built)"
        }
        NoticeCopyWord::Failed => "Could not copy to the clipboard",
        NoticeCopyWord::Nothing => "There are no rows to copy",
    }
}

/// 表示と窓の知らせ。
const fn view(word: NoticeViewWord) -> &'static str {
    match word {
        NoticeViewWord::Zoom => "Text size {0}%",
        NoticeViewWord::Theme => "Theme {0} ({1} / {2})",
        NoticeViewWord::FrozenOff => "Unfroze the columns",
        NoticeViewWord::Frozen => {
            "Columns frozen on the left: {0} (they stay when you scroll sideways)"
        }
        NoticeViewWord::NewWindowFailed => "Could not open a window for the new table",
        NoticeViewWord::NoFileChooser => {
            "A file chooser cannot be shown here. Drop the file onto the window, or pass it when starting the app"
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
            "Cells in a row cut off at 1 MiB cannot be edited (the whole row cannot be read, so saving could not restore it)"
        }
        NoticeEditWord::MissingCell => "This row has no cell in this column",
        NoticeEditWord::NoHeaderToRename => {
            "There is no header row, so column names cannot be edited (set one with “Choose header rows…” in the palette)"
        }
        NoticeEditWord::TrimNoShape => {
            "The header's column count cannot be determined, so extra cells cannot be compared"
        }
        NoticeEditWord::TrimNone => "This row has no cells beyond the header",
        NoticeEditWord::Trimmed => {
            "Cells removed beyond the header: {0} (Ctrl+Z to undo · saving makes the row shorter)"
        }
        NoticeEditWord::ReadOnlyOn => {
            "Read-only is on (operations that change the table are not performed)"
        }
        NoticeEditWord::ReadOnlyOff => "Read-only is off",
        NoticeEditWord::ReadOnlyRefused => {
            "Read-only. To edit, turn it off with “Toggle read-only” in Ctrl+Shift+P"
        }
        NoticeEditWord::OpenedLocked => {
            "Another app (such as Excel) has the file open, so it was opened read-only"
        }
        NoticeEditWord::OpenedDenied => {
            "There is no write permission, so the file was opened read-only"
        }
    }
}

/// 保存の知らせ。
const fn save(word: NoticeSaveWord) -> &'static str {
    match word {
        NoticeSaveWord::NothingToSave => "Nothing was changed, so nothing was saved",
        NoticeSaveWord::StillSaving => "Saving. Editing is not possible until it finishes",
        NoticeSaveWord::ReopenFailed => {
            "Saved. The file could not be reopened, so the view is still the one from before saving"
        }
        NoticeSaveWord::Saved => "Saved (cells: {0} · kept as {1})",
        NoticeSaveWord::SavedArranged => {
            "Saved (cells: {0} · row and column order too · kept as {1})"
        }
        NoticeSaveWord::SavedPlain => "Saved",
        NoticeSaveWord::Unrepresentable => {
            "“{1}” U+{2} at {0} cannot be represented in {3}, so the file could not be saved (fix it, then Ctrl+S · your edits are kept)"
        }
        NoticeSaveWord::UnrepresentableMany => {
            "“{1}” U+{2} at {0} cannot be represented in {3}, so the file could not be saved (cells with this character: {4} · fix them, then Ctrl+S · your edits are kept)"
        }
    }
}

/// 保存できなかった理由の知らせ。
const fn save_problem(word: NoticeSaveProblemWord) -> &'static str {
    match word {
        NoticeSaveProblemWord::ChangedOutside => {
            "Another app changed the file after it was opened, so it was not overwritten"
        }
        NoticeSaveProblemWord::Locked => "Another app has the file open, so it could not be saved",
        NoticeSaveProblemWord::Unrepresentable => {
            "“{0}” cannot be represented in the file's encoding, so the file could not be saved"
        }
        NoticeSaveProblemWord::HardLinked => "The file has hard links, so it was not saved",
        NoticeSaveProblemWord::NoSpace => {
            "There is not enough free space at the destination, so the file was not saved (needed {0} · free {1})"
        }
        NoticeSaveProblemWord::Interrupted => {
            "Replacing the file stopped partway. The new content was left in .nene-ledger-*.tmp in the same folder"
        }
        NoticeSaveProblemWord::Unplannable => {
            "The edited rows could not be read, so the file could not be saved"
        }
        NoticeSaveProblemWord::Cancelled => "Saving was cancelled. The file is unchanged",
        NoticeSaveProblemWord::Untitled => {
            "The new table has no file yet. Press Ctrl+Shift+S to save it with a name"
        }
        NoticeSaveProblemWord::Other => "Could not save",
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
            "The reading of a new table cannot be changed (save it with a name first)"
        }
        NoticeReadingWord::NeedsSave => {
            "The reading cannot be changed while there are unsaved changes (save with Ctrl+S first)"
        }
        NoticeReadingWord::MemoryChanged => {
            "The source file has changed, so the remembered reading was not used and it was detected automatically"
        }
        NoticeReadingWord::MemoryUnavailable => {
            "The remembered readings could not be read, so the reading was detected automatically (the settings are not changed)"
        }
        NoticeReadingWord::MemoryUnsaved => {
            "The reading could not be remembered (the operation on the table is complete)"
        }
        NoticeReadingWord::BothUnsure => {
            "Unsure of the encoding and the format (opened as {0}) · Ctrl+Shift+P → “encoding” / “detect”"
        }
        NoticeReadingWord::EncodingUnsure => {
            "Unsure of the encoding (opened as {0}) · Ctrl+Shift+P → “encoding” to choose again"
        }
        NoticeReadingWord::QuotingUnsure => {
            "{0} is certain. The quoting is undecided (opened as {1} · {2} is also possible) · Ctrl+Shift+P → “detect” to choose again"
        }
        NoticeReadingWord::DialectUnsureRival => {
            "Unsure of the format (opened as {0} · {1} is also possible) · Ctrl+Shift+P → “detect” to choose again"
        }
        NoticeReadingWord::DialectUnsure => {
            "Unsure of the format (opened as {0}) · Ctrl+Shift+P → “detect” to choose again"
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
        NoticeRowsWord::Unread => "The rows could not be read, so the operation was cancelled",
        NoticeRowsWord::TooMany => "There are too many rows for this operation (maximum rows: {0})",
        NoticeRowsWord::AwaitIndex => {
            "The end of the table can be worked on once the row count is known (the index is being built)"
        }
    }
}

/// 列の足し消しの知らせ。
const fn columns(word: NoticeColumnsWord) -> &'static str {
    match word {
        NoticeColumnsWord::Inserted => "Columns added: {0}",
        NoticeColumnsWord::Removed => "Columns deleted: {0} (Ctrl+Z to undo)",
        NoticeColumnsWord::Undone => "Undone (columns: {0})",
        NoticeColumnsWord::Redone => "Redone (columns: {0})",
        NoticeColumnsWord::Reordered => {
            "The reordered columns are apart, so columns cannot be added or deleted (use “Reset column order” first)"
        }
        NoticeColumnsWord::KeepOne => "Not all columns can be deleted",
        NoticeColumnsWord::Moved => "Columns moved: {0} (Ctrl+Z to undo)",
        NoticeColumnsWord::Duplicated => "Columns duplicated: {0} (Ctrl+Z to undo)",
        NoticeColumnsWord::AwaitIndex => {
            "Columns can be duplicated, split or joined once the row count is known (the index is being built)"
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
            "Select two or more adjacent columns to join (click a column header, then Shift-click its neighbour)"
        }
        NoticeColumnsWord::UnreadableSplit => {
            "The way to split could not be read (type the delimiter characters · a regular expression must be one that splits · fixed widths like 3,5)"
        }
        NoticeColumnsWord::NothingSplits => {
            "That way of splitting does not split the value in any row (no columns were added)"
        }
    }
}

/// 外からの変更と読み直しの知らせ。
const fn outside(word: NoticeOutsideWord) -> &'static str {
    match word {
        NoticeOutsideWord::Changed => "The file was changed outside · F5 to reload",
        NoticeOutsideWord::ChangedEdited => {
            "The file was changed outside · your edits are kept · F5 to discard them and reload"
        }
        NoticeOutsideWord::Missing => {
            "The file cannot be found (it was deleted or moved) · put it back, then F5 to reload"
        }
        NoticeOutsideWord::MissingEdited => {
            "The file cannot be found (it was deleted or moved) · your edits are kept"
        }
        NoticeOutsideWord::DiscardToReload => {
            "Press F5 again to discard your edits and reload (any other key cancels)"
        }
        NoticeOutsideWord::Reloaded => "Reloaded (same reading)",
        NoticeOutsideWord::ReloadFailed => {
            "Could not reload (the file cannot be opened). The table is as it was"
        }
        NoticeOutsideWord::NothingToReload => "A new table has no file to reload",
    }
}

/// 書き出しの知らせ。
const fn export(word: NoticeExportWord) -> &'static str {
    match word {
        NoticeExportWord::Written => "Exported ({0}) · the current file is unchanged",
        NoticeExportWord::Busy => "Exporting. Editing is not possible until it finishes",
        NoticeExportWord::Unrepresentable => {
            "Cells with characters that cannot be represented in {0}: {1}, so nothing was exported (moved to the first such cell)"
        }
        NoticeExportWord::SameFile => {
            "The export destination is the same as the current file. Choose another name (nothing was exported)"
        }
        NoticeExportWord::Cancelled => {
            "Exporting was cancelled. The destination file was not created"
        }
        NoticeExportWord::NoSpace => {
            "There is not enough free space at the destination, so nothing was exported (needed {0} · free {1})"
        }
        NoticeExportWord::Locked => {
            "Another app has the destination open, so it could not be exported (close it and try again)"
        }
        NoticeExportWord::ChangedOutside => {
            "The file was changed outside during the export, so the export was stopped"
        }
        NoticeExportWord::Unplannable => {
            "There are rows that cannot be read or are too long, so it could not be exported"
        }
        NoticeExportWord::Failed => "Could not export",
    }
}

/// 選んだ範囲の集計の文。
const fn totals(word: NoticeTotalsWord) -> &'static str {
    match word {
        NoticeTotalsWord::Counting => "Calculating the totals {0}% (Esc to stop)",
        NoticeTotalsWord::Stopped => "Stopped the totals",
        NoticeTotalsWord::Failed => "Could not calculate the totals",
        NoticeTotalsWord::Truncated => {
            "A long row cannot be read in full, so the totals cannot be calculated"
        }
        NoticeTotalsWord::RaggedHead => "Rows with a different column count",
        NoticeTotalsWord::RaggedRows => "Rows with a different column count: {0}",
        NoticeTotalsWord::Count => "Count {0}",
        NoticeTotalsWord::Sum => "Sum {0}",
        NoticeTotalsWord::Overflow => "overflow",
        NoticeTotalsWord::Average => "Average {0}",
        NoticeTotalsWord::Range => "Range {0} to {1}",
        NoticeTotalsWord::Rewritten => "Read through symbols or exponents {0}",
        NoticeTotalsWord::NotNumbers => "Not numbers {0}",
        NoticeTotalsWord::Empties => "Empty {0}",
    }
}
