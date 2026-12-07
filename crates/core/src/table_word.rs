//! 表・詳細ペイン・セルの編集の語（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。
//!
//! 1 つの `match` が関数の行数の上限に収まるよう、まとまりごとの子の `enum`（`table_…_word.rs`）に分けて持つ。
//! 子を足したら [`TableWord::all`] に足す。

use alloc::vec::Vec;

use crate::table_detail_word::TableDetailWord;
use crate::table_find_word::TableFindWord;
use crate::table_hint_word::TableHintWord;
use crate::table_mark_word::TableMarkWord;
use crate::table_record_word::TableRecordWord;
use crate::table_replace_word::TableReplaceWord;
use crate::table_start_word::TableStartWord;

/// 表・詳細ペイン・セルの編集の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableWord {
    /// 行の番号（{0}）。
    RowNumber,
    /// 列の番号（{0}）。名前の無い列の呼び名にも使う。
    ColumnNumber,
    /// 並べるものの間のつなぎ（{0} にそこまで、{1} に次の 1 つ）。
    ListJoin,
    /// 状態の行の右側・窓の飾り・行へ飛ぶ段の案内。
    Hint(TableHintWord),
    /// 検索（範囲の名札・結果の知らせ・絞り込む条件）。
    Find(TableFindWord),
    /// 全部の置換（欄の案内・状態の行・確かめの内訳）。
    Replace(TableReplaceWord),
    /// 詳細ペイン（案内・断り書き・見出しの行の補助の情報）。
    Detail(TableDetailWord),
    /// 表の印（見えない字）の名前。
    Mark(TableMarkWord),
    /// 元の行の編集（分け直しの見え・知らせ）と切り詰めた行。
    Record(TableRecordWord),
    /// 引数なしの起動の入口。
    Start(TableStartWord),
}

impl TableWord {
    /// 全部の語（文言の表の試験が、全部の言語で確かめる）。
    #[must_use]
    pub fn all() -> Vec<Self> {
        let mut all = Vec::from([Self::RowNumber, Self::ColumnNumber, Self::ListJoin]);
        all.extend(TableHintWord::ALL.map(Self::Hint));
        all.extend(TableFindWord::ALL.map(Self::Find));
        all.extend(TableReplaceWord::ALL.map(Self::Replace));
        all.extend(TableDetailWord::ALL.map(Self::Detail));
        all.extend(TableMarkWord::ALL.map(Self::Mark));
        all.extend(TableRecordWord::ALL.map(Self::Record));
        all.extend(TableStartWord::ALL.map(Self::Start));
        all
    }
}
