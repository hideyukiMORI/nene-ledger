//! 式の履歴を段の欄に呼び戻す（ADR 0046 の補足）。

use alloc::string::String;
use alloc::vec::Vec;

/// 覚えておく式の数。
pub const FORMULA_HISTORY: usize = 20;

/// 段の欄に呼び戻す式の履歴（新しい順）と、いま見ている位置。↑ で古いほうへ、↓ で新しいほうへ動き、いちばん新しい
/// 式より下は、呼び戻す前に打っていた文字列に戻る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaRecall {
    past: Vec<String>,
    at: Option<usize>,
    draft: String,
}

impl FormulaRecall {
    /// 履歴の無い状態。
    #[must_use]
    pub const fn empty() -> Self {
        Self::of(Vec::new())
    }

    /// 履歴 `past`（新しい順）から始める。
    #[must_use]
    pub const fn of(past: Vec<String>) -> Self {
        Self {
            past,
            at: None,
            draft: String::new(),
        }
    }

    /// 1 つ古い式。欄にいま打ってある `typed` は、初めて呼び戻すときに覚えておく。これより古い式が無ければ `None`。
    pub fn older(&mut self, typed: &str) -> Option<&str> {
        let next = self.at.map_or(0, |at| at.saturating_add(1));
        let text = self.past.get(next)?;
        if self.at.is_none() {
            self.draft = String::from(typed);
        }
        self.at = Some(next);
        Some(text)
    }

    /// 1 つ新しい式。いちばん新しい式より下は、呼び戻す前に打っていた文字列。呼び戻していなければ `None`。
    pub fn newer(&mut self) -> Option<&str> {
        let at = self.at?;
        self.at = at.checked_sub(1);
        match self.at {
            Some(index) => self.past.get(index).map(String::as_str),
            None => Some(&self.draft),
        }
    }
}

/// 履歴 `past`（新しい順）の先頭に、書いた式 `text` を足す。同じ式は 1 つにし、[`FORMULA_HISTORY`] 本まで。
pub fn remember(past: &mut Vec<String>, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    past.retain(|seen| seen != text);
    past.insert(0, String::from(text));
    past.truncate(FORMULA_HISTORY);
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::borrow::ToOwned;

    #[test]
    fn up_goes_back_and_down_returns_to_what_was_typed() {
        let mut recall = FormulaRecall::of(Vec::from(["new".to_owned(), "old".to_owned()]));
        assert_eq!(recall.newer(), None);
        assert_eq!(recall.older("draft"), Some("new"));
        assert_eq!(recall.older("new"), Some("old"));
        assert_eq!(recall.older("old"), None);
        assert_eq!(recall.newer(), Some("new"));
        assert_eq!(recall.newer(), Some("draft"));
        assert_eq!(recall.newer(), None);
        assert_eq!(FormulaRecall::empty().older("x"), None);
    }

    #[test]
    fn remembered_formulas_are_newest_first_without_repeats() {
        let mut past = Vec::new();
        for text in [" a ", "b", "a", "  "] {
            remember(&mut past, text);
        }
        assert_eq!(past, ["a", "b"]);
        for number in 0_u32..30_u32 {
            remember(&mut past, &alloc::format!("{number}"));
        }
        assert_eq!(past.len(), FORMULA_HISTORY);
        assert_eq!(past.first().map(String::as_str), Some("29"));
    }
}
