//! 元の行の編集の知らせ（ADR 0038）。

/// 始められない理由と、確定した結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordNotice {
    /// 足した行には原本がない。
    NoSource,
    /// 同じ行の変更か列の並びの変更を先に保存する。
    NeedsSave,
    /// 元の行を読めなかった。
    Unread,
    /// 切り詰めた行は直せない。
    Cut,
    /// 復号できないバイトは、文字コードを選び直してから直す。
    Malformed,
    /// 確定後のレコードの数。
    Applied(usize),
}
