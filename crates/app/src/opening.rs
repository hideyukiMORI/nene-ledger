//! ファイルを開き、先頭の行を表示の値にする（索引を待たない・BIG-01）。

use std::path::Path;

use nene_ledger_application::cell_row::CellRow;
use nene_ledger_application::cut_record::CutRecord;
use nene_ledger_application::format_summary::FormatSummary;
use nene_ledger_application::notice::Notice;
use nene_ledger_application::reading_doubt::ReadingDoubt;
use nene_ledger_core::binary_sniff::looks_binary;
use nene_ledger_core::desktop_word::DesktopWord;
use nene_ledger_core::detecting::READ_LIMIT;
use nene_ledger_core::detection::Detection;
use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::encoding_guess::EncodingGuess;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::language::Language;
use nene_ledger_core::line_ending_counts::LineEndingCounts;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::text_format::TextFormat;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;
use nene_ledger_scan::block_size::BlockSize;
use nene_ledger_scan::scan_failure::ScanFailure;
use nene_ledger_scan::source::Source;
use nene_ledger_store::reading_profile::ReadingProfile;

use crate::dialect_doubt::DialectDoubt;
use crate::guessed::Guessed;
use crate::open_failure::OpenFailure;
use crate::rows::{Rows, read_first_window};

/// 開いた先頭の行と、窓の題名と、推し量った読み方（の要約）と、見出しのレコードの番号と、判別に確信が無いときの点数。
#[derive(Debug)]
pub(crate) struct Opened {
    rows: Rows,
    title: String,
    summary: FormatSummary,
    header: Option<HeaderRows>,
    binary: bool,
    doubt: Option<DialectDoubt>,
    encoding_doubt: Option<TextEncoding>,
}

impl Opened {
    /// 読み方の要約（状態の行に出す）。
    pub(crate) fn summary(&self) -> FormatSummary {
        self.summary
    }

    /// 先頭から読んだ行（復号したセルの値・テストで比べる）。
    #[cfg(test)]
    pub(crate) fn rows(&self) -> &[CellRow] {
        self.rows.cells()
    }

    /// 先頭から読んだ行を取り出す（画面に持ち主ごと渡す・後には空の並びが残る・GitHub Issue #22）。
    pub(crate) fn take_rows(&mut self) -> Vec<CellRow> {
        self.rows.take_cells()
    }

    /// 先頭から読んだ行のうち、上限で切り詰めたレコード（GitHub Issue #36）。
    pub(crate) fn cuts(&self) -> &[CutRecord] {
        self.rows.cuts()
    }

    /// 文字のファイルでないようか（Issue #57）。
    pub(crate) fn looks_binary(&self) -> bool {
        self.binary
    }

    /// 見出しのレコードの番号。
    pub(crate) fn header(&self) -> Option<HeaderRows> {
        self.header
    }

    /// 方言の判別に確信が無ければ、その上位 2 つの点数（状態の行で知らせる・Issue #3）。
    pub(crate) fn doubt(&self) -> Option<DialectDoubt> {
        self.doubt
    }

    /// 開いたときの注意。バイナリ警告を優先し、文字コードと方言の曖昧さは一緒に知らせる（FR-023）。
    pub(crate) fn notice(&self) -> Option<Notice> {
        if self.binary {
            return Some(Notice::LooksBinary);
        }
        match (self.doubt(), self.encoding_doubt) {
            (Some(doubt), encoding) => Some(Notice::ReadingUnsure(ReadingDoubt::Dialect {
                top: doubt.top(),
                rival: doubt.rival(),
                encoding,
            })),
            (None, Some(encoding)) => Some(Notice::ReadingUnsure(ReadingDoubt::Encoding(encoding))),
            (None, None) => None,
        }
    }

    pub(crate) fn title(&self) -> &str {
        &self.title
    }
}

/// ファイル `path` の窓の題名（`<ファイルの名前> — NeNe Ledger`）。
pub(crate) fn title_of(path: &Path) -> String {
    let name = path
        .file_name()
        .map_or_else(|| path.to_string_lossy(), |name| name.to_string_lossy());
    format!("{name} — NeNe Ledger")
}

