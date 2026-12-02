//! 同じ編集欄で直している内容。

/// セルの値か、区切りと引用符を含むレコードの文字列か。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditContent {
    /// セルの値（見出しも含む）。
    Cell,
    /// 元の1レコード（ADR 0038）。
    Record,
}
