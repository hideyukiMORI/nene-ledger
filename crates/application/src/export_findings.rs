//! 書き出しで書けないセルの数と、最初の所（SAVE-04・ADR 0036 の決定 5）。

/// 書き出しで書けない（文字コードで表せない字のある）セルの数と、最初の所。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportFindings {
    count: u64,
    first: Option<(u64, usize)>,
    roundtrip: u64,
    roundtrip_first: Option<(u64, usize)>,
}

impl ExportFindings {
    /// 1 つも無い。
    #[must_use]
    pub const fn none() -> Self {
        Self {
            count: 0,
            first: None,
            roundtrip: 0,
            roundtrip_first: None,
        }
    }

    /// 表の行の位置 `row`・列の位置 `column` のセルを数える。
    pub fn add(&mut self, row: u64, column: usize) {
        self.count = self.count.saturating_add(1);
        self.first = Some(
            self.first
                .map_or((row, column), |first| first.min((row, column))),
        );
    }

    /// 往復で変わる可能性のあるセルを数える（表せない字のあるセルとは別）。
    pub fn add_roundtrip(&mut self, row: u64, column: usize) {
        self.roundtrip = self.roundtrip.saturating_add(1);
        self.roundtrip_first = Some(
            self.roundtrip_first
                .map_or((row, column), |first| first.min((row, column))),
        );
    }

    /// 往復で変わる可能性のあるセルの数。
    #[must_use]
    pub const fn roundtrip_count(&self) -> u64 {
        self.roundtrip
    }

    /// 往復で変わる可能性のある最初のセル（表の位置・0始まり）。
    #[must_use]
    pub const fn roundtrip_first(&self) -> Option<(u64, usize)> {
        self.roundtrip_first
    }

    /// セルの数。
    #[must_use]
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// 最初のセルの所（書き出す表の行の位置・列の位置。どちらも 0 始まりで、前書きと見出しの行も数える）。
    #[must_use]
    pub const fn first(&self) -> Option<(u64, usize)> {
        self.first
    }
}
