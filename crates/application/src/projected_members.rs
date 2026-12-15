//! 投影した本文のどの原本行が集計対象かを表す。
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ProjectedMembers {
    Bits(Vec<u64>),
    Sparse(Vec<u64>),
    Except(crate::hidden_rows::HiddenRows),
}
