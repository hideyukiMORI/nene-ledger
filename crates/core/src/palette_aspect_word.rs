//! パレットの語：読み方の面ごとの欄の案内・呼び名と、文字コードの注（FR-034・ADR 0011 の決定 2）。`{0}`・`{1}` は `wording::fill` が引数で埋める穴。

/// 読み方の面ごとの欄の案内・呼び名と、文字コードの注。閉じた集合。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteAspectWord {
    /// `英字で絞るか、区切りの字を 1 つ打つ（例: tab, #）`。
    FilterDelimiter,
    /// `英字で絞る（例: sjis, utf8）`。
    FilterEncoding,
    /// `英字で絞る（例: single）`。
    FilterQuoting,
    /// `行の番号で絞る（例: 2・2-3）`。
    FilterHeader,
    /// `英字で絞る（例: literal）`。
    FilterUnclosed,
    /// `文字コード`（候補の呼び名）。
    Encoding,
    /// `区切り`（候補の呼び名）。
    Delimiter,
    /// `引用符の扱い`（候補の呼び名）。
    Quoting,
    /// `見出しの行`（候補の呼び名）。
    HeaderRow,
    /// `閉じていない引用符の読み方`（候補の呼び名）。
    UnclosedQuote,
    /// `多くのソフトの標準`。
    NoteUtf8,
    /// `Excel で開ける UTF-8`。
    NoteUtf8Bom,
    /// `Windows・Excel の日本語`。
    NoteShiftJis,
    /// `古い Unix の日本語`。
    NoteEucJp,
    /// `欧文の Windows`。
    NoteWindows1252,
    /// `Excel の Unicode テキスト`。
    NoteUtf16,
    /// JIS X 0201・0208（拡張なし）。
    NoteJis,
}

impl PaletteAspectWord {
    /// 全部の語。
    pub const ALL: [Self; 17] = [
        Self::FilterDelimiter,
        Self::FilterEncoding,
        Self::FilterQuoting,
        Self::FilterHeader,
        Self::FilterUnclosed,
        Self::Encoding,
        Self::Delimiter,
        Self::Quoting,
        Self::HeaderRow,
        Self::UnclosedQuote,
        Self::NoteUtf8,
        Self::NoteUtf8Bom,
        Self::NoteShiftJis,
        Self::NoteEucJp,
        Self::NoteWindows1252,
        Self::NoteUtf16,
        Self::NoteJis,
    ];
}
