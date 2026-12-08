//! 検査セッションとページ要求の所有者。保存先と続行許可は保持しない。

use crate::encoding_snapshot::EncodingSnapshot;
use crate::failure_text;
use crate::reader::Reader;
use nene_ledger_application::encoding_page::EncodingPage;
use nene_ledger_application::encoding_page_request::EncodingPageRequest;
use nene_ledger_application::encoding_target::EncodingTarget;
use nene_ledger_application::table_changes::TableChanges;
use nene_ledger_application::wakeup::Wakeup;
use nene_ledger_core::failure_check_word::FailureCheckWord;
use nene_ledger_core::language::Language;
use nene_ledger_store::encoding_check_failure::EncodingCheckFailure;
use nene_ledger_store::encoding_check_job::EncodingCheckJob;
use std::sync::Arc;

/// Viewerの世代は保存/読み直しでも進める。履歴revision単独の再利用を避ける。
#[derive(Debug)]
pub(crate) struct EncodingInspection {
    number: u64,
    revision: u64,
    request: u64,
    snapshot: Arc<EncodingSnapshot>,
    job: Option<EncodingCheckJob>,
}

impl EncodingInspection {
    pub(crate) fn new(
        (number, revision): (u64, u64),
        reader: &Reader,
        (changes, target): (TableChanges<'_>, EncodingTarget),
        language: Language,
    ) -> Result<Self, EncodingCheckFailure> {
        Ok(Self {
            number,
            revision,
            request: 0,
            snapshot: Arc::new(EncodingSnapshot::capture(
                reader,
                changes,
                (target, language),
            )?),
            job: None,
        })
    }

    pub(crate) fn is_current(&self, (number, revision): (u64, u64), reader: &Reader) -> bool {
        self.number == number && self.revision == revision && self.snapshot.matches(reader)
    }

    pub(crate) fn check_source(&self) -> Result<(), EncodingCheckFailure> {
        self.snapshot.check_source()
    }

    pub(crate) fn start(
        &mut self,
        request: EncodingPageRequest,
        wakeup: Arc<dyn Wakeup>,
    ) -> Result<(), EncodingCheckFailure> {
        self.cancel();
        self.request = self.request.checked_add(1).ok_or_else(|| {
            EncodingCheckFailure::Read(failure_text::check(
                self.snapshot.language(),
                FailureCheckWord::NumberExhausted,
                &[],
            ))
        })?;
        let snapshot = Arc::clone(&self.snapshot);
        self.job = Some(EncodingCheckJob::spawn(
            move |control| snapshot.inspect(request, control),
            wakeup,
        )?);
        Ok(())
    }

    pub(crate) fn key(&self) -> (u64, u64) {
        (self.number, self.request)
    }

    pub(crate) fn checked(&self) -> Option<u64> {
        self.job.as_ref().map(EncodingCheckJob::checked)
    }

    pub(crate) fn take_result(
        &mut self,
    ) -> Option<((u64, u64), Result<EncodingPage, EncodingCheckFailure>)> {
        let result = self.job.as_mut()?.take_result()?;
        self.job = None;
        Some((self.key(), result))
    }

    pub(crate) fn cancel(&mut self) {
        self.job = None;
    }
}

/// 読み取り専用の検査を完了できなかった理由。
pub(crate) fn failure_message(failure: EncodingCheckFailure, language: Language) -> String {
    match failure {
        EncodingCheckFailure::Cancelled => {
            failure_text::check(language, FailureCheckWord::Cancelled, &[])
        }
        EncodingCheckFailure::ChangedOutside => {
            failure_text::check(language, FailureCheckWord::SourceChanged, &[])
        }
        EncodingCheckFailure::Read(message) => message,
        EncodingCheckFailure::Spawn(kind) => failure_text::check(
            language,
            FailureCheckWord::NotStarted,
            &[&format!("{kind:?}")],
        ),
        EncodingCheckFailure::Panicked => {
            failure_text::check(language, FailureCheckWord::Incomplete, &[])
        }
    }
}
