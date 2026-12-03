//! 書込みを行わない文字コード検査の失敗。

use std::io::ErrorKind;

/// 途中の件数やページを、完成した結果と区別する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncodingCheckFailure {
    /// 利用者が中止した。
    Cancelled,
    /// 開いた原本または現在の道筋の印が変わった。
    ChangedOutside,
    /// 表を読み出せず、完全な検査ができなかった。
    Read(String),
    /// 作業のスレッドを作れなかった。
    Spawn(ErrorKind),
    /// 作業のスレッドが異常終了した。
    Panicked,
}
