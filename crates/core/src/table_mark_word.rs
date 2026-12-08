//! 表の語のうち、表の印（見えない字）の名前（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 表の印（見えない字）の名前の語。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TableMarkWord {
    /// 改行。
    LineBreak,
    /// タブ。
    Tab,
    /// 全角の空白。
    IdeographicSpace,
    /// 改行しない空白。
    NoBreakSpace,
    /// 幅の無い字。
    ZeroWidth,
    /// 制御文字。
    Control,
}

impl TableMarkWord {
    /// 全部の語。
    pub const ALL: [Self; 6] = [
        Self::LineBreak,
        Self::Tab,
        Self::IdeographicSpace,
        Self::NoBreakSpace,
        Self::ZeroWidth,
        Self::Control,
    ];
}
