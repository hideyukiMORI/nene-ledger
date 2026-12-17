//! 検査の結果を 2 つのファイルに分けるときの件数（ADR 0053 の決定 4）。

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_split_word::PaletteSplitWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::check_verdict::CheckVerdict;

/// 見出しを除く全部の行の内訳。全体 ＝ 対象外 ＋ 正常 ＋ 要確認 が、組み立て方から必ず成り立つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckSplitCounts {
    outside: u64,
    passed: u64,
    flagged: u64,
}

impl CheckSplitCounts {
    /// 1 行も数えていない。
    #[must_use]
    pub const fn none() -> Self {
        Self {
            outside: 0,
            passed: 0,
            flagged: 0,
        }
    }

    /// 判定 `verdict` の 1 行を数える。
    pub fn add(&mut self, verdict: &CheckVerdict) {
        let slot = match verdict {
            CheckVerdict::Outside => &mut self.outside,
            CheckVerdict::Passed => &mut self.passed,
            CheckVerdict::Flagged(_) => &mut self.flagged,
        };
        *slot = slot.saturating_add(1);
    }

    /// 見出しを除く全部の行の数。
    #[must_use]
    pub const fn total(self) -> u64 {
        self.outside
            .saturating_add(self.passed)
            .saturating_add(self.flagged)
    }

    /// 対象外の行の数。
    #[must_use]
    pub const fn outside(self) -> u64 {
        self.outside
    }

    /// 正常な行の数。
    #[must_use]
    pub const fn passed(self) -> u64 {
        self.passed
    }

    /// 要確認の行の数。
    #[must_use]
    pub const fn flagged(self) -> u64 {
        self.flagged
    }

    /// 確認・完了・数え直しの画面の行。先頭の文 `first`、件数、正常と要確認の書き出す先 `[ok, review]`。
    #[must_use]
    pub fn lines(
        self,
        language: Language,
        first: PaletteSplitWord,
        [ok, review]: [&str; 2],
    ) -> Vec<String> {
        let counts = [self.total(), self.outside, self.passed, self.flagged].map(|n| n.to_string());
        let fill = |label, args: &[&str]| {
            wording::fill(language, Word::Palette(PaletteWord::Split(label)), args)
        };
        alloc::vec![
            String::from(wording::text(
                language,
                Word::Palette(PaletteWord::Split(first))
            )),
            fill(
                PaletteSplitWord::Counts,
                &[&counts[0], &counts[1], &counts[2], &counts[3]]
            ),
            fill(PaletteSplitWord::OkFile, &[ok]),
            fill(PaletteSplitWord::ReviewFile, &[review]),
        ]
    }
}
