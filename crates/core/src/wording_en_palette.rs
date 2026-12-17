//! 文言の表: Englishのパレット（見出し・欄の案内・段の文）（ADR 0011 の決定 2）。

use crate::column_menu_word::ColumnMenuWord;
use crate::formula_blank::FormulaBlank;
use crate::formula_fault::FormulaFault;
use crate::palette_about_word::PaletteAboutWord;
use crate::palette_aspect_word::PaletteAspectWord;
use crate::palette_columns_word::PaletteColumnsWord;
use crate::palette_compare_word::PaletteCompareWord;
use crate::palette_encoding_word::PaletteEncodingWord;
use crate::palette_export_word::PaletteExportWord;
use crate::palette_field_word::PaletteFieldWord;
use crate::palette_find_word::PaletteFindWord;
use crate::palette_formula_word::PaletteFormulaWord;
use crate::palette_group_word::PaletteGroupWord;
use crate::palette_heading_word::PaletteHeadingWord;
use crate::palette_hint_word::PaletteHintWord;
use crate::palette_key_word::PaletteKeyWord;
use crate::palette_procedure_fault_word::PaletteProcedureFaultWord;
use crate::palette_procedure_word::PaletteProcedureWord;
use crate::palette_reading_word::PaletteReadingWord;
use crate::palette_repair_word::PaletteRepairWord;
use crate::palette_row_word::PaletteRowWord;
use crate::palette_run_item_word::PaletteRunItemWord;
use crate::palette_split_word::PaletteSplitWord;
use crate::palette_structure_word::PaletteStructureWord;
use crate::palette_sum_word::PaletteSumWord;
use crate::palette_word::PaletteWord;
use crate::validation_word::ValidationWord;
use crate::vim_help_word::VimHelpWord;

/// 語 `word` のEnglishの型紙。
pub(crate) const fn text(word: PaletteWord) -> &'static str {
    match word {
        PaletteWord::ColumnMenu(word) => column_menu(word),
        PaletteWord::Validation(word) => validation(word),
        PaletteWord::Theme => "theme",
        PaletteWord::Heading(word) => heading(word),
        PaletteWord::Field(word) => field(word),
        PaletteWord::Columns(word) => columns(word),
        PaletteWord::Formula(word) => formula(word),
        PaletteWord::Fault(word) => fault(word),
        PaletteWord::Blank(word) => blank(word),
        PaletteWord::Find(word) => find(word),
        PaletteWord::Hint(word) => hint(word),
        PaletteWord::Vim(word) => vim_help(word),
        PaletteWord::Row(word) => row(word),
        PaletteWord::Reading(word) => reading(word),
        PaletteWord::Aspect(word) => aspect(word),
        PaletteWord::Export(word) => export(word),
        PaletteWord::Key(word) => key(word),
        PaletteWord::About(word) => about(word),
        PaletteWord::Encoding(word) => encoding(word),
        PaletteWord::Repair(word) => repair(word),
        PaletteWord::Structure(word) => structure(word),
        PaletteWord::Split(word) => split(word),
        PaletteWord::Sum(word) => sum(word),
        PaletteWord::Compare(word) => compare(word),
        PaletteWord::RunItem(word) => run_item(word),
        PaletteWord::Procedure(word) => procedure(word),
        PaletteWord::ProcedureFault(word) => procedure_fault(word),
        PaletteWord::Group(word) => group(word),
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
        PaletteHeadingWord::Reading => "Reading and encoding (if text looks garbled)",
        PaletteHeadingWord::View => "View",
        PaletteHeadingWord::Help => "Help",
        PaletteHeadingWord::Categories => "Browse by category",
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
        PaletteFieldWord::About => "About NeNe Ledger (Esc to close)",
        PaletteFieldWord::Problems => "Problems (Enter to go to the first row)",
        PaletteFieldWord::EncodingIssues => "Encoding problems (Enter to go, Esc to stop)",
        PaletteFieldWord::Themes => "Type a theme name (e.g. solarized)",
        PaletteFieldWord::Candidates => "Type to filter (e.g. tab, comma). Best score first",
    }
}

/// 式で列を作る段の文。
const fn formula(word: PaletteFormulaWord) -> &'static str {
    match word {
        PaletteFormulaWord::Argument => "{0} · Argument {1} · {2}",
        PaletteFormulaWord::Condition => "Condition",
        PaletteFormulaWord::WhenTrue => "Value if true",
        PaletteFormulaWord::WhenFalse => "Value if false",
        PaletteFormulaWord::Number => "Number",
        PaletteFormulaWord::Digits => "Digits to round to",
        PaletteFormulaWord::Value => "Value",
        PaletteFormulaWord::Fallback => "Value if blank (optional)",
        PaletteFormulaWord::TextValue => "Text",
        PaletteFormulaWord::Characters => "Character count (optional)",
        PaletteFormulaWord::WithTax => "Add tax · {0}",
        PaletteFormulaWord::Multiply => "Multiply by a rate · {0}",
        PaletteFormulaWord::JoinColumns => "Join two columns · {0}",
        PaletteFormulaWord::Complete => "Tab to insert · {0}",
        PaletteFormulaWord::RewriteHint => "Enter rewrites this column · Tab: new column instead",
        PaletteFormulaWord::BesideHint => "Enter adds a new column · Tab: rewrite this column",
        PaletteFormulaWord::Field => "Formula, e.g. Total = ROUNDDOWN([Price]*110%, 0)",
        PaletteFormulaWord::Hint => "Enter adds a column on the right · Empty is not 0: NZ([Col])",
        PaletteFormulaWord::Empty => {
            "Type to preview visible rows · ↑ History · [Column]? Templates"
        }
        PaletteFormulaWord::Name => "Calc {0}",
        PaletteFormulaWord::At => "At character {0}: {1}",
        PaletteFormulaWord::Blank => "(blank: {0})",
    }
}

