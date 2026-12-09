# Store listing (English) (ADR 0035 / GitHub Issue #342)

> Copy into Partner Center → Store listings → English. Submitted as 1.0.0 and published on 2026-12-09 (<https://apps.microsoft.com/detail/9NWL80964HVB>, GitHub Issue #801). This is the copy of the submitted text; for the next version, edit here first. Say honestly what works and what does not.

## Product name

NeNe Ledger

## Short description

A CSV / TSV editor that keeps values as text, with find and replace, copy and paste, and encoding checks before saving.

## Description

NeNe Ledger is a table editor for CSV and TSV files. Edit leading zeros, date-like values and long numbers as text. NeNe Ledger treats values as text without automatically converting them to numbers or dates. During a normal save, source rows unaffected by edits or row/column structure changes are preserved byte for byte. Changing row order, column structure or output format may adjust record boundaries or rebuild affected rows.

• Displays rows while counting and indexing continue in the background. Processing time depends on the file and your PC.
• Detects how the file is written — delimiter, encoding (UTF-8, Shift_JIS, UTF-16, EUC-JP and more), quoting and header rows — and lets you try another reading on the spot.
• Edit and save — edit cells (including Japanese input), add and remove rows and columns, undo and redo, save as. Paste multi-cell ranges from Excel. Copy as TSV and HTML with text formatting; the receiving app decides which format to use.
• Check encodings before saving — locate characters that cannot be represented or may change when read back in Shift_JIS or EUC-JP. Normal saves check edited values remaining in the table; exports check the output table. Roundtrip changes require explicit confirmation. Replacement suggestions are limited to characters with a verified basis; copying a suggestion does not edit the cell.
• Find and replace — case, full-/half-width and kana options, regular expressions. Before replacing everything it shows the change count and search/replacement terms, and warns when only part of a value changes. One Ctrl+Z undoes it all.
• Spot broken rows — rows whose column count differs from the header are marked, and you can jump to the next or previous one.
• Keyboard first — Ctrl+Shift+P finds every command by name. 125 color themes, light/dark and high contrast, text size.
• No network — no account, no ads, nothing about your files leaves your PC.

License: NeNe Ledger License 1.0 (free to use, credit required for modified versions, free distribution only, no sale, no warranty).

## Current limitations

- Sorting, row filtering and a row-by-row before/after replacement preview table are not implemented yet.
- Normal cell edits can be undone after saving. Saves that change row or column identities reset undo/redo history.
- Replacement suggestions are not available for every encoding problem.
- The interface is available in Japanese, English, Simplified Chinese, Traditional Chinese, Korean and Spanish (it follows the Windows language and can be changed from the command palette). Text other than Japanese has not yet been checked by native speakers. In file dialogs, the title and file type names follow the display language; the rest follows the Windows language.

## What's new (1.0.0)

The interface is now available in six languages (Japanese, English, Simplified Chinese, Traditional Chinese, Korean and Spanish). It follows the Windows language; type "language" in the command palette to change it. Commands can be found by their names in the language shown. Added an encoding problem list with limited replacement suggestions, remembered confirmed file readings, export in another format, split and join columns, and HTML copy for spreadsheet apps. Improved value and missing-cell preservation after row/column operations, undo/redo, and cut protection when copying fails.

## Product features (up to 20, 200 characters each)

- Never changes values on its own (leading zeros, dates, long numbers and scientific notation stay as written)
- On a normal save, rows untouched by edits or row/column changes are kept byte for byte
- Shows the table right away while rows are still being counted
- Detects the delimiter, encoding and header rows, and lets you try another reading on the spot
- Supports Shift_JIS, UTF-8 (with or without BOM), UTF-16 and EUC-JP
- Edit cells, add and remove rows and columns, undo and redo
- Paste from Excel; copy as TSV and as HTML marked as text
- Encoding check before saving, with a problem list and replacement suggestions for some characters
- Find and replace (regular expressions; full-/half-width and kana options)
- Before replacing everything, shows the count and conditions, and warns about cells where only part of the value changes
- Marks rows whose column count differs from the header and jumps to them
- Count, sum and average of the selected range
- Command palette (find every command by its name in the language shown)
- 125 color themes; follows the OS light/dark setting and high contrast
- Interface in 6 languages (Japanese, English, Simplified Chinese, Traditional Chinese, Korean, Spanish)
- No network access, no account required

## Keywords (up to 7)

CSV, TSV, table, editor, Shift_JIS, encoding, large files

## Category

Productivity
