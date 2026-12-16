//! 二つの表を見比べる操作（ADR 0050）。

/// 操作の一覧から窓に渡すペインの操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaneCommand {
    /// 左右に分割する。
    SideBySide,
    /// 上下に分割する。
    Stacked,
    /// 別のファイルを隣のペインで開く…。
    OpenOther,
    /// 隣のペインに移る。
    Switch,
    /// スクロールの同期を切り替える。
    ToggleSync,
    /// このペインを閉じる。
    Close,
    /// 操作中のペインを 5% 大きくする（区切りのドラッグの代わり・GitHub #1425）。
    Enlarge,
    /// 操作中のペインを 5% 小さくする。
    Shrink,
    /// 二つのペインを同じ大きさにする。
    Equalize,
}
