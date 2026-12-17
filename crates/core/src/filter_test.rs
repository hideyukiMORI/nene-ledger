//! 絞り込みの条件 1 つの演算（ADR 0040 の決定 8）。

use alloc::string::String;

use crate::find_query::FindQuery;

/// 条件 1 つの演算。閉じた集合。
///
/// 「含む」と「正規表現」は、探すときと同じ問い [`FindQuery`] に通す（大文字小文字・全角半角・かなの畳み方と
/// 式の読み方を 1 か所にする）。ほかの演算は、条件の比較の方法で読んだ値どうしを比べる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterTest {
    /// 指定した列の規則に違反する値（比較方法による読み替えはしない）。
    Invalid(crate::cell_rules::CellRules),
    /// 比較の方法で読んだ値が、相手の値と等しい（数なら `1.10` と `1.1` は等しい）。
    Equal(String),
    /// 値の一覧で選んだ文字列のどれかに完全一致する。比較の方法は見ず、セルの欠落は除く。
    TextIn(alloc::collections::BTreeSet<String>),
    /// 比較の方法で読んだ値が、相手の値以上。
    AtLeast(String),
    /// 比較の方法で読んだ値が、相手の値以下。
    AtMost(String),
    /// 比較の方法で読んだ値が、1 つ目の値以上・2 つ目の値以下（両端を含む）。
    Between(String, String),
    /// 空のセルか、「セルが無い」。
    Empty,
    /// 空でないセル。
    NotEmpty,
    /// 空でなく、指定の比較方法で読める。
    Readable,
    /// 空でなく、指定の比較方法で読めない。
    Unreadable,
    /// 探す問いに当たる（含む・セル全体の一致・正規表現）。比較の方法は見ない。
    Find(FindQuery),
    /// グループ集計の組の値が等しい（明細の絞り込み・ADR 0055 の決定 2）。比較の方法は見ない。
    Group(crate::group_part::GroupPart, crate::group_key::GroupKey),
}
