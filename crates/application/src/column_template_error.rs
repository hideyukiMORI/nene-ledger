//! テンプレートの1行と、現在表の見出しを文字列のまま対応させる。

use alloc::{collections::BTreeMap, string::String, vec::Vec};

/// 位置はテンプレートの先頭を1とする。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnTemplateError {
    /// 空・上限超過・CSV の不備。
    Invalid,
    /// テンプレート自体に同じ指定がある。
    Repeated(usize),
    /// 指定した名前の列が無い。
    Missing(usize),
    /// 指定した名前が表の複数の列にある。
    Ambiguous(usize),
    /// 表の準備ができていない。
    Unavailable,
}

pub(crate) fn resolve(
    input: &str,
    width: usize,
    mut name: impl FnMut(usize) -> Option<String>,
) -> Result<Vec<usize>, ColumnTemplateError> {
    let mut wanted = BTreeMap::new();
    let mut positions = Vec::new();
    for text in crate::column_values::csv_names(input).ok_or(ColumnTemplateError::Invalid)? {
        let index = positions.len();
        if wanted.insert(text, index).is_some() {
            return Err(ColumnTemplateError::Repeated(index.saturating_add(1)));
        }
        positions.push(None);
    }
    for source in 0..width {
        let Some(index) = name(source).and_then(|text| wanted.get(&text).copied()) else {
            continue;
        };
        let position = positions
            .get_mut(index)
            .ok_or(ColumnTemplateError::Invalid)?;
        if position.replace(source).is_some() {
            return Err(ColumnTemplateError::Ambiguous(index.saturating_add(1)));
        }
    }
    positions
        .into_iter()
        .enumerate()
        .map(|(index, position)| {
            position.ok_or(ColumnTemplateError::Missing(index.saturating_add(1)))
        })
        .collect()
}