/// 新しい表の題名（ADR 0028）。「無題」は言語 `language` の文言の表から引く（ADR 0011）。
pub(crate) fn blank_title(language: Language) -> String {
    let untitled = wording::text(language, Word::Desktop(DesktopWord::Untitled));
    format!("{untitled} — NeNe Ledger")
}

/// 新しい表の読み方。BOM 付きの UTF-8・カンマ・RFC 4180 の引用（ADR 0028 の決定 3）。改行は、内訳が空なので
/// 足した行の書き方の既定の CRLF になる（`Document::changes`）。
pub(crate) fn blank_summary() -> FormatSummary {
    let format = TextFormat::new(TextEncoding::Utf8WithBom, Dialect::rfc4180());
    FormatSummary::new(format, LineEndingCounts::tally(core::iter::empty()))
}

/// 新しい表の原本。BOM だけのメモリのバイト列で、ファイルは作らない。保存の計画は最初のレコードの前（BOM）を写すので、
/// 新しいファイルも BOM 付きで書かれる（ADR 0028 の決定 2・3・特別な経路を作らない）。
pub(crate) fn blank_source() -> Source {
    Source::from_bytes(TextEncoding::Utf8WithBom.bom())
}

/// `path` を開き、文字コードと方言を推し量り、先頭の行を表示の値にする。
#[cfg(test)]
pub(crate) fn open(path: &Path) -> Result<Opened, OpenFailure> {
    let source = Source::open(path)?;
    open_source(path, &source, None)
}

/// 同じ開いた原本に対し、記憶した明示設定または通常判別で読む（CLI は記憶を渡さない）。
pub(crate) fn open_source(
    path: &Path,
    source: &Source,
    remembered: Option<ReadingProfile>,
) -> Result<Opened, OpenFailure> {
    let guessed = guess_format(source)?;
    let format = remembered.map_or(guessed.format(), ReadingProfile::format);
    let header = remembered.map_or(guessed.header(), ReadingProfile::header);
    let endings = if remembered.is_some() {
        detect(source, format.encoding())?.line_endings()
    } else {
        guessed.line_endings()
    };
    let rows = read_first_window(source, format, header)?;
    let malformed = rows.malformed();
    Ok(Opened {
        rows,
        title: title_of(path),
        summary: FormatSummary::new(format, endings),
        header,
        binary: guessed.looks_binary(),
        doubt: if remembered.is_some() {
            None
        } else {
            guessed.doubt()
        },
        encoding_doubt: if remembered.is_some() {
            None
        } else {
            guessed
                .encoding_doubt()
                .or_else(|| malformed.then_some(format.encoding()))
        },
    })
}

/// 先頭を読んで文字コードを推し量り、BOM の後ろから方言を推し量る。
pub(crate) fn guess_format(source: &Source) -> Result<Guessed, OpenFailure> {
    let sample = read_sample(source)?;
    let mut encoding_guess = EncodingGuess::of(&sample);
    if let Some(start) = EncodingGuess::tail_start(&sample, source.len()) {
        let size = BlockSize::new(nene_ledger_core::detecting::SAMPLE_LIMIT)
            .unwrap_or(BlockSize::MEBIBYTE);
        let tail = source.read_block(start, size)?;
        encoding_guess = encoding_guess.with_tail(start, &tail);
    }
    let encoding = encoding_guess.best();
    let content = after_bom(source, &sample, encoding)?;
    let detection = Detection::of_encoded(content, encoding.units());
    let binary = looks_binary(content, encoding.units());
    Ok(Guessed::new(&encoding_guess, &detection, binary))
}

