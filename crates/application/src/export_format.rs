//! 書き出しの形式（文字コード・区切り・改行・引用符の付け方・ADR 0036 の決定 1）。

use alloc::string::String;

use nene_ledger_core::delimiter::Delimiter;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::language::Language;
use nene_ledger_core::line_ending::LineEnding;
use nene_ledger_core::palette_export_word::PaletteExportWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::quote_policy::QuotePolicy;
use nene_ledger_core::quoting::Quoting;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::export_aspect::ExportAspect;
use crate::export_scope::ExportScope;
use crate::export_shape::ExportShape;
use crate::status_line::encoding_name;

/// 選べる文字コード（段で替わる順）。
const ENCODINGS: [TextEncoding; 6] = [
    TextEncoding::Utf8,
    TextEncoding::Utf8WithBom,
    TextEncoding::ShiftJis,
    TextEncoding::JisShift,
    TextEncoding::EucJp,
    TextEncoding::Utf16LeWithBom,
];

/// 選べる区切り（段で替わる順）。
const DELIMITERS: [u8; 4] = *b",\t;|";

/// 選べる行の終わり方。
const LINE_BREAKS: [LineEnding; 2] = [LineEnding::CrLf, LineEnding::Lf];

/// 選べる引用符の付け方。
const POLICIES: [QuotePolicy; 2] = [QuotePolicy::AsNeeded, QuotePolicy::All];

/// 手順の `output` の段と `:export` の命令で区切りを指す語（ADR 0052）。
const DELIMITER_WORDS: [(&str, u8); 4] = [
    ("csv", b','),
    ("tsv", b'\t'),
    ("semicolon", b';'),
    ("pipe", b'|'),
];

/// 文字コードを指す語。
const ENCODING_WORDS: [(&str, TextEncoding); 6] = [
    ("utf-8", TextEncoding::Utf8),
    ("utf-8-bom", TextEncoding::Utf8WithBom),
    ("cp932", TextEncoding::ShiftJis),
    ("shift-jis-x0208", TextEncoding::JisShift),
    ("euc-jp", TextEncoding::EucJp),
    ("utf-16le-bom", TextEncoding::Utf16LeWithBom),
];

/// 行の終わり方を指す語。
const LINE_WORDS: [(&str, LineEnding); 2] = [("crlf", LineEnding::CrLf), ("lf", LineEnding::Lf)];

/// 引用符の付け方を指す語。
const QUOTE_WORDS: [(&str, QuotePolicy); 2] = [
    ("as-needed", QuotePolicy::AsNeeded),
    ("quote-all", QuotePolicy::All),
];

/// 書き出す行の範囲を指す語。
const ROW_WORDS: [(&str, ExportScope); 3] = [
    ("all-rows", ExportScope::All),
    ("visible", ExportScope::Visible),
    ("selection", ExportScope::Selection),
];

/// 引用符（書き出しはいつも `"` を二重にして逃がす）。
const QUOTE: u8 = b'"';

/// 書き出しの形式。どの面も、選べる集合の中の値だけを持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportFormat {
    encoding: TextEncoding,
    delimiter: u8,
    line_break: LineEnding,
    policy: QuotePolicy,
    /// 表示条件があるときの全件数と表示件数（見出しを除く）。
    counts: Option<(u64, u64)>,
    scope: ExportScope,
    preserve: bool,
    selection: Option<(u64, usize, bool)>,
}

impl ExportFormat {
    /// 今の読み方 `format` と、今のファイルでいちばん多い行の終わり方 `line_break` から始める。選べる集合に無い値は、
    /// UTF-8・カンマ・CRLF にする。引用符は「必要なときだけ」。
    #[must_use]
    pub fn starting(format: TextFormat, line_break: Option<LineEnding>) -> Self {
        let kept = |wanted: TextEncoding| ENCODINGS.contains(&wanted).then_some(wanted);
        let delimiter = format.dialect().delimiter().byte();
        Self {
            encoding: kept(format.encoding()).unwrap_or(TextEncoding::Utf8),
            delimiter: if DELIMITERS.contains(&delimiter) {
                delimiter
            } else {
                b','
            },
            line_break: match line_break {
                Some(LineEnding::Lf) => LineEnding::Lf,
                Some(LineEnding::CrLf | LineEnding::Cr | LineEnding::EndOfInput) | None => {
                    LineEnding::CrLf
                }
            },
            policy: QuotePolicy::AsNeeded,
            counts: None,
            scope: ExportScope::All,
            preserve: false,
            selection: None,
        }
    }

