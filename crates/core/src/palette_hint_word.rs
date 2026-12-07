//! パレットの語：欄の下の案内と、候補の所に出す 1 行（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 欄の下の案内と、候補の所に出す 1 行。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteHintWord {
    /// `Enter で決める · Esc で戻す · 試し中: {0}`（{0} は試している配色の名前）。
    TryTheme,
    /// `Enter で開き直す · Esc で戻す · 試し中: {0}`（{0} は試している読み方の名前）。
    TryReopen,
    /// `Enter か ← → で値を替える · 今のファイルは変えません`。
    ExportTurn,
    /// `Enter で書き出す先を選ぶ · 今のファイルは変えません`。
    ExportChoose,
    /// `読み戻すと字が変わる可能性：{0} セル（円記号・上線など）`（{0} はセルの数）。
    RoundtripCells,
    /// `数字で行の番号を（列も選ぶなら 1200,3）`。
    GoToHelp,
    /// `Enter で {0} 行目 へ`（{0} は行の番号）。
    GoToRow,
    /// `Enter で {0} 行目 · {1} 列目 へ`（{0} は行の番号・{1} は列の番号）。
    GoToCell,
    /// `このファイルは既にあります。Enter をもう一度で上書き・Esc でやめる`。
    Overwrite,
    /// `Enter で、この道筋に名前を付けて保存する（方言と文字コードは今のまま）`。
    SaveHere,
    /// `Enter で書き出す（{0}）`（{0} は書き出しの形式）。
    ExportHere,
    /// `“{0}” に合う{1}は無い`（{0} は打った字・{1} は候補の呼び名）。
    NoMatch,
    /// `「{0}」はまだありません（今後の版で足す予定です）`（{0} はまだ無い機能の名前）。
    Planned,
}

impl PaletteHintWord {
    /// 全部の語。
    pub const ALL: [Self; 13] = [
        Self::TryTheme,
        Self::TryReopen,
        Self::ExportTurn,
        Self::ExportChoose,
        Self::RoundtripCells,
        Self::GoToHelp,
        Self::GoToRow,
        Self::GoToCell,
        Self::Overwrite,
        Self::SaveHere,
        Self::ExportHere,
        Self::NoMatch,
        Self::Planned,
    ];
}
