//! 二表の照合に使う保存順の列番号。入力だけ1始まり（DIFF-01）。

use alloc::vec::Vec;

/// 先頭がキーの組、以降が比較する値の組。各側で同じ列を重ねて使わない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchSpec {
    columns: Vec<(usize, usize)>,
    keys: usize,
}

impl MatchSpec {
    /// 例は `:match 1=2,3=4 5=6`。比較列を省くと存在だけを検査する。
    #[must_use]
    pub fn parse(input: &str, widths: (usize, usize)) -> Option<Self> {
        let mut parts = input.split_ascii_whitespace();
        if parts.next()? != ":match" {
            return None;
        }
        let mut columns = Vec::new();
        pairs(&mut columns, parts.next()?, widths)?;
        let keys = columns.len();
        if let Some(values) = parts.next() {
            pairs(&mut columns, values, widths)?;
        }
        parts.next().is_none().then_some(Self { columns, keys })
    }

    /// 保存順の左列と右列。0始まり。
    #[must_use]
    pub fn columns(&self) -> &[(usize, usize)] {
        &self.columns
    }

    /// 複合キーを構成する列の数。
    #[must_use]
    pub const fn keys(&self) -> usize {
        self.keys
    }
}

fn pairs(columns: &mut Vec<(usize, usize)>, input: &str, widths: (usize, usize)) -> Option<()> {
    for pair in input.split(',') {
        let (left, right) = pair.split_once('=')?;
        let a = number(left, widths.0)?;
        let b = number(right, widths.1)?;
        if columns.len() >= 32 || columns.iter().any(|&(x, y)| x == a || y == b) {
            return None;
        }
        columns.push((a, b));
    }
    Some(())
}

fn number(input: &str, width: usize) -> Option<usize> {
    if !input.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    input
        .parse::<usize>()
        .ok()?
        .checked_sub(1)
        .filter(|&i| i < width)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn match_spec_rejects_invalid_or_reused_columns() {
        for input in [
            ":match",
            ":match 0=1",
            ":match 2=3",
            ":match 1=2,2=2",
            ":match 1=1 1=2",
            ":match 1=2,",
            ":match 1=1 2=2 3=3",
        ] {
            assert_eq!(MatchSpec::parse(input, (3, 2)), None, "{input}");
        }
        let spec = MatchSpec::parse(":match 1=2,3=1 2=3", (3, 3)).unwrap();
        assert_eq!(spec.keys(), 2);
        assert_eq!(spec.columns(), &[(0, 1), (2, 0), (1, 2)]);
    }
}