/// 式が読めなかった理由。
const fn fault(word: FormulaFault) -> &'static str {
    match word {
        FormulaFault::Empty => "Type a formula",
        FormulaFault::TooLong => "The formula is too long (up to 1,000 characters)",
        FormulaFault::TooDeep => "Too many nested parentheses or functions (up to 32)",
        FormulaFault::Unexpected => "Unexpected character, or the formula ends too early",
        FormulaFault::UnclosedText => "The text is missing its closing \"",
        FormulaFault::UnclosedColumn => "The column is missing its closing ]",
        FormulaFault::UnknownColumn => "No column has that name (you can also write [#3])",
        FormulaFault::AmbiguousColumn => "More than one column has that name (write [#3] instead)",
        FormulaFault::UnknownFunction => {
            "Unknown function (IF, AND, OR, NOT, ROUND, ROUNDDOWN, ROUNDUP, NZ, LEFT)"
        }
        FormulaFault::Arguments => "Wrong number of arguments",
        FormulaFault::BadNumber => "Not a valid number",
        FormulaFault::Percent => "% can only follow a number, as in 110%",
        FormulaFault::Power => "^ (power) is not supported",
        FormulaFault::Chain => "Comparisons cannot be chained (use AND)",
        FormulaFault::Truth => {
            "A condition (TRUE/FALSE) cannot be a number or text; put a comparison where a condition goes"
        }
        FormulaFault::Compare => {
            "These cannot be compared (text with a number, or text by < and >)"
        }
    }
}

/// 式の結果が空になる理由の呼び名。
const fn blank(word: FormulaBlank) -> &'static str {
    match word {
        FormulaBlank::Empty => "empty cells",
        FormulaBlank::Unreadable => "not a number",
        FormulaBlank::DivideByZero => "divided by zero",
        FormulaBlank::Overflow => "too many digits",
        FormulaBlank::Argument => "bad argument",
    }
}

/// 列の分割と結合の段の文。
const fn columns(word: PaletteColumnsWord) -> &'static str {
    match word {
        PaletteColumnsWord::SplitLiteral => "Text to split at (e.g. - or a space)",
        PaletteColumnsWord::SplitPattern => "Regular expression for where to split (e.g. [-/.])",
        PaletteColumnsWord::SplitWidths => "Widths in characters, separated by commas (e.g. 3,5,2)",
        PaletteColumnsWord::Join => "Text to join with (can be empty)",
        PaletteColumnsWord::SplitHint => {
            "Enter: add columns to the right (original kept) · Tab: {0}"
        }
        PaletteColumnsWord::JoinHint => {
            "Enter adds a column to the right joining the selected ones (originals kept)"
        }
        PaletteColumnsWord::SplitEmpty => "Type to preview how the visible rows will be split",
        PaletteColumnsWord::JoinEmpty => {
            "If you type nothing, the columns are joined with nothing between them"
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
        PaletteHintWord::Print => "Print",
        PaletteHintWord::TryTheme => "Enter to apply · Esc to go back · Trying: {0}",
        PaletteHintWord::TryReopen => "Enter to reopen · Esc to go back · Trying: {0}",
        PaletteHintWord::ExportTurn => {
            "Enter or ← → changes the value · The current file isn't changed"
        }
        PaletteHintWord::ExportChoose => {
            "Enter chooses where to export · The current file isn't changed"
        }
        PaletteHintWord::RoundtripCells => {
            "Cells that may change when read back: {0} (yen sign, overline, etc.)"
        }
        PaletteHintWord::GoToHelp => "Type a row number in digits (1200,3 to pick a column too)",
        PaletteHintWord::GoToRow => "Enter to go to row {0}",
        PaletteHintWord::GoToCell => "Enter to go to row {0} · column {1}",
        PaletteHintWord::Overwrite => {
            "This file already exists. Press Enter again to overwrite, or Esc to cancel"
        }
        PaletteHintWord::SaveHere => {
            "Enter to save under this path (the format and encoding stay the same)"
        }
        PaletteHintWord::ExportHere => "Enter to export ({0})",
        PaletteHintWord::NoMatch => "No {1} matches “{0}”",
        PaletteHintWord::Planned => "“{0}” isn't available yet (planned for a future version)",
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
        PaletteRowWord::RoundtripSave => "Save anyway (characters may change)",
        PaletteRowWord::RoundtripSaveStop => "Cancel saving",
        PaletteRowWord::RoundtripExport => "Export anyway (characters may change)",
        PaletteRowWord::RoundtripExportStop => "Cancel exporting",
        PaletteRowWord::Back => "Back",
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
        PaletteAspectWord::NoteJis => "JIS X 0201/0208 without extensions",
        PaletteAspectWord::FilterDelimiter => {
            "Type to filter, or type a single delimiter (e.g. tab, #)"
        }
        PaletteAspectWord::FilterEncoding => "Type to filter (e.g. sjis, utf8)",
        PaletteAspectWord::FilterQuoting => "Type to filter (e.g. single)",
        PaletteAspectWord::FilterHeader => "Filter by row number (e.g. 2, 2-3)",
        PaletteAspectWord::FilterUnclosed => "Type to filter (e.g. literal)",
        PaletteAspectWord::Encoding => "encoding",
        PaletteAspectWord::Delimiter => "delimiter",
        PaletteAspectWord::Quoting => "quoting rule",
        PaletteAspectWord::HeaderRow => "header row",
        PaletteAspectWord::UnclosedQuote => "unclosed-quote handling",
        PaletteAspectWord::NoteUtf8 => "Standard for most tools",
        PaletteAspectWord::NoteUtf8Bom => "UTF-8 that Excel can open",
        PaletteAspectWord::NoteShiftJis => "Japanese in Windows and Excel",
        PaletteAspectWord::NoteEucJp => "Japanese on older Unix systems",
        PaletteAspectWord::NoteWindows1252 => "Western European Windows",
        PaletteAspectWord::NoteUtf16 => "Excel's Unicode text",
    }
}

