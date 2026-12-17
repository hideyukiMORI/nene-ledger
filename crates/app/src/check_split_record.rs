//! 2 つのファイルの書き出しに付ける実行の記録の、書く前に決まる事実（ADR 0054）。

use crate::check_split_output::shown;
use crate::encoding_snapshot::EncodingSnapshot;
use nene_ledger_application::made_by::MadeBy;
use nene_ledger_application::recorded_file::RecordedFile;
use nene_ledger_application::run_record::{RunRecord, confirm_lines};
use nene_ledger_core::language::Language;
use nene_ledger_store::encoding_check_failure::EncodingCheckFailure;
use std::path::{Path, PathBuf};

/// 実行の記録の書き出す先と、書く時点の表から決まる事実（条件の文・未保存の編集の有無・対象の範囲・作り方）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SplitRecord {
    path: PathBuf,
    /// 元のファイルの名前（フォルダを含まない）。
    source: String,
    conditions: String,
    unsaved: bool,
    filtered: bool,
    /// 結果の作り方（当てた手順と式で作った列・ADR 0054 の追記 #1410）。
    made: MadeBy,
}

impl SplitRecord {
    /// 元のファイル `original` の隣の記録 `売上.run.csv` と、検査の条件の文 `conditions`・未保存の編集があるか
    /// `unsaved`・検査のほかに絞り込みがあるか `filtered`。
    pub(crate) fn new(
        original: &Path,
        (conditions, unsaved, filtered): (String, bool, bool),
    ) -> Self {
        Self {
            path: original.with_extension("run.csv"),
            source: shown(original),
            conditions,
            unsaved,
            filtered,
            made: MadeBy::none(),
        }
    }

    /// 結果の作り方 `made`（表の [`nene_ledger_application::document::Document::made_by`]）を足す。
    pub(crate) fn with_made(self, made: MadeBy) -> Self {
        Self { made, ..self }
    }

    /// 記録の書き出す先。
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// 確認と完了の画面に足す行（記録の名前・記録する条件の文・未保存の編集の注意）。
    pub(crate) fn lines(&self, language: Language) -> Vec<String> {
        confirm_lines(
            language,
            &shown(&self.path),
            (&self.conditions, self.unsaved),
            &self.made,
        )
    }

    /// 元のファイルの元のバイト列のハッシュを求め、出力より前に決まる記録の事実にする。
    pub(crate) fn run(
        &self,
        snapshot: &EncodingSnapshot,
        stopped: &dyn Fn() -> bool,
    ) -> Result<RunRecord, EncodingCheckFailure> {
        let (bytes, sha256) = snapshot.source_digest(stopped)?;
        Ok(RunRecord::new(
            RecordedFile::new(self.source.clone(), bytes, sha256),
            self.unsaved,
            (self.conditions.clone(), self.filtered),
        )
        .with_made(self.made.clone()))
    }
}
