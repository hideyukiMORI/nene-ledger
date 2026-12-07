//! 文言の表: Englishのパレット（見出し・欄の案内・段の文）（ADR 0011 の決定 2）。

use crate::palette_about_word::PaletteAboutWord;
use crate::palette_aspect_word::PaletteAspectWord;
use crate::palette_columns_word::PaletteColumnsWord;
use crate::palette_encoding_word::PaletteEncodingWord;
use crate::palette_export_word::PaletteExportWord;
use crate::palette_field_word::PaletteFieldWord;
use crate::palette_find_word::PaletteFindWord;
use crate::palette_heading_word::PaletteHeadingWord;
use crate::palette_hint_word::PaletteHintWord;
use crate::palette_key_word::PaletteKeyWord;
use crate::palette_reading_word::PaletteReadingWord;
use crate::palette_repair_word::PaletteRepairWord;
use crate::palette_row_word::PaletteRowWord;
use crate::palette_structure_word::PaletteStructureWord;
use crate::palette_word::PaletteWord;

/// 語 `word` のEnglishの型紙。
pub(crate) const fn text(word: PaletteWord) -> &'static str {
    match word {
        PaletteWord::Theme => "theme",
        PaletteWord::Heading(word) => heading(word),
        PaletteWord::Field(word) => field(word),
        PaletteWord::Columns(word) => columns(word),
        PaletteWord::Find(word) => find(word),
        PaletteWord::Hint(word) => hint(word),
        PaletteWord::Row(word) => row(word),
        PaletteWord::Reading(word) => reading(word),
        PaletteWord::Aspect(word) => aspect(word),
        PaletteWord::Export(word) => export(word),
        PaletteWord::Key(word) => key(word),
        PaletteWord::About(word) => about(word),
        PaletteWord::Encoding(word) => encoding(word),
        PaletteWord::Repair(word) => repair(word),
        PaletteWord::Structure(word) => structure(word),
    }
}

/// 何も打っていない操作の一覧の見出し。
const fn heading(word: PaletteHeadingWord) -> &'static str {
    match word {
        PaletteHeadingWord::Recent => "Recently used",
        PaletteHeadingWord::Frequent => "Frequently used",
        PaletteHeadingWord::File => "File",
        PaletteHeadingWord::Find => "Find and replace",
        PaletteHeadingWord::Edit => "Edit",
        PaletteHeadingWord::RowsColumns => "Rows and columns",
        PaletteHeadingWord::MoveSelect => "Move and select",
        PaletteHeadingWord::Reading => "Reading and encoding (when text is garbled)",
        PaletteHeadingWord::View => "View",
        PaletteHeadingWord::Help => "Help",
    }
}

/// 欄が空のときの案内。
const fn field(word: PaletteFieldWord) -> &'static str {
    match word {
        PaletteFieldWord::Commands => "Type what you want to do (e.g. save, replace, encoding)",
        PaletteFieldWord::GoTo => "Row number (e.g. 1200, or 1200,3 to pick a column too)",
        PaletteFieldWord::Find => "Text to find (Enter for next, Shift+Enter for previous)",
        PaletteFieldWord::SavePath => "Path of the file to save to (e.g. /srv/data/table.csv)",
        PaletteFieldWord::ExportPath => {
            "Path of the file to export to (e.g. /srv/data/table-export.csv)"
        }
        PaletteFieldWord::RoundtripSave => "Continue saving? (↑ ↓ to choose, Enter to confirm)",
        PaletteFieldWord::RoundtripExport => {
            "Continue exporting? (↑ ↓ to choose, Enter to confirm)"
        }
        PaletteFieldWord::Export => "Choose the export format (↑ ↓ line · ← → value)",
        PaletteFieldWord::Keys => "Filter by key or command name (e.g. ctrl, shift, copy)",
        PaletteFieldWord::About => "About this app (Esc to close)",
        PaletteFieldWord::Problems => "Problems (Enter to go to the first row)",
        PaletteFieldWord::EncodingIssues => "Encoding problems (Enter to go, Esc to stop)",
        PaletteFieldWord::Themes => "Theme name in Latin letters (e.g. solarized)",
        PaletteFieldWord::Candidates => {
            "Filter in Latin letters (e.g. tab, comma). Best score first"
        }
    }
}

