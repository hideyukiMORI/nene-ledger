//! 保存順の位置を表示順に持つ。見出しは固定領域に置き、位置の列には含めない。
use crate::check_tally::CheckTally;
use crate::hidden_rows::HiddenRows;
use crate::query_positions::QueryPositions;
use crate::row_visibility::RowVisibility;
use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::header_rows::HeaderRows;

type Gap = Option<core::ops::Range<u64>>;

/// 照合した時点の行の位置。セルを直しても再実行まで動かさない（ADR 0040）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryResults {
    distinct: Option<crate::column_values::ColumnValues>,
    checks: Vec<crate::column_check::ColumnCheck>,
    input: String,
    positions: QueryPositions,
    /// 実際の位置が保存順なら、逆引きも非表示の適用も境界を二分探索できる。
    ordered: bool,
    /// 並べ替えも絞り込みも無いときは位置の配列を作らず表の長さだけを持つ。
    natural: Option<u64>,
    /// 保存順で指定した非表示と、照合結果の上で除く位置。
    hidden: HiddenRows,
    skipped: HiddenRows,
    unreadable: u64,
    scan_revision: Option<u64>,
    /// 検査した件数の内訳（GitHub #1406・#1449）。
    tally: Option<CheckTally>,
}

impl QueryResults {
    pub(crate) fn new(
        input: String,
        positions: Vec<u64>,
        unreadable: u64,
        distinct: Option<crate::column_values::ColumnValues>,
    ) -> Self {
        Self {
            distinct,
            checks: Vec::new(),
            input,
            ordered: positions.is_sorted(),
            positions: QueryPositions::List(alloc::sync::Arc::new(positions)),
            natural: None,
            hidden: HiddenRows::empty(),
            skipped: HiddenRows::empty(),
            unreadable,
            scan_revision: None,
            tally: None,
        }
    }

    pub(crate) fn matches(input: String, rows: crate::matching_rows::MatchingRows) -> Self {
        let mut view = Self::new(input, Vec::new(), 0, None);
        view.positions = QueryPositions::Matches(alloc::sync::Arc::new(rows));
        view
    }

    pub(crate) fn with_checks(mut self, checks: Vec<crate::column_check::ColumnCheck>) -> Self {
        self.checks = checks;
        self
    }

    pub(crate) const fn with_tally(mut self, tally: Option<CheckTally>) -> Self {
        self.tally = tally;
        self
    }

    /// 検査した件数の内訳。
    pub(crate) const fn tally(&self) -> Option<CheckTally> {
        self.tally
    }

    pub(crate) fn check(&self) -> Option<&crate::column_check::ColumnCheck> {
        self.checks.first()
    }

    pub(crate) fn checks(&self) -> &[crate::column_check::ColumnCheck] {
        &self.checks
    }

    pub(crate) fn check_for(
        &self,
        column: usize,
        revision: u64,
    ) -> Option<&crate::column_check::ColumnCheck> {
        self.checks
            .iter()
            .find(|rule| rule.column == column && !self.stale_unique(revision, rule))
    }

    pub(crate) fn check_editor(&self) -> Option<String> {
        self.check()?;
        let rules: Vec<_> = self
            .clauses()
            .filter(|clause| clause.starts_with("check "))
            .collect();
        Some(alloc::format!(
            ":checks {}",
            rules.join("; ").strip_prefix("check ")?
        ))
    }

    /// 照合の条件の文（打った形のまま）。
    pub(crate) fn input(&self) -> &str {
        &self.input
    }

    pub(crate) fn recheck(&self) -> Option<&str> {
        self.check().map(|_| self.input.as_str())
    }

    pub(crate) fn hidden_matches(&self) -> u64 {
        self.skipped.count()
    }

    pub(crate) fn filtered(&self) -> bool {
        self.natural.is_none()
    }

    pub(crate) fn in_save_order(&self) -> bool {
        self.ordered
    }

    /// 末尾の行だけは直前・直後に別のボタンが必要な場合がある。
    pub(crate) fn reveal_width(&self, half: u32) -> u32 {
        let width = self.button_width(half);
        if width > 0
            && self.len().checked_sub(1).is_some_and(|last| {
                self.gaps(last)
                    .is_some_and(|(a, b)| a.is_some() && b.is_some())
            })
        {
            return width.saturating_mul(2);
        }
        width
    }

    pub(crate) fn button_width(&self, half: u32) -> u32 {
        self.hidden
            .count()
            .checked_ilog10()
            .map_or(0, |digits| half.saturating_mul(digits.saturating_add(5)))
    }

