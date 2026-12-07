//! パレット（見出し・欄の案内・段の文）の語（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。
//!
//! 語が増えて 1 つの `match` が関数の行数の上限に収まらなくなったら、まとまりごとの子の `enum`（`palette_…_word.rs`）に分けて
//! ここに入れ、[`PaletteWord::all`] に足す。

use alloc::vec::Vec;

/// パレット（見出し・欄の案内・段の文）の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteWord {
    /// 配色の段の候補の呼び名。
    Theme,
}

impl PaletteWord {
    /// 全部の語（文言の表の試験が、全部の言語で確かめる）。
    #[must_use]
    pub fn all() -> Vec<Self> {
        Vec::from([Self::Theme])
    }
}