/// 書き出しの段の文。
const fn export(word: PaletteExportWord) -> &'static str {
    match word {
        PaletteExportWord::Template => {
            "Select columns on the left in this order and open export settings"
        }
        PaletteExportWord::TemplateRepeated => "Repeated name at position {0}",
        PaletteExportWord::TemplateAmbiguous => "Multiple columns match name {0}",
        PaletteExportWord::TemplateMissing => "No column matches name {0}",
        PaletteExportWord::SaveCount => "Output {0} rows   Added {1}   Deleted {2}",
        PaletteExportWord::SaveOrder => "Source rows reordered",
        PaletteExportWord::SaveSchema => "Columns changed",
        PaletteExportWord::SaveCells => "Changed {0} rows ({1} hidden)   {2} cells",
        PaletteExportWord::SaveExamples => "Source row, column  {0}",
        PaletteExportWord::SaveBreaks => "Source endings {0}   Added rows {1}",
        PaletteExportWord::MatchScope => "All rows including unsaved edits   Left / Right",
        PaletteExportWord::MatchEqual => "Equal",
        PaletteExportWord::MatchChanged => "Changed",
        PaletteExportWord::MatchLeft => "Left only",
        PaletteExportWord::MatchRight => "Right only",
        PaletteExportWord::MatchDuplicate => "Duplicate · review candidates",
        PaletteExportWord::MatchMissing => "Missing key",
        PaletteExportWord::MatchLimit => "Comparison limit exceeded",
        PaletteExportWord::MatchHelp => "Open another table and specify file-order column numbers",
        PaletteExportWord::MatchTotal => "Input rows",
        PaletteExportWord::MatchKeys => "↓ Exceptions   Ctrl+Shift+S CSV",
        PaletteExportWord::MatchJump => "↑↓ Exceptions   ← Left row   → Right row   Tab Field",
        PaletteExportWord::MatchSave => "Create exceptions CSV   Enter / Esc",
        PaletteExportWord::MatchSaved => "Exported",
        PaletteExportWord::MatchFailed => "Cannot export. Existing files are unchanged",
        PaletteExportWord::MatchAdded => "Added row",
        PaletteExportWord::MatchAbsent => "Absent",
        PaletteExportWord::TemplateWait => "Check headers, visible rows and indexing",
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
        PaletteExportWord::Rows => "Rows",
        PaletteExportWord::AllRows => "All · file order",
        PaletteExportWord::Selection => "Selection",
        PaletteExportWord::SelectedColumns => "Columns with header",
        PaletteExportWord::VisibleRows => "Visible · display order",
        PaletteExportWord::Write => "Export in this format…",
    }
}

/// キーの一覧に出す、パレットに無い操作の名前。
const fn key(word: PaletteKeyWord) -> &'static str {
    match word {
        PaletteKeyWord::MoveCursor => "Move the cursor",
        PaletteKeyWord::ExtendSelection => "Extend the selection",
        PaletteKeyWord::Page => "Move by one screen",
        PaletteKeyWord::RowEnds => "Go to the start or end of the row",
        PaletteKeyWord::ExtendClick => "Extend the selection to the clicked cell",
        PaletteKeyWord::AddRange => "Add another range to the selection",
        PaletteKeyWord::Sideways => "Scroll sideways",
        PaletteKeyWord::WheelZoom => "Change the text size",
        PaletteKeyWord::NextTheme => "Try the next theme",
        PaletteKeyWord::PreviousTheme => "Try the previous theme",
        PaletteKeyWord::Palette => "Open the command palette",
        PaletteKeyWord::Cancel => "Cancel or go back",
        PaletteKeyWord::EditCell => {
            "Edit the cell from the end (switch between entry and edit mode)"
        }
        PaletteKeyWord::SwitchTyping => "Switch typing between the cell and the detail pane",
        PaletteKeyWord::ClearCell => "Clear the cell",
        PaletteKeyWord::BreakLine => "Insert a line break in the cell",
        PaletteKeyWord::FillSelection => "Enter the same value in every selected cell",
        PaletteKeyWord::Advance => "Confirm and move right, left, or up",
    }
}

/// 「このアプリについて」の行。
const fn about(word: PaletteAboutWord) -> &'static str {
    match word {
        PaletteAboutWord::License => "Free to use · Modified versions must give credit",
        PaletteAboutWord::Distribution => "Redistribution must be free of charge · No selling",
        PaletteAboutWord::Warranty => "No warranty · NeNe Ledger License 1.0",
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
        PaletteEncodingWord::NoIssues => "No encoding problems found",
        PaletteEncodingWord::PageSummary => {
            "Cells {0}–{1} / {2} · Can't be written: {3} · Changes: {4}"
        }
        PaletteEncodingWord::IssueUnrepresentable => {
            "Row {0} · Column {1} · Can't be written: “{2}” U+{3}"
        }
        PaletteEncodingWord::IssueRoundtrip => {
            "Row {0} · Column {1} · Character changes: “{2}” U+{3}"
        }
        PaletteEncodingWord::FirstPage => "First 100",
        PaletteEncodingWord::PreviousPage => "Previous 100",
        PaletteEncodingWord::NextPage => "Next 100",
        PaletteEncodingWord::LastPage => "Last 100",
        PaletteEncodingWord::ContinueSave => "Continue saving as {0}? (↑ ↓ · Enter to confirm)",
        PaletteEncodingWord::ContinueExport => {
            "Continue exporting as {0}? (↑ ↓ · Enter to confirm)"
        }
        PaletteEncodingWord::HiddenRow => "Row {1}, column {2} is hidden · {0}",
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
            "This is a different character. Make sure it means the same thing"
        }
        PaletteRepairWord::KeepWithUtf8 => {
            "To keep the character, export in another format with UTF-8"
        }
        PaletteRepairWord::ReceiverDiffers => {
            "The recipient's software may show a different character"
        }
        PaletteRepairWord::FirstOnly => "Only the first issue per cell. Recheck before saving.",
        PaletteRepairWord::CopyCandidate => {
            "Ctrl+C copies the suggestion · Press Esc to edit or find and replace"
        }
        PaletteRepairWord::MoveOnly => {
            "Enter only goes to the cell. Press Esc to edit or find and replace"
        }
    }
}