/// 列の分割と結合の段の文。
const fn columns(word: PaletteColumnsWord) -> &'static str {
    match word {
        PaletteColumnsWord::SplitLiteral => "Delimiter text to split at (e.g. - or a space)",
        PaletteColumnsWord::SplitPattern => "Regular expression for where to split (e.g. [-/.])",
        PaletteColumnsWord::SplitWidths => "Character counts separated by commas (e.g. 3,5,2)",
        PaletteColumnsWord::Join => "Delimiter text to join with (may be left empty)",
        PaletteColumnsWord::SplitHint => {
            "Enter: add columns to the right (original kept) · Tab: {0}"
        }
        PaletteColumnsWord::JoinHint => {
            "Enter adds a column to the right joining the selected ones (originals kept)"
        }
        PaletteColumnsWord::SplitEmpty => "Type to preview here how the visible rows are split",
        PaletteColumnsWord::JoinEmpty => {
            "With no delimiter typed, the columns are joined as they are"
        }
    }
}

/// 探す段と置換の段の文。
const fn find(word: PaletteFindWord) -> &'static str {
    match word {
        PaletteFindWord::MatchCase => "Match case",
        PaletteFindWord::WholeCell => "Whole cell",
        PaletteFindWord::Regex => "Regex",
        PaletteFindWord::MatchWidth => "Match width",
        PaletteFindWord::MatchKana => "Match kana",
        PaletteFindWord::FindLabel => "Find",
        PaletteFindWord::ReplaceLabel => "Replace with",
        PaletteFindWord::FindText => "Text to find",
        PaletteFindWord::ReplaceText => "Replacement text (leave empty to delete the matches)",
        PaletteFindWord::BrokenRegex => "Invalid regular expression",
        PaletteFindWord::ReplaceScoped => "{0} · Enter replace and go to next · Alt+A all",
        PaletteFindWord::ReplaceKeys => {
            "Enter replace and go to next · Alt+A all · Tab switch field"
        }
    }
}

/// 欄の下の案内と、候補の所に出す 1 行。
const fn hint(word: PaletteHintWord) -> &'static str {
    match word {
        PaletteHintWord::TryTheme => "Enter to apply · Esc to go back · Trying: {0}",
        PaletteHintWord::TryReopen => "Enter to reopen · Esc to go back · Trying: {0}",
        PaletteHintWord::ExportTurn => {
            "Enter or ← → changes the value · The current file is not changed"
        }
        PaletteHintWord::ExportChoose => {
            "Enter chooses where to export · The current file is not changed"
        }
        PaletteHintWord::RoundtripCells => {
            "Cells that may change when read back: {0} (yen sign, overline, etc.)"
        }
        PaletteHintWord::GoToHelp => "Type a row number in digits (1200,3 to pick a column too)",
        PaletteHintWord::GoToRow => "Enter to go to row {0}",
        PaletteHintWord::GoToCell => "Enter to go to row {0} · column {1}",
        PaletteHintWord::Overwrite => {
            "This file already exists. Enter again to overwrite, Esc to cancel"
        }
        PaletteHintWord::SaveHere => {
            "Enter to save under this path (the dialect and encoding stay as they are)"
        }
        PaletteHintWord::ExportHere => "Enter to export ({0})",
        PaletteHintWord::NoMatch => "No {1} matches “{0}”",
        PaletteHintWord::Planned => "“{0}” is not available yet (planned for a future version)",
    }
}

/// 候補の行の名前・右の字・候補の呼び名。
const fn row(word: PaletteRowWord) -> &'static str {
    match word {
        PaletteRowWord::Command => "command",
        PaletteRowWord::Key => "key",
        PaletteRowWord::Line => "line",
        PaletteRowWord::Kind => "kind",
        PaletteRowWord::Problem => "problem",
        PaletteRowWord::Language => "language",
        PaletteRowWord::Candidate => "candidate",
        PaletteRowWord::Light => "Light",
        PaletteRowWord::Dark => "Dark",
        PaletteRowWord::CurrentTheme => "Current theme · {0}",
        PaletteRowWord::Count => "{0} found",
        PaletteRowWord::InspectEncoding => "Cancel and open the list of problems",
        PaletteRowWord::EnterToGo => "Enter to go",
        PaletteRowWord::Score => "{0}% · Columns: {1}",
        PaletteRowWord::RoundtripSave => "Save, accepting that characters may change",
        PaletteRowWord::RoundtripSaveStop => "Cancel saving",
        PaletteRowWord::RoundtripExport => "Export, accepting that characters may change",
        PaletteRowWord::RoundtripExportStop => "Cancel exporting",
    }
}

