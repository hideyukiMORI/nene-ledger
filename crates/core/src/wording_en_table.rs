//! 文言の表: Englishの表・詳細ペイン・セルの編集（ADR 0011 の決定 2）。まとまりごとに 1 関数。

use crate::table_detail_word::TableDetailWord;
use crate::table_find_word::TableFindWord;
use crate::table_hint_word::TableHintWord;
use crate::table_mark_word::TableMarkWord;
use crate::table_record_word::TableRecordWord;
use crate::table_replace_word::TableReplaceWord;
use crate::table_start_word::TableStartWord;
use crate::table_word::TableWord;

/// 語 `word` のEnglishの型紙。
pub(crate) const fn text(word: TableWord) -> &'static str {
    match word {
        TableWord::RowNumber => "Row {0}",
        TableWord::ColumnNumber => "Column {0}",
        TableWord::ListJoin => "{0}, {1}",
        TableWord::Hint(word) => hint(word),
        TableWord::Find(word) => find(word),
        TableWord::Replace(word) => replace(word),
        TableWord::Detail(word) => detail(word),
        TableWord::Mark(word) => mark(word),
        TableWord::Record(word) => record(word),
        TableWord::Start(word) => start(word),
    }
}

/// 状態の行の右側・窓の飾り・行へ飛ぶ段の案内。
const fn hint(word: TableHintWord) -> &'static str {
    match word {
        TableHintWord::PaletteHint => "F1 · Ctrl+Shift+P for all commands",
        TableHintWord::Entering => "Entering · Enter confirm · Esc cancel · F2 for edit mode",
        TableHintWord::Editing => "Editing · Enter confirm · Esc cancel · F2 for entry mode",
        TableHintWord::MenuLabel => "≡ Menu",
        TableHintWord::ReadOnly => "{0} (read-only)",
        TableHintWord::MoveColumns => "Release to move the columns here (Esc to cancel)",
        TableHintWord::MoveRows => "Release to move the rows here (Esc to cancel)",
        TableHintWord::DragSize => "{0}R × {1}C",
        TableHintWord::SaveThenClose => "Saving, then closing…",
        TableHintWord::StructureProblems => "Structure problems: {0} (Problems)",
        TableHintWord::StructureProblemsPartial => {
            "Structure problems: {0} · only partly checked (Problems)"
        }
        TableHintWord::Saving => "Saving… (Esc to cancel)",
        TableHintWord::SavingPercent => "Saving… {0}% (Esc to cancel)",
        TableHintWord::Exporting => "Exporting… (Esc to cancel)",
        TableHintWord::ExportingPercent => "Exporting… {0}% (Esc to cancel)",
        TableHintWord::CountingRows => "Counting the rows",
        TableHintWord::RowRange => "Rows 1–{0}",
        TableHintWord::GoToRange => "{0} · Columns 1–{1}",
        TableHintWord::RowsUpTo => "The last row is {0} (Enter to go there)",
        TableHintWord::ColumnsUpTo => "The last column is {0} (Enter to go there)",
    }
}

/// 検索（範囲の名札・結果の知らせ・絞り込む条件）。
const fn find(word: TableFindWord) -> &'static str {
    match word {
        TableFindWord::ScopeColumns => "Range: {0}",
        TableFindWord::ScopeRow => "Range: row {0} × {1}",
        TableFindWord::ScopeRows => "Range: rows {0}–{1} × {2}",
        TableFindWord::ColumnSpan => "{0}–{1} (columns: {2})",
        TableFindWord::NotFound => "Not found",
        TableFindWord::Wrapped => "Found after wrapping around the table",
        TableFindWord::Stopped => "Search stopped",
        TableFindWord::Failed => "Couldn't read the file, so the search stopped",
        TableFindWord::NothingToRepeat => "No previous search to repeat",
        TableFindWord::BrokenPattern => "The regular expression isn't valid",
        TableFindWord::HeaderProblem => "There is a problem in header row {0}",
        TableFindWord::EditedStructure => {
            "There are unsaved changes. The check will run again after you save"
        }
        TableFindWord::NoRagged => "No matching rows found",
        TableFindWord::NoShape => "The number of header columns is unknown",
        TableFindWord::NoUnclosedQuote => "There are no unclosed quotes",
        TableFindWord::OptionCase => "match case",
        TableFindWord::OptionWholeCell => "whole cell",
        TableFindWord::OptionRegex => "regular expression",
        TableFindWord::OptionWidth => "match width",
        TableFindWord::OptionsOn => "{0} (on: {1})",
        TableFindWord::Finding => "Searching… (Esc to cancel)",
        TableFindWord::FindingPercent => "Searching… {0}% (Esc to cancel)",
    }
}

