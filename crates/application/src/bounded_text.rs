//! byte上限を守る文字列への追記（TSV/HTMLコピー共通）。

use alloc::string::String;

/// 追記すると上限を超えるなら何も足さず返す。加算のoverflowも拒否する。
pub(crate) fn append(text: &mut String, piece: &str, limit: usize) -> Option<()> {
    fits(text, piece.len(), limit)?;
    text.push_str(piece);
    Some(())
}

/// 追加するbyte数が残りの上限に収まるか。引用後の長さを先に求めるときにも使う。
pub(crate) fn fits(text: &str, additional: usize, limit: usize) -> Option<()> {
    (text.len().checked_add(additional)? <= limit).then_some(())
}