/// 読み方の候補の名前。
const fn reading(word: PaletteReadingWord) -> &'static str {
    match word {
        PaletteReadingWord::UnclosedToEnd => "Read to the end as one cell (default, RFC 4180)",
        PaletteReadingWord::UnclosedLiteral => {
            "Read the unclosed quote as text (split normally after it)"
        }
        PaletteReadingWord::NoHeader => "No header",
        PaletteReadingWord::HeaderOne => "Row {0} is the header",
        PaletteReadingWord::HeaderRange => "Rows {0}–{1} are the header",
        PaletteReadingWord::QuoteRfc => "\"\" inside quotes means a quote (RFC 4180)",
        PaletteReadingWord::QuoteSingle => "Enclose in single quotes (')",
        PaletteReadingWord::QuoteOther => "Enclose in {0}; write {0} as {0}{0}",
        PaletteReadingWord::QuoteBackslash => "Escape with \\ inside quotes",
        PaletteReadingWord::QuoteOtherBackslash => "Enclose in {0}; escape with \\ inside",
        PaletteReadingWord::NoQuoteBackslash => "No quotes, escape with \\",
        PaletteReadingWord::Plain => "No quoting or escaping",
        PaletteReadingWord::Dialect => "{0}, {1}",
        PaletteReadingWord::Current => "Current reading",
    }
}

/// 読み方の面ごとの欄の案内・呼び名と、文字コードの注。
const fn aspect(word: PaletteAspectWord) -> &'static str {
    match word {
        PaletteAspectWord::FilterDelimiter => {
            "Filter in Latin letters, or type one delimiter (e.g. tab, #)"
        }
        PaletteAspectWord::FilterEncoding => "Filter in Latin letters (e.g. sjis, utf8)",
        PaletteAspectWord::FilterQuoting => "Filter in Latin letters (e.g. single)",
        PaletteAspectWord::FilterHeader => "Filter by row number (e.g. 2, 2-3)",
        PaletteAspectWord::FilterUnclosed => "Filter in Latin letters (e.g. literal)",
        PaletteAspectWord::Encoding => "encoding",
        PaletteAspectWord::Delimiter => "delimiter",
        PaletteAspectWord::Quoting => "quote handling",
        PaletteAspectWord::HeaderRow => "header row",
        PaletteAspectWord::UnclosedQuote => "unclosed-quote reading",
        PaletteAspectWord::NoteUtf8 => "Standard for most tools",
        PaletteAspectWord::NoteUtf8Bom => "UTF-8 that Excel can open",
        PaletteAspectWord::NoteShiftJis => "Japanese on Windows and Excel",
        PaletteAspectWord::NoteEucJp => "Japanese on older Unix",
        PaletteAspectWord::NoteWindows1252 => "Western European Windows",
        PaletteAspectWord::NoteUtf16 => "Excel's Unicode text",
    }
}

/// 書き出しの段の文。
const fn export(word: PaletteExportWord) -> &'static str {
    match word {
        PaletteExportWord::Tab => "Tab",
        PaletteExportWord::Semicolon => "Semicolon",
        PaletteExportWord::Pipe => "Pipe",
        PaletteExportWord::Comma => "Comma",
        PaletteExportWord::AsNeeded => "Only when needed",
        PaletteExportWord::AllCells => "Every cell",
        PaletteExportWord::Describe => "{0} · {1} · {2} · Quotes: {3}",
        PaletteExportWord::Encoding => "Encoding",
        PaletteExportWord::Delimiter => "Delimiter",
        PaletteExportWord::LineBreak => "Line ending",
        PaletteExportWord::Quotes => "Quotes",
        PaletteExportWord::Write => "Export in this format…",
    }
}

/// キーの一覧に出す、パレットに無い操作の名前。
const fn key(word: PaletteKeyWord) -> &'static str {
    match word {
        PaletteKeyWord::MoveCursor => "Move the cursor",
        PaletteKeyWord::ExtendSelection => "Extend the selection",
        PaletteKeyWord::Page => "Move by one screen",
        PaletteKeyWord::RowEnds => "Go to the ends of the row",
        PaletteKeyWord::ExtendClick => "Extend the selection to the clicked cell",
        PaletteKeyWord::AddRange => "Add a separate range",
        PaletteKeyWord::Sideways => "Scroll sideways",
        PaletteKeyWord::WheelZoom => "Change the text size",
        PaletteKeyWord::NextTheme => "Try the next theme",
        PaletteKeyWord::PreviousTheme => "Try the previous theme",
        PaletteKeyWord::Palette => "Open the command palette",
        PaletteKeyWord::Cancel => "Cancel or go back",
        PaletteKeyWord::EditCell => {
            "Edit the cell from its end (switch between typing and editing)"
        }
        PaletteKeyWord::SwitchTyping => "Switch typing between the cell and the detail pane",
        PaletteKeyWord::ClearCell => "Clear the cell",
        PaletteKeyWord::BreakLine => "Insert a line break in the cell",
        PaletteKeyWord::FillSelection => "Write to every cell in the selection",
        PaletteKeyWord::Advance => "Confirm and move right, left or up",
    }
}