/// 構造の問題の一覧の文。
const fn structure(word: PaletteStructureWord) -> &'static str {
    match word {
        PaletteStructureWord::Columns => "Column count differs from the header",
        PaletteStructureWord::UnclosedQuote => "Unclosed quote",
        PaletteStructureWord::InvalidEncoding => "Bytes not valid in the encoding",
        PaletteStructureWord::TrailingQuote => "Text after a closing quote",
        PaletteStructureWord::Unasked => "The structure will be checked once the index is ready",
        PaletteStructureWord::Counting => "Checking the structure…",
        PaletteStructureWord::Stale => "Another app changed the file. Press F5 to reload",
        PaletteStructureWord::Failed => "The structure couldn't be checked. Reload and try again",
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
        PaletteStructureWord::NoProblems => "No structure problems found",
        PaletteStructureWord::Keys => {
            "Enter: first row · F8 / Shift+F8: next / previous of the same kind"
        }
    }
}

const fn vim_help(word: VimHelpWord) -> &'static str {
    match word {
        VimHelpWord::Search => "Vim  Find a key or action",
        VimHelpWord::Practice => "New to Vim? Try a sample table",
        VimHelpWord::Toggle => "Switch Basic / Vim",
        VimHelpWord::Move => "Move left, down, up, right",
        VimHelpWord::Down => "Down two rows (count first)",
        VimHelpWord::Top => "Go to the first row",
        VimHelpWord::Bottom => "Last row / row number",
        VimHelpWord::Cell => "Visible data row 5, column 5",
        VimHelpWord::Original => "Source row 5 incl. header, col. 5",
        VimHelpWord::Address => "Go to row or end of row range",
        VimHelpWord::Relative => "Down 2 / up 1 / last row",
        VimHelpWord::Ends => "First / last column",
        VimHelpWord::Nonblank => "First / last nonempty cell",
        VimHelpWord::Next => "Next / previous nonempty cell",
        VimHelpWord::Lines => "First value below / above",
        VimHelpWord::Screen => "Screen top, middle, bottom",
        VimHelpWord::Scroll => "Align row at top, center, bottom",
        VimHelpWord::Page => "Half a page down / up",
        VimHelpWord::Find => "Search forward / backward",
        VimHelpWord::Again => "Next / reverse / third hit",
        VimHelpWord::Exact => "Find the exact cell value",
        VimHelpWord::Partial => "Find cells containing the value",
        VimHelpWord::Edit => "Edit at start / end",
        VimHelpWord::Escape => "Commit edit and return to NORMAL",
        VimHelpWord::Replace => "Open Replace",
        VimHelpWord::One => "First A to B in this cell",
        VimHelpWord::All => "All A to B. Confirm the count",
        VimHelpWord::Undo => "Undo / redo",
        VimHelpWord::Mark => "Set mark / return to cell",
        VimHelpWord::Jump => "Older / newer jump",
        VimHelpWord::Scan => "Find X to right / stop before X",
        VimHelpWord::Blank => "Previous / next empty row",
        VimHelpWord::Labels => "Jump by row and column labels",
        VimHelpWord::Task => "Type here using English input",
        VimHelpWord::Type => "Press",
        VimHelpWord::Retry => "Backspace to correct, or click here to clear",
        VimHelpWord::Osaka => "Find Osaka",
        VimHelpWord::Nara => "Change Osaka to Nara. Next we’ll undo it.",
        VimHelpWord::Restore => "Undo to restore Osaka",
        VimHelpWord::Done => "Done! Your table is unchanged",
        VimHelpWord::Intro => "In Vim, letter keys move between cells",
        VimHelpWord::Mode => "Use Vim at bottom left, Basic to go back",
        VimHelpWord::Normal => "In navigation mode letters act as commands",
        VimHelpWord::Safe => "Practice table · Your file is unchanged",
        VimHelpWord::Below => "Move down from Tokyo to Osaka",
        VimHelpWord::Above => "Move up to Tokyo",
        VimHelpWord::Arrow => "Like the arrow key. No Enter needed.",
        VimHelpWord::Twice => "Press 2, then j to move down twice",
        VimHelpWord::First => "Press lowercase g twice",
        VimHelpWord::Slash => "Like Ctrl+F. Type / then the text to find",
        VimHelpWord::Swap => ":s/old/new/ changes the current cell",
        VimHelpWord::Revert => "Like Ctrl+Z, undo the last change",
        VimHelpWord::Quiz => "Your turn · Find Kyoto",
        VimHelpWord::Reveal => "Show a hint",
        VimHelpWord::Demo => "Click for demo",
        VimHelpWord::AgainLesson => "Practise again",
        VimHelpWord::Back => "Back to guide",
    }
}

