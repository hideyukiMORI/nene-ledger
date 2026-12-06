//! XIM サーバとのやり取りの段（ADR 0026・GitHub Issue #749）。

/// 接続から入力文脈ができるまでの段。閉じた集合。答えを待っている相手で名付ける。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum XimStage {
    /// 接続の答えを待っている。
    Connecting,
    /// 入力メソッドを開いた答えを待っている。
    Opening,
    /// 使える入力の形の答えを待っている。
    AskingStyles,
    /// 符号化の交渉の答えを待っている。
    Negotiating,
    /// 入力文脈を作った答えを待っている。
    Creating,
    /// 入力文脈ができた。キーを転送できる。
    Ready,
    /// 続けられない（失敗の知らせ・読めない答え）。keysym から打つ従来の経路に戻る。
    Lost,
}
