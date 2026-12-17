//! 別の原本を持つ二表だけで照合する。結果を表示する前に両方の印を再確認する。

use crate::{encoding_snapshot::EncodingSnapshot, reader::Reader};
use nene_ledger_application::{
    document::Document, encoding_target::EncodingTarget, match_builder::MatchBuilder,
    match_entry::MatchEntry, match_failure::MatchFailure, match_report, match_spec::MatchSpec,
    write_kind::WriteKind,
};
use nene_ledger_core::{
    header_rows::HeaderRows, language::Language, palette_export_word::PaletteExportWord as Label,
};
use nene_ledger_store::{
    encoding_check_control::EncodingCheckControl, encoding_check_failure::EncodingCheckFailure,
    encoding_check_job::EncodingCheckJob,
};
use std::sync::Arc;

type Input<'a> = (&'a Document, &'a Reader);
type ResultRows = (Vec<MatchEntry>, Vec<String>);

/// 確定結果は入力の版と一緒に保持する。
#[derive(Debug)]
pub(crate) struct TableMatch {
    sources: [Arc<EncodingSnapshot>; 2],
    revisions: [u64; 2],
    job: Option<EncodingCheckJob<ResultRows>>,
    review: nene_ledger_application::match_review::MatchReview,
    entries: Arc<Vec<MatchEntry>>,
    destination_path: Option<std::path::PathBuf>,
    output: Option<EncodingCheckJob<()>>,
    /// 照合の命令（`:match 1=2`・手順の保存が照合の段階を書くのに使う・ADR 0052）。
    command: String,
}

impl TableMatch {
    #[cfg(test)]
    pub(crate) fn entries(&self) -> &[MatchEntry] {
        &self.entries
    }
    pub(crate) fn start(
        [left, right]: [Input<'_>; 2],
        command: &str,
        language: Language,
    ) -> Result<Self, EncodingCheckFailure> {
        let widths = (
            left.0.changes().shape().columns(),
            right.0.changes().shape().columns(),
        );
        let spec = MatchSpec::parse(command, widths)
            .ok_or_else(|| failure(language, MatchFailure::Invalid))?;
        let capture = |(doc, reader): Input<'_>| {
            let target = EncodingTarget::new(WriteKind::Export, reader.format().encoding());
            EncodingSnapshot::capture(reader, doc.changes(), (target, language)).map(Arc::new)
        };
        let sources = [capture(left)?, capture(right)?];
        let review = nene_ledger_application::match_review::MatchReview::new(
            spec.clone(),
            [left.0, right.0],
        );
        let worker = sources.clone();
        let headers = [left.0.file_header(), right.0.file_header()];
        let job = EncodingCheckJob::spawn(
            move |control| run(&worker, headers, spec, control),
            left.1.wakeup(),
        )?;
        Ok(Self {
            review,
            sources,
            revisions: [left.0.content_revision(), right.0.content_revision()],
            job: Some(job),
            entries: Arc::new(Vec::new()),
            destination_path: None,
            output: None,
            command: String::from(command.trim()),
        })
    }

    /// 照合の命令。
    pub(crate) fn command(&self) -> &str {
        &self.command
    }

    pub(crate) const fn running(&self) -> bool {
        self.job.is_some() || self.output.is_some()
    }

