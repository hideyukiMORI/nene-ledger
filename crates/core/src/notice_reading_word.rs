//! 知らせの語：読み方と判別の知らせ（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 読み方と判別の知らせ。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeReadingWord {
    /// 新しい表は読み方を変えられない。
    NeedsFile,
    /// 変えた所がある間は読み方を変えられない。
    NeedsSave,
    /// 原本が変わったので、記憶した読み方を使わなかった。
    MemoryChanged,
    /// 読み方の記憶を読めなかった。
    MemoryUnavailable,
    /// 読み方を記憶できなかった。
    MemoryUnsaved,
    /// 文字コードにも方言にも確信が無い（{0} は開いた文字コード）。
    BothUnsure,
    /// 文字コードに確信が無い（{0} は開いた文字コード）。
    EncodingUnsure,
    /// 区切りは確かで、引用の読み方が決まらない（{0} は区切り・{1} は開いた読み方・{2} はもう 1 つの読み方）。
    QuotingUnsure,
    /// 判別に確信が無く、競った読み方がある（{0} は開いた読み方・{1} はもう 1 つの読み方）。
    DialectUnsureRival,
    /// 判別に確信が無い（{0} は開いた読み方）。
    DialectUnsure,
    /// 方言の短い名前（{0} は区切り・{1} は引用の読み方）。
    DialectName,
}

impl NoticeReadingWord {
    /// 全部の語。
    pub const ALL: [Self; 11] = [
        Self::NeedsFile,
        Self::NeedsSave,
        Self::MemoryChanged,
        Self::MemoryUnavailable,
        Self::MemoryUnsaved,
        Self::BothUnsure,
        Self::EncodingUnsure,
        Self::QuotingUnsure,
        Self::DialectUnsureRival,
        Self::DialectUnsure,
        Self::DialectName,
    ];
}
