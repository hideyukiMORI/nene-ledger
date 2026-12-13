//! 跳び先の印を出している間に、鍵を 1 つ受けた結果（イージーモーション・ADR 0044）。

/// 鍵を 1 つ受けた結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EasyStep {
    /// 2 文字の印の 1 文字目。次の鍵を待つ。
    Wait,
    /// 表示順のこの行へ跳ぶ。
    Row(u64),
    /// 表示順のこの列へ跳ぶ。
    Column(usize),
    /// どの印にも当たらない。やめる。
    Miss,
}
