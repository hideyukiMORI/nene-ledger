//! 読み方設定の失敗。原本の読み書きの失敗とは分ける（ADR0042）。

use nene_ledger_application::replace_failure::ReplaceFailure;
use std::io::ErrorKind;

/// 設定が読めないときも、原本は通常判別で開く。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingFailure {
    /// 設定のI/Oに失敗した。
    Io(ErrorKind),
    /// 版・鍵・値・重複が不正。既存設定は保持する。
    Invalid,
    /// 件数またはバイトの上限を超えた。
    TooLarge,
    /// 別の更新が設定をロックしている。
    Busy,
    /// 原本または自動更新の元の記録が変わった。
    Changed,
    /// 設定自身を原本として開いた。原本を変更しない。
    OwnSettings,
    /// 同期した一時設定で置き換えられなかった。
    Replace(ReplaceFailure),
}
