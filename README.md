# NeNe Ledger

A CSV / TSV editor for Windows and X11. Rust, no UI toolkit. Fast on huge files, and it never changes your data on its own.

> **Windows downloads (2026-12-20)** — [Microsoft Store **1.6.0**](https://apps.microsoft.com/detail/9NWL80964HVB) (free) · [GitHub ZIP **1.4.0**](https://github.com/hideyukiMORI/nene-ledger/releases/tag/v1.4.0)
>
> Version 1.7.0 was submitted to the Store on 2026-12-20 and is in certification. Until it is published, the Store installs 1.6.0. See [feature status](docs/FEATURES.md) for what is confirmed and what remains, and [quality gates](docs/QUALITY_GATES.md) for the checks in effect.

## Download (Windows)

1. Install **[NeNe Ledger from the Microsoft Store](https://apps.microsoft.com/detail/9NWL80964HVB)**. The Store signs the package, so SmartScreen does not warn, and updates and uninstalling are handled by the Store.
2. Start it and choose a file (`Ctrl+O` opens another one), or use **Open with** on a `.csv`, `.tsv` or `.tab` file.
3. The **≡** button in the title bar (or `Ctrl+Shift+P` / `F1`) opens the command palette, with the key list and **About** (version and license). Commands can be searched by their names in the language shown; type `language` to change the display language.

For a portable installation, download the [Windows x64 ZIP and SHA-256 checksum](https://github.com/hideyukiMORI/nene-ledger/releases/tag/v1.4.0). Extract the ZIP and run `nene-ledger.exe`. The ZIP build is unsigned, so Windows may show a SmartScreen warning. The ZIP is older than the Store version: it does not have the split view, file matching or the save summary.

Release notes (in Japanese):

| Version | Published | Main changes |
| --- | --- | --- |
| [1.7.0](docs/release/1.7.0.md) | In Store certification | Grouped totals, checked rows split into two files with a run record, saved procedures |
| [1.6.0](docs/release/1.6.0.md) | 2026-12-16, Store only | Matching two files by key, a summary of changes before saving |
| [1.5.0](docs/release/1.5.0.md) | Not released separately, included in 1.6.0 | Split view, two files side by side |
| [1.4.0](docs/release/1.4.0.md) | 2026-12-15 | Hidden rows, totals for visible rows, column checks, full screen |
| [1.3.0](docs/release/1.3.0.md) | 2026-12-15 | Calculated columns and reusable formulas |
| [1.2.0](docs/release/1.2.0.md) | 2026-12-13 | Jump labels, optional cursor animation |
| [1.1.0](docs/release/1.1.0.md) | 2026-12-13 | Sorting and filtering from the column headings, optional Vim keys |
| [1.0.0](docs/release/1.0.0.md) | 2026-12-09 | First Store release |

## Core features

- **Huge files, at once.** A 1 GB / 12-million-row CSV shows its first screen immediately; the row index is built in the background. Delimiter, encoding (UTF-8, Shift_JIS, UTF-16, EUC-JP and others) and line endings are detected and can be changed from the palette, with a preview of the first rows. A reading you confirmed is remembered for that file.
- **Your data stays as it is.** `00123` stays `00123`; dates, long numbers and exponents are never reinterpreted. On a normal save, rows unaffected by edits or row/column changes are written back byte for byte.
- **Edit and save.** Edit cells (type, F2, double-click, IME), or edit long values in the detail pane like a formula bar (`F6` switches typing between the cell and the pane). Insert, remove, duplicate and drag rows and columns, split and join columns, rename a column from its header, edit a row as raw text, undo and redo, save in the background with progress and `Esc` to cancel, *Save As*, and a new blank table (`Ctrl+N`).
- **Encodings, checked before saving.** A list of characters that cannot be represented, or that change when read back (Shift_JIS, EUC-JP), with jumps to each place; a save with read-back changes waits for your confirmation. Export to another encoding or delimiter as a separate file.
- **Paste, cut and copy.** Paste a multi-cell range from Excel (rows and columns are added past the edge; one `Ctrl+Z` undoes it). Cut (`Ctrl+X`) empties the source when you paste. Copy goes out as TSV and as HTML marked as text, so leading zeros are less likely to be dropped by the receiving app.
- **Find and replace.** `Ctrl+F` finds in the shown values and marks the matches (full-/half-width and case folded by default; 1 GB to the last row in about 1.6 s, in parallel). `Ctrl+H` replaces one by one, or all at once after showing the count and the terms — cells where only a part of the value changes are flagged — as one undo step. Select a column or a range of cells first to find and replace only there. `Alt+R` switches to regular expressions; `$1` keeps the original characters.
- **Broken rows are visible.** Rows whose number of cells differs from the header are marked and counted in the status line; structural problems (wrong cell count, unclosed quotes and others) are listed and can be walked by kind, and `F8` / `Shift+F8` jumps to the next / previous one. You can correct a broken row in its original text. Missing cells are drawn apart from empty cells.
- **Sort and filter.** From the arrow in a column heading, or with a query in the palette (below). The file itself keeps its row order.
- **Compare and check.** Two positions in one table or two files side by side, matching by key with a list of exceptions, and column checks for required values, length, dates, duplicates and more.
- **Move fast.** Jump labels on the row numbers and column headings take you to any visible cell in two or three keys; optional Vim keys (below); an optional animation shows where the cursor went.
- **Look.** Six interface languages (Japanese, English, Simplified Chinese, Traditional Chinese, Korean, Spanish), frozen columns, column reordering, a resizable detail pane, sum and count of the selection, 125 colour themes, zoom, high contrast.

A row-by-row preview for replace-all remains open. Interface text other than Japanese has not been checked by native speakers.

Bugs and ideas: [GitHub Issues](https://github.com/hideyukiMORI/nene-ledger/issues).

## New in 1.7.0 (in Store certification)

Open the command palette with **F1** and type the command or its name. Column numbers start at 1 in file order.

- **Grouped totals.** `:group by 3; sum 6` lists the row count, sum and average of column 6 for each value in column 3. Combine up to eight columns, and group dates with `:group by 2, 3 month; sum 5`. Press Enter to see the rows of a group and Esc to go back. The result can be written to a new `*.group.csv`. Rounding, unit conversion and the treatment of blanks are explicit options; without them, values are not rounded or converted.
- **Split checked rows into two files.** After a column check, write the rows that pass to `*.ok.csv` and the rows that need review, with reasons, to `*.review.csv`. `:check-split sum 4 by 3; record` also writes `*.run.csv` with hashes, conditions, counts and totals, which a later run can be compared with. Existing files are never replaced.
- **Saved procedures.** Save the formulas, checks, filters, sorting, column order, matching and export settings of the current table as a text file (`.nlrecipe`) and apply them to next month's table. Columns are found by header name. If a header is missing or repeated, nothing is changed. You review the steps and counts before applying.
- **Smaller changes.** Drag the line between two panes to resize them. With whole columns selected, `Ctrl+Shift+Insert` adds columns to the right.

Grouped totals stop at 10,000 groups. See the [release notes](docs/release/1.7.0.md) (Japanese) for examples and limits.

## Feature guide

Everything here works in the Store version 1.6.0 unless marked 1.7.0. The GitHub ZIP is 1.4.0, so items marked 1.5.0 or later are not in it.

- **Choose a Shift_JIS mapping.** The default Japanese Shift_JIS option is CP932. For the historical JIS X 0201/0208 mapping, press F1, choose **Reopen with a different encoding**, type `jis0208`, review the preview and press Enter. For export choose **Shift_JIS（JIS X 0201/0208）**. This excludes CP932 extensions. Some fonts show similar glyphs for the yen sign (5C) and backslash (81 5F). Overline is 7E. See [the nine differences](docs/adr/0015-encodings-with-encoding-rs.md). Remembering a JIS choice updates the reading settings to version 2, which older builds cannot load.
- **Filter by value and count.** Open a column heading’s arrow and choose **Select values**. Counts include all data rows, even hidden and filtered rows, and reflect unsaved edits. Blank fields count separately from missing cells, which do not appear in the list. Use ↑ and ↓ to move and Enter to toggle a choice. Choose **Apply** to keep any checked value together with filters on other columns. **Select all** applies to the current search results. Press Esc to cancel. If the list exceeds 10,000 values, 4,096 UTF-8 bytes per value or 1 MiB of distinct text, use a typed condition instead.
- **Formula availability.** Creating a formula column and importing formulas require a completed index and at most 100,000 total rows including headers and preamble. Clear sorting, filters and manual hides first. Ledger checks before opening the formula field or reading a formula file.
- **Compare sort options.** Choose this item in a column heading’s menu to check how many visible, non-empty values can be read as text, numbers or year-first dates. Each method is tested separately, so a value like `20230101` can count as both a number and a date. Choose ↑ or ↓ to sort. Unreadable values go last in either direction. Esc cancels the comparison. The original text and save order stay unchanged.
- **Check a column.** Open the header menu and choose **Column summary**. Select the first line to switch between visible and all data rows. Distinct values, duplicates and character lengths exclude blank and missing cells. Choose **Duplicate rows**, **Values appearing once** or **Blank** to filter this column while keeping other filters and manual hides. Use Clear column filter to remove the condition. Select a top-five value to filter by its exact text. The percentage uses non-empty cells in the current scope. Ties use text order, so `001` and `1` are distinct. A quoted label can show a line break as `\n`. If the list exceeds its limits, the summary labels the estimated number of distinct values (HyperLogLog). The top five, duplicate and singleton counts and their filters are unavailable.
- **Column preferences.** Use `:as 2 num` or `:as 2 date` to open the second column’s summary as numbers or dates. The date summary shows the earliest and latest readable dates and times. Dates without a time count as midnight. Select the valid or invalid count to filter that column. Blank and missing cells are excluded from both counts. Return to the text summary without losing the preference, or reset it with `:as 2 text`.
- **View as numbers.** In **Column summary**, choose **View as numbers** to see the numeric count, minimum, maximum, sum, average, median and quartiles. Q1 and Q3 are the medians of the lower and upper halves, excluding the middle value for odd counts. For one number all three equal that number. Even counts use the exact midpoint or show overflow. Above 1,048,576 readable numbers, the column summary labels the median and quartiles as estimates (t-digest). Input order and large gaps can affect them. The histogram is unavailable, and estimates are omitted if arithmetic fails. Other totals continue. The first line switches between visible and all rows. The fraction and percentage show how many non-empty values can be read as numbers. A dash means there are no non-empty values. Choose the numeric or non-numeric count to replace this column’s filter. Other columns and manual hides still apply. Blank, missing and non-numeric cells are counted separately and excluded from the average. An average is rounded to six decimal places. No numbers and overflow are shown separately from zero. This view leaves the original spelling of codes like `001` intact. Choose **Column summary** to return.
- **Histogram.** Scroll to the end of **View as numbers**. Four equal intervals span the minimum to the maximum. Each bar shows the count relative to the busiest interval, with the exact count on the right. An internal boundary belongs to the next interval. The last interval includes the maximum. Equal values share a single bar. If an exact boundary cannot be represented, the histogram reports overflow.
- **Export visible rows.** After sorting, filtering or hiding rows, choose Export in F1 and change the row scope to Visible. The new file includes headers and edits in display order, including matching rows off screen. The default export and Ctrl+S keep all rows in source order.
- **Export a selection.** After indexing finishes, select a single rectangle and open Export in F1. Move left on Rows to choose Selection. The dimensions show output rows × columns. A rectangle contains just the selected cells in display order. Missing fields become empty. Select whole columns with Ctrl+Space to include the headers and all visible rows. Separate selections cannot be exported together.
- **Check product codes.** In the column menu, choose the column check and a rule to narrow the current results. The status bar shows the original row, column and first problem. Corrected records stay in the list until you recheck. Manually hidden matches count toward the total. Use `:show all` to reveal them. Esc stops a running check.
- **Compare two views** (1.5.0). Press F1 and choose **Split side by side** or **Split top and bottom**. Click a pane or choose **Switch panes**. The two views share edits, undo, sorting and filters, with separate selections. Choose **Toggle synchronized scrolling** to scroll together (↕). **Close this pane** keeps the other view open.
- **Compare two files** (1.5.0). Choose **Open another file in the other pane…**. On X11, drop the file onto the split window. Each file has its own undo history. Copy from one pane and paste into the other. Save affects the active file (▶). A dot (●) marks unsaved changes.
- **Full screen.** Press F11 or choose **Toggle full screen** in the command palette. Repeat to restore the previous window, including its maximized state. On X11 this requires a window manager that supports EWMH full screen.
- **X11 window controls.** Alt+F9 minimizes, Alt+F10 toggles maximization and Alt+F4 closes the window. Desktop shortcuts take priority. Minimizing and maximizing require a supporting window manager. Alt+Space or a right-click on the title bar requests the window menu on desktops supporting `_GTK_SHOW_WINDOW_MENU`.
- **Insert blank rows below.** Press `Ctrl+Shift+Insert` to add one row under the current cell or as many rows as you selected. From 1.7.0, with whole columns selected it adds columns to the right instead. To set a count, use the F1 commands below. Undo reverses each insertion in one step. Clear sorting, filters and hidden rows before inserting.
- **Enter records across rows.** In Basic mode, use Tab to move from B2 through C2 to D2. Press Enter to commit D2 and move to B3. Shift+Tab can retrace the row. Arrow keys, a click or Esc end the sequence. On the last row, Enter commits without adding a row.
- **Check a column total.** Click a column heading or press `Ctrl+Space` in a cell. The status bar names the column and shows the row scope, numeric count and sum. After filtering or sorting, press `Ctrl+Space` again with one whole column selected to switch between visible rows and all rows. This changes only the total. If you stop the calculation with Esc, press Ctrl+Space to retry the same scope. Copy still uses the visible rows. The all-rows switch requires a finished index and unchanged row and column structure. Unsaved edits count and header rows do not. A column without numbers is marked separately from a sum of zero.

Open the command palette with **F1**, type a command and press Enter.

| Command | Result |
| --- | --- |
| `:transform 2 upper` | Preview changes in column 2 across all data rows, including hidden rows and unsaved edits. Press Enter to see the count and first difference. Press Enter again to apply or Esc to cancel. Other rules are `lower`, `first` (uppercase only the first character), `trim` (outer whitespace) and `compact` (collapse runs of ASCII spaces). Rules also affect later edits in the column. Undo removes one rule at a time. Saving with active rules clears undo history. |
| `:transform 2 wide` | Convert printable ASCII including spaces and half-width Japanese kana to full width. Use `narrow` for the reverse direction. Kana use the same mappings and voiced combinations as Find. Circled numbers and other compatibility characters stay as written. |
| `:transform 2 remove U+200B` | Remove only the specified invisible character, such as a zero-width space. Use four hex digits for a character marked in the grid. Other characters, including joiners, remain unless explicitly selected. |
| `:transform 2 replace old,new` | Replace every exact match, respecting case and character width. Supply two CSV fields (up to 4096 UTF-8 bytes together, including CSV punctuation). Use `"A,B",C` to match a comma or `old,` to delete matches. Quote leading spaces. |
| `:transform 2 regex x([0-9]+),ID-$1` | Use a regular expression and capture references. Empty matches are ignored. Both replacement commands block confirmation if any matched cell would exceed 1 MiB in UTF-8. Later edits that would exceed this limit skip that rule for that cell. |
| `:transform 2 date dmy iso` | Read day/month/year (`dmy`), month/day/year (`mdy`) or year-first only (`ymd`). All three accept year-first dates. Choose `iso` (2026-02-01), `slash` (2026/02/01), `compact` (20260201) or `jp` (2026年2月1日). Time and outer spaces stay intact. The preview counts unreadable dates and keeps them unchanged. Empty and missing cells are excluded from that count. |
| `:calc` | Select a range or column first. Use ↑ or ↓ to pick SUM, AVERAGE, COUNT (numbers), COUNTA (non-empty cells), COUNTBLANK (empty cells), MIN or MAX. Ctrl+C copies the value. Press Esc, select a destination and paste. Missing fields are excluded. AVERAGE rounds to six decimal places. Check the non-numeric count and the row scope before copying. |
| `:calc more` | Once the selection totals are ready, press Enter to calculate MEDIAN (up to 1,048,576 numbers) and COUNTUNIQUE (distinct non-empty strings, up to 10,000 kinds, 4,096 bytes each and 1 MiB total). Leading zeros and case count. Missing fields are skipped. A limit on one result still allows the other. |
| `:calc sum 2`, `:calc average -1` | Round the sum or the exact average to −38 through 10 places. Negative places round to tens, hundreds, etc. ROUND rounds ties away from zero, ROUNDDOWN toward zero and ROUNDUP away from zero. Select a result and press Ctrl+C. |
| `:as 2 num` | Set the comparison for column 2 while the table stays open. Choose `text` (default), `num` or `date` (year first). Enter `:as 2` to check it. Short forms such as `:sort 2 desc`, `:filter 2 >= 10` and `:any 2 = 2` use that choice. An explicit method overrides it for that query. The current results and cell text stay unchanged. |
| `:template code,id` | Paste one CSV header line to select columns in that order and open export settings. The initial scope includes the headers and visible rows of the selected columns. Each requested name must match exactly one column. Use ` / ` between nonempty levels of a multi-row header. Other columns stay on the right. Esc cancels export and keeps the selection. Use **Reset column order** to restore the view. The original file order stays unchanged. |
| `:match 1=2` (1.6.0) | Compare two separate panes by exact key, using column 1 on the left and column 2 on the right. Column numbers start at 1 in file order. The first pane is the left or top pane, regardless of focus. |
| `:match 1=2,3=4 5=6` (1.6.0) | Match two key columns, then compare left column 5 with right column 6. All data rows and unsaved edits are included. Whitespace and leading zeros are significant. A blank or absent key component marks that row as missing. A duplicate on either side flags every candidate. |
| `:match-save 1=2 3=4 &#124; month.nlmatch` (1.6.0) | Save a new versioned, all-rows rule. Use a single, complete header row with unique names for the required columns. The first Enter previews the mapping. The second creates the file. Esc cancels. |
| `:match-load month.nlmatch` (1.6.0) | Map the stored left and right names to the current columns. Review the old and new column numbers, then press Enter again. Missing or ambiguous names and unknown versions stop the comparison. Use a full path to choose the directory. |
| After `:match` (1.6.0) | Down and Up step through exceptions. Tab cycles fields. Left and Right jump to the corresponding input row. Jumping to a hidden row clears the destination pane’s filter and hidden rows. Ctrl+Shift+S previews the new `*.exceptions.csv` path beside the left file. Enter creates it, Esc cancels. Existing files are never replaced. |
| `:save-summary` (1.6.0) | Preview file-order output before saving. Counts added and removed rows, edited source rows (including hidden rows) and changed source cells. Examples use one-based source row and column numbers. Esc closes the preview without writing. |
| `:save-summary visible` (1.6.0) | Preview the scope of `:save-visible` in display order, including fixed headers. Rows outside the view do not count as deletions. |
| `:save-visible` | Save a separate copy with fixed headers and all visible rows in display order, including unsaved edits. Uses the original format and the usual save rules for untouched bytes. Requires a completed index and 1–100,000 visible data rows after filtering, sorting or hiding rows. The source stays open with its edits and history. To change the format, use Export instead. |
| `:duplicates first 2 3` | Keep the first row for each combination of columns 2 and 3 and show the other copies. Use `last` to keep the last in file order. Specify 1–32 key columns. Compares exact text across all data rows, including manually hidden rows. Missing fields differ from empty ones. Review the candidates before running `:delete-filtered`. After any edit, run the duplicate query again. |
| `:delete-filtered` | Press Enter to see how many visible rows would be deleted. Type that number and press Enter again, or press Esc to cancel. Ordinary filters retain their last result across cell edits. Duplicate queries require a fresh result. Requires a nonempty subset and up to 100,000 data rows. Fixed headers and manually hidden rows survive. Clears the view and keeps the remaining rows in file order. Ctrl+Z undoes the deletion. Ctrl+S saves. |
| `:apply-sort` | Make the displayed sort order an unsaved edit. Requires a completed index, a changed order, no filters or hidden rows, and at most 100,000 data rows. Fixed headers keep their file positions. Press Ctrl+Z to undo before saving or Ctrl+S to write the change. |
| `:check 1 name=id; check 2 name="Unit Price" num` | Check column names at the specified positions before scanning rows. Put `name=` immediately after the column number. Double quotation marks inside a quoted name. Join nonempty header levels with ` / `. A mismatch keeps the previous result. Names must be nonempty, at most 4096 UTF-8 bytes, without controls or semicolons. |
| `:check 1 name=id required unique` | Flag **every** occurrence of a repeated nonempty value, including the first. Tests exact text across all data rows before filtering. Missing and blank cells need `required` to fail. Each checked column is independent. This needs a preliminary scan, so the progress counter includes both passes. After edits use `:recheck` to update uniqueness. To keep one copy, use `:duplicates`. |
| `:check 1 num; check 2 required date` | Show each row that fails either check once. Combine rules for the same column in one clause. The status line prioritizes a failure under the cursor, then the first remaining failure in the row. A new check from a heading replaces the set. |
| `:check 2 required digits=3 trim` | List failures in column 2. A dashed underline marks each failing cell and updates on edit or undo. Keep any combination of rules. `001` passes, `1` and `１２３` fail. `trim` flags surrounding whitespace without changing it. Empty and missing fields pass unless required. |
| `:check 2 required date` | Check year-first dates using the same rules as date sorting. Use `:check 2 num` for numbers. Blank or missing cells only fail with `required`. Use `trim` as well to flag surrounding whitespace. The check preserves the original cell text. |
| `:check 1 required one-of=001,002,"A,B",Blue Sky` | Flag values outside a list. Put `one-of=` last. Use CSV double quotes for embedded commas. Spaces count, including after a comma. Case, character width and leading zeros must match exactly. Omit `required` to allow blank or missing cells. Use up to 10,000 different non-empty values, 4,096 UTF-8 bytes each and 1 MiB of list text. Semicolons and line breaks are unavailable inside choices. |
| `:check 1 regex=^A[0-9]+$` | Flag non-empty values without a non-empty match. The standard Find settings apply, so both A12 and a13 pass. Use anchors to check the entire value, `\x20` for a space and `\x3b` for a semicolon. Add `required` to flag empty cells. |
| `:check 1 no-emoji` | Flag default emoji presentation (except when followed by VS15), emoji characters with VS16, keycaps and joined pictographs. Plain digits, © and text-style symbols pass. Use `:faults` to jump to the marked cell. |
| `:check 2 cp932` | List values that the Shift JIS writer cannot encode. The first rejected code point appears in `:faults`. Encodable characters such as the yen sign may read back differently. Check the export warnings too. |
| `:check 1 jis0201` | Show rows containing characters outside the 158 entries in the [Unicode JIS X 0201 mapping](https://www.unicode.org/Public/MAPPINGS/OBSOLETE/EASTASIA/JIS/JIS0201.TXT). This check accepts space, Roman characters (yen sign and overline in place of backslash and tilde), and half-width punctuation and kana. It rejects tabs, line breaks and full-width kana. The first offending code point is shown. Add `required` to reject missing or empty cells. |
| `:check 1 max-chars=3 max-width=4 no-half-kana` | Check Unicode scalar count, Japanese width and half-width katakana. Each rule is optional. Press `F6` to see the same width after the character and byte counts in the detail pane. In a narrow pane, ch means characters, B means bytes and W means width. Widen the window for the full labels. Width counts ASCII, U+0080 and U+FF61–FF9F as 1 and other characters as 2. This does not check encodability. The kana rule covers U+FF66–FF9F, including voicing marks. |
| `:checks` | Recall active rules. Edit and press Enter to keep the current filters and sort, or press Esc to cancel. Ctrl+C copies just the `:check` command for reuse in F1. |
| `:save-checks` | Save the active rules to a new UTF-8 file (up to 1 MiB, 32 fields). Filters and sort order stay in the table. From 1.7.0, when the table has a header, each rule also records its column header (`name=`) so it can follow the column if the order changes. Choose a location on Windows. On X11, `items.csv` uses `items.checks.txt` in the same folder. Existing files are protected. The destination must support hard links. |
| `:preset` | Press Enter to list files in `checks` beside the executable. Use ↑/↓ and Enter to review one, then Enter to apply or Esc to cancel. See `checks/README.md` for column order, headers and limitations. |
| `:open-checks` | Load rules into the editor. On X11, use the same name as above. From 1.7.0, rules with `name=` are moved to the column with that exact header, and each move is listed as "Column 2 → column 4"; if the header is missing or appears more than once, nothing is loaded. Rules without `name=` keep their column numbers. Check the column numbers, then press Enter to apply within the current filters and sort. Esc cancels. Version 2 presets also display their stated review date and source URL. Saving your own rules creates a new version 1 file without these fields. |
| `:faults` | In a check result, list the first problem for each failing column of the current row. Use the arrow keys and Enter to jump to a cell. A field still awaiting data is labeled separately. |
| `:recheck` | Run the active check again, including unsaved changes |
| `:above 3`, `:below 100` | Add blank rows above or below the selection (1–100,000) |
| `:left 2`, `:right 5` | Add blank columns to the left or right (1–16,384) |
| `:hide` | Hide the selected row or contiguous range of rows |
| `:hide 2-4` | Hide underlying rows 2 through 4, keeping header rows |
| `:show 2-4` | Restore just those rows, keeping any active filter |
| `:show all` | Restore all manually hidden rows, even from an empty view |

Click `+N` by a row number to restore an adjacent group of N hidden rows in display order. If groups sit on both sides of the last visible row, use ↑N or ↓N to restore the group above or below. The `↶N` button at the top of the row numbers restores all manually hidden rows. Row visibility commands use the underlying 1-based row numbers and require a finished index. Run each command separately. Clearing a sort or filter keeps manually hidden rows hidden. Use `:show all` to restore them. Undoing a change to the table structure resets the view.

## Sort and filter

Click the arrow at the right of a column heading. Choose ascending or descending text or number order, or select empty cells. To filter, type a value in the field and choose contains, exact match, numeric minimum or numeric maximum. Filters on different columns combine. Choosing a new sort keeps the filters.

For multiple sort keys and additional comparisons, open the command palette with **F1** or **Ctrl+Shift+P**, paste a query and press Enter.

| Query | Result |
| --- | --- |
| `:sort 2 num desc` | Largest numbers in column 2 first |
| `:filter 1 text contains Tokyo` | Rows containing Tokyo in column 1 |
| `:filter 2 num >= 100; sort 3 date desc; sort 1 natural` | At least 100 in column 2, newest date first, then a2 before a10 |
| `:filter 1 text filled; filter 2 num <= 20` | Both conditions must hold |

Combine alternatives with `any` and negate an individual test with `not`.

| Query | Result |
| --- | --- |
| `:any 1 text = Tokyo; any 1 text = Osaka; filter 2 num >= 100` | Tokyo or Osaka, with a value of at least 100 in column 2 |
| `:any 1 text = Tokyo; any 2 num >= 100` | Tokyo in column 1 or at least 100 in column 2 |
| `:filter 1 text not contains Tokyo` | Exclude rows containing Tokyo in column 1 |
| `:filter 2 num unreadable` | Non-empty values that cannot be read as numbers. Use `readable` for the numeric values |
| `:filter 3 date readable` | Non-empty values that can be read as dates. Use `unreadable` for invalid dates |
| `:filter 1 text regex ^A[0-9]+$` | Match a code using the standard Find rules for case and character width |
| `:filter 2 num between 10..20` | Keep values from 10 through 20 inclusive |
| `:filter 3 date between 2024-02-01..2024-02-29` | Include both endpoints. A date without a time means midnight |

A regular expression needs a non-empty match, just as in Find. Write `\x3b` for a literal semicolon in a pattern. For `between`, separate two non-empty bounds with `..`. When the bounds contain this separator, use separate `>=` and `<=` conditions. Invalid patterns and reversed bounds leave the previous result in place.

Use `:where (a | b) & !c; a 1 text = Tokyo; b 1 text = Osaka; c 2 text empty` for Tokyo or Osaka with a non-empty second column. Define and use each lowercase letter once. Precedence is `!` (NOT), then `&` (AND), then `|` (OR). Parentheses and negations can nest up to 32 levels. The expression and its definitions count toward the clause limit. Heading filters and sorts keep the expression. Press Esc to remove the whole query.

All `filter` clauses must hold. When checks are present, the row must also fail at least one checked column. All `any` clauses form one group. If present, at least one must match. A row appears once even when several alternatives match. A heading filter adds a required condition and leaves the group in place. An unreadable number or missing cell fails a numeric comparison, so `num not >= 100` includes those rows too. Press Esc to clear the query.

Use 1-based table columns. Choose `text`, `num`, `date`, `len` or `natural`. Sort defaults to `text asc`. Filters accept `=`, `>=`, `<=`, `empty`, `filled` and `contains`. A semicolon separates clauses (up to 32). Trailing spaces in text values count.

Results appear directly in the table. Headers stay fixed and row numbers refer to the underlying table. Ties keep their original order. Unreadable keys sort last in either direction and the warning count shows affected rows. Press Esc to cancel a running query or clear the current view. The heading menu also offers **Clear sort and filters**.

Copy and search follow the displayed rows. Editing a cell keeps it in place until you run the query again. **Ctrl+S saves all rows in their underlying order**, including hidden rows. Clear the view before inserting, deleting or duplicating rows or columns, splitting or joining columns, editing raw records or pasting beyond the table.

When many rows match a filter without sorting, Ledger can store the matches as a bit per table row plus counts every 512 rows. Sparse results and sorted rows keep a list of positions. A query stops if estimated result storage exceeds 128 MiB or a record cannot be read in full. Available since 1.1.0.

## Optional Vim keys

Press **Ctrl+Shift+Space** to switch between standard editing and Vim keys. Try `10j`, `/Tokyo`, `n` and `:s/Tokyo/Edo/`. Press **F1**, type `vim` and press **Enter** for an offline reference. Select the first entry to practise on three sample rows without editing your file. See the [Vim guide (Japanese)](docs/VIM.md).

## Columns from formulas in [1.3.0](docs/release/1.3.0.md)

Open the palette (**F1**), choose **New column from formula…** and type a formula such as `Total = ROUNDDOWN([Price]*[Qty]*110%, 0)`. The visible rows are previewed as you type, `[` lists the column names (use **↑ ↓** to select and **Tab** to insert), and **Enter** adds a column on the right. The results are written as plain values: the CSV stays a CSV, and the original columns are not touched. An empty cell is not treated as 0 (use `NZ([Col])`), and rows that cannot be calculated stay empty and are counted with the reason.

- **Insert a column.** Click a visible column heading outside the formula panel, or type `[` and choose a name with **↑ ↓** and **Tab**.
- **Find a function.** Type `RO`, select `ROUNDDOWN(` with **↑ ↓**, then press **Tab**. The faint suffix shows what Tab will insert. Inside the parentheses, the hint describes the current argument.
- **Try a template.** Type `Gross = [Price]?`, choose the tax template and press **Tab**. Finish with `10%)` to get `Gross = [Price]*(1+10%)`. Check the preview before pressing **Enter**. The other templates multiply by a rate or join two columns. Use `?` after a single column reference.
- **Revise or reuse.** On a calculated column, the same command reopens its formula. **Enter** rewrites that column. When no suggestions are open, **↑** recalls earlier formulas from the current window.
- **Export formulas…** writes the names and formulas of those columns to a small text file (`name = formula`, one per line). **Import formulas…** on another table adds the same columns. Formulas are saved nowhere else.

Available after indexing for tables of up to 100,000 rows. Recalculate manually after changing inputs. The decisions are in [ADR 0046](docs/adr/0046-formula-column.md) (Japanese).

## Design principles

- The first screen appears at once; the row index is built in the background with visible progress.
- Cells are text. `00123` stays `00123`, `1-2` stays `1-2`, and nothing is inferred. Rows you did not touch are written back byte for byte.
- Saving writes a temporary file and replaces the original, so the original is never overwritten in place.
- Every widget is drawn by the app itself: Win32 + Direct2D on Windows, `x11rb` + cairo on Linux. No Electron, no GTK, no Qt, no JVM.

## What is next

Pivot tables, lookups from another file, xlsx export and printing are planned but not available yet. The order is in the [roadmap](docs/ROADMAP.md), and the scope of the next version is being decided in [#1505](https://github.com/hideyukiMORI/nene-ledger/issues/1505) (both in Japanese).

The requirements are in [SPECIFICATION.md](SPECIFICATION.md) (Japanese).

## Building from source

The toolchain is pinned by `rust-toolchain.toml` (it also adds the Windows target). On Linux:

```console
$ make build            # the X11 build (needs libcairo2 and fonts-noto-cjk to display Japanese)
$ make build-windows    # the Windows exe with mingw-w64 (x86_64-w64-mingw32-gcc)
$ make dist             # the zip for GitHub Releases (exe, LICENSE, notices, guide, samples)
$ make msix             # the MSIX for the Microsoft Store (needs the Windows SDK; ADR 0035)
```

`make doctor` lists the tools that are missing. The checks a change must pass are described in [docs/DEVELOPMENT_WORKFLOW.md](docs/DEVELOPMENT_WORKFLOW.md).

## How it is built

This repository follows the AYANE strict policy: **one meaning, one canonical implementation path, enforced by machines.**
Its documents are derived from NeNeDocket.

- `docs/ARCHITECTURE_CONSTITUTION.md` — the rules (ARC-NNN)
- `docs/CODING_RULES.md` — the approved subset of Rust (RS-NNN)
- `docs/QUALITY_GATES.md` — what is enforced right now (active / planned / impossible), the only source of truth
- `docs/adr/` — decisions
- GitHub Issues are the units of work and a pull request is the integration boundary (ADR 0021)

## License

NeNe Ledger License 1.0 (`LicenseRef-NeNe-Ledger-1.0`): free to use for any purpose including commercial use; modified versions must keep the credit; redistribution only free of charge; no sale. See [LICENSE](LICENSE). This is not an OSI open-source license.
