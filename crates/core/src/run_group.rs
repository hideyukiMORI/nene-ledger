//! 等しい鍵のまとまり（ADR 0041 の決定 3）。

use alloc::vec::Vec;

/// 等しい鍵の 1 まとまり: 鍵・件数・最初の行の位置。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunGroup {
    /// 鍵（バイト列の大小で比べられる形）。
    pub key: Vec<u8>,
    /// この鍵の行の数。
    pub count: u64,
    /// この鍵の行のうち、いちばん上の行の位置（0 始まり）。画面は、この行のセルを値の見本として読む。
    pub first: u64,
}
