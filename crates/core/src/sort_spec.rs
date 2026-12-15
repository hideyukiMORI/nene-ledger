//! 複数キーの並べ替えの指定と、参照の並べ方（正本・ADR 0040 の決定 6）。
//!
//! 行は「キーの順に並べたセル」で受け取る（`None` は「セルが無い」）。列からセルを取り出すのは呼ぶ側の仕事。
//! 速い経路（鍵を符号化して並べる・一時ファイルに書いて合わせる・ADR 0041）は、ここの [`SortSpec::reference_order`] と
//! 同じ並びになることを試験で固定する（QLT-008）。

use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::sort_column::SortColumn;
use crate::sort_key_bytes::encode_sort_key;

/// 並べ替えの指定。キーは 1 つ以上で、前のキーで等しい行を次のキーで比べる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortSpec {
    columns: Vec<SortColumn>,
}

/// 行 `cells` の `index` 番目のキーのセル。足りない分は「セルが無い」。
fn cell_at<'a>(cells: &[Option<&'a str>], index: usize) -> Option<&'a str> {
    cells.get(index).copied().flatten()
}

impl SortSpec {
    /// キーの並び `columns` から作る。キーが 1 つも無ければ `None`（並べ替えない、は指定が無いことで表す）。
    #[must_use]
    pub fn new(columns: Vec<SortColumn>) -> Option<Self> {
        if columns.is_empty() {
            return None;
        }
        Some(Self { columns })
    }

    /// キーの並び。
    #[must_use]
    pub fn columns(&self) -> &[SortColumn] {
        &self.columns
    }

    /// 行 `left` と `right`（キーの順に並べたセル）の順。全部のキーで等しければ `Equal`（元の順を保つのは並べる側）。
    ///
    /// あるキーで読めない値どうしは等しいので、その行どうしは次のキーで比べる（決定 5 の「その中は元の順」は、
    /// キーが尽きたときのこと）。
    #[must_use]
    pub fn compare(&self, left: &[Option<&str>], right: &[Option<&str>]) -> Ordering {
        self.columns
            .iter()
            .enumerate()
            .map(|(index, column)| {
                let one = column.comparison.key(cell_at(left, index));
                let other = column.comparison.key(cell_at(right, index));
                one.compare(&other, column.direction)
            })
            .find(|order| *order != Ordering::Equal)
            .unwrap_or(Ordering::Equal)
    }

    /// 行 `cells` の鍵を、バイト列の大小で比べられる形で `out` の後ろに足す（キーの順に鍵を続ける）。
    ///
    /// 2 つの行の、このバイト列の辞書順は [`Self::compare`] と同じ。
    /// どれか一つでも読めない鍵があれば true を返す。後続の鍵も必ず書く。
    pub fn encode(&self, cells: &[Option<&str>], out: &mut Vec<u8>) -> bool {
        let mut unreadable = false;
        for (index, column) in self.columns.iter().enumerate() {
            let key = column.comparison.key(cell_at(cells, index));
            unreadable |= key.is_unreadable();
            encode_sort_key(&key, column.direction, out);
        }
        unreadable
    }

