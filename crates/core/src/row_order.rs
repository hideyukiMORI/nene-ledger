//! 行の並び（ADR 0024 の決定 2・層 1・EDIT-03）。原本の行の区間と足した行の列を並べた piece table。
//!
//! 行の挿入と削除は区間を割って並べ替えるだけで、原本は読まない。記憶は編集の回数に比例する（BIG-13）。
//! 位置（画面の行の順）は 0 始まりで、前書きと見出しのレコードも数える（原本のレコードの番号と同じ数え方）。
//! 表示位置からは区間の累積長を目印にする。逆引きは、細かく分かれたときだけ連続する番号の先頭から探す。

use alloc::vec;
use alloc::vec::Vec;

use crate::order_run::OrderRun;
use crate::row_id::RowId;

const STRIDE: usize = 64;

/// 行の並び。区間の列と、次に足す行の通し番号。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowOrder {
    runs: Vec<OrderRun>,
    next_added: u64,
    /// STRIDE 区間ごとの次の開始位置。先頭の 0 は格納しない。
    starts: Vec<u64>,
    /// 原本と追加分のそれぞれについて (連続する番号の先頭, その表示位置)。
    sources: Vec<(u64, u64)>,
    additions: Vec<(u64, u64)>,
}

impl RowOrder {
    const WHOLE: OrderRun = OrderRun::Source {
        first: 0,
        count: None,
    };

    /// 開いた直後の並び（原本の頭から終わりまでの 1 区間）。
    #[must_use]
    pub fn whole() -> Self {
        Self {
            runs: vec![Self::WHOLE],
            next_added: 0,
            starts: Vec::new(),
            sources: Vec::new(),
            additions: Vec::new(),
        }
    }

    /// 区間の列（保存の計画が頭から辿る）。
    #[must_use]
    pub fn runs(&self) -> &[OrderRun] {
        &self.runs
    }

    /// 並びが原本の先頭から終わりまでの1区間か。行を足してから取り消した場合も含む。
    #[must_use]
    pub fn is_whole(&self) -> bool {
        self.runs.as_slice() == [Self::WHOLE]
    }

    /// 行の数。原本のレコードの数 `source_records` から数える。
    #[must_use]
    pub fn len(&self, source_records: u64) -> u64 {
        self.runs.iter().fold(0, |sum: u64, run| {
            sum.saturating_add(run.len(source_records))
        })
    }

    /// `index` 番目の行。並びの外なら `None`（終わりまでの区間に落ちれば、原本の終わりを確かめずに返す）。
    #[must_use]
    pub fn row_at(&self, index: u64) -> Option<RowId> {
        let (runs, mut rest) = self.starting_at(index);
        for run in runs {
            let open = matches!(run, OrderRun::Source { count: None, .. });
            let length = run.len(0);
            if open || rest < length {
                return run.row_at(rest);
            }
            rest = rest.saturating_sub(length);
        }
        None
    }

    /// index 以前の最後の目印から先と、そこからの相対位置。小さい表は先頭から。
    fn starting_at(&self, index: u64) -> (&[OrderRun], u64) {
        if self.starts.is_empty() {
            return (&self.runs, index);
        }
        let n = self.starts.partition_point(|&start| start <= index);
        let Some(&base) = n.checked_sub(1).and_then(|i| self.starts.get(i)) else {
            return (&self.runs, index);
        };
        let skip = n.saturating_mul(STRIDE);
        (
            self.runs.get(skip..).unwrap_or_default(),
            index.saturating_sub(base),
        )
    }

    /// 行 `row` の位置。並びに無ければ `None`（終わりまでの区間は、原本の終わりを確かめずに数える）。
    #[must_use]
    pub fn position_of(&self, row: RowId) -> Option<u64> {
        if !self.sources.is_empty() || !self.additions.is_empty() {
            return self.indexed_position(row);
        }
        let mut before = 0_u64;
        for run in &self.runs {
            if let Some(offset) = offset_in(run, row) {
                return Some(before.saturating_add(offset));
            }
            before = before.saturating_add(run.len(0));
        }
        None
    }

