//! 前の実行の記録と今の表を比べる段（ADR 0054 の決定 7）。記録のファイルを上限付きで読み、記録の条件と集計の指定で
//! 今の表を裏で数え直して、記録を書くときと同じ道（[`SplitRecord::run`]・[`RunRecord::entries`]）で項目を作り、
//! 違う項目だけを並べる。何も書かず、表と画面の検査を変えない。
//!
//! [`RunRecord::entries`]: nene_ledger_application::run_record::RunRecord::entries

use crate::check_split_output::shown;
use crate::check_split_record::SplitRecord;
use crate::check_split_task::form_of;
use crate::encoding_snapshot::EncodingSnapshot;
use crate::reader::Reader;
#[cfg(windows)]
use nene_ledger_adapters_windows::check_text;
#[cfg(not(windows))]
use nene_ledger_adapters_x11::check_text;
use nene_ledger_application::check_split_command::CheckSplitCommand;
use nene_ledger_application::cp932::Cp932;
use nene_ledger_application::document::Document;
use nene_ledger_application::encoding_target::EncodingTarget;
use nene_ledger_application::recorded_entries::RecordedEntries;
use nene_ledger_application::row_query::RowQuery;
use nene_ledger_application::run_comparison::{RunComparison, sentence, wrapped};
use nene_ledger_application::run_record::Entry;
use nene_ledger_application::write_kind::WriteKind;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_compare_word::PaletteCompareWord;
use nene_ledger_store::encoding_check_failure::EncodingCheckFailure;
use nene_ledger_store::encoding_check_job::EncodingCheckJob;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// 前の記録と今の表を比べる段。
#[derive(Debug)]
pub(crate) struct CheckCompareTask {
    /// 読んだ前の記録。
    record: RecordedEntries,
    /// 比べ始めたときに画面に出ていた検査の条件の文（無ければ `None`）。
    screen: Option<String>,
    job: Option<EncodingCheckJob<Vec<Entry>>>,
    language: Language,
}

impl CheckCompareTask {
    /// 記録のファイル `path` を読み、記録の条件で今の表を数え直し始める。比べられなければ、その理由の画面の行。
    pub(crate) fn start(
        table: (&Document, &Reader),
        cp932: &Cp932,
        (path, language): (&Path, Language),
    ) -> Result<Self, Vec<String>> {
        let original = table.1.path().ok_or_else(|| no_file(language))?;
        let name = shown(path);
        let text = check_text::read(path).map_err(|error| {
            // UTF-8 で読めないファイルは、実行の記録ではない（記録は UTF-8 で書く・ADR 0054 の決定 2）。
            let word = if error.kind() == ErrorKind::FileTooLarge {
                PaletteCompareWord::TooLarge
            } else if error.kind() == ErrorKind::InvalidData {
                PaletteCompareWord::NotRecord
            } else {
                PaletteCompareWord::Unreadable
            };
            wrapped(&sentence(language, word, &[&name]))
        })?;
        let record = RecordedEntries::parse(&text)
            .map_err(|refusal| wrapped(&refusal.sentence(language, &name)))?;
        let mut task = Self {
            record,
            screen: table.0.check_query(),
            job: None,
            language,
        };
        task.spawn(table, cp932, original)?;
        Ok(task)
    }

