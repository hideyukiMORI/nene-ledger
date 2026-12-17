//! 手順のファイル（`.nlrecipe`）を確かめてから当てる・保存する段（ADR 0052 の決定 5・9）。照合の条件ファイルの
//! [`crate::match_rule_file::MatchRuleFile`] と同じ二段の確かめで、同じ道筋・同じ中身・同じ表の版で二度目の Enter を
//! 押したときだけ進む。確かめる段では表に触らず、行の条件の件数は既存の中止できる裏の仕事で数える。

#[cfg(windows)]
use nene_ledger_adapters_windows::check_text;
#[cfg(not(windows))]
use nene_ledger_adapters_x11::check_text;
use nene_ledger_application::applied_recipe::AppliedRecipe;
use nene_ledger_application::cp932::Cp932;
use nene_ledger_application::document::Document;
use nene_ledger_application::encoding_target::EncodingTarget;
use nene_ledger_application::procedure::{EXTENSION, LOAD, Procedure, SAVE};
use nene_ledger_application::procedure_plan::{ProcedurePlan, Tables};
use nene_ledger_application::procedure_refusal::{ProcedureRefusal, fault, fill};
use nene_ledger_application::query_results::QueryResults;
use nene_ledger_application::row_query::RowQuery;
use nene_ledger_application::run_comparison::wrapped;
use nene_ledger_application::write_kind::WriteKind;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_procedure_fault_word::PaletteProcedureFaultWord as Fault;
use nene_ledger_core::palette_procedure_word::PaletteProcedureWord as Said;
use nene_ledger_store::encoding_check_failure::EncodingCheckFailure;
use nene_ledger_store::encoding_check_job::EncodingCheckJob;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::encoding_snapshot::EncodingSnapshot;
use crate::reader::Reader;

/// 確かめた手順。同じ手順・同じ表の版の二度目の Enter で当てるか書く。
#[derive(Debug)]
pub(crate) struct ProcedureFile {
    path: PathBuf,
    text: String,
    save: bool,
    revisions: Vec<u64>,
    plan: Option<ProcedurePlan>,
    lines: Vec<String>,
    /// 件数の行を差し込む所（`lines` の中の位置）。
    count_at: usize,
    count: Option<EncodingCheckJob<QueryResults>>,
}

impl ProcedureFile {
    /// 欄 `input` が手順の命令なら、保存か（`true`）と、続く道筋（空なら OS の画面で選ばせる）。
    pub(crate) fn command(input: &str) -> Option<(bool, &str)> {
        [(false, LOAD), (true, SAVE)]
            .into_iter()
            .find_map(|(save, command)| {
                let rest = input.strip_prefix(command)?;
                (rest.is_empty() || rest.starts_with(' ')).then(|| (save, rest.trim()))
            })
    }

    /// 道筋 `path` の手順を読み、表 `tables` に読み替えて確かめる。読めない・当てられないなら、その理由の行。
    pub(crate) fn load(
        path: &Path,
        tables: Tables<'_>,
        (cp932, language): (&Cp932, Language),
    ) -> Result<Self, Vec<String>> {
        let name = path.display().to_string();
        let refuse = |refusal: ProcedureRefusal| wrapped(&refusal.sentence(language, &name));
        extension(path).map_err(refuse)?;
        let text = check_text::read(path).map_err(|error| {
            // UTF-8 で読めないファイルは手順ではない（手順は UTF-8 で書く・ADR 0052 の決定 1）。
            let word = if error.kind() == ErrorKind::FileTooLarge {
                Fault::TooLarge
            } else if error.kind() == ErrorKind::InvalidData {
                Fault::NotProcedure
            } else {
                Fault::Unreadable
            };
            refuse(ProcedureRefusal::whole(word, &name))
        })?;
        let procedure = Procedure::parse(&text).map_err(refuse)?;
        let plan = ProcedurePlan::new(&procedure, tables, (cp932, language)).map_err(refuse)?;
        let mut lines = wrapped(&fill(language, Said::LoadReady, &[]));
        lines.push(name);
        if tables.0.display_changed() {
            lines.extend(wrapped(&fill(language, Said::ResetDisplay, &[])));
        }
        let count_at = lines.len().saturating_add(plan.count_at());
        lines.extend(plan.lines().iter().cloned());
        if plan.rows().is_some() && !plan.countable() {
            lines.insert(
                count_at,
                format!("  {}", fill(language, Said::CountLater, &[])),
            );
        }
        Ok(Self {
            path: path.to_path_buf(),
            text,
            save: false,
            revisions: revisions(tables),
            plan: Some(plan),
            lines,
            count_at,
            count: None,
        })
    }