    fn indexed_position(&self, row: RowId) -> Option<u64> {
        let (keys, number) = match row {
            RowId::Source(i) => (&self.sources, i),
            RowId::Added(i) => (&self.additions, i),
        };
        let end = keys.partition_point(|&(first, _)| first <= number);
        let &(first, base) = keys.get(end.checked_sub(1)?)?;
        let at = base.checked_add(number.checked_sub(first)?)?;
        // 先頭以外は削除済みの番号が途中にあるため、順引きで同じ行か照合する。
        (first == number || self.row_at(at) == Some(row)).then_some(at)
    }

    /// `index` 番目から `count` 行の区間（原本の区間は行の数を決めて返す）。原本を読む側が区間ごとに読む。
    /// 終わりまでの区間に落ちる分は、原本の終わりを確かめずに `count` 行まで返す（読む側で短くなる）。
    #[must_use]
    pub fn slice(&self, start_index: u64, mut count: u64) -> Vec<OrderRun> {
        let (runs, mut index) = self.starting_at(start_index);
        let mut result = Vec::new();
        for run in runs {
            if count == 0 {
                break;
            }
            let open = matches!(run, OrderRun::Source { count: None, .. });
            let length = run.len(0);
            if !open && index >= length {
                index = index.saturating_sub(length);
                continue;
            }
            let take = if open {
                count
            } else {
                count.min(length.saturating_sub(index))
            };
            result.push(match run {
                OrderRun::Source { first, .. } => OrderRun::Source {
                    first: first.saturating_add(index),
                    count: Some(take),
                },
                OrderRun::Added(rows) => {
                    // index と take はこの区間の実際の要素数の範囲内。
                    let start = usize::try_from(index).unwrap_or(rows.len());
                    let end = usize::try_from(index.saturating_add(take)).unwrap_or(rows.len());
                    OrderRun::Added(rows.get(start..end).unwrap_or_default().to_vec())
                }
            });
            index = 0;
            count = count.saturating_sub(take);
        }
        result
    }

    /// `index` 番目の前に `count` 行を足し、足した行を返す。並びの終わりより後ろなら終わりに足す。
    pub fn insert(&mut self, index: u64, count: u64) -> Vec<RowId> {
        let first = self.next_added;
        self.next_added = self.next_added.saturating_add(count);
        let added: Vec<u64> = (first..self.next_added).collect();
        let rows = added.iter().map(|&row| RowId::Added(row)).collect();
        self.restore(index, vec![OrderRun::Added(added)]);
        rows
    }

    /// `index` 番目から `count` 行を消し、消した区間を返す（[`Self::restore`] で同じ位置に戻せる・Undo）。
    pub fn remove(&mut self, index: u64, count: u64) -> Vec<OrderRun> {
        let start = self.split(index);
        let end = self.split(index.saturating_add(count));
        let removed: Vec<OrderRun> = self.runs.drain(start..end).collect();
        self.normalize();
        removed
    }

    /// 消した区間 `runs` を `index` 番目の前に戻す（足した行の通し番号はそのまま）。
    pub fn restore(&mut self, index: u64, runs: Vec<OrderRun>) {
        let at = self.split(index);
        let tail = self.runs.split_off(at);
        self.runs.extend(runs);
        self.runs.extend(tail);
        self.normalize();
    }

    /// `index` 番目の行の前で区間を割り、その位置の区間の番号を返す。並びより後ろなら区間の数。
    fn split(&mut self, index: u64) -> usize {
        let mut rest = index;
        let mut position = 0_usize;
        while let Some(run) = self.runs.get_mut(position) {
            if rest == 0 {
                return position;
            }
            let open = matches!(run, OrderRun::Source { count: None, .. });
            let length = run.len(0);
            if !open && rest >= length {
                rest = rest.saturating_sub(length);
                position = position.saturating_add(1);
                continue;
            }
            let tail = split_run(run, rest);
            self.runs.insert(position.saturating_add(1), tail);
            return position.saturating_add(1);
        }
        position
    }

