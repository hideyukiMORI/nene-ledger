# Store listing (English) (ADR 0035 / GitHub Issue #342)

> Microsoft Store listing draft for NeNe Ledger 1.7.0 (not submitted).

## Product name

NeNe Ledger

## Short description

A CSV / TSV editor that keeps values as text, with find and replace, copy and paste, and encoding checks before saving.

## Description

NeNe Ledger is a table editor for CSV and TSV files. Edit leading zeros, date-like values and long numbers as text. NeNe Ledger treats values as text without automatically converting them to numbers or dates. During a normal save, source rows unaffected by edits or row/column structure changes are preserved byte for byte. Changing row order, column structure or output format may adjust record boundaries or rebuild affected rows.

• Displays rows while counting and indexing continue in the background. Processing time depends on the file and your PC.
• Detects how the file is written — delimiter, encoding (UTF-8, Shift_JIS, UTF-16, EUC-JP and more), quoting and header rows — and lets you try another reading on the spot.
• Edit and save — edit cells (including Japanese input), add and remove rows and columns, undo and redo, save as. Paste multi-cell ranges from Excel. Copy as TSV and HTML with text formatting; the receiving app decides which format to use.
• Calculate a new column with a formula such as Total = [Price]*[Qty]. The CSV stores the results. Export formulas separately to reuse them in another table.
• Group rows by several columns for counts, sums and averages. Split checked rows into one file for OK rows and one for rows that need review. Save formulas, checks, filters and matching as a procedure, then review and apply it to next month's table.
• Check encodings before saving — locate characters that cannot be represented or may change when read back in Shift_JIS or EUC-JP. Normal saves check edited values remaining in the table; exports check the output table. Roundtrip changes require explicit confirmation. Replacement suggestions are limited to characters with a verified basis; copying a suggestion does not edit the cell.
• Find and replace — case, full-/half-width and kana options, regular expressions. Before replacing everything it shows the change count and search/replacement terms, and warns when only part of a value changes. One Ctrl+Z undoes it all.
• Spot broken rows — rows whose column count differs from the header are marked, and you can jump to the next or previous one.
• Sort and filter from column headings. Copy and search follow the displayed rows. Ctrl+S saves hidden rows too. Save visible rows in display order to a separate file.
• Check for missing or duplicate codes and jump to invalid cells. Preview date and text conversions. Column rules apply to hidden rows and future edits. Saving with active rules clears undo history.
• Optional Vim keys. Try navigation, search and replacement in the offline F1 tutorial without changing your table.
• Jump to any visible cell — labels appear on the row numbers and column headings; press two keys to land on a cell. An animated cursor frame is available as an option.
• Keyboard first — Ctrl+Shift+P finds every command by name. 125 color themes, light/dark and high contrast, text size.
• No network — no account, no ads, nothing about your files leaves your PC.

License: NeNe Ledger License 1.0 (free to use, credit required for modified versions, free distribution only, no sale, no warranty).

## Current limitations

- Saving visible rows separately requires a completed index and 1 to 100,000 visible data rows. Some statistics are labeled as estimates for large tables.
- Formulas support tables of up to 100,000 rows after indexing and expressions of up to 1,000 characters. Recalculate manually after editing the inputs.
- Numeric comparisons and statistics count leading zeros toward the 38-digit limit on the significand. Longer values are treated as nonnumeric.
- Grouped totals support up to 10,000 groups. Procedures cannot include grouped totals yet.
- A row-by-row preview of replacements is unavailable.
- Normal cell edits can be undone after saving. Saves that change row or column identities reset undo/redo history.
- Replacement suggestions are not available for every encoding problem.
- The interface is available in Japanese, English, Simplified Chinese, Traditional Chinese, Korean and Spanish (it follows the Windows language and can be changed from the command palette). Text other than Japanese has not yet been checked by native speakers. In file dialogs, the title and file type names follow the display language; the rest follows the Windows language.

## What's new (1.7.0)

Group rows by several columns to get counts, sums and averages. Open a group to see its rows and press Esc to go back. You can also set rounding and unit conversion.

Split checked rows into two CSV files: OK rows and rows that need review. Keep a record of counts, totals and conditions, then compare it with a later run.

Save formulas, checks, filters and matching as a procedure and apply it to next month's table. Columns are found by header name, and you review the steps and row counts first.

Drag the divider to resize the two panes.

## Product features (up to 20, 200 characters each)

- Compare two views side by side or stacked, with optional synchronized scrolling
- Group rows by several columns for counts, sums and averages, then open the rows in any group
- Split checked rows into one CSV for OK rows and one for rows that need review, with a record of counts and totals
- Save formulas, checks, filters and matching as a procedure, then review and apply it to next month's table
- Sort and filter by column, including multiple values, text matches and numeric conditions
- Optional Vim keys with an offline guide and interactive practice table
- Jump to any visible cell with two keys, using labels on row numbers and column headings
- Formula columns with live previews, column and function suggestions, and formula import and export
- Never changes values on its own (leading zeros, dates, long numbers and scientific notation stay as written)
- On a normal save, rows untouched by edits or row/column changes are kept byte for byte
- Check product codes and duplicates and preview date and text conversions
- Detects the delimiter, encoding and header rows, and lets you try another reading on the spot
- Supports Shift_JIS (CP932 or explicit JIS), UTF-8 (with or without BOM), UTF-16 and EUC-JP
- Edit cells, rows and columns with undo and redo; paste from Excel; copy as TSV and as HTML marked as text
- Encoding check before saving, with a problem list and replacement suggestions for some characters
- Find and replace with regular expressions and width and kana options; review the count first, with warnings when only part of a value changes
- Marks rows whose column count differs from the header and jumps to them
- Compare visible and full column totals and save visible rows separately
- Command palette (find every command by its name in the language shown); no network access or account required
- 125 color themes, OS light and dark modes, high contrast and an interface in Japanese, English, Simplified Chinese, Traditional Chinese, Korean and Spanish

## Keywords (up to 7)

CSV, TSV, table, editor, Shift_JIS, encoding, large files

## Category

Productivity

## Screenshot captions

- Check stock levels while keeping the leading zeros in product IDs.
- Synchronize scrolling to compare December and November stock for product 000003.
- Count rows and total the amounts by customer and month.
- Review the counts before splitting checked rows into two files.
