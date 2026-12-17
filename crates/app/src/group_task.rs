//! 複数の列でまとめて集計する段（`:group`・ADR 0055 の決定 2）。裏で数えて、操作の一覧の箱に 1 組ずつ並べる。
//! 組を選んで Enter でその組の行だけを表に出し（行の問いに組の絞り込みを渡す）、Esc で元の表示条件・カーソル・表示位置と
//! 箱の同じ組に戻る。箱の書き出しの項目は、確認してから `名前.group.csv` を新しく作る。

use crate::encoding_snapshot::EncodingSnapshot;
use crate::reader::Reader;
use nene_ledger_application::document::Document;
use nene_ledger_application::document::pane_position::PanePosition;
use nene_ledger_application::encoding_target::EncodingTarget;
use nene_ledger_application::export_view::ExportView;
use nene_ledger_application::group_command::{GroupCommand, refusal_sentence};
use nene_ledger_application::group_limit::GroupLimit;
use nene_ledger_application::group_page::{GroupScope, lines, word};
use nene_ledger_application::group_tally::GroupTally;
use nene_ledger_application::query_results::QueryResults;
use nene_ledger_application::row_query::RowQuery;
use nene_ledger_application::write_kind::WriteKind;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_group_word::PaletteGroupWord;
use nene_ledger_store::encoding_check_failure::EncodingCheckFailure;
use nene_ledger_store::encoding_check_job::EncodingCheckJob;
use std::path::PathBuf;
use std::sync::Arc;

/// 箱に出す行・項目の頭の行の番目・選ぶ項目。
pub(crate) type GroupView = (Vec<String>, Vec<usize>, usize);

/// グループ集計の段。
#[derive(Debug)]
pub(crate) struct GroupTask {
    /// 打った命令（打ち替えたら数え直す）。
    input: String,
    language: Language,
    /// 数えた範囲（絞り込み中なら表示中の行）。明細も同じ範囲から取る。
    view: Option<ExportView>,
    /// 絞り込み中か・表の全部の行の数（絞り込んでいなければ数えた行の数）。
    filtered: (bool, Option<u64>),
    /// 書き出す先（ファイルの無い表なら無い）。
    path: Option<PathBuf>,
    /// 数え始めたときの表の中身の版。
    revision: u64,
    tally: Option<Arc<GroupTally>>,
    /// 箱で選んでいる項目。
    selected: usize,
    /// 書き出しの項目の下に出す確認・結果の文。確認を出していれば `true`。
    note: Option<(String, bool)>,
    /// 明細を出す前の表示条件と位置（明細を出している間だけ）。
    detail: Option<(Option<QueryResults>, PanePosition)>,
    counting: Option<EncodingCheckJob<GroupTally>>,
    showing: Option<EncodingCheckJob<QueryResults>>,
    writing: Option<EncodingCheckJob<u64>>,
}

impl GroupTask {
    /// 命令 `input` で数え始める。命令の誤り・裏の仕事を始められないときは、その文を返す。
    pub(crate) fn start(
        (document, reader): (&Document, &Reader),
        (input, language): (&str, Language),
    ) -> Result<Self, String> {
        let width = document.widths().columns().len();
        let command = match GroupCommand::parse(input, width) {
            Some(Ok(command)) => command,
            Some(Err(refusal)) => return Err(refusal_sentence(refusal, language, width)),
            None => {
                return Err(word(
                    language,
                    PaletteGroupWord::Syntax,
                    &[&width.to_string()],
                ));
            }
        };
        let counts = document.export_counts();
        let mut task = Self {
            input: String::from(input),
            language,
            view: document.export_view(),
            filtered: (
                counts.is_some_and(|(all, shown)| all != shown),
                counts.map(|(all, _)| all),
            ),
            path: reader.path().map(|path| path.with_extension("group.csv")),
            revision: document.content_revision(),
            tally: None,
            selected: 0,
            note: None,
            detail: None,
            counting: None,
            showing: None,
            writing: None,
        };
        let tally = GroupTally::new(command, document.check_labels());
        let header = document.file_header();
        let snapshot = task.snapshot(document, reader)?;
        let job = EncodingCheckJob::spawn(
            move |control| {
                let mut tally = tally;
                let columns = tally.required_columns();
                let mut limit = None;
                snapshot.visit((&columns, header), control, |row| {
                    limit = tally.push(row).err();
                    limit.is_none()
                })?;
                match limit {
                    None => Ok(tally),
                    Some(limit) => Err(EncodingCheckFailure::Read(limit_sentence(
                        snapshot.language(),
                        &limit,
                    ))),
                }
            },
            reader.wakeup(),
        );
        task.counting = Some(task.started(job)?);
        Ok(task)
    }

