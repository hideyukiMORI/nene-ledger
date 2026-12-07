//! 画面に出す文言の名前（FR-034・ADR 0011）。画面の側に文字列を書かず、`wording` の表から言語ごとの文字列を引く（ARC-001）。

use crate::close_word::CloseWord;
use crate::command_word::CommandWord;
use crate::split_kind::SplitKind;
use crate::status_word::StatusWord;

/// 画面の語。閉じた集合（RS-002）。まとまりごとの語は、それぞれの `enum` に分けて持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Word {
    /// 言語の選択肢の「OS に従う」。
    FollowSystem,
    /// その場で試す段の案内（Enter で決める・Esc で戻す）。
    TryHint,
    /// 「表示言語」（言語の段の名前・決めたときの知らせの頭）。
    DisplayLanguage,
    /// 未保存のまま閉じるときに尋ねる画面の語。
    Close(CloseWord),
    /// 列の分け方の名前。
    Split(SplitKind),
    /// 操作の名前（パレットの操作の一覧）。
    Command(CommandWord),
    /// 状態の行の文。
    Status(StatusWord),
}
