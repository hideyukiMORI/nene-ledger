//! 画面の検査の結果を、正常な行と要確認の行の 2 つのファイルに書き出す段（ADR 0053）。数えて確認を見せ、Enter で
//! 書く時点の表で数え直しながら書く。件数が変わっていれば書かずに、新しい件数で確認し直す。

use crate::check_split_output::{SplitOutcome, count, sentence, shown, write};
use crate::encoding_snapshot::EncodingSnapshot;
use crate::reader::Reader;
use nene_ledger_application::check_split_counts::CheckSplitCounts;
use nene_ledger_application::check_split_form::CheckSplitForm;
use nene_ledger_application::cp932::Cp932;
use nene_ledger_application::document::Document;
use nene_ledger_application::encoding_target::EncodingTarget;
use nene_ledger_application::export_shape::ExportShape;
use nene_ledger_application::row_query::RowQuery;
use nene_ledger_application::write_kind::WriteKind;
use nene_ledger_core::language::Language;
use nene_ledger_core::line_ending::LineEnding;
use nene_ledger_core::palette_split_word::PaletteSplitWord;
use nene_ledger_core::quote_policy::QuotePolicy;
use nene_ledger_store::encoding_check_failure::EncodingCheckFailure;
use nene_ledger_store::encoding_check_job::EncodingCheckJob;
use std::path::{Path, PathBuf};

/// 検査の結果を 2 つのファイルに書き出す段。
#[derive(Debug)]
pub(crate) struct CheckSplitTask {
    /// 正常・要確認の書き出す先（原本の隣）。
    paths: [PathBuf; 2],
    /// 確認の画面に出した件数（Enter で書くときに照らす）。
    confirmed: Option<CheckSplitCounts>,
    job: Option<EncodingCheckJob<SplitOutcome>>,
    /// 裏の仕事が書いているか（数えているだけでないか）。
    writing: bool,
    language: Language,
}

impl CheckSplitTask {
    /// 画面の検査の結果を数え始める。検査の結果が無い・ファイルの無い表なら、その文を返す。
    pub(crate) fn start(
        table: (&Document, &Reader),
        cp932: &Cp932,
        language: Language,
    ) -> Result<Self, String> {
        let paths = table
            .1
            .path()
            .map(destinations)
            .ok_or_else(|| sentence(language, PaletteSplitWord::NoFile, &[]))?;
        let mut task = Self {
            paths,
            confirmed: None,
            job: None,
            writing: false,
            language,
        };
        task.spawn(table, cp932, None)?;
        Ok(task)
    }

    /// 確認した件数で書き始める（数え直して違えば書かない）。確認していなければ何もしない。
    pub(crate) fn write(
        &mut self,
        table: (&Document, &Reader),
        cp932: &Cp932,
    ) -> Result<(), String> {
        let Some(expected) = self.confirmed.take() else {
            return Ok(());
        };
        self.spawn(table, cp932, Some(expected))
    }

    /// 裏の仕事を走らせる。`expected` があれば書く、無ければ数えるだけ。
    fn spawn(
        &mut self,
        (document, reader): (&Document, &Reader),
        cp932: &Cp932,
        expected: Option<CheckSplitCounts>,
    ) -> Result<(), String> {
        let language = self.language;
        let no_check = || sentence(language, PaletteSplitWord::NoCheck, &[]);
        let input = document.check_query().ok_or_else(no_check)?;
        let width = document.widths().columns().len();
        let query = RowQuery::parse_with_cp932(&input, width, Some(cp932)).ok_or_else(no_check)?;
        let form = form_of(document, reader, language);
        let target = EncodingTarget::new(WriteKind::Export, reader.format().encoding());
        let failed = |error| crate::encoding_inspection::failure_message(error, language);
        let snapshot = EncodingSnapshot::capture(reader, document.changes(), (target, language))
            .map_err(failed)?;
        let paths = self.paths.clone();
        let job = EncodingCheckJob::spawn(
            move |control| match expected {
                None => count(&snapshot, (query, &form), &paths, control),
                Some(expected) => write(&snapshot, (query, &form), (&paths, expected), control),
            },
            reader.wakeup(),
        )
        .map_err(failed)?;
        self.job = Some(job);
        self.writing = expected.is_some();
        Ok(())
    }

    /// 裏の仕事が走っているか。
    pub(crate) const fn running(&self) -> bool {
        self.job.is_some()
    }

    /// 確認の画面を出していて、Enter で書けるか。
    pub(crate) const fn confirming(&self) -> bool {
        self.job.is_none() && self.confirmed.is_some()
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
            Ok(outcome) => self.finished(outcome),
            Err(error) => vec![self.failure(error)],
        })
    }

    /// 数え終えたか書き終えた。数え直しで件数が違ったら、その件数で確認し直す。
    fn finished(&mut self, (counts, written): SplitOutcome) -> Vec<String> {
        let first = if written {
            PaletteSplitWord::Done
        } else if self.writing {
            PaletteSplitWord::Recounted
        } else {
            PaletteSplitWord::Confirm
        };
        self.confirmed = (!written).then_some(counts);
        let [ok, review] = self.paths.each_ref().map(|path| shown(path));
        counts.lines(self.language, first, [&ok, &review])
    }

    /// 失敗の文。取り消しと原本の変化は、何も書いていないことを添えた文にする。
    fn failure(&self, error: EncodingCheckFailure) -> String {
        let label = match error {
            EncodingCheckFailure::Cancelled => PaletteSplitWord::Cancelled,
            EncodingCheckFailure::ChangedOutside => PaletteSplitWord::Changed,
            EncodingCheckFailure::Read(_)
            | EncodingCheckFailure::Spawn(_)
            | EncodingCheckFailure::Panicked => {
                return crate::encoding_inspection::failure_message(error, self.language);
            }
        };
        sentence(self.language, label, &[])
    }
}

/// 正常な行のファイルの形は元の表のまま（方言・文字コード・いちばん多い行の終わり方・BOM）。
fn form_of(document: &Document, reader: &Reader, language: Language) -> CheckSplitForm {
    let format = reader.format();
    let encoding = format.encoding();
    let ending = document
        .format_summary()
        .line_endings()
        .dominant()
        .unwrap_or(LineEnding::CrLf);
    let shape = ExportShape::new(
        format.dialect().with_units(encoding.units()),
        QuotePolicy::AsNeeded,
        ending,
    );
    CheckSplitForm::new(
        document.file_header(),
        document.check_labels(),
        language,
        (shape, !encoding.bom().is_empty()),
    )
}

/// 原本 `path` の隣の書き出す先。`売上.csv` なら `売上.ok.csv` と `売上.review.csv`（ADR 0053 の決定 5）。
fn destinations(path: &Path) -> [PathBuf; 2] {
    let ok = match path.extension() {
        Some(extension) => {
            let mut name = std::ffi::OsString::from("ok.");
            name.push(extension);
            path.with_extension(name)
        }
        None => path.with_extension("ok"),
    };
    [ok, path.with_extension("review.csv")]
}
