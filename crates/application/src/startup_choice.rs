//! 引数なし起動の入口で選ぶ操作（ADR 0028）。

/// 起動の入口の選択。通常のCtrl+N/Ctrl+Oとは窓の扱いが異なる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupChoice {
    /// 入口を閉じ、背面の新しい表を編集する。
    NewTable,
    /// ファイルを選び、入口と同じ窓で開く。
    OpenFile,
}
