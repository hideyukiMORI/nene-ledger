//! 読み方を記憶・復元できなかった知らせ（ADR0042）。

/// 設定の失敗を、原本の読み書きの失敗と分ける。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingMemoryNotice {
    /// 原本が変わり、通常判別で開いた。
    Changed,
    /// 設定を読めず、通常判別で開いた。
    Unavailable,
    /// 表の操作は成功したが記憶できなかった。
    Unsaved,
}
