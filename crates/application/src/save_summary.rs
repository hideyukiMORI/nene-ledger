//! 保存計画と同じ入力からパレットの確認行を作る（DIFF-04）。

use crate::{
    format_summary::FormatSummary, save_cell_counts::SaveCellCounts, save_rows::SaveRows,
    table_changes::TableChanges,
};
use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use nene_ledger_core::{
    language::Language, line_ending::LineEnding, palette_export_word::PaletteExportWord as Label,
    palette_word::PaletteWord, word::Word, wording,
};

/// 確認が終わるまで表は書き換えない。例は原本の1始まりの位置。
#[must_use]
pub fn lines(
    language: Language,
    changes: TableChanges<'_>,
    format: FormatSummary,
    (rows, cells): (SaveRows, SaveCellCounts),
) -> Vec<String> {
    let say = |word, args: &[&str]| {
        wording::fill(language, Word::Palette(PaletteWord::Export(word)), args)
    };
    let mut out = match rows {
        SaveRows::Pending => return vec![say(Label::TemplateWait, &[])],
        SaveRows::View { output } => vec![format!("{}  {output}", say(Label::VisibleRows, &[]))],
        SaveRows::All {
            output,
            added,
            removed,
            reordered,
        } => {
            let mut lines = vec![
                say(Label::AllRows, &[]),
                say(
                    Label::SaveCount,
                    &[
                        &output.to_string(),
                        &added.to_string(),
                        &removed.to_string(),
                    ],
                ),
            ];
            if reordered {
                lines.push(say(Label::SaveOrder, &[]));
            }
            lines
        }
    };
    out.push(say(
        Label::SaveCells,
        &[
            &cells.rows.to_string(),
            &cells.hidden_rows.to_string(),
            &cells.cells.to_string(),
        ],
    ));
    if cells.cells > 0 {
        let examples = cells
            .examples
            .iter()
            .flatten()
            .map(|(r, c)| format!("({},{})", r.saturating_add(1), c.saturating_add(1)))
            .collect::<Vec<_>>()
            .join("  ");
        out.push(say(Label::SaveExamples, &[&examples]));
    }
    if !changes.columns().is_whole() {
        out.push(format!(
            "{}  {}",
            say(Label::SaveSchema, &[]),
            changes.shape().columns()
        ));
    }
    append_format(&mut out, language, changes, format);
    out
}

fn append_format(
    out: &mut Vec<String>,
    language: Language,
    changes: TableChanges<'_>,
    format: FormatSummary,
) {
    let say = |word, args: &[&str]| {
        wording::fill(language, Word::Palette(PaletteWord::Export(word)), args)
    };
    let encoding = format.format().encoding();
    out.push(format!(
        "{}  {}   BOM {} B",
        say(Label::Encoding, &[]),
        crate::status_line::encoding_name(encoding),
        encoding.bom().len()
    ));
    let endings = format.line_endings();
    let source = [
        (endings.crlf(), "CRLF"),
        (endings.lf(), "LF"),
        (endings.cr(), "CR"),
    ]
    .into_iter()
    .filter_map(|(n, name)| (n > 0).then_some(name))
    .collect::<Vec<_>>()
    .join("/");
    let added = match changes.shape().line_ending() {
        LineEnding::CrLf => "CRLF",
        LineEnding::Cr => "CR",
        LineEnding::Lf => "LF",
        LineEnding::EndOfInput => "—",
    };
    out.push(say(
        Label::SaveBreaks,
        &[if source.is_empty() { "—" } else { &source }, added],
    ));
}
