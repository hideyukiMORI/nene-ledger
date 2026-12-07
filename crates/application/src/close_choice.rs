//! 未保存のまま閉じるときの選び方（ADR 0026 の決定 7）。

use nene_ledger_core::close_word::CloseWord;

/// 尋ねる画面の 3 つのボタン。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseChoice {
    /// 保存して閉じる（S・Enter）。保存が終わってから閉じ、失敗したら閉じない。
    Save,
    /// 保存しないで閉じる（D）。書き換えを捨てる。
    Discard,
    /// やめる（Esc）。閉じない。
    Cancel,
}

impl CloseChoice {
    /// 左からの並び。
    pub const ALL: [Self; 3] = [Self::Save, Self::Discard, Self::Cancel];

    /// ボタンの語（未保存のまま閉じるとき）。
    #[must_use]
    pub const fn word(self) -> CloseWord {
        match self {
            Self::Save => CloseWord::Save,
            Self::Discard => CloseWord::Discard,
            Self::Cancel => CloseWord::Cancel,
        }
    }

    /// ボタンの語（ファイルが外から変わったとき）。
    #[must_use]
    pub const fn outside_word(self) -> CloseWord {
        match self {
            Self::Save => CloseWord::SaveAs,
            Self::Discard => CloseWord::Reload,
            Self::Cancel => CloseWord::Cancel,
        }
    }
}