    fn rebuild_reverse(&mut self) {
        self.sources = Vec::new();
        self.additions = Vec::new();
        if self.runs.len() <= STRIDE
            && !self
                .runs
                .iter()
                .any(|r| matches!(r,OrderRun::Added(ids) if ids.len()>STRIDE))
        {
            return;
        }
        let mut base = 0_u64;
        for run in &self.runs {
            match run {
                OrderRun::Source { first, .. } => self.sources.push((*first, base)),
                OrderRun::Added(ids) => index_added(&mut self.additions, ids, base),
            }
            base = base.saturating_add(run.len(0));
        }
        self.sources.sort_unstable();
        self.additions.sort_unstable();
    }

    /// 空の区間を除き、続いた区間をまとめる（同じ並びが同じ形になる・消して戻すと元の形）。
    fn normalize(&mut self) {
        self.runs.retain(|run| !run.is_empty());
        self.runs.dedup_by(merge_into_previous);
        self.rebuild_reverse();
        self.starts.clear();
        let blocks = self.runs.len().saturating_sub(1) / STRIDE;
        if blocks == 0 {
            self.starts = Vec::new();
            return;
        }
        let mut total = 0_u64;
        for block in self.runs.as_chunks::<STRIDE>().0.iter().take(blocks) {
            let Some(next) = block.iter().try_fold(total, closed_end) else {
                return;
            };
            total = next;
            self.starts.push(total);
        }
    }
}

fn index_added(keys: &mut Vec<(u64, u64)>, ids: &[u64], base: u64) {
    let mut next = None;
    for (at, &id) in (base..).zip(ids) {
        if next != Some(id) {
            keys.push((id, at));
        }
        next = id.checked_add(1);
    }
}

/// 終わりが未確定の区間や累積長が収まらない所から先には目印を作らない。
fn closed_end(total: u64, run: &OrderRun) -> Option<u64> {
    if matches!(run, OrderRun::Source { count: None, .. }) {
        return None;
    }
    total.checked_add(run.len(0))
}

/// `dedup_by` が渡す順は後ろ、前。連続したときは前にまとめて後ろを除く。
fn merge_into_previous(run: &mut OrderRun, previous: &mut OrderRun) -> bool {
    match (previous, run) {
        (
            OrderRun::Source { first, count },
            OrderRun::Source {
                first: next,
                count: rest,
            },
        ) if count.is_some_and(|length| first.saturating_add(length) == *next) => {
            *count = count
                .zip(*rest)
                .map(|(left, right)| left.saturating_add(right));
            true
        }
        (OrderRun::Added(rows), OrderRun::Added(more)) => {
            rows.append(more);
            true
        }
        (OrderRun::Source { .. } | OrderRun::Added(_), _) => false,
    }
}

/// 区間 `run` の中の、行 `row` の位置。区間に無ければ `None`。
fn offset_in(run: &OrderRun, row: RowId) -> Option<u64> {
    match (run, row) {
        (OrderRun::Source { first, count }, RowId::Source(record)) => {
            let offset = record.checked_sub(*first)?;
            count.is_none_or(|count| offset < count).then_some(offset)
        }
        (OrderRun::Added(rows), RowId::Added(added)) => {
            added_position(rows, added).and_then(|index| u64::try_from(index).ok())
        }
        (OrderRun::Source { .. }, RowId::Added(_)) | (OrderRun::Added(_), RowId::Source(_)) => None,
    }
}

/// まとめて足した行は番号が連続する。先頭からの候補を照合し、途中で行が消えたときは
/// その位置の実際の番号からずれを1回だけ補正する。並べ替えなどで合わなければ全体を探す。
fn added_position(rows: &[u64], added: u64) -> Option<usize> {
    if let Some(index) = added
        .checked_sub(*rows.first()?)
        .and_then(|offset| usize::try_from(offset).ok())
        && let Some(&actual) = rows.get(index)
    {
        if actual == added {
            return Some(index);
        }
        let delta = i128::from(added) - i128::from(actual);
        if let Ok(shift) = isize::try_from(delta)
            && let Some(corrected) = index.checked_add_signed(shift)
            && rows.get(corrected) == Some(&added)
        {
            return Some(corrected);
        }
    }
    rows.iter().position(|&listed| listed == added)
}