    fn gaps(&self, body: u64) -> Option<(Gap, Gap)> {
        if body >= self.len() {
            return None;
        }
        let position = self.skipped.original(body)?;
        let gaps = if self.filtered() {
            &self.skipped
        } else {
            &self.hidden
        };
        let before = gaps.before(position);
        let after = if body.checked_add(1) == Some(self.len()) {
            let end = self
                .natural
                .unwrap_or_else(|| u64::try_from(self.positions.len()).unwrap_or(u64::MAX));
            gaps.before(end)
                .filter(|gap| position.checked_add(1) == Some(gap.start))
        } else {
            None
        };
        Some((before, after))
    }

    /// 右端からの何番目かと、表示する件数・記号・再表示する範囲を共用する。
    pub(crate) fn reveal(
        &self,
        body: Option<u64>,
        slot: u32,
    ) -> Option<(u64, &'static str, RowVisibility)> {
        let Some(body) = body else {
            let count = self.hidden.count();
            return (slot == 0 && count > 0).then_some((count, "↶", RowVisibility::ShowAll));
        };
        let (range, mark) = match (self.gaps(body)?, slot) {
            ((Some(top), Some(_)), 1) => (top, "↑"),
            ((Some(_), Some(bottom)), 0) => (bottom, "↓"),
            ((Some(gap), None) | (None, Some(gap)), 0) => (gap, "+"),
            _ => return None,
        };
        let count = range.end.saturating_sub(range.start);
        let action = if self.filtered() {
            RowVisibility::ShowProjected(range)
        } else {
            RowVisibility::Show(range)
        };
        Some((count, mark, action))
    }

    pub(crate) fn projected_gap(&self, range: core::ops::Range<u64>) -> Option<Vec<u64>> {
        let start = usize::try_from(range.start).ok()?;
        let end = usize::try_from(range.end).ok()?;
        (start <= end && end <= self.positions.len()).then_some(())?;
        (start..end)
            .map(|index| self.positions.original(index))
            .collect()
    }

    pub(crate) fn hidden(&self) -> &HiddenRows {
        &self.hidden
    }

    /// 絞り込み自体の結果を保ち、手動で隠した位置だけを別に除外する。
    pub(crate) fn masked(
        query: Option<Self>,
        hidden: HiddenRows,
        records: u64,
        header: Option<HeaderRows>,
    ) -> Option<Self> {
        let query = query.filter(Self::filtered);
        if hidden.count() == 0 && query.is_none() {
            return None;
        }
        let mut view = query.unwrap_or_else(|| {
            let mut natural = Self::new(String::new(), Vec::new(), 0, None);
            natural.natural = Some(records);
            natural
        });
        view.skipped = HiddenRows::empty();
        if view.filtered() && hidden.count() > 0 && view.ordered {
            let boundary =
                |limit| u64::try_from(view.positions.boundary(limit)).unwrap_or(u64::MAX);
            view.skipped.hide(
                hidden
                    .ranges()
                    .map(|range| boundary(range.start)..boundary(range.end)),
                None,
            );
        } else if view.filtered() && hidden.count() > 0 {
            let gaps = view
                .positions
                .list()?
                .iter()
                .zip(0_u64..)
                .filter_map(|(&line, index)| {
                    hidden
                        .visible(line)
                        .is_none()
                        .then_some(index..index.saturating_add(1))
                });
            view.skipped.hide(gaps, None);
        } else if !view.filtered() {
            view.skipped = hidden.clone();
            if let Some(header) = header {
                view.skipped.hide(core::iter::once(header.lines()), None);
            }
        }
        view.hidden = hidden;
        Some(view)
    }

    /// 変換の確認用。表の表示順へ適用しない。
    #[must_use]
    pub fn transform_preview(&self) -> Option<&crate::transform_preview::TransformPreview> {
        self.distinct.as_ref()?.transform.as_deref()
    }

    /// 列の要約を指定した走査だけが返す。
    #[must_use]
    pub fn column_summary(&self) -> Option<&crate::column_summary::ColumnSummary> {
        self.distinct.as_ref()?.summary.as_deref()
    }

    pub(crate) fn into_values(self) -> Option<crate::column_values::ColumnValues> {
        self.distinct
    }

    /// 見出しで選んだ並べ方は既存の並べ方を、絞り込みは同じ列の条件を置き換える。
    pub(crate) fn combined(&self, command: &str) -> String {
        let mut clauses = Vec::new();
        if !Self::clearing(command) {
            clauses.push(command.trim_start_matches(':'));
        }
        let filter = command
            .strip_prefix(":filter ")
            .and_then(|part| part.split_once(' '));
        for clause in self.clauses() {
            let keep = match filter {
                Some((column, _)) => clause
                    .strip_prefix("filter ")
                    .is_none_or(|part| part.split(' ').next() != Some(column)),
                None if command.starts_with(":check ") => !clause.starts_with("check "),
                None => !clause.starts_with("sort "),
            };
            if keep {
                clauses.push(clause);
            }
        }
        if clauses.is_empty() {
            String::from(":clear")
        } else {
            alloc::format!(":{}", clauses.join("; "))
        }
    }