const fn column_menu(word: ColumnMenuWord) -> &'static str {
    match word {
        ColumnMenuWord::EstimatedDistinct => "Estimated distinct values",
        ColumnMenuWord::KeepFirst => "Keep first, show later copies",
        ColumnMenuWord::KeepLast => "Keep last, show earlier copies",
        ColumnMenuWord::RecheckDuplicates => "Run :duplicates again after editing",
        ColumnMenuWord::ReplaceLimit => "over 1 MiB · Cannot apply",
        ColumnMenuWord::ReplaceSkipped => "Later edits with results over 1 MiB skip this rule",
        ColumnMenuWord::UnreadDates => "Unreadable dates kept as is",
        ColumnMenuWord::TransformEffect => "Also affects future edits · Saving clears undo history",
        ColumnMenuWord::TransformConfirm => "Enter to apply to column · Esc to cancel",
        ColumnMenuWord::TransformPreview => "Would change / all data rows incl. hidden",
        ColumnMenuWord::Text => "Text",
        ColumnMenuWord::Number => "Number",
        ColumnMenuWord::Empty => "Empty cells",
        ColumnMenuWord::Clear => "Clear sort and filters",
        ColumnMenuWord::Prompt => "Type a value to filter",
        ColumnMenuWord::Select => "Select values",
        ColumnMenuWord::Search => "Search values",
        ColumnMenuWord::SelectAll => "Select all",
        ColumnMenuWord::Apply => "Apply",
        ColumnMenuWord::Cancel => "Cancel",
        ColumnMenuWord::Contains => "contains",
        ColumnMenuWord::Equal => "equals",
        ColumnMenuWord::ClearColumn => "Clear column filter",
        ColumnMenuWord::Blank | ColumnMenuWord::BlankRows => "Blank",
        ColumnMenuWord::Limit => "Too many or long values. Type a condition",
        ColumnMenuWord::Scope => "Count · all rows",
        ColumnMenuWord::Summary => "Column summary",
        ColumnMenuWord::Visible => "Visible rows",
        ColumnMenuWord::All => "All rows",
        ColumnMenuWord::DeleteFiltered => "Delete filtered rows · Enter to review count",
        ColumnMenuWord::DeleteCount => "Delete {0} visible rows? Type {0} + Enter · Esc cancels",
        ColumnMenuWord::DeleteLimit => "Filter to a subset first (up to {0} data rows)",
        ColumnMenuWord::SaveVisible => "Copy headers and visible rows in the original format",
        ColumnMenuWord::SaveVisibleLimit => {
            "Filter, sort or hide rows first · 1–{0} visible data rows"
        }
        ColumnMenuWord::ColumnView => "Set how to compare this column · Values stay unchanged",
        ColumnMenuWord::ApplySort => "Use display order · Ctrl+Z undo · Ctrl+S save",
        ColumnMenuWord::ApplySortLimit => "Sort all rows first (up to {0} data rows)",
        ColumnMenuWord::CompareSort => "Compare sort options",
        ColumnMenuWord::Date => "Date",
        ColumnMenuWord::UnreadableLast => "Unreadable values go last",
        ColumnMenuWord::Nonempty => "Non-empty cells",
        ColumnMenuWord::Singletons => "Values appearing once",
        ColumnMenuWord::DuplicateRows => "Duplicate rows",
        ColumnMenuWord::Missing => "Missing",
        ColumnMenuWord::Distinct => "Distinct",
        ColumnMenuWord::Repeated => "Repeated values",
        ColumnMenuWord::Length => "Length",
        ColumnMenuWord::InvalidDates => "Invalid dates",
        ColumnMenuWord::AsNumbers => "View as numbers",
        ColumnMenuWord::Minimum => "Minimum",
        ColumnMenuWord::Top => "Top 5 · Non-empty cells",
        ColumnMenuWord::Maximum => "Maximum",
        ColumnMenuWord::SummaryLimit => "Limit reached · duplicates and frequencies unavailable",
    }
}

const fn validation(word: ValidationWord) -> &'static str {
    match word {
        ValidationWord::NameMissing => "No column is headed “{0}”",
        ValidationWord::NameAmbiguous => "More than one column is headed “{0}”",
        ValidationWord::Moved => "Column {0} → column {1}",
        ValidationWord::CheckedAll => "Checked rows: {0} · OK: {1}",
        ValidationWord::CheckedFiltered => "Checked rows: {0} of {2} · OK: {1}",
        ValidationWord::Preset => "Bundled rules",
        ValidationWord::Verified => "Review date in file",
        ValidationWord::Duplicate => "Duplicate value",
        ValidationWord::HeaderExpected => "Expected header in column {0}",
        ValidationWord::HeaderActual => "Current header",
        ValidationWord::OutsideCp932 => "Outside CP932 · U+{0}",
        ValidationWord::Emoji => "Contains emoji",
        ValidationWord::Unchecked => "Not checked yet",
        ValidationWord::NoCheckRow => "Select a row in the check results",
        ValidationWord::Review => "Review first · Enter to check · Esc to cancel",
        ValidationWord::Saved => "Checks saved",
        ValidationWord::Exists => "File exists. Move or rename it first",
        ValidationWord::NoRules => "Run :check first",
        ValidationWord::BadFile => "Invalid rule or column number",
        ValidationWord::BadVersion => "Unsupported check file",
        ValidationWord::FileLimit => "Check files must be at most 1 MiB",
        ValidationWord::ReadFailed => "Cannot read checks",
        ValidationWord::WriteFailed => "Cannot save checks",
        ValidationWord::Check => "Check column",
        ValidationWord::Required => "Required",
        ValidationWord::Digits => "3 ASCII digits",
        ValidationWord::Trim => "No outer whitespace",
        ValidationWord::Combined => "Required, 3 digits, no spaces",
        ValidationWord::Missing => "Required field missing",
        ValidationWord::Blank => "Required field empty",
        ValidationWord::Space => "Outer whitespace",
        ValidationWord::Number => "Non-ASCII digit or other character",
        ValidationWord::Characters => "More than {0} characters",
        ValidationWord::Width => "Width exceeds {0} (full-width counts as 2)",
        ValidationWord::OutsideJis0201 => "Outside JIS X 0201 · U+{0}",
        ValidationWord::Pattern => "Does not match the pattern",
        ValidationWord::NotListed => "Value is outside the allowed list",
        ValidationWord::UnreadableNumber => "Invalid number",
        ValidationWord::UnreadableDate => "Invalid date",
        ValidationWord::HalfKana => "Contains half-width kana",
        ValidationWord::CheckKana => "Check for half-width kana",
        ValidationWord::Length => "Expected {0} ASCII digits",
        ValidationWord::Corrected => "Corrected",
        ValidationWord::Previous => "Last check",
        ValidationWord::Hidden => "Hidden",
    }
}