    /// 今の画面から作った手順 `procedure` を、読み戻して同じ字になると確かめてから、道筋 `path` に書く中身にする。
    /// 出力の段が無ければ、そのことを添える。表 `tables` は版を覚えるだけ（式の列は既に表にあるので、読み替えは当てるときに確かめる）。
    pub(crate) fn save(
        path: &Path,
        procedure: &Procedure,
        tables: Tables<'_>,
        language: Language,
    ) -> Result<Self, Vec<String>> {
        let name = path.display().to_string();
        let refuse = |refusal: ProcedureRefusal| wrapped(&refusal.sentence(language, &name));
        extension(path).map_err(refuse)?;
        let text = procedure.render();
        let again = Procedure::parse(&text).map_err(refuse)?;
        if again.render() != text {
            return Err(refuse(ProcedureRefusal::whole(Fault::Unsupported, "")));
        }
        let mut lines = wrapped(&fill(language, Said::SaveReady, &[]));
        lines.push(name);
        lines.extend(text.lines().map(String::from));
        if output_missing(procedure) {
            lines.extend(wrapped(&fill(language, Said::NoOutput, &[])));
        }
        Ok(Self {
            path: path.to_path_buf(),
            text,
            save: true,
            revisions: revisions(tables),
            plan: None,
            lines,
            count_at: 0,
            count: None,
        })
    }

    /// 前に確かめたものと同じ手順・道筋・表の版か。
    pub(crate) fn same(&self, other: &Self) -> bool {
        self.path == other.path
            && self.text == other.text
            && self.save == other.save
            && self.revisions == other.revisions
    }

    /// 保存の段か。
    pub(crate) const fn saving(&self) -> bool {
        self.save
    }

    /// 確かめた結果の画面の行。
    pub(crate) fn lines(&self) -> &[String] {
        &self.lines
    }

    /// 当てる手順のファイルの名前（フォルダを含まない）と、確かめるために読んだ中身の版と SHA-256（後で読み直さない・
    /// ADR 0054 の追記 #1410）。
    pub(crate) fn recipe(&self) -> AppliedRecipe {
        let name = crate::check_split_output::shown(&self.path);
        AppliedRecipe::read(name, &self.text)
    }

    /// 当てる手順（保存の段なら `None`）。
    pub(crate) fn into_plan(self) -> Option<ProcedurePlan> {
        self.plan
    }

    /// 保存の段の中身を、新しいファイルとして書く（既にあれば置き換えない）。結果の画面の行。
    pub(crate) fn write(&self, language: Language) -> Vec<String> {
        let name = self.path.display().to_string();
        match check_text::create(&self.path, &self.text) {
            Ok(()) => vec![fill(language, Said::Saved, &[]), name],
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                wrapped(&fault(language, Fault::Exists, &[&name]))
            }
            Err(_error) => wrapped(&fault(language, Fault::Unwritable, &[&name])),
        }
    }

    /// 行の条件を今の表で数え始める（式の列を指さないときだけ）。表には触らない。
    pub(crate) fn start_count(
        &mut self,
        (document, reader): (&Document, &Reader),
        (cp932, language): (&Cp932, Language),
    ) {
        let Some((_, input)) = self
            .plan
            .as_ref()
            .filter(|plan| plan.countable())
            .and_then(ProcedurePlan::rows)
        else {
            return;
        };
        let width = document.widths().columns().len();
        let Some(query) = RowQuery::parse_with_cp932(input, width, Some(cp932)) else {
            return;
        };
        if let Ok(job) = query_job((document, reader), query, language) {
            self.count = Some(job);
            self.lines.insert(
                self.count_at,
                format!("  {}", fill(language, Said::Counting, &[])),
            );
        }
    }

    /// 件数を数えているか。
    pub(crate) const fn counting(&self) -> bool {
        self.count.is_some()
    }

    /// 数え終えていれば、件数の行に置き換えて `true`。
    pub(crate) fn poll_count(&mut self, language: Language) -> bool {
        let Some(result) = self.count.as_mut().and_then(EncodingCheckJob::take_result) else {
            return false;
        };
        self.count = None;
        let counted = match (result, self.plan.as_ref()) {
            (Ok(results), Some(plan)) => plan.count_lines(&results),
            (Err(error), _) => {
                let text = crate::encoding_inspection::failure_message(error, language);
                vec![format!("  {text}")]
            }
            (Ok(_), None) => Vec::new(),
        };
        // 「数えています」の 1 行を、件数の行に置き換える。
        self.lines
            .splice(self.count_at..self.count_at.saturating_add(1), counted);
        true
    }
}