    /// 元の形式を保つ別ファイル出力。通常保存と同じ読み方で、形式選択の段は通らない。
    #[must_use]
    pub fn visible_copy(format: TextFormat, counts: (u64, u64)) -> Option<Self> {
        if counts.1 == 0 || counts.1 > counts.0 || counts.1 > crate::document::MAX_COPY_ROWS {
            return None;
        }
        Some(Self {
            encoding: format.encoding(),
            delimiter: format.dialect().delimiter().byte(),
            scope: ExportScope::Visible,
            preserve: true,
            counts: Some(counts),
            ..Self::starting(format, None)
        })
    }

    /// 再符号化せず通常保存の計画を使うか。
    #[must_use]
    pub const fn preserves_source(self) -> bool {
        self.preserve
    }

    /// 表示順を選べるときは保存順・表示順の本文の件数を持つ。初期値は全件。
    #[must_use]
    pub fn with_counts(mut self, counts: Option<(u64, u64)>) -> Self {
        self.counts = counts;
        self.preserve = false;
        self.scope = ExportScope::All;
        self
    }

    /// 単一の選択範囲を候補にする。件数は実際に出る行数で、列全体なら見出しも数える。
    #[must_use]
    pub fn with_selection(mut self, view: Option<&crate::export_view::ExportView>) -> Self {
        self.selection =
            view.and_then(|v| Some((v.lines(), v.selected_width()?, v.lines() > v.records())));
        self.preserve = false;
        self.scope = ExportScope::All;
        self
    }

    /// 選んだ範囲の種類。
    #[must_use]
    pub const fn scope(self) -> ExportScope {
        self.scope
    }

    fn next_scope(self, forward: bool) -> ExportScope {
        use ExportScope::{All, Selection, Visible};
        let choices: &[ExportScope] = match (self.counts.is_some(), self.selection.is_some()) {
            (false, false) => &[All],
            (true, false) => &[All, Visible],
            (false, true) => &[All, Selection],
            (true, true) => &[All, Visible, Selection],
        };
        neighbour(choices, self.scope, forward)
    }

    /// 全件の代わりに表示順だけを書き出すか。
    #[must_use]
    pub const fn visible_only(self) -> bool {
        matches!(self.scope, ExportScope::Visible)
    }

    pub(crate) fn rows_label(self, language: Language) -> Option<String> {
        let name = self.value_name(language, ExportAspect::Rows);
        if self.scope == ExportScope::Selection {
            let (rows, width, _) = self.selection?;
            return Some(alloc::format!(
                "{} × {width}  ·  {name}",
                crate::status_line::group_digits(rows)
            ));
        }
        let Some((all, shown)) = self.counts else {
            return self.selection.map(|_| String::from(name));
        };
        let count = crate::status_line::group_digits(if self.visible_only() { shown } else { all });
        Some(alloc::format!(
            "{count} / {}  ·  {}",
            crate::status_line::group_digits(all),
            self.value_name(language, ExportAspect::Rows)
        ))
    }

    pub(crate) const fn offers_rows(self) -> bool {
        self.counts.is_some() || self.selection.is_some()
    }

    /// 面 `aspect` の値を、選べる集合の次（`forward` でなければ前）に替えた形式。端からは反対の端へ回る。
    #[must_use]
    pub fn turned(self, aspect: ExportAspect, forward: bool) -> Self {
        if self.preserve {
            return self;
        }
        match aspect {
            ExportAspect::Rows => Self {
                scope: self.next_scope(forward),
                ..self
            },
            ExportAspect::Encoding => Self {
                encoding: neighbour(&ENCODINGS, self.encoding, forward),
                ..self
            },
            ExportAspect::Delimiter => Self {
                delimiter: neighbour(&DELIMITERS, self.delimiter, forward),
                ..self
            },
            ExportAspect::LineBreak => Self {
                line_break: neighbour(&LINE_BREAKS, self.line_break, forward),
                ..self
            },
            ExportAspect::Quotes => Self {
                policy: neighbour(&POLICIES, self.policy, forward),
                ..self
            },
        }
    }

    /// 文字コード。
    #[must_use]
    pub const fn encoding(&self) -> TextEncoding {
        self.encoding
    }

    /// 書き出しの形（方言・引用符の付け方・行の終わり方）。
    #[must_use]
    pub fn shape(&self) -> ExportShape {
        let dialect = Delimiter::new(self.delimiter)
            .and_then(|delimiter| Dialect::new(delimiter, Quoting::Doubled, QUOTE))
            .unwrap_or_else(|_failure| Dialect::rfc4180());
        ExportShape::new(dialect, self.policy, self.line_break)
    }