/// 全部の置換（欄の案内・状態の行・確かめの内訳）。
const fn replace(word: TableReplaceWord) -> &'static str {
    match word {
        TableReplaceWord::GuideReady => "Cells to replace: {0} · Enter replace · Esc cancel",
        TableReplaceWord::GuideCountingPercent => {
            "Counting the cells to replace… {0}% · Esc cancel"
        }
        TableReplaceWord::GuideCounting => "Counting the cells to replace… · Esc cancel",
        TableReplaceWord::GuideReplaced => "Cells replaced: {0} · Ctrl+Z in the table to undo",
        TableReplaceWord::NoMatchingCells => "No matching cells",
        TableReplaceWord::TooMany => {
            "More than 1,000,000 cells, so nothing is replaced (narrow the range or the conditions)"
        }
        TableReplaceWord::Changed => "The table changed while counting (press Alt+A again)",
        TableReplaceWord::Stopped => "Replacing stopped",
        TableReplaceWord::Failed => "Couldn't read the file, so replacing stopped",
        TableReplaceWord::StatusReady => {
            "Cells to replace: {0}{1} (Enter to replace · Esc to cancel)"
        }
        TableReplaceWord::StatusCountingPercent => {
            "Counting the cells to replace… {0}% (Esc to cancel)"
        }
        TableReplaceWord::StatusCounting => "Counting the cells to replace… (Esc to cancel)",
        TableReplaceWord::Variant => "Cells also matching variants such as “{0}”: {1}",
        TableReplaceWord::Erase => "The replacement is empty, so the matched text is deleted",
        TableReplaceWord::Whole => "“{0}”→“{1}” cells: {2}",
        TableReplaceWord::WholeOthers => "“{0}”→“{1}” cells: {2} · other pairs: {3}",
        TableReplaceWord::Partial => "Cells only partly changed: {0}, e.g. “{1}”→“{2}”",
    }
}

/// 詳細ペイン（案内・断り書き・見出しの行の補助の情報）。
const fn detail(word: TableDetailWord) -> &'static str {
    match word {
        TableDetailWord::CloseHint => "Ctrl+Shift+U to close",
        TableDetailWord::EditingHint => {
            "Editing · Enter confirm · Alt+Enter line break · Esc cancel"
        }
        TableDetailWord::OriginalRow => "Original row",
        TableDetailWord::OutOfView => "〈The cursor row is outside the visible range〉",
        TableDetailWord::Missing => "〈This row has no cell in this column〉",
        TableDetailWord::NoVisibleRows => "〈No rows are visible〉",
        TableDetailWord::NoRows => "〈The table has no rows (only the header)〉",
        TableDetailWord::EmptyCell => "〈Empty cell〉",
        TableDetailWord::MoreLines => "〈More lines: {0}〉",
        TableDetailWord::RowTooWide => {
            "{0} (columns: {1} · header: {2} · delete them with Ctrl+Shift+P “extra cell”)"
        }
        TableDetailWord::RowWidthDiffers => "{0} (column count differs: {1} · header: {2})",
        TableDetailWord::Characters => "Characters: {0}",
        TableDetailWord::BytesIn => "Bytes in {0}: {1}",
        TableDetailWord::Unrepresentable => "Contains “{1}” U+{2}, which {0} can't represent",
        TableDetailWord::CheckWidth => "Width {0}",
        TableDetailWord::CompactCounts => "{0} ch · {1} B · W {2}",
        TableDetailWord::JsonPretty => "JSON (shown formatted)",
    }
}

/// 表の印（見えない字）の名前。
const fn mark(word: TableMarkWord) -> &'static str {
    match word {
        TableMarkWord::LineBreak => "line break",
        TableMarkWord::Tab => "tab",
        TableMarkWord::IdeographicSpace => "full-width space",
        TableMarkWord::NoBreakSpace => "no-break space",
        TableMarkWord::ZeroWidth => "zero-width character",
        TableMarkWord::Control => "control character",
    }
}

/// 元の行の編集（分け直しの見え・知らせ）と切り詰めた行。
const fn record(word: TableRecordWord) -> &'static str {
    match word {
        TableRecordWord::PreviewOne => "Cells in this row: {0}",
        TableRecordWord::PreviewSplit => "Split into rows: {0} · cells: {1}",
        TableRecordWord::PreviewExpected => "{0} (header: {1})",
        TableRecordWord::CellRange => "{0}–{1}",
        TableRecordWord::ClosedOnSave => "Closed at the end on save; the next row stays the same",
        TableRecordWord::KeptAsText => "Saved as a character; the next row stays the same",
        TableRecordWord::ClosedOnSaveLast => "Closed at the end on save",
        TableRecordWord::KeptAsTextLast => "Saved as a character",
        TableRecordWord::PreviousRow => "Previous row ({0})",
        TableRecordWord::NextRow => "Next row ({0})",
        TableRecordWord::FileLine => "{0} (file line {1})",
        TableRecordWord::FileLines => "{0} (file lines {1}–{2})",
        TableRecordWord::CutWithTotal => "Cut at 1 MiB (whole row: {0})",
        TableRecordWord::CutUnknown => "Cut at 1 MiB (the row is larger than 1 MiB)",
        TableRecordWord::NoSource => "An added row has no original text. Save first, then edit it",
        TableRecordWord::NeedsSave => {
            "This row or the column order has changes. Save first, then edit the original row"
        }
        TableRecordWord::Unread => "Couldn't read the original row",
        TableRecordWord::TooLong => {
            "This row is too long to edit as a whole. If a quote is unclosed, reopen with unclosed quotes read as text"
        }
        TableRecordWord::Malformed => {
            "Some bytes can't be read. Choose a different encoding, then edit"
        }
        TableRecordWord::Applied => "Re-read the original row (rows: {0}) · Ctrl+Z to undo",
    }
}

/// 引数なしの起動の入口。
const fn start(word: TableStartWord) -> &'static str {
    match word {
        TableStartWord::Heading => "How do you want to start?",
        TableStartWord::NewTable => "Create a new table",
        TableStartWord::OpenFile => "Open a file…",
        TableStartWord::Keys => "Tab select · Enter confirm · Esc new table",
        TableStartWord::ArgumentHint => {
            "To open a file at startup, pass its path on the command line"
        }
    }
}
