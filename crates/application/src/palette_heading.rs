//! 何も打っていない操作の一覧の見出し（GitHub Issue #420）。

use nene_ledger_core::language::Language;
use nene_ledger_core::palette_heading_word::PaletteHeadingWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 何も打っていない操作の一覧の見出し。選べない行で、↑↓ は飛ばす。打って絞っている間は出さない。
/// 初めて使う人が「何ができるアプリか」を、分類の見出しで一目に分かるように（業界のペルソナと専門家の相談・2026-11-09）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteHeading {
    /// 最近使った操作。
    Recent,
    /// よく使う操作（固定）。
    Frequent,
    /// ファイル。
    File,
    /// 探す・置き換える。
    Find,
    /// 編集。
    Edit,
    /// 行と列。
    RowsColumns,
    /// 移動と選択。
    MoveSelect,
    /// 読み方・文字コード。
    Reading,
    /// 表示。
    View,
    /// ヘルプ。
    Help,
    /// 分類の行の上の見出し（「分類から選ぶ」・GitHub Issue #1448）。分類そのものではない。
    Categories,
}

impl PaletteHeading {
    /// 分類の見出し（`Recent`・`Frequent` を除く）を、一覧に並べる順に。
    pub const SECTIONS: [Self; 8] = [
        Self::File,
        Self::Find,
        Self::Edit,
        Self::RowsColumns,
        Self::MoveSelect,
        Self::Reading,
        Self::View,
        Self::Help,
    ];

    /// 言語 `language` での見出しの言葉（ADR 0011）。
    #[must_use]
    pub const fn name(self, language: Language) -> &'static str {
        let word = match self {
            Self::Recent => PaletteHeadingWord::Recent,
            Self::Frequent => PaletteHeadingWord::Frequent,
            Self::File => PaletteHeadingWord::File,
            Self::Find => PaletteHeadingWord::Find,
            Self::Edit => PaletteHeadingWord::Edit,
            Self::RowsColumns => PaletteHeadingWord::RowsColumns,
            Self::MoveSelect => PaletteHeadingWord::MoveSelect,
            Self::Reading => PaletteHeadingWord::Reading,
            Self::View => PaletteHeadingWord::View,
            Self::Help => PaletteHeadingWord::Help,
            Self::Categories => PaletteHeadingWord::Categories,
        };
        wording::text(language, Word::Palette(PaletteWord::Heading(word)))
    }
}
