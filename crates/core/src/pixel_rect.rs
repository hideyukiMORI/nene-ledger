//! 物理画素の矩形。

use crate::pixel_point::PixelPoint;
use crate::pixel_size::PixelSize;

/// 物理画素の矩形（左上と大きさ）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PixelRect {
    origin: PixelPoint,
    size: PixelSize,
}

impl PixelRect {
    /// 矩形を作る。
    #[must_use]
    pub fn new(origin: PixelPoint, size: PixelSize) -> Self {
        Self { origin, size }
    }

    /// 矩形の内側なら左上からの位置を返す。右端と下端は次の領域に属する。
    #[must_use]
    pub fn local_point(self, at: PixelPoint) -> Option<PixelPoint> {
        let x = at.x().checked_sub(self.origin.x())?;
        let y = at.y().checked_sub(self.origin.y())?;
        (x < self.size.width() && y < self.size.height()).then(|| PixelPoint::new(x, y))
    }

    /// 左上。
    #[must_use]
    pub fn origin(self) -> PixelPoint {
        self.origin
    }

    /// 大きさ。
    #[must_use]
    pub fn size(self) -> PixelSize {
        self.size
    }
}
