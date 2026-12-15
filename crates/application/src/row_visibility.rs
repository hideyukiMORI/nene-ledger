//! 操作欄からの行の非表示と再表示。利用者の行番号は 1 始まり、内部は保存順の半開区間。

use core::ops::Range;

/// 行の表示を変える指示。行の挿入・削除や保存とは独立する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowVisibility {
    /// 選択中の行を隠す。
    HideSelection,
    /// 保存順の行を隠す。
    Hide(Range<u64>),
    /// 指定した区間だけを戻す。
    Show(Range<u64>),
    /// 絞り込み・並べ替え後の一覧の指定区間を戻す（画面のボタン用）。
    ShowProjected(Range<u64>),
    /// 手動で隠した行をすべて戻す。
    ShowAll,
}

impl RowVisibility {
    /// `:hide`、`:hide 2-4`、`:show 8`、`:show all` を読む。範囲外を丸めて実行しない。
    #[must_use]
    pub fn parse(input: &str, records: u64) -> Option<Self> {
        let mut words = input.split_whitespace();
        let action = words.next()?;
        let range = words.next();
        if words.next().is_some() {
            return None;
        }
        match (action, range) {
            (":hide", None) => Some(Self::HideSelection),
            (":show", Some("all")) => Some(Self::ShowAll),
            (":hide" | ":show", Some(numbers)) => {
                let (left, right) = numbers.split_once('-').unwrap_or((numbers, numbers));
                let first = left.parse::<u64>().ok()?.checked_sub(1)?;
                let end = right.parse::<u64>().ok()?;
                if first >= end || end > records {
                    return None;
                }
                Some(if action == ":hide" {
                    Self::Hide(first..end)
                } else {
                    Self::Show(first..end)
                })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_visibility_checks_both_ends_before_converting() {
        assert_eq!(
            RowVisibility::parse(":hide", 8),
            Some(RowVisibility::HideSelection)
        );
        assert_eq!(
            RowVisibility::parse(":hide 2-4", 8),
            Some(RowVisibility::Hide(1..4))
        );
        assert_eq!(
            RowVisibility::parse(":show 8", 8),
            Some(RowVisibility::Show(7..8))
        );
        assert_eq!(
            RowVisibility::parse(":show all", 0),
            Some(RowVisibility::ShowAll)
        );
        for input in [
            ":hide 0",
            ":hide 2-1",
            ":show",
            ":show 9",
            ":hide 1-8 3",
            ":hide 2-",
            ":hide 1-18446744073709551616",
        ] {
            assert_eq!(RowVisibility::parse(input, 8), None, "{input}");
        }
    }
}