/// 検査の結果を 2 つのファイルに書き出す段の文（ADR 0053）。
const fn split(word: PaletteSplitWord) -> &'static str {
    match word {
        PaletteSplitWord::Confirm => {
            "Write two files next to the original   Enter write / Esc cancel"
        }
        PaletteSplitWord::Counts => "Total {0} rows = out of scope {1} + OK {2} + needs review {3}",
        PaletteSplitWord::OkFile => "OK rows → {0}",
        PaletteSplitWord::ReviewFile => "Rows to review → {0}",
        PaletteSplitWord::Done => "Wrote both files",
        PaletteSplitWord::NoCheck => "Run a check first (:check …)",
        PaletteSplitWord::NoFile => "This table has no file yet. Save it with a name first",
        PaletteSplitWord::Exists => "{0} already exists. Nothing was written",
        PaletteSplitWord::NoSpace => "Not enough free space. Nothing was written",
        PaletteSplitWord::Cancelled => "Cancelled. Nothing was written",
        PaletteSplitWord::Changed => {
            "The original file changed outside the app. Nothing was written"
        }
        PaletteSplitWord::Unwritable => "Could not write. Nothing was written",
        PaletteSplitWord::Unrepresentable => {
            "Some values cannot be written in the original encoding. Nothing was written"
        }
        PaletteSplitWord::Incomplete => "Incomplete: {0} was created, but {1} was not",
        PaletteSplitWord::Recounted => {
            "The counts changed. Nothing was written. Check the new counts and press Enter to write"
        }
        PaletteSplitWord::Undecodable => {
            "Row {0} has bytes that cannot be read in this encoding. Nothing was written"
        }
        PaletteSplitWord::ConfirmRecord => {
            "Write three files next to the original   Enter write / Esc cancel"
        }
        PaletteSplitWord::RecordFile => "Run record → {0}",
        PaletteSplitWord::RecordRecipe => "Recorded recipe: {0}",
        PaletteSplitWord::RecordFormula => "Recorded formula: “{0}” = {1}",
        PaletteSplitWord::RecordConditions => "Recorded conditions: {0}",
        PaletteSplitWord::RecordUnsaved => {
            "The original's SHA-256 covers the saved file, not the unsaved edits"
        }
        PaletteSplitWord::DoneRecord => "Wrote all three files",
        PaletteSplitWord::ListJoin => "{0}, {1}",
    }
}

/// 書き出しの段の集計の文。
const fn sum(word: PaletteSumWord) -> &'static str {
    match word {
        PaletteSumWord::Line => "{0} [{1}]  {2}",
        PaletteSumWord::LineBare => "{0}  {1}",
        PaletteSumWord::UnitMarked => "{0} {1}",
        PaletteSumWord::NoUnit => "no unit",
        PaletteSumWord::Passed => "OK {0} (rows: {1})",
        PaletteSumWord::PassedExcluded => "OK {0} (rows: {1}, left out: {2})",
        PaletteSumWord::Flagged => "Needs review {0} (rows: {1})",
        PaletteSumWord::FlaggedExcluded => "Needs review {0} (rows: {1}, left out: {2})",
        PaletteSumWord::Both => "{0} · {1}",
        PaletteSumWord::Uncountable => "cannot be calculated",
        PaletteSumWord::Syntax => {
            "Write it as :check-split sum 4; sum 6 by 5; record (columns 1…{0})"
        }
        PaletteSumWord::NoColumn => {
            "There is no column {0}. Columns are 1…{1} (:check-split sum 4; sum 6 by 5; record)"
        }
        PaletteSumWord::TooManyUnits => {
            "{0} has more than 20 units. Check the by column. Nothing was written"
        }
        PaletteSumWord::Rule => "Rules for {0}: {1}",
        PaletteSumWord::OkClass => "OK",
        PaletteSumWord::ReviewClass => "Needs review",
        PaletteSumWord::Ruled => {
            "{0} {1} (used: {2}, zero: {3}; left out: blank {4}, not measured {5}, not a number {6})"
        }
        PaletteSumWord::RuledZeroed => {
            "{0} {1} (used: {2}, zero: {3}, blank counted as 0: {4}; left out: not measured {5}, not a number {6})"
        }
        PaletteSumWord::Round => {
            "Write rounding with all three words: round places half|down|up each|total (places -38…10)"
        }
        PaletteSumWord::Repeated => "Write {0} only once in a sum clause",
        PaletteSumWord::Rate => {
            "Write conversion as rate unit=rate,… to unit, together with by. Rates are decimals greater than 0"
        }
        PaletteSumWord::RepeatedUnit => {
            "Write each unit only once. The to unit has rate 1, so leave it out of rate"
        }
        PaletteSumWord::Name => {
            "Names cannot contain ; or control characters. Put names with spaces, commas, = or \" in \"…\""
        }
        PaletteSumWord::SameSum => "Column {0} is summed twice without rules. Write it once",
    }
}