    pub(crate) fn clearing(command: &str) -> bool {
        command
            .strip_prefix(":filter ")
            .and_then(|tail| tail.split_once(' '))
            .is_some_and(|(_, op)| op == "clear")
    }

    pub(crate) fn filter_on(&self, column: usize) -> Option<&str> {
        self.clauses().find_map(|clause| {
            let (index, test) = clause.strip_prefix("filter ")?.split_once(' ')?;
            (index.parse::<usize>().ok()? == column).then_some(test)
        })
    }

    pub(crate) fn filters_column(&self, column: usize) -> bool {
        self.clauses().any(|clause| {
            let Some((op, rest)) = clause.split_once(' ') else {
                return false;
            };
            (matches!(op, "filter" | "any") || crate::filter_expression::letter(op).is_some())
                && rest.split(' ').next().and_then(|n| n.parse::<usize>().ok()) == Some(column)
        })
    }

    pub(crate) fn at_revision(mut self, revision: u64) -> Self {
        self.scan_revision = (self.duplicates()
            || self
                .checks
                .iter()
                .any(|check| check.rules.repeated.is_some()))
        .then_some(revision);
        self
    }

    pub(crate) fn stale_unique(
        &self,
        revision: u64,
        check: &crate::column_check::ColumnCheck,
    ) -> bool {
        check.rules.repeated.is_some() && self.scan_revision != Some(revision)
    }

    pub(crate) fn stale_duplicates(&self, revision: u64) -> bool {
        self.duplicates() && self.scan_revision != Some(revision)
    }

    fn duplicates(&self) -> bool {
        self.input.starts_with(":duplicates ")
    }

    fn clauses(&self) -> impl Iterator<Item = &str> {
        self.input
            .trim_start_matches(':')
            .split(';')
            .map(str::trim_start)
    }

    /// 指定された本文の全件が各1回だけ現れる並べ替えに限る（ADR 0040、SORT-04）。
    pub(crate) fn full_sort(&self, records: u64, header: Option<HeaderRows>) -> Option<&[u64]> {
        if self.ordered
            || self.hidden.count() != 0
            || self.skipped.count() != 0
            || self.natural.is_some()
            || !self.clauses().all(|part| part.starts_with("sort "))
            || self.len() != crate::body_mapping::body_count(records, header)
        {
            return None;
        }
        self.checked_positions(records, header)?;
        self.positions.list()
    }

    /// 条件に一致したうち手動で隠した行を除く。重複は非表示の分も検査する。
    pub(crate) fn filtered_rows(
        &self,
        records: u64,
        header: Option<HeaderRows>,
    ) -> Option<Vec<bool>> {
        if self.natural.is_some()
            || self.len() == 0
            || self.len() >= crate::body_mapping::body_count(records, header)
            || !(self.duplicates()
                || self.clauses().any(|part| {
                    part.starts_with("filter ")
                        || part.starts_with("any ")
                        || part.starts_with("where ")
                }))
        {
            return None;
        }
        self.checked_positions(records, header)
    }

    fn checked_positions(&self, records: u64, header: Option<HeaderRows>) -> Option<Vec<bool>> {
        let mut seen = alloc::vec![false;usize::try_from(records).ok()?];
        for index in 0..self.positions.len() {
            let position = self.positions.original(index)?;
            let already = seen.get_mut(usize::try_from(position).ok()?)?;
            if *already || header.is_some_and(|fixed| fixed.contains(position)) {
                return None;
            }
            *already = true;
        }
        if self.hidden.count() > 0 {
            for (position, selected) in (0_u64..).zip(&mut seen) {
                *selected &= self.hidden.visible(position).is_some();
            }
        }
        Some(seen)
    }

    pub(crate) fn direction(&self, column: usize) -> Option<bool> {
        self.clauses().find_map(|clause| {
            let mut parts = clause.strip_prefix("sort ")?.split(' ');
            let index = parts.next()?.parse::<usize>().ok()?.checked_sub(1)?;
            (index == column).then(|| clause.ends_with(" desc"))
        })
    }

    pub(crate) fn len(&self) -> u64 {
        self.natural
            .unwrap_or_else(|| u64::try_from(self.positions.len()).unwrap_or(u64::MAX))
            .saturating_sub(self.skipped.count())
    }