    /// 書き出す先のファイルの拡張子（タブ区切りなら `tsv`、ほかは `csv`）。
    #[must_use]
    pub const fn extension(&self) -> &'static str {
        if self.delimiter == b'\t' {
            "tsv"
        } else {
            "csv"
        }
    }

    /// 言語 `language` での、面 `aspect` の今の値の名前。文字コードと改行の名前は訳さない。
    #[must_use]
    pub fn value_name(&self, language: Language, aspect: ExportAspect) -> &'static str {
        let word = match aspect {
            ExportAspect::Encoding => return encoding_name(self.encoding),
            ExportAspect::Delimiter => match self.delimiter {
                b'\t' => PaletteExportWord::Tab,
                b';' => PaletteExportWord::Semicolon,
                b'|' => PaletteExportWord::Pipe,
                _other => PaletteExportWord::Comma,
            },
            ExportAspect::LineBreak => {
                return match self.line_break {
                    LineEnding::Lf => "LF",
                    LineEnding::CrLf | LineEnding::Cr | LineEnding::EndOfInput => "CRLF",
                };
            }
            ExportAspect::Rows => match self.scope {
                ExportScope::All => PaletteExportWord::AllRows,
                ExportScope::Visible => PaletteExportWord::VisibleRows,
                ExportScope::Selection if self.selection.is_some_and(|(_, _, fixed)| fixed) => {
                    PaletteExportWord::SelectedColumns
                }
                ExportScope::Selection => PaletteExportWord::Selection,
            },
            ExportAspect::Quotes => match self.policy {
                QuotePolicy::AsNeeded => PaletteExportWord::AsNeeded,
                QuotePolicy::All => PaletteExportWord::AllCells,
            },
        };
        wording::text(language, Word::Palette(PaletteWord::Export(word)))
    }

    /// 語 `words`（`csv utf-8 crlf as-needed visible` の形・面ごとに 1 語まで・順は問わない）で面を選んだ形式（ADR 0052）。
    /// 書かない面は今の値のまま。知らない語・同じ面の 2 語・選べない行の範囲（絞り込みが無いのに `visible` など）なら `None`。
    #[must_use]
    pub fn with_words(self, words: &str) -> Option<Self> {
        let chosen = self.chosen(words)?;
        let ready = match chosen.scope {
            ExportScope::All => true,
            ExportScope::Visible => chosen.counts.is_some(),
            ExportScope::Selection => chosen.selection.is_some(),
        };
        ready.then_some(chosen)
    }

    /// 語 `words` が形式の語として読めるか（行の範囲を選べるかは、当てる表で [`Self::with_words`] が確かめる）。
    #[must_use]
    pub fn known_words(words: &str) -> bool {
        Self::starting(
            TextFormat::new(TextEncoding::Utf8, Dialect::rfc4180()),
            None,
        )
        .chosen(words)
        .is_some()
    }

    /// 全部の面を語で並べた文（区切り・文字コード・行の終わり方・引用符・行の範囲）。[`Self::with_words`] で読み戻せる。
    #[must_use]
    pub fn words(&self) -> String {
        let parts = [
            word_of(&DELIMITER_WORDS, self.delimiter),
            word_of(&ENCODING_WORDS, self.encoding),
            word_of(&LINE_WORDS, self.line_break),
            word_of(&QUOTE_WORDS, self.policy),
            word_of(&ROW_WORDS, self.scope),
        ];
        parts
            .into_iter()
            .flatten()
            .collect::<alloc::vec::Vec<_>>()
            .join(" ")
    }

    /// 語で面を選ぶ（行の範囲を選べるかは見ない）。
    fn chosen(self, words: &str) -> Option<Self> {
        let mut format = Self {
            preserve: false,
            ..self
        };
        let mut seen = alloc::vec::Vec::new();
        for word in words.split_ascii_whitespace() {
            let aspect = format.choose(word)?;
            if seen.contains(&aspect) {
                return None;
            }
            seen.push(aspect);
        }
        (!seen.is_empty()).then_some(format)
    }

    /// 1 語 `word` が指す面の値を入れ、その面を返す。知らない語なら `None`。
    fn choose(&mut self, word: &str) -> Option<ExportAspect> {
        if let Some(delimiter) = named(&DELIMITER_WORDS, word) {
            self.delimiter = delimiter;
            return Some(ExportAspect::Delimiter);
        }
        if let Some(encoding) = named(&ENCODING_WORDS, word) {
            self.encoding = encoding;
            return Some(ExportAspect::Encoding);
        }
        if let Some(line_break) = named(&LINE_WORDS, word) {
            self.line_break = line_break;
            return Some(ExportAspect::LineBreak);
        }
        if let Some(policy) = named(&QUOTE_WORDS, word) {
            self.policy = policy;
            return Some(ExportAspect::Quotes);
        }
        self.scope = named(&ROW_WORDS, word)?;
        Some(ExportAspect::Rows)
    }

    /// 言語 `language` で、形式の全部の面を並べた文言。
    #[must_use]
    pub fn describe_in(&self, language: Language) -> String {
        if self.preserve
            && let Some(rows) = self.rows_label(language)
        {
            return alloc::format!("{rows} · {}", encoding_name(self.encoding));
        }
        let description = wording::fill(
            language,
            Word::Palette(PaletteWord::Export(PaletteExportWord::Describe)),
            &[
                self.value_name(language, ExportAspect::Encoding),
                self.value_name(language, ExportAspect::Delimiter),
                self.value_name(language, ExportAspect::LineBreak),
                self.value_name(language, ExportAspect::Quotes),
            ],
        );
        if let Some(rows) = self.rows_label(language) {
            return alloc::format!("{rows} · {description}");
        }
        description
    }
}

