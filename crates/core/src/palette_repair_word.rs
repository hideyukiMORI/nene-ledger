//! パレットの語：文字コードの問題の字の、置き換えの候補の案内（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 文字コードの問題の字の、置き換えの候補の案内。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteRepairWord {
    /// `置き換えの候補「{0}」U+{1} · 保存して開き直すと変わる字`（{0} は候補の字・{1} は符号位置）。
    Readback,
    /// `置き換えの候補「{0}」U+{1} · 受け取る側で変わりうる字`（{0} は候補の字・{1} は符号位置）。
    Mapping,
    /// `置き換えの候補はありません`。
    NoCandidate,
    /// `別の字です。同じ意味かは確かめてください`。
    DifferentCharacter,
    /// `元の字を保つには「形式を変えて書き出す」で UTF-8 を選んでください`。
    KeepWithUtf8,
    /// `受け取る側のソフトによって、字が変わることがあります`。
    ReceiverDiffers,
    /// `セルの最初の問題の字だけです。直した後も、保存の前にもう一度検査してください`。
    FirstOnly,
    /// `Ctrl+C で候補をコピー · 編集と置き換えは Esc で閉じてから`。
    CopyCandidate,
    /// `Enter は移動だけです。編集と置き換えは Esc で閉じてから`。
    MoveOnly,
}

impl PaletteRepairWord {
    /// 全部の語。
    pub const ALL: [Self; 9] = [
        Self::Readback,
        Self::Mapping,
        Self::NoCandidate,
        Self::DifferentCharacter,
        Self::KeepWithUtf8,
        Self::ReceiverDiffers,
        Self::FirstOnly,
        Self::CopyCandidate,
        Self::MoveOnly,
    ];
}
