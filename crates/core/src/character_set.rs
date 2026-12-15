//! 列の規則で指定する文字の集合（VALD-07）。

/// 保存時の文字コードとは独立に、セルの文字を検査する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterSet {
    /// 文字の集合を制限しない。
    Unrestricted,
    /// JIS X 0201 の図形文字と空白。カナは半角で照合する。
    Jis0201,
}
