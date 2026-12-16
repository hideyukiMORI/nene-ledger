//! 照合条件を確認してから新規作成または再実行する。

#[cfg(windows)]
use nene_ledger_adapters_windows::check_text;
#[cfg(not(windows))]
use nene_ledger_adapters_x11::check_text;
use nene_ledger_application::{
    column_template_error::ColumnTemplateError as Error, command_palette::CommandPalette,
    document::Document, match_report::name, match_rule::MatchRule,
};
use nene_ledger_core::{language::Language, palette_export_word::PaletteExportWord as Label};
use std::path::PathBuf;

/// 同じ条件・パス・表の版を二度確認したときだけ受理する。
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct MatchRuleFile {
    path: PathBuf,
    rule: MatchRule,
    save: bool,
    revisions: [u64; 2],
}

impl MatchRuleFile {
    pub(crate) fn handle(
        input: &str,
        docs: Option<[&Document; 2]>,
        language: Language,
        (state, pending): (&mut CommandPalette, &mut Option<Self>),
    ) -> Option<String> {
        let prepared = docs
            .ok_or(Error::Unavailable)
            .and_then(|tables| Self::prepare(input, tables));
        let current = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                *pending = None;
                state.template_error(error);
                return None;
            }
        };
        if pending.as_ref() != Some(&current) {
            state.set_preview(current.lines(language));
            *pending = Some(current);
            return None;
        }
        *pending = None;
        if !current.save {
            return Some(current.rule.command);
        }
        let result = if check_text::create(&current.path, &current.rule.text).is_ok() {
            Label::MatchSaved
        } else {
            Label::MatchFailed
        };
        state.set_preview(vec![
            String::from(name(language, result)),
            current.path.display().to_string(),
        ]);
        None
    }

    fn prepare(input: &str, docs: [&Document; 2]) -> Result<Self, Error> {
        let (save, destination, spec) = if let Some(rest) = input.strip_prefix(":match-save ") {
            let (columns, path) = rest.split_once('|').ok_or(Error::Invalid)?;
            (true, path, Some(format!(":match {}", columns.trim())))
        } else {
            (
                false,
                input.strip_prefix(":match-load ").ok_or(Error::Invalid)?,
                None,
            )
        };
        let path = PathBuf::from(destination.trim());
        if path.extension().and_then(|s| s.to_str()) != Some("nlmatch") {
            return Err(Error::Invalid);
        }
        let rule = if let Some(command) = spec {
            MatchRule::capture(&command, docs)?
        } else {
            let text = check_text::read(&path).map_err(|_error| Error::Invalid)?;
            MatchRule::load(&text, docs)?
        };
        Ok(Self {
            save,
            path,
            rule,
            revisions: docs.map(Document::content_revision),
        })
    }

    fn lines(&self, language: Language) -> Vec<String> {
        let action = if self.save {
            ":match-save"
        } else {
            ":match-load"
        };
        let mut lines = vec![
            format!("{action}   Enter / Esc"),
            self.path.display().to_string(),
            String::from(name(language, Label::MatchScope)),
            self.rule.command.clone(),
        ];
        lines.extend(self.rule.mappings.iter().cloned());
        lines
    }
}
