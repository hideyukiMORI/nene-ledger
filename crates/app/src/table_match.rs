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
    entries: Vec<MatchEntry>,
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
        let worker = sources.clone();
        let headers = [left.0.file_header(), right.0.file_header()];
        let job = EncodingCheckJob::spawn(
            move |control| run(&worker, headers, spec, control),
            left.1.wakeup(),
        )?;
        Ok(Self {
            sources,
            revisions: [left.0.content_revision(), right.0.content_revision()],
            job: Some(job),
            entries: Vec::new(),
        })
    }

    pub(crate) const fn running(&self) -> bool {
        self.job.is_some()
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

    pub(crate) fn poll(&mut self) -> Option<Result<Vec<String>, EncodingCheckFailure>> {
        let result = self.job.as_mut()?.take_result()?;
        self.job = None;
        Some(result.and_then(|(entries, lines)| {
            for source in &self.sources {
                source.check_source()?;
            }
            self.entries = entries;
            Ok(lines)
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
