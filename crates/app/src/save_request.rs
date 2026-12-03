//! 通常保存または名前を付けて保存の、一回限りの要求。

use crate::write_destination::WriteDestination;

/// 往復確認後も保存先とその印を保持する。取消で要求ごと捨てる。
#[derive(Debug)]
pub(crate) enum SaveRequest {
    /// 原本の印は読み手が開いた時点のものを使う。
    Original { confirmed: bool },
    /// 別名保存先の印は確認前に固定する。
    As(WriteDestination),
}

impl SaveRequest {
    pub(crate) fn into_path(self) -> Option<std::path::PathBuf> {
        match self {
            Self::Original { .. } => None,
            Self::As(destination) => Some(destination.path().to_path_buf()),
        }
    }

    pub(crate) fn confirmed(self) -> Self {
        match self {
            Self::Original { .. } => Self::Original { confirmed: true },
            Self::As(destination) => Self::As(destination.confirmed()),
        }
    }
}