    /// 数えた範囲の表の写し。
    fn snapshot(&self, document: &Document, reader: &Reader) -> Result<EncodingSnapshot, String> {
        let target = EncodingTarget::new(WriteKind::Export, reader.format().encoding());
        let changes = document.changes().with_export_view(self.view.as_ref());
        EncodingSnapshot::capture(reader, changes, (target, self.language))
            .map_err(|error| crate::encoding_inspection::failure_message(error, self.language))
    }

    /// 始めた裏の仕事か、始められなかった理由の文。
    fn started<T>(
        &self,
        job: Result<EncodingCheckJob<T>, EncodingCheckFailure>,
    ) -> Result<EncodingCheckJob<T>, String> {
        job.map_err(|error| crate::encoding_inspection::failure_message(error, self.language))
    }

    /// 数えた結果（試験で明細と比べる）。
    #[cfg(test)]
    pub(crate) fn tally(&self) -> Option<&GroupTally> {
        self.tally.as_deref()
    }

    /// 数え終えていれば、その命令（手順の出力として覚える・#1482）。数えている途中・やめた・失敗したときは `None`。
    pub(crate) fn counted_input(&self) -> Option<&str> {
        self.tally.as_ref().map(|_| self.input.as_str())
    }

    /// 打った命令。
    pub(crate) fn input(&self) -> &str {
        &self.input
    }

    /// 裏の仕事が走っているか。
    pub(crate) const fn running(&self) -> bool {
        self.counting.is_some() || self.showing.is_some() || self.writing.is_some()
    }

    /// 数えている間・明細を集めている間に箱に出す、見た行の数。走っていなければ `None`。
    pub(crate) fn progress(&self) -> Option<GroupView> {
        let checked = match (&self.counting, &self.showing) {
            (Some(job), _) => job.checked(),
            (None, Some(job)) => job.checked(),
            (None, None) => return self.writing.as_ref().map(|_| sentence("…   Esc")),
        };
        Some(sentence(&format!("… {checked}   Esc")))
    }

    /// 走っている裏の仕事をやめさせる（結果は出さない）。
    pub(crate) fn cancel(&self) {
        if let Some(job) = &self.counting {
            job.cancel();
        }
        if let Some(job) = &self.showing {
            job.cancel();
        }
        if let Some(job) = &self.writing {
            job.cancel();
        }
    }

    /// 数え終えて、表が数えたときのままか。
    pub(crate) fn current(&self, revision: u64) -> bool {
        self.tally.is_some() && self.revision == revision && !self.running()
    }

    /// 箱の行。表が数えたときから変わっていれば、数え直すよう知らせる行だけ。
    pub(crate) fn page(&self, revision: u64) -> GroupView {
        let Some(tally) = self.tally.as_deref() else {
            return (Vec::new(), Vec::new(), 0);
        };
        if self.revision != revision {
            return sentence(&word(self.language, PaletteGroupWord::Stale, &[]));
        }
        let name = self.path.as_deref().map(crate::group_output::shown);
        let (mut shown, starts) = lines(tally, self.language, self.scope(tally), name.as_deref());
        if let (Some((note, _)), Some(&at), true) = (&self.note, starts.first(), name.is_some()) {
            let after = starts.get(1).copied().unwrap_or(shown.len());
            let extra = nene_ledger_application::run_comparison::wrapped(&format!("    {note}"));
            let count = extra.len();
            shown.splice(after..after, extra);
            let moved = starts
                .iter()
                .map(|&start| start.saturating_add(count.saturating_mul(usize::from(start > at))))
                .collect();
            return (shown, moved, self.selected);
        }
        (shown, starts, self.selected)
    }

    /// 範囲の事実。
    fn scope(&self, tally: &GroupTally) -> GroupScope {
        let (filtered, total) = self.filtered;
        (filtered, total.unwrap_or_else(|| tally.rows()))
    }

    /// 箱の `entry` 番目の項目が書き出しなら `true`。
    fn is_export(&self, entry: usize) -> bool {
        entry == 0
            && self.path.is_some()
            && self
                .tally
                .as_deref()
                .is_some_and(|tally| !tally.groups().is_empty())
    }

    /// 箱の `entry` 番目の項目の組（書き出しの項目を除いた番目）。
    fn group_at(&self, entry: usize) -> usize {
        if self.path.is_some() {
            entry.saturating_sub(1)
        } else {
            entry
        }
    }

    /// 箱の `entry` 番目で Enter。書き出しなら確認か書き始め、組なら今の表示を取っておいて明細を取り始める。
    pub(crate) fn choose(
        &mut self,
        entry: usize,
        (document, reader): (&Document, &Reader),
    ) -> Result<(), String> {
        self.selected = entry;
        if self.is_export(entry) {
            return self.export((document, reader));
        }
        let tally = self.tally.clone().ok_or_else(String::new)?;
        let filter = tally
            .detail_filter(self.group_at(entry))
            .ok_or_else(String::new)?;
        let header = document.file_header();
        let snapshot = self.snapshot(document, reader)?;
        let job = EncodingCheckJob::spawn(
            move |control| snapshot.query(RowQuery::group(filter), header, control),
            reader.wakeup(),
        );
        self.showing = Some(self.started(job)?);
        self.detail = Some((document.row_view(), document.pane_position()));
        Ok(())
    }

