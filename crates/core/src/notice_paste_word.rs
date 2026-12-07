//! 知らせの語：貼り付けと切り取りの知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 貼り付けと切り取りの知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticePasteWord {
    /// 切り取った（{0} は行・{1} は列の数）。
    Cut,
    /// 貼る所の行を読めなかった。
    Unread,
    /// 離れた範囲は切り取れない。
    CutManyRanges,
    /// 貼り付けが大きすぎる。
    TooLarge,
    /// 表の終わりを越えるかもしれないので、行を数え終えるまで貼れない。
    AwaitIndex,
    /// 貼った（{0} は行・{1} は列の数）。
    Pasted,
    /// 切り取った範囲を動かした（{0} は行・{1} は列の数）。
    Moved,
    /// 貼った知らせ（{0}）に、足した列の数（{1}）を添える。
    AddedColumns,
    /// 貼った知らせ（{0}）に、足した行の数（{1}）を添える。
    AddedRows,
    /// 貼った知らせ（{0}）に、足した行（{1}）と列（{2}）の数を添える。
    AddedBoth,
}

impl NoticePasteWord {
    /// 全部の語。
    pub const ALL: [Self; 10] = [
        Self::Cut,
        Self::Unread,
        Self::CutManyRanges,
        Self::TooLarge,
        Self::AwaitIndex,
        Self::Pasted,
        Self::Moved,
        Self::AddedColumns,
        Self::AddedRows,
        Self::AddedBoth,
    ];
}