/// 区間 `run` の頭の `offset` 行を残し、後ろを返す。
fn split_run(run: &mut OrderRun, offset: u64) -> OrderRun {
    match run {
        OrderRun::Source { first, count } => {
            let rest = count.map(|length| length.saturating_sub(offset));
            *count = Some(offset);
            OrderRun::Source {
                first: first.saturating_add(offset),
                count: rest,
            }
        }
        OrderRun::Added(rows) => {
            let at = usize::try_from(offset)
                .unwrap_or(usize::MAX)
                .min(rows.len());
            // 小さな削除区間を履歴に残すとき、大きい側の領域を抱え込まない。
            let tail = if at < rows.len().saturating_sub(at) {
                let head = rows.drain(..at).collect();
                core::mem::replace(rows, head)
            } else {
                rows.split_off(at)
            };
            OrderRun::Added(tail)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: u64 = 40;

    fn listed(order: &RowOrder) -> Vec<RowId> {
        (0..order.len(SOURCE))
            .map(|index| order.row_at(index).unwrap())
            .collect()
    }

    fn check_boundaries(order: &RowOrder, expected: &[RowId]) {
        for (index, &row) in expected.iter().enumerate() {
            let start = u64::try_from(index).unwrap();
            assert_eq!(order.row_at(start), Some(row));
            assert_eq!(order.position_of(row), Some(start));
            let length = 9.min(expected.len() - index);
            let mut block = Vec::new();
            for run in order.slice(start, u64::try_from(length).unwrap()) {
                block.extend((0..run.len(0)).map(|i| run.row_at(i).unwrap()));
            }
            assert_eq!(block, expected[index..index + length]);
        }
    }

    #[test]
    fn row_order_sparse_boundaries_survive_split_restore_and_undo() {
        let mut order = RowOrder::whole();
        let runs: Vec<_> = (0_u64..205)
            .rev()
            .map(|i| OrderRun::Source {
                first: i * 3,
                count: Some(i % 3 + 1),
            })
            .collect();
        let mut expected: Vec<_> = (0_u64..205)
            .rev()
            .flat_map(|i| (i * 3..=i * 3 + i % 3).map(RowId::Source))
            .collect();
        let end = u64::try_from(expected.len()).unwrap();
        let original = order.remove(0, 615);
        expected.extend((615..645).map(RowId::Source));
        order.restore(0, runs);
        assert_eq!(order.starts.len(), 3);
        check_boundaries(&order, &expected);
        let added = order.insert(128, 9);
        expected.splice(128..128, added);
        check_boundaries(&order, &expected);
        let removed = order.remove(117, 212);
        let piece: Vec<_> = expected.drain(117..329).collect();
        check_boundaries(&order, &expected);
        order.restore(117, removed);
        expected.splice(117..117, piece);
        check_boundaries(&order, &expected);
        order.remove(128, 9);
        expected.drain(128..137);
        check_boundaries(&order, &expected);
        order.remove(0, end);
        order.restore(0, original);
        assert_eq!(
            order,
            RowOrder {
                next_added: 9,
                ..RowOrder::whole()
            }
        );
    }

    #[test]
    fn row_order_reverse_skips_deleted_numbers_and_follows_added_blocks() {
        let mut order = RowOrder::whole();
        order.insert(0, 1000);
        assert_eq!(order.additions.len(), 1);
        order.remove(0, 1000);
        let ids: Vec<_> = (0..1000).filter(|i| i % 4 != 2).rev().collect();
        order.restore(0, vec![OrderRun::Added(ids.clone())]);
        for id in 0..=1000 {
            let expected = ids
                .iter()
                .position(|&i| i == id)
                .map(|i| u64::try_from(i).unwrap());
            assert_eq!(order.position_of(RowId::Added(id)), expected);
        }
        assert_eq!(order.position_of(RowId::Source(22)), Some(772));
        order.remove(0, 750);
        assert!(order.sources.is_empty() && order.additions.is_empty());
    }

    #[test]
    fn a_fresh_order_is_the_whole_source() {
        let order = RowOrder::whole();
        assert!(order.is_whole());
        assert_eq!(order.len(SOURCE), SOURCE);
        assert_eq!(order.row_at(7), Some(RowId::Source(7)));
        // 索引を作り終える前は、終わりを確かめずに返す。
        assert_eq!(order.row_at(1_000), Some(RowId::Source(1_000)));
    }

    #[test]
    fn only_an_open_run_from_zero_counts_as_the_whole_source() {
        let mut order = RowOrder::whole();
        let first = order.remove(0, 1);
        assert!(!order.is_whole());
        order.restore(0, first);
        assert!(order.is_whole());
        order.insert(0, 1);
        assert!(!order.is_whole());
        order.remove(0, 1);
        assert!(order.is_whole());
        assert_eq!(order.insert(0, 1), [RowId::Added(1)]);
    }

    #[test]
    fn inserting_and_removing_split_the_runs_without_reading_the_source() {
        let mut order = RowOrder::whole();
        let added = order.insert(2, 2);
        assert_eq!(added, vec![RowId::Added(0), RowId::Added(1)]);
        assert_eq!(order.row_at(1), Some(RowId::Source(1)));
        assert_eq!(order.row_at(2), Some(RowId::Added(0)));
        assert_eq!(order.row_at(4), Some(RowId::Source(2)));
        let removed = order.remove(1, 4);
        assert_eq!(order.row_at(1), Some(RowId::Source(3)));
        assert_eq!(order.len(SOURCE), SOURCE - 2);
        order.restore(1, removed);
        assert_eq!(order.row_at(2), Some(RowId::Added(0)));
        // 足した行を消して戻すと、元の 1 区間に戻る。
        let _gone = order.remove(2, 2);
        assert!(order.is_whole());
    }

    #[test]
    fn rows_can_be_added_at_the_end_once_the_length_is_known() {
        let mut order = RowOrder::whole();
        let _cut = order.remove(SOURCE - 1, 1);
        assert_eq!(order.len(SOURCE), SOURCE - 1);
        let added = order.insert(SOURCE - 1, 1);
        assert_eq!(order.row_at(SOURCE - 1), added.first().copied());
    }

    #[test]
    fn slices_match_row_lookup_across_moved_and_disjoint_runs() {
        let mut order = RowOrder::whole();
        order.insert(3, 13);
        order.remove(7, 2);
        let moved = order.remove(1, 6);
        order.restore(11, moved);
        order.insert(20, 4);
        for start in 0..32_u64 {
            for count in 0..35_u64 {
                let runs = order.slice(start, count);
                assert!(runs.iter().all(|run| !run.is_empty()));
                let actual = runs
                    .iter()
                    .flat_map(|run| (0..run.len(0)).map(|offset| run.row_at(offset)));
                assert!(actual.eq((start..start + count).map(|position| order.row_at(position))));
            }
        }
        assert_eq!(
            RowOrder::whole().slice(u64::MAX, 1),
            [OrderRun::Source {
                first: u64::MAX,
                count: Some(1)
            }]
        );
    }

    #[test]
    fn positions_and_slices_follow_the_runs() {
        let mut order = RowOrder::whole();
        let added = order.insert(2, 2);
        let _gone = order.remove(5, 1);
        // 並び: S0 S1 A0 A1 S2 S4 S5 …
        assert_eq!(order.position_of(RowId::Source(1)), Some(1));
        assert_eq!(order.position_of(added[1]), Some(3));
        assert_eq!(order.position_of(RowId::Source(3)), None);
        assert_eq!(order.position_of(RowId::Source(4)), Some(5));
        assert_eq!(
            order.slice(1, 5),
            vec![
                OrderRun::Source {
                    first: 1,
                    count: Some(1)
                },
                OrderRun::Added(vec![0, 1]),
                OrderRun::Source {
                    first: 2,
                    count: Some(1)
                },
                OrderRun::Source {
                    first: 4,
                    count: Some(1)
                },
            ]
        );
        // 終わりまでの区間は、求めた数まで。
        assert_eq!(
            RowOrder::whole().slice(10, 3),
            vec![OrderRun::Source {
                first: 10,
                count: Some(3)
            }]
        );
    }

    /// 決まった種から作る疑似乱数（テストの決定性）。
    struct Xorshift(u64);

    impl Xorshift {
        fn below(&mut self, bound: u64) -> u64 {
            self.0 ^= self.0 << 13_u32;
            self.0 ^= self.0 >> 7_u32;
            self.0 ^= self.0 << 17_u32;
            self.0 % bound.max(1)
        }
    }

    /// 1 手の記録（位置・行の数・消した区間。足したなら `None`）。
    type Step = (u64, u64, Option<Vec<OrderRun>>);

    /// 無作為に 1 手（足すか消す）進め、素朴な列 `model` にも同じことをする。
    fn random_step(rng: &mut Xorshift, order: &mut RowOrder, model: &mut Vec<RowId>) -> Step {
        let length = u64::try_from(model.len()).unwrap();
        let at = rng.below(length + 1);
        let place = usize::try_from(at).unwrap();
        if rng.below(2) == 0 {
            let count = 1 + rng.below(3);
            let added = order.insert(at, count);
            model.splice(place..place, added);
            return (at, count, None);
        }
        let count = rng.below(length - at + 1);
        let removed = order.remove(at, count);
        model.drain(place..usize::try_from(at + count).unwrap());
        (at, count, Some(removed))
    }

    /// 1 手戻す。
    fn undo((at, count, removed): Step, order: &mut RowOrder) {
        match removed {
            Some(runs) => order.restore(at, runs),
            None => drop(order.remove(at, count)),
        }
    }

    #[test]
    fn repeated_appends_and_restores_keep_one_added_run_in_order() {
        let mut order = RowOrder::whole();
        for index in 0..1024_u64 {
            order.insert(index, 1);
        }
        for at in [0_u64, 512, 1023] {
            let removed = order.remove(at, 1);
            assert_eq!(removed, [OrderRun::Added(vec![at])]);
            order.restore(at, removed);
        }
        assert_eq!(order.runs().len(), 2);
        assert_eq!(
            order.runs().first(),
            Some(&OrderRun::Added((0..1024_u64).collect()))
        );
        assert_eq!(order.row_at(1024), Some(RowId::Source(0)));
    }

    #[test]
    fn added_positions_match_after_gaps_moves_and_reinsertion() {
        let mut order = RowOrder::whole();
        let rows = order.insert(3, 10);
        let gap = order.remove(7, 1);
        assert_eq!(order.position_of(rows[4]), None);
        let moved = order.remove(3, 2);
        order.restore(10, moved);
        for (offset, index) in [2_usize, 3, 5, 6, 7, 8, 9, 0, 1].into_iter().enumerate() {
            assert_eq!(
                order.position_of(rows[index]),
                Some(3 + u64::try_from(offset).unwrap())
            );
        }
        order.restore(5, gap);
        assert_eq!(order.position_of(rows[4]), Some(5));
        assert_eq!(order.position_of(RowId::Added(u64::MAX)), None);
    }

    fn assert_positions(order: &RowOrder, model: &[RowId]) {
        for (&row, at) in model.iter().zip(0_u64..) {
            assert_eq!(order.position_of(row), Some(at));
        }
    }

    #[test]
    fn random_edits_match_a_plain_list_and_undo_back_to_the_whole() {
        let mut rng = Xorshift(0x0DD5_EED0_1234_5678);
        for _ in 0..300_u32 {
            let mut order = RowOrder::whole();
            let mut model: Vec<RowId> = (0..SOURCE).map(RowId::Source).collect();
            let mut steps: Vec<Step> = Vec::new();
            for _ in 0..rng.below(12) {
                steps.push(random_step(&mut rng, &mut order, &mut model));
                assert_eq!(listed(&order), model);
                assert_positions(&order, &model);
            }
            for step in steps.into_iter().rev() {
                undo(step, &mut order);
            }
            assert!(order.is_whole(), "{order:?}");
        }
    }
}