    /// 表示範囲の位置を保存順に写す。表示の並びは動かさない。
    pub(crate) fn source_lines(
        &self,
        rows: core::ops::RangeInclusive<u64>,
    ) -> Option<crate::projected_rows::ProjectedRows> {
        if self.natural.is_some() {
            return crate::projected_rows::ProjectedRows::excluding(
                self.original(*rows.start())?,
                self.original(*rows.end())?,
                self.skipped.clone(),
            );
        }
        if let QueryPositions::Matches(matches) = &self.positions {
            return crate::projected_rows::ProjectedRows::matching(
                self.original(*rows.start())?,
                self.original(*rows.end())?,
                matches.clone(),
                self.skipped.clone(),
            );
        }
        if self.skipped.count() > 0 {
            let selected: Option<Vec<_>> = rows.map(|body| self.original(body)).collect();
            return crate::projected_rows::ProjectedRows::new(&selected?);
        }
        let first = usize::try_from(*rows.start()).ok()?;
        let last = usize::try_from(*rows.end()).ok()?;
        crate::projected_rows::ProjectedRows::new(self.positions.list()?.get(first..=last)?)
    }

    /// 画面の固定見出しと本文を保存順の位置へ戻す。表示順書き出しでも同じ対応を使う。
    pub(crate) fn original_line(&self, line: u64, header: Option<HeaderRows>) -> Option<u64> {
        let fixed = header.and_then(|h| h.at(0));
        if fixed.is_some_and(|h| h.contains(line)) {
            return header?.first().checked_add(line);
        }
        self.original(crate::body_mapping::body_of(line, fixed))
    }

    pub(crate) fn original(&self, body: u64) -> Option<u64> {
        let index = self.skipped.original(body)?;
        if let Some(records) = self.natural {
            return (index < records).then_some(index);
        }
        self.positions.original(usize::try_from(index).ok()?)
    }

    /// 投影時は見出しを先頭に集め、本文の表示位置には見出しの行数を足す。
    pub(crate) fn visible_line(&self, original: u64, header: Option<HeaderRows>) -> Option<u64> {
        if let Some(fixed) = header.filter(|h| h.contains(original)) {
            return original.checked_sub(fixed.first());
        }
        Some(crate::body_mapping::record_of(
            self.body(original)?,
            header.and_then(|h| h.at(0)),
        ))
    }

    pub(crate) fn body(&self, original: u64) -> Option<u64> {
        if let Some(records) = self.natural {
            return self
                .skipped
                .visible(original)
                .filter(|_| original < records);
        }
        let index = self.positions.position(original, self.ordered)?;
        self.skipped.visible(u64::try_from(index).ok()?)
    }

    pub(crate) fn unreadable(&self) -> u64 {
        self.unreadable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_marks_conditions_but_only_edits_direct_filters() {
        let input = ":where a|b; a 1 text = A; b 2 text = B; any 3 text filled; sort 4 text";
        let view = QueryResults::new(String::from(input), alloc::vec![1], 0, None);
        for column in 1..=3 {
            assert!(view.filters_column(column));
            assert_eq!(view.filter_on(column), None);
        }
        assert!(!view.filters_column(4));
        assert_eq!(view.combined(":filter 1 clear"), input);
        assert_eq!(
            view.combined(":filter 1 text filled"),
            alloc::format!(":filter 1 text filled; {}", &input[1..])
        );
    }

    #[test]
    fn filtered_masks_match_dense_rows_in_both_orders() {
        for selected in 0..64_u64 {
            let mut positions: Vec<u64> = (0..6).filter(|row| selected & (1 << row) != 0).collect();
            compare_masks(&positions);
            positions.reverse();
            compare_masks(&positions);
        }
    }

    fn compare_masks(positions: &[u64]) {
        let view = QueryResults::new(String::new(), positions.to_vec(), 0, None);
        for mask in 0..64_u64 {
            compare_mask(&view, positions, mask);
        }
    }

    fn compare_mask(view: &QueryResults, positions: &[u64], mask: u64) {
        let mut hidden = HiddenRows::empty();
        hidden.hide(
            (0..6)
                .filter(|row| mask & (1 << row) != 0)
                .map(|row| row..row + 1),
            None,
        );
        let visible: Vec<u64> = positions
            .iter()
            .copied()
            .filter(|row| mask & (1 << row) == 0)
            .collect();
        let masked = QueryResults::masked(Some(view.clone()), hidden, 6, None).unwrap();
        assert_eq!(masked.len(), u64::try_from(visible.len()).unwrap());
        for row in 0..=6 {
            assert_eq!(
                masked.original(row),
                visible.get(usize::try_from(row).unwrap()).copied()
            );
            let expected = visible.iter().position(|&line| line == row);
            assert_eq!(
                masked.body(row),
                expected.map(|i| u64::try_from(i).unwrap())
            );
        }
    }
}
