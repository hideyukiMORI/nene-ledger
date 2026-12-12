//! Vim 操作ガイドと練習の文言。

/// 表示言語ごとの Vim 操作の説明。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VimHelpWord {
    /// Vim 操作ガイド。Vim  キーや操作を検索。
    Search,
    /// Vim 操作ガイド。練習を始める（元の表は変わりません）。
    Practice,
    /// Vim 操作ガイド。通常と Vim を切り替える。
    Toggle,
    /// Vim 操作ガイド。左・下・上・右に移動。
    Move,
    /// Vim 操作ガイド。2 行下へ。数字は移動回数。
    Down,
    /// Vim 操作ガイド。先頭行へ戻る。
    Top,
    /// Vim 操作ガイド。最終行 / 指定行へ。
    Bottom,
    /// Vim 操作ガイド。表示順のデータ 5 行目・5 列目。
    Cell,
    /// Vim 操作ガイド。見出しを含む元の 5 行目・5 列目。
    Original,
    /// Vim 操作ガイド。行へ移動。カンマは行範囲。
    Address,
    /// Vim 操作ガイド。2 行下 / 1 行上 / 最終行。
    Relative,
    /// Vim 操作ガイド。先頭列 / 最終列。
    Ends,
    /// Vim 操作ガイド。最初 / 最後の空でないセル。
    Nonblank,
    /// Vim 操作ガイド。次 / 前の空でないセル。
    Next,
    /// Vim 操作ガイド。次行 / 前行の最初の値へ。
    Lines,
    /// Vim 操作ガイド。画面の上・中央・下へ。
    Screen,
    /// Vim 操作ガイド。現在行を上・中央・下に寄せる。
    Scroll,
    /// Vim 操作ガイド。半画面下 / 上に送る。
    Page,
    /// Vim 操作ガイド。前方 / 後方に検索。
    Find,
    /// Vim 操作ガイド。次 / 逆方向 / 3 件先へ。
    Again,
    /// Vim 操作ガイド。現在の値を完全一致で検索。
    Exact,
    /// Vim 操作ガイド。現在の値を部分一致で検索。
    Partial,
    /// Vim 操作ガイド。先頭 / 末尾からセルを編集。
    Edit,
    /// Vim 操作ガイド。入力を確定して移動に戻る。
    Escape,
    /// Vim 操作ガイド。置換欄を開く。
    Replace,
    /// Vim 操作ガイド。現在のセルの最初の A を B に。
    One,
    /// Vim 操作ガイド。表全体の A を B に。件数を確認。
    All,
    /// Vim 操作ガイド。取り消し / やり直し。
    Undo,
    /// Vim 操作ガイド。印を付ける / 印のセルへ戻る。
    Mark,
    /// Vim 操作ガイド。ジャンプ履歴を戻る / 進む。
    Jump,
    /// Vim 操作ガイド。右の X を探す / 手前で止まる。
    Scan,
    /// Vim 操作ガイド。前 / 次の空行へ。
    Blank,
    /// Vim 操作ガイド。練習用の表だけで試せます。
    Task,
    /// Vim 操作ガイド。見本どおりに入力。
    Type,
    /// Vim 操作ガイド。入力を確認。Backspace で修正。
    Retry,
    /// Vim 操作ガイド。Osaka を検索。
    Osaka,
    /// Vim 操作ガイド。Osaka を Nara に置換。
    Nara,
    /// Vim 操作ガイド。取り消して Osaka に戻す。
    Restore,
    /// Vim 操作ガイド。練習完了！ 元の表は変わっていません。
    Done,
    /// Vim 操作ガイド。ガイドに戻る。
    Back,
}

impl VimHelpWord {
    /// 全部の語。
    pub const ALL: [Self; 40] = [
        Self::Search,
        Self::Practice,
        Self::Toggle,
        Self::Move,
        Self::Down,
        Self::Top,
        Self::Bottom,
        Self::Cell,
        Self::Original,
        Self::Address,
        Self::Relative,
        Self::Ends,
        Self::Nonblank,
        Self::Next,
        Self::Lines,
        Self::Screen,
        Self::Scroll,
        Self::Page,
        Self::Find,
        Self::Again,
        Self::Exact,
        Self::Partial,
        Self::Edit,
        Self::Escape,
        Self::Replace,
        Self::One,
        Self::All,
        Self::Undo,
        Self::Mark,
        Self::Jump,
        Self::Scan,
        Self::Blank,
        Self::Task,
        Self::Type,
        Self::Retry,
        Self::Osaka,
        Self::Nara,
        Self::Restore,
        Self::Done,
        Self::Back,
    ];
}
