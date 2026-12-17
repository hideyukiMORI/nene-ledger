//! パレットの語：何も打っていない操作の一覧の見出し（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 何も打っていない操作の一覧の見出し。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteHeadingWord {
    /// `最近使った操作`。
    Recent,
    /// `よく使う`。
    Frequent,
    /// `ファイル`。
    File,
    /// `探す・置き換える`。
    Find,
    /// `編集`。
    Edit,
    /// `行と列`。
    RowsColumns,
    /// `移動と選択`。
    MoveSelect,
    /// `読み方・文字コード（文字化けしたとき）`。
    Reading,
    /// `表示`。
    View,
    /// `ヘルプ`。
    Help,
    /// `分類から選ぶ`（分類の行の上・GitHub Issue #1448）。
    Categories,
}

impl PaletteHeadingWord {
    /// 全部の語。
    pub const ALL: [Self; 11] = [
        Self::Recent,
        Self::Frequent,
        Self::File,
        Self::Find,
        Self::Edit,
        Self::RowsColumns,
        Self::MoveSelect,
        Self::Reading,
        Self::View,
        Self::Help,
        Self::Categories,
    ];
}