/// 「このアプリについて」の行。
const fn about(word: PaletteAboutWord) -> &'static str {
    match word {
        PaletteAboutWord::License => {
            "Free to use · Changes need credit · Distribution free of charge · No selling"
        }
        PaletteAboutWord::Warranty => {
            "No warranty (NeNe Ledger License 1.0 · LicenseRef-NeNe-Ledger-1.0)"
        }
        PaletteAboutWord::Notices => {
            "Full text: LICENSE · Third-party notices: THIRD-PARTY-NOTICES.txt"
        }
    }
}

/// 文字コードの問題の一覧の文。
const fn encoding(word: PaletteEncodingWord) -> &'static str {
    match word {
        PaletteEncodingWord::ScopeSave => "Edited cells to save",
        PaletteEncodingWord::ScopeExport => "Whole table to export",
        PaletteEncodingWord::Counting => "Checking · Cells checked: {0} · Esc to stop",
        PaletteEncodingWord::NoIssues => "No encoding problems were found",
        PaletteEncodingWord::PageSummary => {
            "Cells {0}–{1} / {2} · Cannot be written: {3} · Changes: {4}"
        }
        PaletteEncodingWord::IssueUnrepresentable => {
            "Row {0} · Column {1} · Cannot be written: “{2}” U+{3}"
        }
        PaletteEncodingWord::IssueRoundtrip => {
            "Row {0} · Column {1} · Character changes: “{2}” U+{3}"
        }
        PaletteEncodingWord::FirstPage => "To the first 100",
        PaletteEncodingWord::PreviousPage => "To the previous 100",
        PaletteEncodingWord::NextPage => "To the next 100",
        PaletteEncodingWord::LastPage => "To the last 100",
        PaletteEncodingWord::ContinueSave => "Continue saving as {0}? (↑ ↓ · Enter to confirm)",
        PaletteEncodingWord::ContinueExport => {
            "Continue exporting as {0}? (↑ ↓ · Enter to confirm)"
        }
        PaletteEncodingWord::InHeader => "{0} · Header row {1}, column {2}",
        PaletteEncodingWord::InTable => "{0} · Table row {1}, column {2}",
    }
}

/// 文字コードの問題の字の、置き換えの候補の案内。
const fn repair(word: PaletteRepairWord) -> &'static str {
    match word {
        PaletteRepairWord::Readback => "Suggested replacement “{0}” U+{1} · read back",
        PaletteRepairWord::Mapping => "Suggested replacement “{0}” U+{1} · mapping difference",
        PaletteRepairWord::NoCandidate => "No suggested replacement",
        PaletteRepairWord::DifferentCharacter => {
            "This is a different character. Check that it means the same"
        }
        PaletteRepairWord::KeepWithUtf8 => {
            "To keep the character, export in another format as UTF-8"
        }
        PaletteRepairWord::ReceiverDiffers => "The character may differ depending on the receiver",
        PaletteRepairWord::FirstOnly => {
            "First problem character only. After fixing, check again before saving"
        }
        PaletteRepairWord::CopyCandidate => {
            "Ctrl+C copies the suggestion · Edit or find and replace after Esc"
        }
        PaletteRepairWord::MoveOnly => "Enter only goes there. Edit or find and replace after Esc",
    }
}

/// 構造の問題の一覧の文。
const fn structure(word: PaletteStructureWord) -> &'static str {
    match word {
        PaletteStructureWord::Columns => "Column count differs from the header",
        PaletteStructureWord::UnclosedQuote => "Quote is not closed",
        PaletteStructureWord::InvalidEncoding => "Bytes unreadable in the encoding",
        PaletteStructureWord::TrailingQuote => "Text after a closing quote",
        PaletteStructureWord::Unasked => "The structure will be checked once the index is ready",
        PaletteStructureWord::Counting => "Checking the structure…",
        PaletteStructureWord::Stale => "The file was changed from outside. Press F5 to reload",
        PaletteStructureWord::Failed => "The structure could not be checked. Reload and try again",
        PaletteStructureWord::Edited => {
            "Unsaved changes. The structure will be checked again after saving"
        }
        PaletteStructureWord::PartialUnknown => {
            "Partly checked · Header columns unknown, not compared"
        }
        PaletteStructureWord::PartialUnknownSkipped => {
            "Partly checked · Header columns unknown, not compared · Unread rows: {0}"
        }
        PaletteStructureWord::PartialLong => "Partly checked · Long rows not read in full: {0}",
        PaletteStructureWord::NoProblems => "No structure problems were found",
        PaletteStructureWord::Keys => {
            "Enter: first row · F8 / Shift+F8: next / previous of the same kind"
        }
    }
}