/// 手順のファイルの名前は `.nlrecipe` で終わる。
fn extension(path: &Path) -> Result<(), ProcedureRefusal> {
    if path.extension().and_then(|s| s.to_str()) == Some(EXTENSION) {
        Ok(())
    } else {
        Err(ProcedureRefusal::whole(Fault::Extension, ""))
    }
}

/// 出力の段階が無い手順か。
fn output_missing(procedure: &Procedure) -> bool {
    !procedure.steps().iter().any(|step| {
        matches!(
            step,
            nene_ledger_application::procedure_step::ProcedureStep::Export(_)
                | nene_ledger_application::procedure_step::ProcedureStep::Split(..)
                | nene_ledger_application::procedure_step::ProcedureStep::Group(..)
        )
    })
}

/// 表の版（操作中の表と、あれば隣の表）。
fn revisions((main, other): Tables<'_>) -> Vec<u64> {
    let mut revisions = vec![main.content_revision()];
    revisions.extend(other.map(|(document, _)| document.content_revision()));
    revisions
}

/// 行の条件 `query` を、表 `document` の今の行に当てる裏の仕事（打った行の条件と同じ `EncodingSnapshot::query`）。
pub(crate) fn query_job(
    (document, reader): (&Document, &Reader),
    query: RowQuery,
    language: Language,
) -> Result<EncodingCheckJob<QueryResults>, EncodingCheckFailure> {
    let target = EncodingTarget::new(WriteKind::Export, reader.format().encoding());
    let header = document.file_header();
    let snapshot = EncodingSnapshot::capture(reader, document.changes(), (target, language))?;
    EncodingCheckJob::spawn(
        move |control| snapshot.query(query, header, control),
        reader.wakeup(),
    )
}

/// 手順のファイルの初めの名前：`元の名前.nlrecipe`。まだファイルの無い表は `無題.nlrecipe`。
fn file_name(current: Option<&Path>, language: Language) -> String {
    let stem = crate::formula_files::file_name(current, language);
    let base = stem.strip_suffix(".formulas.txt").unwrap_or(&stem);
    format!("{base}.{EXTENSION}")
}

/// 手順のファイルを OS の画面で選ばせる（保存なら新しい名前）。やめれば `None`。
#[cfg(all(windows, not(test)))]
pub(crate) fn choose(current: Option<&Path>, save: bool, language: Language) -> Option<PathBuf> {
    if save {
        nene_ledger_ui_win32::desktop::choose_recipe_save(
            current.and_then(Path::parent),
            &file_name(current, language),
            language,
        )
    } else {
        nene_ledger_ui_win32::desktop::choose_recipe_file(language)
    }
}

/// 選ぶ画面の無いときの手順のファイル：今のファイルのフォルダの `元の名前.nlrecipe`。
#[cfg(any(not(windows), test))]
pub(crate) fn beside(current: Option<&Path>, language: Language) -> PathBuf {
    nene_ledger_store::locating::folder_of(current).join(file_name(current, language))
}
