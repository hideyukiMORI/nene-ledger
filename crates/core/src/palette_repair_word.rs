//! パレットの語：文字コードの問題の字の、置き換えの候補の案内（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 文字コードの問題の字の、置き換えの候補の案内。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteRepairWord {
    /// `置換候補「{0}」U+{1} · 読み戻し`（{0} は候補の字・{1} は符号位置）。
    Readback,
    /// `置換候補「{0}」U+{1} · 写像差`（{0} は候補の字・{1} は符号位置）。
    Mapping,
    /// `置換候補なし`。
    NoCandidate,
    /// `別の文字です。同じ意味かは確認してください`。
    DifferentCharacter,
    /// `元の字を保つには UTF-8 で別形式書き出し`。
    KeepWithUtf8,
    /// `受け取り側による文字の違いに注意してください`。
    ReceiverDiffers,
    /// `最初の問題文字のみ。直した後も保存前に再検査`。
    FirstOnly,
    /// `Ctrl+C は候補コピー · 編集・検索置換は Esc 後`。
    CopyCandidate,
    /// `Enter は移動のみ。編集・検索置換は Esc 後に`。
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
