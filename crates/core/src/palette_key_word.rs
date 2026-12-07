//! パレットの語：キーの一覧に出す、パレットに無い操作の名前（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// キーの一覧に出す、パレットに無い操作の名前。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteKeyWord {
    /// `カーソルを動かす`。
    MoveCursor,
    /// `選択を広げる`。
    ExtendSelection,
    /// `1 画面ぶん動かす`。
    Page,
    /// `行の端へ移る`。
    RowEnds,
    /// `押したセルまで選択を広げる`。
    ExtendClick,
    /// `離れた範囲を足す`。
    AddRange,
    /// `横に動かす`。
    Sideways,
    /// `文字の大きさを変える`。
    WheelZoom,
    /// `次の配色を試す`。
    NextTheme,
    /// `前の配色を試す`。
    PreviousTheme,
    /// `コマンドパレットを開く`。
    Palette,
    /// `やめる・元に戻す`。
    Cancel,
    /// `セルを続きから直す（入力と編集を替える）`。
    EditCell,
    /// `字を打つ先をセルと詳細ペインで替える`。
    SwitchTyping,
    /// `セルを空にする`。
    ClearCell,
    /// `セルの中で改行する`。
    BreakLine,
    /// `選んだ範囲のすべてのセルに書く`。
    FillSelection,
    /// `確定して右・左・上へ動く`。
    Advance,
}

impl PaletteKeyWord {
    /// 全部の語。
    pub const ALL: [Self; 18] = [
        Self::MoveCursor,
        Self::ExtendSelection,
        Self::Page,
        Self::RowEnds,
        Self::ExtendClick,
        Self::AddRange,
        Self::Sideways,
        Self::WheelZoom,
        Self::NextTheme,
        Self::PreviousTheme,
        Self::Palette,
        Self::Cancel,
        Self::EditCell,
        Self::SwitchTyping,
        Self::ClearCell,
        Self::BreakLine,
        Self::FillSelection,
        Self::Advance,
    ];
}
