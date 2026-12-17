//! 確かめた手順を表に当てている途中の段（ADR 0052 の決定 5）。当てる前の表を持ち、途中で止めたら（Esc・失敗・外での
//! 変更）その表に戻す。裏の仕事（行の条件・照合）は、打った命令と同じ中止できる仕事を使う。

use nene_ledger_application::applied_recipe::AppliedRecipe;
use nene_ledger_application::document::Document;
use nene_ledger_application::procedure_plan::ProcedurePlan;
use nene_ledger_application::query_results::QueryResults;
use nene_ledger_store::encoding_check_job::EncodingCheckJob;

use crate::table_match::TableMatch;

/// 当てている途中の手順。
#[derive(Debug)]
pub(crate) struct ProcedureRun {
    /// 当てる前の表（止めたら戻す）。
    before: Box<Document>,
    plan: ProcedurePlan,
    /// 当てている手順のファイル（当て終えたら表に印を付ける）。
    recipe: AppliedRecipe,
    rows: Option<EncodingCheckJob<QueryResults>>,
    matching: Option<TableMatch>,
}

impl ProcedureRun {
    /// 当てる前の表 `before` に、手順のファイル `recipe` の手順 `plan` を当て始める。
    pub(crate) fn new(
        before: Box<Document>,
        (plan, recipe): (ProcedurePlan, AppliedRecipe),
    ) -> Self {
        Self {
            before,
            plan,
            recipe,
            rows: None,
            matching: None,
        }
    }

    /// 当てる手順。
    pub(crate) const fn plan(&self) -> &ProcedurePlan {
        &self.plan
    }

    /// 行の条件を当てる裏の仕事を持たせる。
    pub(crate) fn wait_rows(&mut self, job: EncodingCheckJob<QueryResults>) {
        self.rows = Some(job);
    }

    /// 照合の裏の仕事を持たせる。
    pub(crate) fn wait_match(&mut self, job: TableMatch) {
        self.matching = Some(job);
    }

    /// 裏の仕事が走っているか。
    pub(crate) const fn running(&self) -> bool {
        self.rows.is_some() || self.matching.is_some()
    }

    /// 行の条件の仕事が終わっていれば、その結果。
    pub(crate) fn take_rows(
        &mut self,
    ) -> Option<Result<QueryResults, nene_ledger_store::encoding_check_failure::EncodingCheckFailure>>
    {
        let result = self.rows.as_mut()?.take_result()?;
        self.rows = None;
        Some(result)
    }

    /// 照合の仕事が終わっていれば、結果の行と、結果を持つ照合。
    pub(crate) fn take_match(
        &mut self,
    ) -> Option<(
        Result<Vec<String>, nene_ledger_store::encoding_check_failure::EncodingCheckFailure>,
        TableMatch,
    )> {
        let result = self.matching.as_mut()?.poll()?;
        let task = self.matching.take()?;
        Some((result, task))
    }

    /// 走っている裏の仕事をやめさせる。
    pub(crate) fn cancel(&self) {
        if let Some(job) = &self.rows {
            job.cancel();
        }
    }

    /// 当て終えた手順のファイルと、当てる前の戻せる手の数。
    pub(crate) fn into_recipe(self) -> (AppliedRecipe, usize) {
        let depth = self.before.undo_depth();
        (self.recipe, depth)
    }

    /// 当てる前の表。
    pub(crate) fn into_before(self) -> Document {
        *self.before
    }
}
