//! 知らせ（操作の結果・状態の行の右側）の語（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。
//!
//! 語が増えて 1 つの `match` が関数の行数の上限に収まらなくなったら、まとまりごとの子の `enum`（`notice_…_word.rs`）に分けて
//! ここに入れ、[`NoticeWord::all`] に足す。

use alloc::vec::Vec;

/// 知らせ（操作の結果・状態の行の右側）の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeWord {
    /// 設定を保存できなかった。
    SettingsUnsaved,
}

impl NoticeWord {
    /// 全部の語（文言の表の試験が、全部の言語で確かめる）。
    #[must_use]
    pub fn all() -> Vec<Self> {
        Vec::from([Self::SettingsUnsaved])
    }
}