    /// 書き出しの項目で Enter。確認を出していなければ（書き出す先が既にあれば断って）確認を出し、出していれば書く。
    fn export(&mut self, (document, reader): (&Document, &Reader)) -> Result<(), String> {
        let (Some(path), Some(tally)) = (self.path.clone(), self.tally.clone()) else {
            return Ok(());
        };
        let name = crate::group_output::shown(&path);
        if nene_ledger_store::pair_saving::existing(&[&path]).is_some() {
            self.note = Some((
                word(self.language, PaletteGroupWord::Exists, &[&name]),
                false,
            ));
            return Ok(());
        }
        if !self
            .note
            .as_ref()
            .is_some_and(|(_, confirming)| *confirming)
        {
            let groups = tally.groups().len().to_string();
            let rows = nene_ledger_application::group_csv::row_count(&tally).to_string();
            let text = word(
                self.language,
                PaletteGroupWord::Confirm,
                &[&name, &groups, &rows],
            );
            self.note = Some((text, true));
            return Ok(());
        }
        self.note = None;
        let target = EncodingTarget::new(WriteKind::Export, reader.format().encoding());
        let snapshot =
            EncodingSnapshot::capture(reader, document.changes(), (target, self.language))
                .map_err(|error| {
                    crate::encoding_inspection::failure_message(error, self.language)
                })?;
        let scope = self.scope(&tally);
        let job = EncodingCheckJob::spawn(
            move |control| crate::group_output::write(&path, &snapshot, (&tally, scope), control),
            reader.wakeup(),
        );
        self.writing = Some(self.started(job)?);
        Ok(())
    }

    /// 数える仕事か書く仕事が終わっていれば、箱に出す行。失敗したら、その文だけ。
    pub(crate) fn poll(&mut self, revision: u64) -> Option<GroupView> {
        if let Some(result) = self
            .counting
            .as_mut()
            .and_then(EncodingCheckJob::take_result)
        {
            self.counting = None;
            return Some(match result {
                Ok(tally) if self.revision == revision => {
                    self.tally = Some(Arc::new(tally));
                    self.page(revision)
                }
                Ok(_) => sentence(&word(self.language, PaletteGroupWord::Stale, &[])),
                Err(error) => self.failed(error),
            });
        }
        let result = self
            .writing
            .as_mut()
            .and_then(EncodingCheckJob::take_result)?;
        self.writing = None;
        let name = self
            .path
            .as_deref()
            .map(crate::group_output::shown)
            .unwrap_or_default();
        self.note = Some(match result {
            Ok(rows) => (
                word(
                    self.language,
                    PaletteGroupWord::Written,
                    &[&name, &rows.to_string()],
                ),
                false,
            ),
            Err(error) => (
                crate::encoding_inspection::failure_message(error, self.language),
                false,
            ),
        });
        Some(self.page(revision))
    }

    /// 失敗の文だけの箱。
    fn failed(&self, error: EncodingCheckFailure) -> GroupView {
        sentence(&crate::encoding_inspection::failure_message(
            error,
            self.language,
        ))
    }

    /// 明細を取る仕事が終わっていれば、その結果（失敗なら文）。失敗したら取っておいた表示を捨てる。
    pub(crate) fn poll_detail(&mut self) -> Option<Result<QueryResults, String>> {
        let result = self
            .showing
            .as_mut()
            .and_then(EncodingCheckJob::take_result)?;
        self.showing = None;
        Some(result.map_err(|error| {
            self.detail = None;
            crate::encoding_inspection::failure_message(error, self.language)
        }))
    }

    /// 明細から戻る。取っておいた表示条件と位置。
    pub(crate) fn leave(&mut self) -> Option<(Option<QueryResults>, PanePosition)> {
        self.detail.take()
    }
}

/// 文 `text` だけの箱（選べる項目は無い）。箱の幅で折り返す。
pub(crate) fn sentence(text: &str) -> GroupView {
    (
        nene_ledger_application::run_comparison::wrapped(text),
        Vec::new(),
        0,
    )
}

/// 上限を超えた文。
fn limit_sentence(language: Language, limit: &GroupLimit) -> String {
    match limit {
        GroupLimit::Groups => word(language, PaletteGroupWord::TooManyGroups, &[]),
        GroupLimit::Units(label) => word(language, PaletteGroupWord::TooManyUnits, &[label]),
    }
}