/// 前の実行の記録と比べる段の文（ADR 0054 の決定 7）。
const fn compare(word: PaletteCompareWord) -> &'static str {
    match word {
        PaletteCompareWord::Same => "The results are the same as before",
        PaletteCompareWord::SourceChanged => "The source file has changed",
        PaletteCompareWord::CountsSame => "The counts and totals are the same",
        PaletteCompareWord::UnsavedNow => {
            "The difference may come from unsaved edits in the current table"
        }
        PaletteCompareWord::UnsavedBefore => {
            "The difference may come from unsaved edits when the record was made"
        }
        PaletteCompareWord::UnsavedBoth => {
            "The difference may come from unsaved edits, both when the record was made and now"
        }
        PaletteCompareWord::Unexplained => "The same input and conditions gave different results",
        PaletteCompareWord::MadeDifferently => {
            "The recipe or a formula differs from before, which may explain the different results"
        }
        PaletteCompareWord::Versions => "App version: before {0} → now {1}",
        PaletteCompareWord::OtherConditions => {
            "Compared with the record's conditions, not the check on screen"
        }
        PaletteCompareWord::Conditions => "Recorded conditions: {0}",
        PaletteCompareWord::Totals => "Recorded totals: {0}",
        PaletteCompareWord::Change => "{0}: {1} → {2}",
        PaletteCompareWord::Unknown => "Item unknown to this version {0}: {1}",
        PaletteCompareWord::NoFile => {
            "A table without a file cannot be compared. Save it with a name first"
        }
        PaletteCompareWord::NotRecord => "{0} is not a run record. Nothing was compared",
        PaletteCompareWord::BadRow => {
            "Line {1} of {0} is not a key and a value. Nothing was compared"
        }
        PaletteCompareWord::MissingKey => "{0} has no item {1}. Nothing was compared",
        PaletteCompareWord::RepeatedKey => "{0} has item {1} twice. Nothing was compared",
        PaletteCompareWord::BadValue => {
            "The value of item {1} in {0} cannot be read. Nothing was compared"
        }
        PaletteCompareWord::Version => {
            "{0} is record format version {1}, which this app cannot compare"
        }
        PaletteCompareWord::Inapplicable => {
            "The recorded conditions or totals do not fit the current table. Nothing was compared"
        }
        PaletteCompareWord::TooLarge => {
            "{0} is larger than 1 MiB and was not read. Nothing was compared"
        }
        PaletteCompareWord::Unreadable => "{0} could not be read. Nothing was compared",
        PaletteCompareWord::Cancelled => "Comparison cancelled",
        PaletteCompareWord::Changed => {
            "The source file changed outside the app. Nothing was compared"
        }
    }
}

/// 前の実行の記録と比べる段に出す、記録の項目の呼び名と値。
const fn run_item(word: PaletteRunItemWord) -> &'static str {
    match word {
        PaletteRunItemWord::RecipeName => "Applied recipe name",
        PaletteRunItemWord::RecipeVersion => "Applied recipe format version",
        PaletteRunItemWord::RecipeSha256 => "Applied recipe SHA-256",
        PaletteRunItemWord::RecipeChanged => "Changes after applying the recipe",
        PaletteRunItemWord::Formula => "Formula of formula column {0} “{1}”",
        PaletteRunItemWord::SourceName => "Source file name",
        PaletteRunItemWord::SourceBytes => "Source file size (bytes)",
        PaletteRunItemWord::Unsaved => "Unsaved edits",
        PaletteRunItemWord::Conditions => "Check conditions",
        PaletteRunItemWord::Scope => "Scope",
        PaletteRunItemWord::Totals => "Totals",
        PaletteRunItemWord::RowsTotal => "All rows",
        PaletteRunItemWord::RowsOutside => "Rows out of scope",
        PaletteRunItemWord::RowsOk => "OK rows",
        PaletteRunItemWord::RowsReview => "Rows needing review",
        PaletteRunItemWord::Fault => "Faults in {0} ({1})",
        PaletteRunItemWord::Column => "column {0} “{1}”",
        PaletteRunItemWord::ColumnUnit => "{0} [{1}]",
        PaletteRunItemWord::SumTotal => "{1} total of {0}",
        PaletteRunItemWord::SumRows => "{1} rows summed in {0}",
        PaletteRunItemWord::SumExcluded => "{1} rows left out in {0}",
        PaletteRunItemWord::ClassOk => "OK",
        PaletteRunItemWord::ClassReview => "needs review",
        PaletteRunItemWord::Yes => "yes",
        PaletteRunItemWord::No => "no",
        PaletteRunItemWord::ScopeAll => "all rows",
        PaletteRunItemWord::ScopeFiltered => "filtered rows",
        PaletteRunItemWord::Absent => "(none)",
        PaletteRunItemWord::ReasonDigits => "digit count",
        PaletteRunItemWord::ReasonCharacters => "character limit",
        PaletteRunItemWord::ReasonWidth => "width limit",
        PaletteRunItemWord::ReasonJis0201 => "outside JIS X 0201",
        PaletteRunItemWord::ReasonCp932 => "not in CP932",
        PaletteRunItemWord::SumZero => "{1} zero values in {0}",
        PaletteRunItemWord::SumBlank => "{1} blank values in {0}",
        PaletteRunItemWord::SumBlankZero => "{1} blanks counted as 0 in {0}",
        PaletteRunItemWord::SumUnmeasured => "{1} not-measured values in {0}",
        PaletteRunItemWord::SumUnreadable => "{1} values not read as numbers in {0}",
        PaletteRunItemWord::SumClause => "{0} (sum clause {1})",
    }
}

/// 版付きの手順（レシピ）を確かめ・当て・保存する段の文（ADR 0052）。
const fn procedure(word: PaletteProcedureWord) -> &'static str {
    match word {
        PaletteProcedureWord::LoadReady => {
            "Procedure checked. The table is unchanged. Press Enter again to apply (Esc to stop)"
        }
        PaletteProcedureWord::ResetDisplay => {
            "The current filter, sort, hidden rows and column order are cleared first"
        }
        PaletteProcedureWord::SaveReady => {
            "This procedure will be written to a new file. Press Enter again to write (Esc to stop)"
        }
        PaletteProcedureWord::Step => "Step {0}: {1}",
        PaletteProcedureWord::Column => "\"{0}\" → column {1}",
        PaletteProcedureWord::AddColumns => "Adds columns to all {0} rows",
        PaletteProcedureWord::Counting => "Counting rows…",
        PaletteProcedureWord::Shown => "{0} rows shown, {1} excluded (of {2})",
        PaletteProcedureWord::Checked => "{1} of {0} checked rows need review",
        PaletteProcedureWord::CountLater => {
            "Uses a formula column, so rows are counted when applying"
        }
        PaletteProcedureWord::MatchLater => {
            "Matches with the other table; rows are counted when applying"
        }
        PaletteProcedureWord::Output => "Planned output: {0}",
        PaletteProcedureWord::NoOutput => {
            "No output step written (nothing has been exported from this table yet)"
        }
        PaletteProcedureWord::Saved => "Procedure saved",
        PaletteProcedureWord::Applied => {
            "Procedure applied. One Ctrl+Z removes the formula columns"
        }
        PaletteProcedureWord::OutputReady => "Press Enter to run the export command in the field",
        PaletteProcedureWord::Cancelled => "Stopped. The table is as it was before applying",
        PaletteProcedureWord::Stopped => {
            "Stopped at step {0}: {1}. The table is as it was before applying"
        }
        PaletteProcedureWord::Changed => "The table changed outside the app",
        PaletteProcedureWord::Unapplied => "Could not apply to the table",
    }
}