    /// 行の並び `rows` を並べ替えた、行の位置（0 始まり）の列。等しい行は元の順（安定）。
    #[must_use]
    pub fn reference_order(&self, rows: &[Vec<Option<&str>>]) -> Vec<usize> {
        let mut list: Vec<(usize, &Vec<Option<&str>>)> = rows.iter().enumerate().collect();
        list.sort_by(|one, other| self.compare(one.1, other.1));
        list.into_iter().map(|entry| entry.0).collect()
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec;

    use super::*;
    use crate::column_id::ColumnId;
    use crate::comparison::Comparison;
    use crate::comparison::tests::random_cells;
    use crate::date_order::DateOrder;
    use crate::sort_direction::SortDirection;

    fn spec(keys: &[(Comparison, SortDirection)]) -> Option<SortSpec> {
        SortSpec::new(
            keys.iter()
                .zip(0_usize..)
                .map(|(key, number)| SortColumn {
                    column: ColumnId::Source(number),
                    comparison: key.0,
                    direction: key.1,
                })
                .collect(),
        )
    }

    const UP: SortDirection = SortDirection::Ascending;
    const DOWN: SortDirection = SortDirection::Descending;

    #[test]
    fn a_spec_needs_at_least_one_key() {
        assert_eq!(SortSpec::new(Vec::new()), None);
        assert_eq!(
            spec(&[(Comparison::Text, UP)]).map(|made| made.columns().len()),
            Some(1_usize)
        );
    }

    #[test]
    fn ties_on_the_first_key_are_broken_by_the_second_then_by_the_original_order() {
        // 金額（数・降順）→ 日付（昇順）。読めない金額は末尾に集まり、その中は 2 つ目のキー（日付）の順。
        let rows: Vec<Vec<Option<&str>>> = vec![
            vec![Some("980,000"), Some("2026/11/01")],
            vec![Some("未定"), Some("2026/12/01")],
            vec![Some("1,200,000"), Some("2026/11/16")],
            vec![Some("980000"), Some("2026/10/02")],
            vec![Some(""), Some("2026/11/20")],
            vec![Some("¥980,000"), Some("2026-11-01")],
            vec![None, Some("2026/01/01")],
        ];
        let order = spec(&[
            (Comparison::Number, DOWN),
            (Comparison::Date(DateOrder::YearFirst), UP),
        ])
        .map(|made| made.reference_order(&rows));
        assert_eq!(
            order,
            Some(vec![
                2_usize, 3_usize, 0_usize, 5_usize, 6_usize, 4_usize, 1_usize
            ])
        );
    }

    #[test]
    fn a_row_with_fewer_cells_than_keys_reads_the_rest_as_missing() {
        let rows: Vec<Vec<Option<&str>>> = vec![vec![Some("a")], vec![Some("a"), Some("")]];
        let order = spec(&[(Comparison::Text, UP), (Comparison::Text, UP)])
            .map(|made| made.reference_order(&rows));
        assert_eq!(order, Some(vec![1_usize, 0_usize]));
    }

    /// 乱数の列 3 本（1 本目は値の種類を少なくして、等しい組を多く作る）から行を作る。
    fn random_rows(count: usize) -> Vec<Vec<Option<String>>> {
        let groups = ["東京", "大阪", "", "a10", "a9"];
        let second = random_cells(0x51_u64, count);
        let third = random_cells(0x52_u64, count);
        groups
            .iter()
            .cycle()
            .zip(second)
            .zip(third)
            .map(|((group, two), three)| vec![Some(String::from(*group)), two, three])
            .collect()
    }

    /// 符号化したバイト列と行の位置で並べた結果。
    fn byte_order(made: &SortSpec, rows: &[Vec<Option<&str>>]) -> Vec<usize> {
        let mut list: Vec<(Vec<u8>, usize)> = rows
            .iter()
            .zip(0_usize..)
            .map(|(row, position)| {
                let mut bytes = Vec::new();
                made.encode(row, &mut bytes);
                (bytes, position)
            })
            .collect();
        list.sort();
        list.into_iter().map(|entry| entry.1).collect()
    }

    #[test]
    fn sorting_by_the_encoded_bytes_and_the_row_position_matches_the_reference_order() {
        let owned = random_rows(120_usize);
        let rows: Vec<Vec<Option<&str>>> = owned
            .iter()
            .map(|row| row.iter().map(Option::as_deref).collect())
            .collect();
        let specs = [
            [
                (Comparison::Text, UP),
                (Comparison::Number, DOWN),
                (Comparison::Natural, UP),
            ],
            [
                (Comparison::Natural, DOWN),
                (Comparison::Date(DateOrder::YearFirst), UP),
                (Comparison::Length, DOWN),
            ],
            [
                (Comparison::Length, UP),
                (Comparison::Text, DOWN),
                (Comparison::Number, UP),
            ],
        ];
        for keys in specs {
            let made = spec(&keys);
            assert_eq!(
                made.as_ref().map(|one| byte_order(one, &rows)),
                made.as_ref().map(|one| one.reference_order(&rows)),
                "{keys:?}"
            );
        }
    }
}
