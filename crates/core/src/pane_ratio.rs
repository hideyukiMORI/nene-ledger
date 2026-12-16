//! 2ペインの大きさの割合（GitHub #1425）。

/// 区切りを除いた長さのうち先の表が占める割合（千分率）。窓の大きさが変わっても割合を保つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PaneRatio(u16);

impl PaneRatio {
    /// 半分ずつ。
    pub const HALF: Self = Self(500);

    /// 千分率 `permille`（1000 を超えれば 1000）。各表の最小の大きさは配置のときに守る。
    #[must_use]
    pub fn of_permille(permille: u16) -> Self {
        Self(permille.min(1000))
    }

    /// 千分率。
    #[must_use]
    pub fn permille(self) -> u16 {
        self.0
    }
}
