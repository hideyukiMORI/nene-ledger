//! 2 つのファイルへの書き出しで、正常と要確認を別に集計する列（ADR 0053 の追記 1）。

use alloc::vec::Vec;
use nene_ledger_core::column_id::ColumnId;

use crate::check_split::COMMAND;
use crate::sum_refusal::SumRefusal;

/// 集計する列 `sum 4` と、単位の列 `by 5`（どちらも 0 始まりで持つ）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SumColumn {
    column: usize,
    unit: Option<usize>,
}

/// 1 つの命令に書ける集計の節の数（`:check` の節と同じ上限）。
const MAX_CLAUSES: usize = 32;

impl SumColumn {
    /// 集計する列（0 始まり）。
    #[must_use]
    pub const fn column(self) -> usize {
        self.column
    }

    /// 単位の列（0 始まり）。`by` が無ければ `None`。
    #[must_use]
    pub const fn unit(self) -> Option<usize> {
        self.unit
    }

    /// 欄 `input` が書き出しの命令（`:check-split` だけか、空白を挟んで続きがある）か。
    #[must_use]
    pub fn is_command(input: &str) -> bool {
        Self::parse_command(input, 0).is_some()
    }

    /// 命令 `input`（`:check-split` と、続く `sum 4; sum 6 by 5`）の集計の列。列は `:check` と同じく 1 始まりの番号で、
    /// 幅 `width` の表に無い番号と、形の誤りは、黙って捨てずに断る。`:check-split` だけなら空。命令でなければ `None`。
    #[must_use]
    pub fn parse_command(input: &str, width: usize) -> Option<Result<Vec<Self>, SumRefusal>> {
        let rest = input.strip_prefix(COMMAND)?;
        if rest.trim().is_empty() {
            return Some(Ok(Vec::new()));
        }
        let clauses = rest.strip_prefix(' ')?;
        if clauses.split(';').count() > MAX_CLAUSES {
            return Some(Err(SumRefusal::Malformed));
        }
        Some(
            clauses
                .split(';')
                .map(|clause| Self::clause(clause, width))
                .collect(),
        )
    }

    /// 1 つの節 `sum 4` か `sum 6 by 5`。
    fn clause(clause: &str, width: usize) -> Result<Self, SumRefusal> {
        let words: Vec<&str> = clause.split_ascii_whitespace().collect();
        let (column, unit) = match words.as_slice() {
            ["sum", column] => (column_at(column, width)?, None),
            ["sum", column, "by", unit] => {
                (column_at(column, width)?, Some(column_at(unit, width)?))
            }
            _ => return Err(SumRefusal::Malformed),
        };
        Ok(Self { column, unit })
    }
}

/// 列の番号 `word`（1 始まり）を、`:check`・`:sort` の列と同じ読み方で 0 始まりにする。
fn column_at(word: &str, width: usize) -> Result<usize, SumRefusal> {
    let number = word.parse::<usize>().ok().ok_or(SumRefusal::Malformed)?;
    match crate::row_query::query_column(word, None, width) {
        Some((ColumnId::Source(index), _)) => Ok(index),
        Some((ColumnId::Added(_), _)) | None => Err(SumRefusal::NoColumn(number)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 読んだ列の番号（0 始まり）の組。
    type Parsed = Option<Result<Vec<(usize, Option<usize>)>, SumRefusal>>;

    fn sums(input: &str) -> Parsed {
        SumColumn::parse_command(input, 6).map(|parsed| {
            parsed.map(|columns| {
                columns
                    .into_iter()
                    .map(|sum| (sum.column(), sum.unit()))
                    .collect()
            })
        })
    }

    #[test]
    fn the_plain_command_sums_nothing_and_other_queries_are_not_the_command() {
        assert_eq!(sums(":check-split"), Some(Ok(Vec::new())));
        assert_eq!(sums(":check-split  "), Some(Ok(Vec::new())));
        assert_eq!(sums(":check-splits"), None);
        assert_eq!(sums(":check 1 required"), None);
    }

    #[test]
    fn columns_are_one_based_like_check_and_take_an_optional_unit() {
        assert_eq!(
            sums(":check-split sum 4; sum 6 by 5"),
            Some(Ok(alloc::vec![(3, None), (5, Some(4))]))
        );
        assert_eq!(
            sums(":check-split  sum 1 ;sum 2  by 1 "),
            Some(Ok(alloc::vec![(0, None), (1, Some(0))]))
        );
    }

    #[test]
    fn bad_columns_and_forms_are_refused_with_the_reason() {
        for (input, refusal) in [
            (":check-split sum 7", SumRefusal::NoColumn(7)),
            (":check-split sum 0", SumRefusal::NoColumn(0)),
            (":check-split sum 2 by 9", SumRefusal::NoColumn(9)),
            (":check-split sum", SumRefusal::Malformed),
            (":check-split sum x", SumRefusal::Malformed),
            (":check-split sum -1", SumRefusal::Malformed),
            (":check-split total 2", SumRefusal::Malformed),
            (":check-split sum 2 by", SumRefusal::Malformed),
            (":check-split sum 2 per 3", SumRefusal::Malformed),
            (":check-split sum 2;", SumRefusal::Malformed),
            (":check-split sum 2 3", SumRefusal::Malformed),
        ] {
            assert_eq!(sums(input), Some(Err(refusal)), "{input}");
        }
    }
}
