//! パレットの語：「このアプリについて」の行（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 「このアプリについて」の行。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteAboutWord {
    /// `使うのは自由・改変はクレジット必須・配布は無償・販売は禁止`。
    License,
    /// `無保証（NeNe Ledger License 1.0・LicenseRef-NeNe-Ledger-1.0）`。
    Warranty,
    /// `全文は LICENSE、部品の著作権表示は THIRD-PARTY-NOTICES.txt`。
    Notices,
}

impl PaletteAboutWord {
    /// 全部の語。
    pub const ALL: [Self; 3] = [Self::License, Self::Warranty, Self::Notices];
}
