//! 並べ替えと絞り込みで比べる鍵（ADR 0040 の決定 3・5）。

use core::cmp::Ordering;

use crate::date_time::DateTime;
use crate::decimal::Decimal;
use crate::natural_order::natural_cmp;
use crate::sort_direction::SortDirection;

/// セル 1 つを、選んだ比較の方法で読んだ鍵。閉じた集合。1 つの並べ替えの鍵は、どれも同じ方法で読んだもの。
///
/// 🔴 `==` は鍵の中身が同じかを見るだけで、並べる順で等しいか（[`Self::compare`] が `Equal`）とは違う
/// （`1.0` と `1`・`a01` と `a1` は、順では等しいが `==` ではない）。順で等しいかは `compare` で確かめる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey<'a> {
    /// 文字列（Unicode の符号位置の順）。
    Text(&'a str),
    /// 数（10 進のまま比べる）。
    Number(Decimal),
    /// 日付と時刻。
    Date(DateTime),
    /// 長さ（字の数）。
    Length(usize),
    /// 自然順で比べる文字列。
    Natural(&'a str),
    /// 読めない値（数・日付として読めない・セルが無い）。昇順でも降順でも末尾に集める。
    Unreadable,
}

impl SortKey<'_> {
    /// 読めない値か。
    #[must_use]
    pub fn is_unreadable(&self) -> bool {
        *self == Self::Unreadable
    }

    /// 種類の順（違う方法で読んだ鍵どうしを比べたときに、順が決まるように）。
    fn rank(&self) -> u32 {
        match self {
            Self::Text(_) => 0_u32,
            Self::Number(_) => 1_u32,
            Self::Date(_) => 2_u32,
            Self::Length(_) => 3_u32,
            Self::Natural(_) => 4_u32,
            Self::Unreadable => 5_u32,
        }
    }

    /// 同じ方法で読んだ鍵どうしの、昇順での順。違う方法の組は `None`。
    fn same_kind_cmp(&self, other: &Self) -> Option<Ordering> {
        if let (Self::Text(one), Self::Text(another)) = (self, other) {
            return Some(one.cmp(another));
        }
        if let (Self::Number(one), Self::Number(another)) = (self, other) {
            return Some(one.total_cmp(*another));
        }
        if let (Self::Date(one), Self::Date(another)) = (self, other) {
            return Some(one.cmp(another));
        }
        if let (Self::Length(one), Self::Length(another)) = (self, other) {
            return Some(one.cmp(another));
        }
        if let (Self::Natural(one), Self::Natural(another)) = (self, other) {
            return Some(natural_cmp(one, another));
        }
        None
    }

    /// 向き `direction` で並べたときの、この鍵と `other` の順。
    ///
    /// 読めない値は、昇順でも降順でも読めた値より後（決定 5）。読めない値どうし・等しい値どうしは `Equal` で、
    /// 元の順を保つのは並べる側の仕事（安定な並べ替え・決定 6）。反射・推移を満たし、どの 2 つも比べられる。
    #[must_use]
    pub fn compare(&self, other: &Self, direction: SortDirection) -> Ordering {
        match (self.is_unreadable(), other.is_unreadable()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => direction.applied(
                self.same_kind_cmp(other)
                    .unwrap_or_else(|| self.rank().cmp(&other.rank())),
            ),
        }
    }
}