/// 手順を読まない・当てない理由（ADR 0052）。
const fn procedure_fault(word: PaletteProcedureFaultWord) -> &'static str {
    match word {
        PaletteProcedureFaultWord::NotProcedure => {
            "{0} is not a procedure file (line 1 is not NeNe Ledger procedure 1)"
        }
        PaletteProcedureFaultWord::Version => {
            "{0} is procedure version {1}, which this app cannot read"
        }
        PaletteProcedureFaultWord::Unknown => "Cannot read this line: {0}",
        PaletteProcedureFaultWord::Number => {
            "Columns are written by heading name, not by number: {0}"
        }
        PaletteProcedureFaultWord::Missing => "No column has the heading \"{0}\"",
        PaletteProcedureFaultWord::Ambiguous => "More than one column has the heading \"{0}\"",
        PaletteProcedureFaultWord::Repeated => "This kind of step can be written only once",
        PaletteProcedureFaultWord::NameTaken => {
            "The formula column name \"{0}\" is already a heading"
        }
        PaletteProcedureFaultWord::Formula => "Cannot read the formula: {0}",
        PaletteProcedureFaultWord::NoHeader => {
            "Applies only to a table with exactly one header row"
        }
        PaletteProcedureFaultWord::NoOther => {
            "The other table to match is not open. Open two tables side by side first"
        }
        PaletteProcedureFaultWord::NeedsChecks => "Writing two files needs a checks step",
        PaletteProcedureFaultWord::ReadOnly => "Cannot add formula columns to a read-only table",
        PaletteProcedureFaultWord::Busy => {
            "The table is still loading or being edited. Wait a moment, then press Enter"
        }
        PaletteProcedureFaultWord::Empty => "{0} has no steps",
        PaletteProcedureFaultWord::NothingToSave => {
            "There is nothing to save yet. Run a check, filter, sort, formula column, comparison or export first"
        }
        PaletteProcedureFaultWord::Extension => "Procedure file names end in .nlrecipe",
        PaletteProcedureFaultWord::TooLarge => "{0} is larger than 1 MiB and was not read",
        PaletteProcedureFaultWord::Unreadable => "Could not read {0}",
        PaletteProcedureFaultWord::Exists => "{0} already exists and was not replaced",
        PaletteProcedureFaultWord::Unwritable => "Could not write {0}",
        PaletteProcedureFaultWord::Unsupported => {
            "{0} on screen cannot be written as a procedure. Nothing was saved"
        }
        PaletteProcedureFaultWord::FormulaRows => "Cannot add the formula column. {0}",
        PaletteProcedureFaultWord::NoRowsLeft => {
            "No rows are left after the row conditions, so the column order cannot be applied"
        }
        PaletteProcedureFaultWord::OutputScope => {
            "The export range {0} needs a step to build it (visible: a check, filter or sort; selection: a column order)"
        }
    }
}

/// 複数の列でまとめて集計する段の文（ADR 0055 の決定 2）。
const fn group(word: PaletteGroupWord) -> &'static str {
    match word {
        PaletteGroupWord::Syntax => {
            "Syntax: :group by 2, 3 month; sum 5 (1–8 group columns, columns 1…{0}, dates take year|month|day)"
        }
        PaletteGroupWord::NoColumn => {
            "There is no column {0}. Columns are 1…{1} (:group by 2, 3 month; sum 5)"
        }
        PaletteGroupWord::Scope => "Scope: {0} · {1} of {2} rows · {3} groups",
        PaletteGroupWord::ScopeAll => "all rows",
        PaletteGroupWord::ScopeShown => "shown rows (filtered)",
        PaletteGroupWord::Export => "Write to {0}  ↵",
        PaletteGroupWord::Confirm => {
            "This creates {0} ({1} groups, {2} rows). Press Enter again to write"
        }
        PaletteGroupWord::Exists => "{0} already exists. It is not replaced",
        PaletteGroupWord::Written => "Wrote {0} ({1} rows)",
        PaletteGroupWord::Failed => "Could not write {0}. Nothing was created",
        PaletteGroupWord::Entry => "{0}  —  {1} rows  ↵",
        PaletteGroupWord::Blank => "(blank)",
        PaletteGroupWord::Missing => "(no cell)",
        PaletteGroupWord::Unreadable => "(not a date)",
        PaletteGroupWord::Sum => {
            "total {0} · average {1} (used {2}, of which zero {3} · excluded: blank {4}, unmeasured {5}, not a number {6})"
        }
        PaletteGroupWord::SumZeroed => {
            "total {0} · average {1} (used {2}, of which zero {3}, blanks counted as 0 {4} · excluded: unmeasured {5}, not a number {6})"
        }
        PaletteGroupWord::NoAverage => "none",
        PaletteGroupWord::TooManyGroups => {
            "More than 10,000 groups. Use fewer group columns or filter first. No result is shown"
        }
        PaletteGroupWord::TooManyUnits => {
            "{0} has more than 20 units in one group. Check the by column. No result is shown"
        }
        PaletteGroupWord::Stale => {
            "The table changed after counting. These counts are not for the current table. Press Enter to count again"
        }
        PaletteGroupWord::NoRows => "There are no rows to count",
    }
}