    pub(crate) fn current(&self, tables: [Input<'_>; 2]) -> bool {
        self.sources.iter().zip(self.revisions).zip(tables).all(
            |((source, revision), (document, reader))| {
                source.matches(reader)
                    && revision == document.content_revision()
                    && document.outside().is_none()
            },
        )
    }

    pub(crate) fn unchanged(&self) -> bool {
        self.sources
            .iter()
            .all(|source| source.check_source().is_ok())
    }

    pub(crate) fn destination(
        &self,
        right: bool,
    ) -> Option<(nene_ledger_core::row_id::RowId, usize)> {
        self.review.destination(&self.entries, right)
    }

    pub(crate) fn review(
        &mut self,
        step: nene_ledger_application::cursor_step::CursorStep,
        language: Language,
    ) -> Option<Vec<String>> {
        use nene_ledger_application::cursor_step::CursorStep;
        match step {
            CursorStep::Up | CursorStep::Down => {
                self.review.advance(&self.entries, step == CursorStep::Down);
            }
            CursorStep::Left | CursorStep::Right => self.review.next_field(),
            CursorStep::PageUp
            | CursorStep::PageDown
            | CursorStep::Top
            | CursorStep::Bottom
            | CursorStep::RowStart
            | CursorStep::RowEnd => return None,
        }
        Some(self.review.lines(&self.entries, language))
    }

    pub(crate) fn exporting(&self) -> bool {
        self.output.is_some()
    }
    pub(crate) fn confirming(&self) -> bool {
        self.destination_path.is_some() && !self.exporting()
    }

    pub(crate) fn ask_export(&mut self, left: &Reader) -> Vec<String> {
        let language = self.sources[0].language();
        let Some(path) = left.path() else {
            return vec![String::from(match_report::name(
                language,
                Label::MatchFailed,
            ))];
        };
        let destination = path.with_extension("exceptions.csv");
        let lines = vec![
            String::from(match_report::name(language, Label::MatchSave)),
            destination.display().to_string(),
        ];
        self.destination_path = Some(destination);
        lines
    }

    pub(crate) fn export(&mut self, left: &Reader) -> Result<(), EncodingCheckFailure> {
        let path = self
            .destination_path
            .clone()
            .ok_or(EncodingCheckFailure::ChangedOutside)?;
        let sources = self.sources.clone();
        let entries = self.entries.clone();
        let (spec, labels) = self.review.columns();
        let spec = spec.clone();
        let labels = labels.to_vec();
        self.output = Some(EncodingCheckJob::spawn(
            move |control| {
                crate::match_output::write(&path, &sources, (&entries, &spec, &labels), control)
            },
            left.wakeup(),
        )?);
        Ok(())
    }

    fn output_result(&mut self) -> Option<Result<Vec<String>, EncodingCheckFailure>> {
        let result = self.output.as_mut()?.take_result()?;
        self.output = None;
        let path = self.destination_path.take()?;
        Some(result.map(|()| {
            vec![
                String::from(match_report::name(
                    self.sources[0].language(),
                    Label::MatchSaved,
                )),
                path.display().to_string(),
            ]
        }))
    }

    pub(crate) fn poll(&mut self) -> Option<Result<Vec<String>, EncodingCheckFailure>> {
        if self.output.is_some() {
            return self.output_result();
        }
        let result = self.job.as_mut()?.take_result()?;
        self.job = None;
        Some(result.and_then(|(entries, lines)| {
            for source in &self.sources {
                source.check_source()?;
            }
            self.entries = Arc::new(entries);
            let language = self.sources[0].language();
            self.review.ready(&self.entries, lines, language);
            Ok(self.review.lines(&self.entries, language))
        }))
    }
}

fn run(
    sources: &[Arc<EncodingSnapshot>; 2],
    headers: [Option<HeaderRows>; 2],
    spec: MatchSpec,
    control: &EncodingCheckControl,
) -> Result<ResultRows, EncodingCheckFailure> {
    let language = sources[0].language();
    let (left, right): (Vec<_>, Vec<_>) = spec.columns().iter().copied().unzip();
    let mut builder = MatchBuilder::new(spec);
    let counts = [
        sources[0].match_rows((false, headers[0]), (&left, &mut builder), control)?,
        sources[1].match_rows((true, headers[1]), (&right, &mut builder), control)?,
    ];
    let stopped = || control.stopped();
    let entries = builder
        .finish(counts, &stopped)
        .map_err(|e| failure(language, e))?;
    let lines = match_report::lines(&entries, counts, language, &stopped)
        .map_err(|e| failure(language, e))?;
    Ok((entries, lines))
}

pub(crate) fn failure(language: Language, error: MatchFailure) -> EncodingCheckFailure {
    let word = match error {
        MatchFailure::Cancelled => return EncodingCheckFailure::Cancelled,
        MatchFailure::Limit => Label::MatchLimit,
        MatchFailure::Invalid => Label::MatchHelp,
    };
    EncodingCheckFailure::Read(String::from(match_report::name(language, word)))
}
