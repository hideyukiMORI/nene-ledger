//! 2 つのファイルへの書き出しで、正常と要確認を別に集計する列（ADR 0053 の追記 1）。命令の読み方は
//! [`crate::check_split_command`]。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::column_id::ColumnId;

use crate::sum_refusal::SumRefusal;

/// 集計する列 `sum 4` と、単位の列 `by 5`（どちらも 0 始まりで持つ）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SumColumn {
    column: usize,
    unit: Option<usize>,
}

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

    /// 命令に書く節（`sum 4`・`sum 6 by 5`）。`:check-split` の節として読み戻せる。
    #[must_use]
    pub fn text(self) -> String {
        let column = self.column.saturating_add(1);
        self.unit.map_or_else(
            || alloc::format!("sum {column}"),
            |unit| alloc::format!("sum {column} by {}", unit.saturating_add(1)),
        )
    }

    /// 1 つの節 `sum 4` か `sum 6 by 5`。
    pub(crate) fn clause(clause: &str, width: usize) -> Result<Self, SumRefusal> {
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
