//! 表・詳細ペイン・セルの編集の語（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。
//!
//! 語が増えて 1 つの `match` が関数の行数の上限に収まらなくなったら、まとまりごとの子の `enum`（`table_…_word.rs`）に分けて
//! ここに入れ、[`TableWord::all`] に足す。

use alloc::vec::Vec;

/// 表・詳細ペイン・セルの編集の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableWord {
    /// 空のセルの印（詳細ペイン）。
    EmptyCell,
}

impl TableWord {
    /// 全部の語（文言の表の試験が、全部の言語で確かめる）。
    #[must_use]
    pub fn all() -> Vec<Self> {
        Vec::from([Self::EmptyCell])
    }
}
