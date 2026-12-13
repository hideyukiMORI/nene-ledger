//! Vim 操作の入力と、表に渡す解釈済みの操作（Issue #800）。
use crate::cell_position::CellPosition;

/// 通常操作と共通でないキー。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VimKey {
    /// Ctrl+Shift+Space。
    Toggle,
    /// Ctrl との組み合わせ。
    Control(char),
    /// 表示順での移動先。
    Target(CellPosition),
    /// 検索欄を開く。真なら前方。
    Search(bool, u64),
    /// 現在のセルの値を検索する。真なら前方。
    Word(bool, bool, u64),
    /// 空行区切りを探す。
    Paragraph(bool, u64),
    /// 直前の検索を、指定の方向と回数で繰り返す。
    Repeat(bool, u64),
    /// 接頭キー・末尾のキー・省略時は 0 の回数。
    Motion(char, char, u64),
    /// カーソルと表示先頭を一緒に変える。
    Scroll(CellPosition, u64),
    /// コロンで始める操作。
    Command,
    /// セルの入力を始める。
    Insert(char),
}

/// 見えている行と列に印を出して跳ぶ操作（パレットから。通常の操作でも Vim でも同じ・ADR 0044）。
#[must_use]
pub fn jump_by_labels() -> crate::intent::Intent {
    crate::intent::Intent::Vim(VimKey::Motion(crate::vim_state::EASY, 'l', 0))
}

/// NORMAL の Ctrl 操作を通常のショートカットと区別する。
#[must_use]
pub fn control(key: char) -> Option<crate::intent::Intent> {
    let c = key.to_ascii_lowercase();
    "efbduioynpjr"
        .contains(c)
        .then_some(crate::intent::Intent::Vim(VimKey::Control(c)))
}
