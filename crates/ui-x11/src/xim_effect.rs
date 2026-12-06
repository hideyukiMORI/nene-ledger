//! XIM サーバの伝言が画面に求めること（ADR 0026・GitHub Issue #749）。

use nene_ledger_core::preedit::Preedit;

/// XIM サーバの伝言が画面に求めること。閉じた集合。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum XimEffect {
    /// 文字列が確定した。編集の欄に挿す。
    Commit(String),
    /// 確定前の文字列が変わった（`None` で消えた）。
    Compose(Option<Preedit>),
    /// サーバが使わなかったキー（32 バイトの X のイベント）。keysym から打つ従来の経路で扱う。
    Key([u8; 32]),
}
