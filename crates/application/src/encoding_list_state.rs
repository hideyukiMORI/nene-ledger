//! 文字コード検査の進捗と完了の区別。

use crate::encoding_page::EncodingPage;
use alloc::string::String;

/// 部分集計を完了した結果として扱わないための状態。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncodingListState {
    /// 現在までに調べたセルの数。
    Counting(u64),
    /// 全件の計数が完了したページ。
    Ready(EncodingPage),
    /// 完了できなかった理由。前の結果は表示しない。
    Failed(String),
}
