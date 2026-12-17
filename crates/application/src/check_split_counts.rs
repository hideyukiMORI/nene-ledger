//! 検査の結果を 2 つのファイルに分けるときの件数（ADR 0053 の決定 4）。

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use nene_ledger_core::cell_fault::CellFault;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_split_word::PaletteSplitWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::check_verdict::CheckVerdict;
use crate::column_totals::ColumnTotals;

/// 見出しを除く全部の行の内訳と、指定した列の正常・要確認の集計（ADR 0053 の追記）。全体 ＝ 対象外 ＋ 正常 ＋ 要確認 が、
/// 組み立て方から必ず成り立つ。確認の画面と書く時点で比べるので、件数と集計のどちらが違っても等しくない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckSplitCounts {
    outside: u64,
    passed: u64,
    flagged: u64,
    totals: Vec<ColumnTotals>,
    /// 列（0 始まり）と理由の固定の名前ごとの違反の数（初めて出た順）。実行の記録を付けるときだけ数える（ADR 0054 の決定 6）。
    faults: Option<Vec<((usize, &'static str), u64)>>,
}

impl CheckSplitCounts {
    /// 1 行も数えていない（集計の列は無い）。
    #[must_use]
    pub const fn none() -> Self {
        Self::with_totals(Vec::new())
    }

    /// 1 行も数えていない。集計の列ごとの空の合計 `totals` を持つ。
    #[must_use]
    pub const fn with_totals(totals: Vec<ColumnTotals>) -> Self {
        Self {
            outside: 0,
            passed: 0,
            flagged: 0,
            totals,
            faults: None,
        }
    }

    /// 列と理由ごとの違反も数える（実行の記録のため）。
    #[must_use]
    pub fn with_faults(self) -> Self {
        Self {
            faults: Some(Vec::new()),
            ..self
        }
    }

    /// 要確認の 1 行の違反 `faults`（列と理由）を、列と理由の固定の名前ごとに足す。違反を数えないときは何もしない。
    pub fn add_faults(&mut self, faults: &[(usize, CellFault)]) {
        let Some(tally) = self.faults.as_mut() else {
            return;
        };
        for &(column, fault) in faults {
            let key = (column, fault.key());
            match tally.iter_mut().find(|(known, _)| *known == key) {
                Some((_, count)) => *count = count.saturating_add(1),
                None => tally.push((key, 1)),
            }
        }
    }

    /// 列（0 始まり）と理由の固定の名前ごとの違反の数。列の順に並べ、同じ列では初めて出た順。数えていなければ空。
    #[must_use]
    pub fn faults(&self) -> Vec<((usize, &'static str), u64)> {
        let mut faults = self.faults.clone().unwrap_or_default();
        faults.sort_by_key(|((column, _), _)| *column);
        faults
    }

    /// 正常（`flagged` が偽）か要確認の 1 行 `row` を、集計の列ごとに足す。単位の種類が上限を超えた列があれば、その列の名前。
    ///
    /// # Errors
    ///
    /// 単位の種類が上限を超えた列の名前。
    pub fn add_amounts(&mut self, flagged: bool, row: &[Option<String>]) -> Result<(), String> {
        for totals in &mut self.totals {
            if !totals.add(flagged, row) {
                return Err(String::from(totals.label()));
            }
        }
        Ok(())
    }

    /// 集計の列ごとの合計（指定の順）。
    #[must_use]
    pub fn totals(&self) -> &[ColumnTotals] {
        &self.totals
    }

    /// 判定 `verdict` の 1 行を数える。
    pub fn add(&mut self, verdict: &CheckVerdict) {
        let slot = match verdict {
            CheckVerdict::Outside => &mut self.outside,
            CheckVerdict::Passed => &mut self.passed,
            CheckVerdict::Flagged(_) => &mut self.flagged,
        };
        *slot = slot.saturating_add(1);
    }

    /// 見出しを除く全部の行の数。
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.outside
            .saturating_add(self.passed)
            .saturating_add(self.flagged)
    }

    /// 対象外の行の数。
    #[must_use]
    pub const fn outside(&self) -> u64 {
        self.outside
    }

    /// 正常な行の数。
    #[must_use]
    pub const fn passed(&self) -> u64 {
        self.passed
    }

    /// 要確認の行の数。
    #[must_use]
    pub const fn flagged(&self) -> u64 {
        self.flagged
    }

    /// 確認・完了・数え直しの画面の行。先頭の文 `first`、件数、集計の列ごと単位ごとの合計、正常と要確認の書き出す先
    /// `[ok, review]`。
    #[must_use]
    pub fn lines(
        &self,
        language: Language,
        first: PaletteSplitWord,
        [ok, review]: [&str; 2],
    ) -> Vec<String> {
        let counts = [self.total(), self.outside, self.passed, self.flagged].map(|n| n.to_string());
        let fill = |label, args: &[&str]| {
            wording::fill(language, Word::Palette(PaletteWord::Split(label)), args)
        };
        [
            String::from(wording::text(
                language,
                Word::Palette(PaletteWord::Split(first)),
            )),
            fill(
                PaletteSplitWord::Counts,
                &[&counts[0], &counts[1], &counts[2], &counts[3]],
            ),
        ]
        .into_iter()
        .chain(self.totals.iter().flat_map(|totals| totals.lines(language)))
        .chain([
            fill(PaletteSplitWord::OkFile, &[ok]),
            fill(PaletteSplitWord::ReviewFile, &[review]),
        ])
        .collect()
    }
}
