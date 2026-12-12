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
    Search(bool),
    /// 現在のセルの値を検索する。真なら前方。
    Word(bool),
    /// コロンで始める操作。
    Command,
    /// セルの入力を始める。
    Insert(char),
}