/// 文字コード `encoding` で、原本 `source` の先頭の標本から方言を推し量る。開くときと、判別の候補を選ぶ段（Issue #3）で
/// 同じ標本・同じ判別を使う 1 経路（ARC-001）。
pub(crate) fn detect(source: &Source, encoding: TextEncoding) -> Result<Detection, ScanFailure> {
    let sample = read_sample(source)?;
    let content = after_bom(source, &sample, encoding)?;
    Ok(Detection::of_encoded(content, encoding.units()))
}

/// 判別に読む標本。
fn read_sample(source: &Source) -> Result<Vec<u8>, ScanFailure> {
    let size = BlockSize::new(READ_LIMIT).unwrap_or(BlockSize::MEBIBYTE);
    source.read_block(0, size)
}

/// 標本 `sample` の、文字コード `encoding` の BOM の後ろ。
fn after_bom<'sample>(
    source: &Source,
    sample: &'sample [u8],
    encoding: TextEncoding,
) -> Result<&'sample [u8], ScanFailure> {
    let start = usize::try_from(source.content_start(encoding)?).unwrap_or(0);
    Ok(sample.get(start..).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_of_a_new_table_follows_the_display_language() {
        assert_eq!(blank_title(Language::Japanese), "無題 — NeNe Ledger");
        assert_eq!(blank_title(Language::English), "Untitled — NeNe Ledger");
        assert_eq!(blank_title(Language::Korean), "제목 없음 — NeNe Ledger");
    }
    use nene_ledger_core::quoting::Quoting;
    use std::path::PathBuf;

    /// 読んだ行を、セルごとの文字列で（比べやすいように）。
    fn strings(rows: &[CellRow]) -> Vec<Vec<String>> {
        rows.iter().map(CellRow::to_strings).collect()
    }

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures")
            .join(name)
    }

    /// `name` に `contents` を書いた一時ファイル（`target/tmp`）。
    fn written(name: &str, contents: &[u8]) -> PathBuf {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join(format!("opening-{name}"));
        std::fs::write(&path, contents).unwrap();
        path
    }

    /// 確信の有無を、判別から開いた画面の通知まで落とさず渡す（GitHub Issue #633）。
    #[test]
    fn encoding_uncertainty_reaches_the_opened_notice() {
        for (name, bytes, encoding) in [
            ("sjis", &b"\xB1\xB2\xB3\xB4\n"[..], TextEncoding::ShiftJis),
            (
                "euc",
                &b"\xA4\xA2\xA4\xA4\xA4\xA6\n"[..],
                TextEncoding::EucJp,
            ),
            ("western", &b"caf\xE9\n"[..], TextEncoding::Windows1252),
            ("utf16le", &b"a\x00\n\x00"[..], TextEncoding::Utf16Le),
            ("utf16be", &b"\x00a\x00\n"[..], TextEncoding::Utf16Be),
        ] {
            let path = written(&format!("uncertain-{name}.csv"), bytes);
            let opened = open(&path).unwrap();
            assert_eq!(opened.summary().format().encoding(), encoding, "{name}");
            assert_eq!(
                opened.notice(),
                Some(Notice::ReadingUnsure(ReadingDoubt::Encoding(encoding))),
                "{name}"
            );
            assert_eq!(std::fs::read(&path).unwrap(), bytes, "{name}");
        }
    }

    #[test]
    fn late_encoding_evidence_respects_explicit_reading_and_binary_sample() {
        let mut bytes = b"id,name\n1,".to_vec();
        bytes.resize(READ_LIMIT + 1, b'x');
        bytes.extend_from_slice(b"\x82\xa0\x82\xa2\n2,ok\n");
        let path = written("late-profile.csv", &bytes);
        let source = Source::open(&path).unwrap();
        let format = guess_format(&source).unwrap().format();
        assert_eq!(format.encoding(), TextEncoding::ShiftJis);
        let chosen =
            ReadingProfile::new(TextFormat::new(TextEncoding::Utf8, format.dialect()), None);
        let opened = open_source(&path, &source, Some(chosen)).unwrap();
        assert_eq!(opened.summary().format().encoding(), TextEncoding::Utf8);
        assert_eq!(opened.encoding_doubt, None);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(
            open(&path).unwrap().encoding_doubt,
            Some(TextEncoding::ShiftJis)
        );
        bytes.push(0);
        assert!(
            !guess_format(&Source::from_bytes(&bytes))
                .unwrap()
                .looks_binary()
        );
    }

    #[test]
    fn malformed_after_sample_warns_without_changing_the_guess_or_source() {
        for (name, tail, warn) in [
            ("cp932", &b"\x82\xa0\x82\xa2"[..], true),
            ("euc", &b"\xa4\xa2\xa4\xa4"[..], true),
            ("western", &b"\xe9cole"[..], true),
            ("literal", "�".as_bytes(), false),
            ("valid", "東京".as_bytes(), false),
        ] {
            let mut bytes = b"id,name\n1,".to_vec();
            bytes.resize(READ_LIMIT + 1, b'x');
            bytes.extend_from_slice(tail);
            bytes.extend(core::iter::repeat_n(b'x', READ_LIMIT));
            bytes.extend_from_slice(b"\n2,ok\n");
            let path = written(&format!("late-{name}.csv"), &bytes);
            let opened = open(&path).unwrap();
            assert_eq!(opened.summary().format().encoding(), TextEncoding::Utf8);
            assert_eq!(
                opened.encoding_doubt,
                warn.then_some(TextEncoding::Utf8),
                "{name}"
            );
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
        }
    }

    #[test]
    fn a_display_cut_or_explicit_profile_does_not_add_an_encoding_guess_warning() {
        let mut bytes = b"id,name\n1,".to_vec();
        bytes.resize(8 + 1_048_576 - 1, b'x');
        bytes.extend_from_slice("東\n2,ok\n".as_bytes());
        let path = written("cut-utf8.csv", &bytes);
        let opened = open(&path).unwrap();
        assert_eq!(opened.cuts().len(), 1);
        assert_eq!(opened.encoding_doubt, None);

        let profile = ReadingProfile::new(opened.summary().format(), opened.header());
        let explicit = written("explicit-utf8.csv", b"id,name\n1,\xff\n");
        let source = Source::open(&explicit).unwrap();
        let chosen = open_source(&explicit, &source, Some(profile)).unwrap();
        assert_eq!(chosen.encoding_doubt, None);
    }

    #[test]
    fn confident_encodings_do_not_warn_and_binary_keeps_priority() {
        for (name, bytes) in [
            ("ascii", &b"hello\n"[..]),
            ("utf8", "日本語\n".as_bytes()),
            ("bom", &b"\xEF\xBB\xBFhello\n"[..]),
            ("sjis", &b"\x93\xFA\x96\x7B\x8C\xEA\n"[..]),
            ("euc", &b"\xC6\xFC\xCB\xDC\xB8\xEC\n"[..]),
        ] {
            let path = written(&format!("confident-{name}.csv"), bytes);
            assert_eq!(open(&path).unwrap().notice(), None, "{name}");
        }
        let path = written("uncertain-binary.csv", b"caf\xE9\0\n");
        let opened = open(&path).unwrap();
        assert!(opened.encoding_doubt.is_some());
        assert_eq!(opened.notice(), Some(Notice::LooksBinary));
    }

    #[test]
    fn encoding_and_dialect_uncertainty_are_both_reported() {
        let path = written("both-uncertain.csv", b"a,b;c\n\xB1\xB2,2;3\n");
        let opened = open(&path).unwrap();
        let doubt = opened.doubt().unwrap();
        assert_eq!(
            opened.notice(),
            Some(Notice::ReadingUnsure(ReadingDoubt::Dialect {
                top: doubt.top(),
                rival: doubt.rival(),
                encoding: Some(TextEncoding::ShiftJis),
            }))
        );
    }

    /// 64 KiB の標本の境目に字がまたがる大きなファイルでも、文字コードを取り違えない（GitHub Issue #10）。
    /// 直す前は、日本語の UTF-8 の表で境目をずらした 12 通りのうち 5 通りが Windows-1252 になった。
    #[test]
    fn a_character_across_the_sample_boundary_keeps_the_encoding() {
        let shift_jis_row: &[u8] = b"1,\x93\xFA\x96\x7B\x8C\xEA\n";
        for (name, bom, row, expected) in [
            (
                "utf8",
                &b""[..],
                "1,山田太郎,東京都\n".as_bytes(),
                TextEncoding::Utf8,
            ),
            (
                "utf8-bom",
                &b"\xEF\xBB\xBF"[..],
                "1,山田太郎,東京都\n".as_bytes(),
                TextEncoding::Utf8WithBom,
            ),
            ("sjis", &b""[..], shift_jis_row, TextEncoding::ShiftJis),
        ] {
            for shift in 0..4 {
                let contents = shifted_table(bom, shift, row);
                let path = written(&format!("boundary-{name}-{shift}.csv"), &contents);
                let source = Source::open(&path).unwrap();
                let format = guess_format(&source).unwrap().format();
                assert_eq!(format.encoding(), expected, "{name} shift {shift}");
            }
        }
    }

    /// `bom` と、`shift` バイトだけ長い見出しの後ろに、[`READ_LIMIT`] を超えるまで `row` を並べた表。
    fn shifted_table(bom: &[u8], shift: usize, row: &[u8]) -> Vec<u8> {
        let mut contents = bom.to_vec();
        contents.extend_from_slice(b"id,name");
        contents.extend(core::iter::repeat_n(b'x', shift));
        contents.extend_from_slice(b",city\n");
        while contents.len() <= READ_LIMIT + 64 {
            contents.extend_from_slice(row);
        }
        contents
    }

    #[test]
    fn values_that_look_like_dates_numbers_or_genes_are_kept_as_text() {
        let path = fixture("keep-values.csv");
        let raw = std::fs::read_to_string(&path).unwrap();
        let expected: Vec<Vec<String>> = raw
            .lines()
            .map(|line| line.split(',').map(String::from).collect())
            .collect();
        let opened = open(&path).unwrap();
        assert_eq!(opened.header(), Some(HeaderRows::single(0)));
        assert_eq!(strings(opened.rows()), expected.as_slice());
        assert!(expected.iter().any(|row| row[1] == "MARCH1"));
        assert!(expected.iter().any(|row| row[1] == " 7 "));
    }

    #[test]
    fn duplicate_and_empty_headers_are_kept_as_they_are() {
        let opened = open(&fixture("duplicate-headers.csv")).unwrap();
        assert_eq!(opened.header(), Some(HeaderRows::single(0)));
        assert_eq!(strings(opened.rows())[0], ["id", "名前", "名前", "", "id"]);
    }

    #[test]
    fn the_screenshot_sample_opens_with_its_bom_skipped() {
        let opened = open(&fixture("screenshot.csv")).unwrap();
        assert_eq!(opened.header(), Some(HeaderRows::single(0)));
        let rows = strings(opened.rows());
        assert_eq!(rows.len(), 7);
        assert_eq!(rows[0][0], "社員番号");
        assert_eq!(rows[1][0], "00123");
        // 改行の見せ方（¶）は画面の状態が決める。ここは復号した値のまま。
        assert_eq!(rows[1][3], "東京都千代田区\n丸の内1-1-1");
        assert_eq!(rows[3][1], "Smith, John");
        assert_eq!(rows[3][5], "引用符の中の \"二重\" 引用符");
        assert_eq!(rows[5].len(), 2);
        assert_eq!(rows[6][4], "1.20E+03");
    }

    #[test]
    fn the_pipe_sample_leads_its_candidates_with_the_pipe() {
        let pipe = detect(
            &Source::open(&fixture("shift-jis-pipe.csv")).unwrap(),
            TextEncoding::ShiftJis,
        )
        .unwrap();
        assert_eq!(pipe.candidates()[0].dialect().delimiter().byte(), b'|');
        assert_eq!(pipe.candidates()[0].columns(), 3);
        assert!(pipe.candidates().len() > 1);
    }

    #[test]
    fn the_screenshot_sample_is_opened_without_a_doubt_about_the_escape_alone() {
        // 見本は 7 行で、引用の中の改行・欠けたセルがあり、カンマの 2 つの流儀（`""` と `\"`）の差が 100 に満たない。
        // 2 つは引用の中の引用符の逃がし方だけが違う（表の形は同じ）ので競わず、確信ありで開く（GitHub Issue #24。
        // 直す前は「判別に確信なし」を知らせた）。逃がし方は候補の一覧で選び直せる。
        let path = fixture("screenshot.csv");
        let detection = detect(&Source::open(&path).unwrap(), TextEncoding::Utf8WithBom).unwrap();
        let (best, second) = (detection.candidates()[0], detection.candidates()[1]);
        assert_eq!(best.dialect().delimiter().byte(), b',');
        assert_eq!(best.dialect().quoting(), Quoting::Doubled);
        assert_eq!(best.columns(), 6);
        assert_eq!(second.dialect().quoting(), Quoting::QuotedBackslash);
        assert!(best.score().saturating_sub(second.score()) < 100);
        assert!(detection.confident());
        assert_ne!(
            detection
                .rival()
                .map(nene_ledger_core::dialect_candidate::DialectCandidate::dialect),
            Some(second.dialect())
        );
        assert_eq!(open(&path).unwrap().doubt(), None);
    }

    #[test]
    fn the_title_and_the_guessed_encoding_are_kept() {
        let opened = open(&fixture("screenshot.csv")).unwrap();
        assert_eq!(opened.title(), "screenshot.csv — NeNe Ledger");
        assert_eq!(
            opened.summary().format().encoding(),
            nene_ledger_core::text_encoding::TextEncoding::Utf8WithBom
        );
    }

    #[test]
    fn a_pipe_delimited_shift_jis_file_opens_and_keeps_its_kanji_whole() {
        // 「表」（95 5C）・「ソ」（83 5C）の 2 バイト目はバックスラッシュ。Issue #18 では断っていた（ADR 0019）。
        let opened = open(&fixture("shift-jis-pipe.csv")).unwrap();
        let format = opened.summary().format();
        assert_eq!(
            format.encoding(),
            nene_ledger_core::text_encoding::TextEncoding::ShiftJis
        );
        assert_eq!(format.dialect().delimiter().byte(), b'|');
        let expected: Vec<Vec<String>> = [
            ["コード", "品名", "単価"],
            ["1", "表計算ソフト", "1200"],
            ["2", "能力表", "300"],
            ["3", "ソース", "50"],
        ]
        .iter()
        .map(|row| row.iter().map(|cell| String::from(*cell)).collect())
        .collect();
        assert_eq!(strings(opened.rows()), expected.as_slice());
    }

    #[test]
    fn an_excel_unicode_text_file_opens_as_utf16_tabs() {
        // Excel の「Unicode テキスト」の形（BOM 付きの UTF-16LE・タブ区切り・CRLF）。Issue #18 では断っていた（ADR 0019）。
        let opened = open(&fixture("utf16le-tab.txt")).unwrap();
        let format = opened.summary().format();
        assert_eq!(
            format.encoding(),
            nene_ledger_core::text_encoding::TextEncoding::Utf16LeWithBom
        );
        assert_eq!(format.dialect().delimiter().byte(), b'\t');
        assert_eq!(opened.header(), Some(HeaderRows::single(0)));
        let expected: Vec<Vec<String>> = [
            &["社員番号", "氏名", "所属", "備考"][..],
            &["0012", "山田 太郎", "経理部", "月末\t締め"][..],
            &["0034", "𠮷田 花子", "営業部", ""][..],
            &["0056", "Smith, John", "開発部", "1.20E+03"][..],
        ]
        .iter()
        .map(|row| row.iter().map(|cell| String::from(*cell)).collect())
        .collect();
        assert_eq!(strings(opened.rows()), expected.as_slice());
    }
}
