//! 進んでいる全部の置換（ADR 0030 の決定 6）。

use alloc::string::String;
use alloc::vec::Vec;

use nene_ledger_core::cell_change::CellChange;
use nene_ledger_core::find_query::FindQuery;

use crate::find_scope::FindScope;
use crate::replace_completion::ReplacementLines;
use crate::search_stamp::SearchStamp;
use nene_ledger_core::language::Language;

/// 進んでいる全部の置換。探す問い（`scope`）と置き換える文字、数え始めたときの表の版、裏で数える仕事を合成ルートが
/// 取ったか、進み具合、数え終えた書き換え（セルの書き換えと、そのセルのファイルの今の値）と飛ばしたレコードの数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReplaceRun {
    query: FindQuery,
    pending: Option<(FindScope, String)>,
    stamp: SearchStamp,
    progress: Option<(u64, u64)>,
    counted: Option<(Vec<(CellChange, String)>, u64)>,
    /// 数え終えた書き換えの内訳（確かめの行に出す・GitHub Issue #289）。
    lines: ReplacementLines,
}

impl ReplaceRun {
    /// 表の版 `revision` で、`scope` の当たりを `replacement` に置き換える数えを始める。
    pub(crate) fn new(scope: FindScope, replacement: String, stamp: SearchStamp) -> Self {
        Self {
            query: scope.query().clone(),
            pending: Some((scope, replacement)),
            stamp,
            progress: None,
            counted: None,
            lines: Vec::new(),
        }
    }

    /// 数え終わった後も確認中の強調に使う。
    pub(crate) const fn query(&self) -> &FindQuery {
        &self.query
    }

    pub(crate) const fn revision(&self) -> u64 {
        self.stamp.revision()
    }

    pub(crate) const fn stamp(&self) -> SearchStamp {
        self.stamp
    }

    /// 編集値を含む範囲と置換文字列を合成ルートに1度だけ渡す。
    pub(crate) fn take(&mut self) -> Option<(FindScope, String)> {
        self.pending.take()
    }

    pub(crate) const fn progress(&self) -> Option<(u64, u64)> {
        self.progress
    }

    pub(crate) fn set_progress(&mut self, done: u64, total: u64) {
        self.progress = Some((done, total));
    }

    /// 数え終えた書き換えと、飛ばしたレコードの数（件数を見せている間）。
    pub(crate) fn counted(&self) -> Option<&(Vec<(CellChange, String)>, u64)> {
        self.counted.as_ref()
    }

    pub(crate) fn set_counted(
        &mut self,
        changes: Vec<(CellChange, String)>,
        skipped: u64,
        lines: ReplacementLines,
    ) {
        self.lines = lines;
        self.counted = Some((changes, skipped));
    }

    /// 背景で完成した表示文字列を借りる。ここでは巨大な値を読み直さない。
    pub(crate) fn lines(&self, language: Language) -> &[(String, bool)] {
        self.lines
            .iter()
            .find(|(key, _)| *key == language)
            .map_or(&[], |(_, lines)| lines.as_slice())
    }

    /// 数え終えた書き換えを取り出す（置き換えるとき）。
    pub(crate) fn take_counted(&mut self) -> Option<(Vec<(CellChange, String)>, u64)> {
        self.lines.clear();
        self.counted.take()
    }
}
