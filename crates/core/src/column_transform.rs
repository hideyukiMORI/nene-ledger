//! 差分の上に重ねる列変換（ADR 0005・0024）。位置が変わっても同じ列と見出しを指す。

use crate::column_id::ColumnId;
use crate::header_rows::HeaderRows;
use crate::row_id::RowId;
use crate::transform::Transform;
use alloc::borrow::Cow;

/// 1 回の操作で登録する規則。見出しは登録時の原本のレコード番号で固定する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnTransform {
    /// 対象の列。
    pub column: ColumnId,
    /// 見出しの原本上の範囲。
    pub header: Option<HeaderRows>,
    /// 対象セルへの作用。
    pub rule: Transform,
}

impl ColumnTransform {
    pub(crate) fn excludes(self, row: RowId) -> bool {
        match row {
            RowId::Source(number) => self.header.is_some_and(|rows| rows.contains(number)),
            RowId::Added(_) => false,
        }
    }

    /// 順に作用させ、最終結果が元の値と異なる場合だけ返す。
    pub(crate) fn change<'a>(rules: &[Self], row: RowId, value: &'a str) -> Option<Cow<'a, str>> {
        let mut result = Cow::Borrowed(value);
        for step in rules {
            if step.excludes(row) {
                continue;
            }
            result = match result {
                Cow::Borrowed(text) => step.rule.change(text).unwrap_or(Cow::Borrowed(text)),
                Cow::Owned(text) => {
                    let changed = step.rule.change(&text).map(Cow::into_owned);
                    Cow::Owned(changed.unwrap_or(text))
                }
            };
        }
        (result != value).then_some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell_edits::CellEdits;
    use crate::cell_value::CellValue;
    use crate::transform::Transform::{Lower, Trim, Upper};

    #[test]
    fn column_transform_follows_identity_and_keeps_header_and_absence() {
        let column = ColumnId::Added(5);
        let step = ColumnTransform {
            column,
            header: HeaderRows::new(1, 2),
            rule: Upper,
        };
        let mut edits = CellEdits::empty();
        edits.push_transform(step);
        assert!(!edits.is_empty());
        assert!(edits.rows().is_empty());
        for index in [1, 2] {
            assert_eq!(
                edits
                    .effective(RowId::Source(index), column, Some("abc"))
                    .as_deref(),
                Some("abc")
            );
        }
        let row = RowId::Added(1);
        assert_eq!(
            edits
                .effective(row, ColumnId::Source(5), Some("abc"))
                .as_deref(),
            Some("abc")
        );
        assert_eq!(edits.effective(row, column, None), None);
        edits.set(row, column, CellValue::Text("ße".into()));
        assert_eq!(
            edits.effective(row, column, Some("abc")).as_deref(),
            Some("SSE")
        );
        edits.set(row, column, CellValue::Absent);
        assert_eq!(edits.effective(row, column, Some("abc")), None);
    }

    #[test]
    fn column_transform_composes_and_removes_in_reverse_order() {
        let column = ColumnId::Source(0);
        let row = RowId::Source(100_000_000);
        let mut edits = CellEdits::empty();
        let step = |rule| ColumnTransform {
            column,
            header: None,
            rule,
        };
        edits.push_transform(step(Upper));
        edits.push_transform(step(Lower));
        assert_eq!(edits.transformed(row, column, "abc"), None);
        edits.push_transform(step(Trim));
        assert_eq!(
            edits.transformed(row, column, " AbC ").as_deref(),
            Some("abc")
        );
        assert!(!edits.pop_transform(step(Upper)));
        assert!(edits.pop_transform(step(Trim)));
        assert!(edits.pop_transform(step(Lower)));
        assert_eq!(
            edits.transformed(row, column, " AbC ").as_deref(),
            Some(" ABC ")
        );
        assert!(edits.pop_transform(step(Upper)));
        assert!(!edits.pop_transform(step(Upper)));
        assert!(edits.is_empty());
    }
}