    /// 記録の条件と集計の指定を今の表に当て、裏で数え直す仕事を走らせる。
    fn spawn(
        &mut self,
        (document, reader): (&Document, &Reader),
        cp932: &Cp932,
        original: &Path,
    ) -> Result<(), Vec<String>> {
        let language = self.language;
        let width = document.widths().columns().len();
        let conditions = self.record.conditions();
        let query = RowQuery::parse_with_cp932(conditions, width, Some(cp932));
        let command = CheckSplitCommand::parse(&self.record.split_command(), width);
        let (Some(query), Some(Ok(command))) = (query, command) else {
            return Err(self.inapplicable());
        };
        let form = form_of(document, reader, language)
            .with_sums(command.sums().to_vec())
            .with_record();
        let facts = SplitRecord::new(
            original,
            (
                String::from(conditions),
                document.has_unsaved(),
                query.filtered(),
            ),
        )
        .with_made(document.made_by());
        let target = EncodingTarget::new(WriteKind::Export, reader.format().encoding());
        let snapshot = EncodingSnapshot::capture(reader, document.changes(), (target, language))
            .map_err(|error| self.failure(error))?;
        let job = EncodingCheckJob::spawn(
            move |control| {
                let stopped = || control.stopped();
                let run = facts.run(&snapshot, &stopped)?;
                let counts = snapshot.split((query, &form), None, control)?;
                Ok(run.entries(&counts, &form))
            },
            reader.wakeup(),
        )
        .map_err(|error| self.failure(error))?;
        self.job = Some(job);
        Ok(())
    }

    /// 記録の条件か集計の指定を今の表に当てられない。記録の条件と集計の指定を、折り返して全文で添える。
    fn inapplicable(&self) -> Vec<String> {
        let language = self.language;
        let mut lines = vec![sentence(language, PaletteCompareWord::Inapplicable, &[])];
        for (word, text) in [
            (PaletteCompareWord::Conditions, self.record.conditions()),
            (PaletteCompareWord::Totals, self.record.totals()),
        ] {
            lines.extend(wrapped(&sentence(language, word, &[text])));
        }
        lines
    }

    /// 裏の仕事が走っているか。
    pub(crate) const fn running(&self) -> bool {
        self.job.is_some()
    }

    /// 走っている裏の仕事をやめさせる（結果は「やめました」で届く）。
    pub(crate) fn cancel(&self) {
        if let Some(job) = &self.job {
            job.cancel();
        }
    }

    /// 裏の仕事が終わっていれば、画面に出す行。
    pub(crate) fn poll(&mut self) -> Option<Vec<String>> {
        let result = self.job.as_mut()?.take_result()?;
        self.job = None;
        Some(match result {
            Ok(now) => {
                RunComparison::new(&self.record, &now, self.screen.as_deref()).lines(self.language)
            }
            Err(error) => self.failure(error),
        })
    }

    /// 失敗の行。取り消しと原本の変化は、比べていないことを言う文にする。
    fn failure(&self, error: EncodingCheckFailure) -> Vec<String> {
        let word = match error {
            EncodingCheckFailure::Cancelled => PaletteCompareWord::Cancelled,
            EncodingCheckFailure::ChangedOutside => PaletteCompareWord::Changed,
            EncodingCheckFailure::Read(_)
            | EncodingCheckFailure::Spawn(_)
            | EncodingCheckFailure::Panicked => {
                let text = crate::encoding_inspection::failure_message(error, self.language);
                return wrapped(&text);
            }
        };
        wrapped(&sentence(self.language, word, &[]))
    }
}

/// ファイルに保存していない表とは比べられない。
pub(crate) fn no_file(language: Language) -> Vec<String> {
    wrapped(&sentence(language, PaletteCompareWord::NoFile, &[]))
}

/// 比べる記録のファイルを、OS の画面で `*.run.csv` から選ばせる。やめれば `None`。試験では OS の画面を開かない
/// （答える人がおらず、終わらなくなる）。
#[cfg(all(windows, not(test)))]
pub(crate) fn choose(current: &Path, language: Language) -> Option<PathBuf> {
    let _: &Path = current;
    nene_ledger_ui_win32::desktop::choose_run_record(language)
}

/// 比べる記録のファイル（試験と Windows のほか）。開いている表 `current` の隣の `名前.run.csv`（`:open-checks` と
/// 同じく、欄に道を打たせない）。
#[cfg(any(not(windows), test))]
pub(crate) fn choose(current: &Path, language: Language) -> Option<PathBuf> {
    let _: Language = language;
    current
        .file_name()
        .map(|_name| current.with_extension("run.csv"))
}