/// 語の表 `table` で `word` が指す値。
fn named<T: Copy>(table: &[(&str, T)], word: &str) -> Option<T> {
    table
        .iter()
        .find(|(name, _)| *name == word)
        .map(|&(_, value)| value)
}

/// 語の表 `table` で値 `value` を指す語。
fn word_of<T: Copy + PartialEq>(table: &[(&'static str, T)], value: T) -> Option<&'static str> {
    table
        .iter()
        .find(|(_, one)| *one == value)
        .map(|&(name, _)| name)
}

/// 集合 `set` の中の `current` の次（`forward` でなければ前）の値。端からは反対の端へ回る。集合に無ければ最初の値。
fn neighbour<T: Copy + PartialEq>(set: &[T], current: T, forward: bool) -> T {
    let count = set.len().max(1);
    let at = set.iter().position(|&value| value == current).unwrap_or(0);
    let next = if forward {
        at.saturating_add(1) % count
    } else {
        at.saturating_add(count).saturating_sub(1) % count
    };
    set.get(next).copied().unwrap_or(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format_of(encoding: TextEncoding, delimiter: u8) -> TextFormat {
        let dialect =
            Dialect::new(Delimiter::new(delimiter).unwrap(), Quoting::Doubled, b'"').unwrap();
        TextFormat::new(encoding, dialect)
    }

    #[test]
    fn it_starts_from_the_current_format_and_falls_back_to_the_common_one() {
        let kept = ExportFormat::starting(
            format_of(TextEncoding::ShiftJis, b'\t'),
            Some(LineEnding::Lf),
        );
        assert_eq!(
            kept.describe_in(Language::Japanese),
            "Shift_JIS（CP932） · タブ · LF · 引用符 必要なときだけ"
        );
        assert_eq!(kept.extension(), "tsv");
        let other = ExportFormat::starting(format_of(TextEncoding::Windows1252, b'#'), None);
        assert_eq!(
            other.describe_in(Language::Japanese),
            "UTF-8 · カンマ · CRLF · 引用符 必要なときだけ"
        );
        assert_eq!(other.extension(), "csv");
        assert_eq!(other.shape().line_break(), "\r\n");
    }

    #[test]
    fn each_aspect_turns_through_its_own_values_and_wraps() {
        let start = ExportFormat::starting(format_of(TextEncoding::Utf8, b','), None);
        let mut turned = start;
        let mut seen = alloc::vec::Vec::new();
        for _ in 0..ENCODINGS.len() {
            turned = turned.turned(ExportAspect::Encoding, true);
            seen.push(turned.encoding());
        }
        assert_eq!(seen.last(), Some(&TextEncoding::Utf8));
        assert_eq!(seen.len(), 6);
        assert!(seen.contains(&TextEncoding::JisShift));
        assert_eq!(
            start.turned(ExportAspect::Encoding, false).encoding(),
            TextEncoding::Utf16LeWithBom
        );
        let all = start
            .turned(ExportAspect::Delimiter, false)
            .turned(ExportAspect::LineBreak, true)
            .turned(ExportAspect::Quotes, true);
        assert_eq!(
            all.describe_in(Language::Japanese),
            "UTF-8 · 縦棒 · LF · 引用符 すべてのセル"
        );
        assert_eq!(all.shape().policy(), QuotePolicy::All);
        assert_eq!(all.shape().dialect().delimiter().byte(), b'|');
    }

    /// 形式の文言は表示言語で替わる。文字コードと改行の名前は訳さない（ADR 0011・GitHub Issue #795）。
    #[test]
    fn the_description_follows_the_display_language() {
        let all = ExportFormat::starting(format_of(TextEncoding::Utf8, b','), Some(LineEnding::Lf))
            .turned(ExportAspect::Delimiter, false)
            .turned(ExportAspect::Quotes, true);
        assert_eq!(
            all.describe_in(Language::English),
            "UTF-8 · Pipe · LF · Quotes: Every cell"
        );
        assert_eq!(
            all.describe_in(Language::SimplifiedChinese),
            "UTF-8 · 竖线 · LF · 引号 所有单元格"
        );
    }
}
