//! 窓の下の状態の行の文言。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::formula_blank::FormulaBlank;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::language::Language;
use nene_ledger_core::language_choice::LanguageChoice;
use nene_ledger_core::line_ending_counts::LineEndingCounts;
use nene_ledger_core::notice_columns_word::NoticeColumnsWord;
use nene_ledger_core::notice_copy_word::NoticeCopyWord;
use nene_ledger_core::notice_edit_word::NoticeEditWord;
use nene_ledger_core::notice_export_word::NoticeExportWord;
use nene_ledger_core::notice_find_word::NoticeFindWord;
use nene_ledger_core::notice_outside_word::NoticeOutsideWord;
use nene_ledger_core::notice_paste_word::NoticePasteWord;
use nene_ledger_core::notice_reading_word::NoticeReadingWord;
use nene_ledger_core::notice_replace_word::NoticeReplaceWord;
use nene_ledger_core::notice_rows_word::NoticeRowsWord;
use nene_ledger_core::notice_save_problem_word::NoticeSaveProblemWord;
use nene_ledger_core::notice_save_word::NoticeSaveWord;
use nene_ledger_core::notice_sheet_word::NoticeSheetWord;
use nene_ledger_core::notice_totals_word::NoticeTotalsWord;
use nene_ledger_core::notice_view_word::NoticeViewWord;
use nene_ledger_core::notice_word::NoticeWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::quoting::Quoting;
use nene_ledger_core::status_word::StatusWord;
use nene_ledger_core::text_encoding::TextEncoding;
use nene_ledger_core::unclosed_quote::UnclosedQuote;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::columns_notice::ColumnsNotice;
use crate::document::MAX_COPY_ROWS;
use crate::export_notice::ExportNotice;
use crate::find_notice::FindNotice;
use crate::format_summary::FormatSummary;
use crate::formula_tally::FormulaTally;
use crate::job_state::JobState;
use crate::notice::Notice;
use crate::outside_change::OutsideChange;
use crate::outside_notice::OutsideNotice;
use crate::paste_notice::PasteNotice;
use crate::read_only_notice::ReadOnlyNotice;
use crate::reading_doubt::ReadingDoubt;
use crate::replace_notice::ReplaceNotice;
use crate::rows_notice::RowsNotice;
use crate::save_problem::SaveProblem;
use crate::selection_stats::SelectionStats;
use crate::selection_totals::SelectionTotals;
use crate::sheet_notice::SheetNotice;
use crate::unrepresentable_notice::UnrepresentableNotice;
use nene_ledger_core::decimal::Decimal;

/// 知らせの語 `word` を、言語 `language` の型紙に引数 `arguments` を埋めて文にする。
fn say(language: Language, word: NoticeWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Notice(word), arguments)
}

/// 数を 1 つ含む知らせ（`count` は桁区切りをしないでそのまま見せる）。
fn counted(language: Language, word: NoticeWord, count: impl core::fmt::Display) -> String {
    say(language, word, &[&format!("{count}")])
}

/// 検索の知らせ。
fn find_status(language: Language, found: FindNotice) -> String {
    let word = match found {
        FindNotice::HeaderProblem(record) => {
            let word = NoticeWord::Find(NoticeFindWord::HeaderProblemAt);
            return counted(language, word, record.saturating_add(1));
        }
        FindNotice::Wrapped => NoticeFindWord::Wrapped,
        FindNotice::NotFound => NoticeFindWord::NotFound,
        FindNotice::Stopped => NoticeFindWord::Stopped,
        FindNotice::Failed => NoticeFindWord::Failed,
        FindNotice::NothingToRepeat => NoticeFindWord::NothingToRepeat,
        FindNotice::BrokenPattern => NoticeFindWord::BrokenPattern,
        FindNotice::EditedStructure => NoticeFindWord::EditedStructure,
        FindNotice::NoRagged => NoticeFindWord::NoRagged,
        FindNotice::NoShape => NoticeFindWord::NoShape,
        FindNotice::NoUnclosedQuote => NoticeFindWord::NoUnclosedQuote,
    };
    say(language, NoticeWord::Find(word), &[])
}

/// 置換の知らせ。
fn replace_status(language: Language, replaced: ReplaceNotice) -> String {
    let word = match replaced {
        ReplaceNotice::Replaced { cells, skipped } => {
            let cells = group_digits(u64::try_from(cells).unwrap_or(u64::MAX));
            let note = skipped_note(language, skipped);
            let word = NoticeWord::Replace(NoticeReplaceWord::Replaced);
            return say(language, word, &[&cells, &note]);
        }
        ReplaceNotice::NothingToReplace { skipped } => {
            let note = skipped_note(language, skipped);
            let word = NoticeWord::Replace(NoticeReplaceWord::NothingToReplace);
            return say(language, word, &[&note]);
        }
        ReplaceNotice::TooMany => NoticeReplaceWord::TooMany,
        ReplaceNotice::Changed => NoticeReplaceWord::Changed,
        ReplaceNotice::Stopped => NoticeReplaceWord::Stopped,
        ReplaceNotice::Failed => NoticeReplaceWord::Failed,
    };
    say(language, NoticeWord::Replace(word), &[])
}

/// 全部の置換が 1 MiB で切り詰めたレコードを飛ばしたなら、その数（無ければ空）。文の途中に挟む添え書き。
pub(crate) fn skipped_note(language: Language, skipped: u64) -> String {
    if skipped == 0 {
        return String::new();
    }
    say(
        language,
        NoticeWord::Replace(NoticeReplaceWord::SkippedNote),
        &[&group_digits(skipped)],
    )
}

/// 表への貼り付けの知らせ。
fn paste_status(language: Language, pasted: PasteNotice) -> String {
    let paste = |word, arguments: &[&str]| say(language, NoticeWord::Paste(word), arguments);
    match pasted {
        PasteNotice::Pasted {
            rows,
            columns,
            added_rows,
            added_columns,
            moved,
        } => {
            let word = if moved {
                NoticePasteWord::Moved
            } else {
                NoticePasteWord::Pasted
            };
            let shape = paste(word, &[&group_digits(rows), &format!("{columns}")]);
            pasted_status(language, &shape, added_rows, added_columns)
        }
        PasteNotice::Cut { rows, columns } => paste(
            NoticePasteWord::Cut,
            &[&group_digits(rows), &format!("{columns}")],
        ),
        PasteNotice::Unread => paste(NoticePasteWord::Unread, &[]),
        PasteNotice::CutManyRanges => paste(NoticePasteWord::CutManyRanges, &[]),
        PasteNotice::TooLarge => paste(NoticePasteWord::TooLarge, &[]),
        PasteNotice::AwaitIndex => paste(NoticePasteWord::AwaitIndex, &[]),
    }
}

/// 貼った（切り取りなら動かした）知らせ `shape` に、表の端を越えて足した行と列があれば添える。
fn pasted_status(language: Language, shape: &str, added_rows: u64, added_columns: usize) -> String {
    let paste = |word, arguments: &[&str]| say(language, NoticeWord::Paste(word), arguments);
    match (added_rows, added_columns) {
        (0, 0) => String::from(shape),
        (0, added) => paste(NoticePasteWord::AddedColumns, &[shape, &format!("{added}")]),
        (added, 0) => paste(NoticePasteWord::AddedRows, &[shape, &group_digits(added)]),
        (rows_added, columns_added) => paste(
            NoticePasteWord::AddedBoth,
            &[
                shape,
                &group_digits(rows_added),
                &format!("{columns_added}"),
            ],
        ),
    }
}

/// 状態の行の語 `word` を、言語 `language` の型紙に引数 `arguments` を埋めて文にする。
fn status(language: Language, word: StatusWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Status(word), arguments)
}

/// 索引の状態を、窓の下の行の文言にする。`header` は行の並びの中の見出しの位置（無ければ `None`）。作り終えたら、
/// データの行の数を見出しと前書きの行と分けて言う（pandas の `len` や件数と突き合わせて 1 行ずれて見えない・GitHub Issue #383）。
#[must_use]
pub fn index_status(language: Language, state: JobState, header: Option<HeaderRows>) -> String {
    reading_index_status(language, state, header, UnclosedQuote::ToEnd)
}

/// [`index_status`] を、閉じていない引用符の読み方 `unclosed` で。規則の正本（終わりまでが 1 つのセル）で読んでいれば、閉じない
/// 引用符は最後の行にあるのでそう言い、利用者が選んで文字として読んでいれば、そう読んだと言う（ADR 0018 の決定 2・3・
/// GitHub Issue #511）。文言は、1024 幅の窓の状態の行に行の数と並べて収まる長さにする。
#[must_use]
pub fn reading_index_status(
    language: Language,
    state: JobState,
    header: Option<HeaderRows>,
    unclosed: UnclosedQuote,
) -> String {
    match state {
        JobState::Waiting => status(language, StatusWord::IndexWaiting, &[]),
        JobState::Running(progress) => {
            let percent = format!("{}", progress.percent());
            match progress.long_quoted_cell() {
                Some(quote) => status(
                    language,
                    StatusWord::IndexRunningQuote,
                    &[&percent, &group_digits(quote)],
                ),
                None => status(language, StatusWord::IndexRunning, &[&percent]),
            }
        }
        JobState::CancelRequested(progress) => status(
            language,
            StatusWord::IndexStopping,
            &[&format!("{}", progress.percent())],
        ),
        JobState::Finished(summary) => match summary.unclosed_quote() {
            Some(quote) => format!(
                "{} · {}",
                records_status(language, summary.records(), header),
                unclosed_status(language, quote, summary.unclosed_record(), unclosed)
            ),
            None => records_status(language, summary.records(), header),
        },
        JobState::Failed => status(language, StatusWord::IndexFailed, &[]),
        JobState::Cancelled => status(language, StatusWord::IndexCancelled, &[]),
    }
}

/// 閉じなかった引用符（バイトの位置 `quote`・行 `record` は 0 始まりで分からなければ `None`）の知らせ。行が分かれば行で
/// 言う（そこへ飛べる・ADR 0018 の決定 2・GitHub Issue #519）。
fn unclosed_status(
    language: Language,
    quote: u64,
    record: Option<u64>,
    unclosed: UnclosedQuote,
) -> String {
    let byte = group_digits(quote);
    match (
        record.map(|record| group_digits(record.saturating_add(1))),
        unclosed,
    ) {
        (Some(row), UnclosedQuote::ToEnd) => {
            status(language, StatusWord::UnclosedRow, &[&row, &byte])
        }
        (Some(row), UnclosedQuote::Literal) => {
            status(language, StatusWord::UnclosedRowLiteral, &[&row])
        }
        (None, UnclosedQuote::ToEnd) => status(language, StatusWord::UnclosedByte, &[&byte]),
        (None, UnclosedQuote::Literal) => {
            status(language, StatusWord::UnclosedByteLiteral, &[&byte])
        }
    }
}

/// 行の数の文言。見出しがあれば、データの行と見出し（と前書き）の行を分ける。
fn records_status(language: Language, records: u64, header: Option<HeaderRows>) -> String {
    let Some(header) = header else {
        return status(language, StatusWord::Records, &[&group_digits(records)]);
    };
    let body_rows = group_digits(records.saturating_sub(header.end()));
    let heading = format!("{}", header.count());
    if header.first() == 0 {
        status(language, StatusWord::DataRecords, &[&body_rows, &heading])
    } else {
        status(
            language,
            StatusWord::DataRecordsPreamble,
            &[&body_rows, &heading, &group_digits(header.first())],
        )
    }
}

/// 列の数の文言。見出しと違う列の数の行があって表の列が見出しより多ければ、見出しの列の数と最大を分ける
/// （空の列が足されて見えるのを、表の列の数と取り違えない・GitHub Issue #383）。
#[must_use]
pub fn width_status(language: Language, columns: usize, expected: Option<usize>) -> String {
    let all = format!("{columns}");
    match expected {
        Some(heading) if heading < columns => status(
            language,
            StatusWord::ColumnsMax,
            &[&format!("{heading}"), &all],
        ),
        Some(_) | None => status(language, StatusWord::Columns, &[&all]),
    }
}

/// 読み方の文言（文字コード · 区切り · 引用の扱い · 改行）。引用の扱いは既定（RFC 4180）でないときだけ（Issue #68）。
#[must_use]
pub fn format_status(language: Language, summary: FormatSummary) -> String {
    let format = summary.format();
    let dialect = format.dialect();
    let quoting = quoting_status(language, dialect.quoting(), dialect.quote())
        .map(|name| format!(" · {name}"))
        .unwrap_or_default();
    // 閉じない引用符を文字として読んでいる（利用者が選んだ・既定でない読み方は見えるように・ADR 0018 の決定 3）。
    let unclosed = match dialect.unclosed_quote() {
        UnclosedQuote::ToEnd => String::new(),
        UnclosedQuote::Literal => format!(
            " · {}",
            status(language, StatusWord::UnclosedIsLiteral, &[])
        ),
    };
    format!(
        "{} · {}{}{} · {}",
        encoding_name(format.encoding()),
        delimiter_name(language, dialect.delimiter().byte()),
        quoting,
        unclosed,
        line_ending_name(language, summary.line_endings())
    )
}

/// 状態の行の、引用の扱いの短い名前。既定（`"` を `""` で書く・RFC 4180）なら `None`。
fn quoting_status(language: Language, quoting: Quoting, quote: u8) -> Option<String> {
    ((quoting, quote) != (Quoting::Doubled, b'"'))
        .then(|| quoting_short_name(language, quoting, quote))
}

/// 引用の扱いの短い名前（状態の行と、判別の候補の一覧で使う）。
pub(crate) fn quoting_short_name(language: Language, quoting: Quoting, quote: u8) -> String {
    let mark = String::from(char::from(quote));
    match (quoting, quote) {
        (Quoting::Doubled, b'"') => status(language, StatusWord::QuoteRfc, &[]),
        (Quoting::Doubled, _) => status(language, StatusWord::QuoteWith, &[&mark]),
        (Quoting::QuotedBackslash, _) => {
            status(language, StatusWord::QuoteBackslashInside, &[&mark])
        }
        (Quoting::Backslash, _) => status(language, StatusWord::BackslashEscape, &[]),
        (Quoting::Plain, _) => status(language, StatusWord::NoQuote, &[]),
    }
}

/// カーソルの位置の文言。`record` はファイルの中のレコードの番号、`column` は列の番号（どちらも 0 始まり・1 始まりで見せる）。
#[must_use]
pub fn cursor_status(language: Language, record: u64, column: usize) -> String {
    status(
        language,
        StatusWord::Cursor,
        &[
            &group_digits(record.saturating_add(1)),
            &format!("{}", column.saturating_add(1)),
        ],
    )
}

/// 読み取り専用の知らせの語（EDIT-13・GitHub Issue #238）。
const fn read_only_word(read_only: ReadOnlyNotice) -> NoticeWord {
    NoticeWord::Edit(match read_only {
        ReadOnlyNotice::On => NoticeEditWord::ReadOnlyOn,
        ReadOnlyNotice::Off => NoticeEditWord::ReadOnlyOff,
        ReadOnlyNotice::Refused => NoticeEditWord::ReadOnlyRefused,
        ReadOnlyNotice::OpenedLocked => NoticeEditWord::OpenedLocked,
        ReadOnlyNotice::OpenedDenied => NoticeEditWord::OpenedDenied,
    })
}

/// 知らせの文言（表示言語 `language` で）。
#[must_use]
pub fn notice_status(language: Language, notice: Notice) -> String {
    let word = match notice {
        Notice::Copied { rows, columns, cut } => {
            return copied_status(language, rows, columns, cut);
        }
        Notice::TooLargeToCopy => NoticeWord::Copy(NoticeCopyWord::TooLarge),
        Notice::LooksBinary => NoticeWord::Copy(NoticeCopyWord::LooksBinary),
        Notice::RangesNotAligned => NoticeWord::Copy(NoticeCopyWord::RangesNotAligned),
        Notice::CopyAwaitsIndex => NoticeWord::Copy(NoticeCopyWord::AwaitsIndex),
        Notice::CopyFailed => NoticeWord::Copy(NoticeCopyWord::Failed),
        Notice::NothingToCopy => NoticeWord::Copy(NoticeCopyWord::Nothing),
        Notice::Zoom(level) => return zoom_status(language, level.percent()),
        Notice::FocusMotion(true) => NoticeWord::View(NoticeViewWord::FocusMotionOn),
        Notice::FocusMotion(false) => NoticeWord::View(NoticeViewWord::FocusMotionOff),
        Notice::ReadingMemory(memory) => reading_memory_word(memory),
        Notice::SettingsUnsaved => NoticeWord::SettingsUnsaved,
        Notice::Theme { name, position } => return theme_status(language, name, position),
        Notice::Language { shown, choice } => return language_status(shown, choice),
        Notice::Frozen { columns } => return frozen_status(language, columns),
        saved @ Notice::Saved { .. } => return saved_status(language, saved),
        Notice::Undone(cells) => return undone_status(language, NoticeEditWord::Undone, cells),
        Notice::Redone(cells) => return undone_status(language, NoticeEditWord::Redone, cells),
        Notice::NothingToUndo => NoticeWord::Edit(NoticeEditWord::NothingToUndo),
        Notice::NothingToRedo => NoticeWord::Edit(NoticeEditWord::NothingToRedo),
        Notice::NothingToSave => NoticeWord::Save(NoticeSaveWord::NothingToSave),
        Notice::StillSaving => NoticeWord::Save(NoticeSaveWord::StillSaving),
        Notice::SaveFailed(problem) => return save_problem_status(language, problem),
        Notice::NewWindowFailed => NoticeWord::View(NoticeViewWord::NewWindowFailed),
        Notice::DropInPane => NoticeWord::View(NoticeViewWord::DropInPane),
        Notice::NoFileChooser => NoticeWord::View(NoticeViewWord::NoFileChooser),
        Notice::ReadOnly(read_only) => read_only_word(read_only),
        Notice::Paste(paste) => return paste_status(language, paste),
        Notice::Find(find) => return find_status(language, find),
        Notice::Replace(replace) => return replace_status(language, replace),
        Notice::ReopenFailed => NoticeWord::Save(NoticeSaveWord::ReopenFailed),
        Notice::ReadingNeedsFile => NoticeWord::Reading(NoticeReadingWord::NeedsFile),
        Notice::ReadingNeedsSave => NoticeWord::Reading(NoticeReadingWord::NeedsSave),
        Notice::Record(notice) => return crate::record_text::record_message_in(language, notice),
        Notice::EditCut => NoticeWord::Edit(NoticeEditWord::CutRecord),
        Notice::Rows(rows) => return rows_status(language, rows),
        Notice::Columns(columns) => return columns_status(language, columns),
        Notice::EditMissingCell => NoticeWord::Edit(NoticeEditWord::MissingCell),
        Notice::NoHeaderToRename => NoticeWord::Edit(NoticeEditWord::NoHeaderToRename),
        Notice::ReadingUnsure(doubt) => return reading_unsure_status(language, doubt),
        Notice::Unrepresentable(found) => return unrepresentable_status(language, found),
        Notice::Export(export) => return export_status(language, export),
        Notice::Outside(outside) => return outside_status(language, outside),
        Notice::Trim(trimmed) => return trim_status(language, trimmed),
    };
    say(language, word, &[])
}

/// 文字の大きさを変えた知らせ（`percent` は百分率）。
fn zoom_status(language: Language, percent: u32) -> String {
    counted(language, NoticeWord::View(NoticeViewWord::Zoom), percent)
}

/// 左の列を固定した（0 列なら外した）知らせ。
fn frozen_status(language: Language, columns: usize) -> String {
    if columns == 0 {
        return say(language, NoticeWord::View(NoticeViewWord::FrozenOff), &[]);
    }
    counted(language, NoticeWord::View(NoticeViewWord::Frozen), columns)
}

/// セルの編集を元に戻した・やり直した知らせ（`cells` はセルの数）。
fn undone_status(language: Language, word: NoticeEditWord, cells: usize) -> String {
    counted(language, NoticeWord::Edit(word), cells)
}

/// 配色の名前とカタログ内の位置。
fn theme_status(language: Language, name: &str, position: usize) -> String {
    say(
        language,
        NoticeWord::View(NoticeViewWord::Theme),
        &[
            name,
            &format!("{}", position.saturating_add(1)),
            &format!("{}", nene_ledger_core::theme_catalog::COUNT),
        ],
    )
}

/// 読み方の記憶の失敗の語。原本の操作の成否とは区別する。
const fn reading_memory_word(
    memory: crate::reading_memory_notice::ReadingMemoryNotice,
) -> NoticeWord {
    use crate::reading_memory_notice::ReadingMemoryNotice;
    NoticeWord::Reading(match memory {
        ReadingMemoryNotice::Changed => NoticeReadingWord::MemoryChanged,
        ReadingMemoryNotice::Unavailable => NoticeReadingWord::MemoryUnavailable,
        ReadingMemoryNotice::Unsaved => NoticeReadingWord::MemoryUnsaved,
    })
}

/// 文字コードで表せない字があって保存できなかった文言（どのセルか・その字のセルの数・GitHub Issue #393）。
fn unrepresentable_status(language: Language, found: UnrepresentableNotice) -> String {
    let place = cursor_status(language, found.line, found.column);
    let character = String::from(found.character);
    let code = format!("{:04X}", u32::from(found.character));
    let encoding = encoding_name(found.encoding);
    if found.cells > 1 {
        say(
            language,
            NoticeWord::Save(NoticeSaveWord::UnrepresentableMany),
            &[
                &place,
                &character,
                &code,
                encoding,
                &group_digits(found.cells),
            ],
        )
    } else {
        say(
            language,
            NoticeWord::Save(NoticeSaveWord::Unrepresentable),
            &[&place, &character, &code, encoding],
        )
    }
}

/// 行の後ろの余計なセルを消した文言（GitHub Issue #413）。
fn trim_status(language: Language, trimmed: Option<usize>) -> String {
    match trimmed {
        None => say(language, NoticeWord::Edit(NoticeEditWord::TrimNoShape), &[]),
        Some(0) => say(language, NoticeWord::Edit(NoticeEditWord::TrimNone), &[]),
        Some(cells) => counted(language, NoticeWord::Edit(NoticeEditWord::Trimmed), cells),
    }
}

/// 保存した文言。書き換えたセルの数と、書いた読み方（開いたときのまま）を言う（GitHub Issue #397）。
fn saved_status(language: Language, notice: Notice) -> String {
    let Notice::Saved {
        cells,
        arranged,
        format,
    } = notice
    else {
        return say(language, NoticeWord::Save(NoticeSaveWord::SavedPlain), &[]);
    };
    let word = if arranged {
        NoticeSaveWord::SavedArranged
    } else {
        NoticeSaveWord::Saved
    };
    say(
        language,
        NoticeWord::Save(word),
        &[&group_digits(cells), &format_status(language, format)],
    )
}

/// 文字コードと方言の曖昧さを、同じ通知で示す。
fn reading_unsure_status(language: Language, doubt: ReadingDoubt) -> String {
    match doubt {
        ReadingDoubt::Encoding(encoding) => encoding_unsure_status(language, encoding),
        ReadingDoubt::Dialect {
            top,
            rival,
            encoding,
        } => match encoding {
            // 両方の長い説明を連結すると、状態行の端で入口が切れる。候補の詳細は既存の試読画面で示す。
            Some(encoding) => say(
                language,
                NoticeWord::Reading(NoticeReadingWord::BothUnsure),
                &[encoding_name(encoding)],
            ),
            None => dialect_unsure_status(language, top, rival),
        },
    }
}

/// 文字コードの候補は既存の試読パレットで選ぶ。フォールバック順を、競った候補とは言わない（ADR 0015）。
fn encoding_unsure_status(language: Language, encoding: TextEncoding) -> String {
    say(
        language,
        NoticeWord::Reading(NoticeReadingWord::EncodingUnsure),
        &[encoding_name(encoding)],
    )
}

/// 判別に確信が無いときの文言（GitHub Issue #381）。区切りが同じなら区切りは疑わせず、引用の読み方の迷いとして言う。
/// 判別の候補から選び直す入口（パレットで引く語）は、型紙の終わりに入っている。
fn dialect_unsure_status(language: Language, top: Dialect, rival: Option<Dialect>) -> String {
    let reading = |word, arguments: &[&str]| say(language, NoticeWord::Reading(word), arguments);
    let opened = dialect_name(language, top);
    match rival {
        Some(other) if other.delimiter() == top.delimiter() => reading(
            NoticeReadingWord::QuotingUnsure,
            &[
                &delimiter_name(language, top.delimiter().byte()),
                &quoting_short_name(language, top.quoting(), top.quote()),
                &quoting_short_name(language, other.quoting(), other.quote()),
            ],
        ),
        Some(other) => reading(
            NoticeReadingWord::DialectUnsureRival,
            &[&opened, &dialect_name(language, other)],
        ),
        None => reading(NoticeReadingWord::DialectUnsure, &[&opened]),
    }
}

/// 方言の短い名前（区切り・引用の読み方）。
fn dialect_name(language: Language, dialect: Dialect) -> String {
    say(
        language,
        NoticeWord::Reading(NoticeReadingWord::DialectName),
        &[
            &delimiter_name(language, dialect.delimiter().byte()),
            &quoting_short_name(language, dialect.quoting(), dialect.quote()),
        ],
    )
}

/// コピーした知らせの文言（`cut` は 1 MiB で切り詰めた行の数）。
fn copied_status(language: Language, rows: u64, columns: usize, cut: u64) -> String {
    let (rows, columns) = (group_digits(rows), format!("{columns}"));
    if cut == 0 {
        say(
            language,
            NoticeWord::Copy(NoticeCopyWord::Copied),
            &[&rows, &columns],
        )
    } else {
        say(
            language,
            NoticeWord::Copy(NoticeCopyWord::CopiedCut),
            &[&rows, &columns, &group_digits(cut)],
        )
    }
}

/// 行の足し消しの知らせの文言。
fn rows_status(language: Language, notice: RowsNotice) -> String {
    let (word, rows) = match notice {
        RowsNotice::Inserted(rows) => (NoticeRowsWord::Inserted, rows),
        RowsNotice::Duplicated(rows) => (NoticeRowsWord::Duplicated, rows),
        RowsNotice::Moved(rows) => (NoticeRowsWord::Moved, rows),
        RowsNotice::Removed(rows) => (NoticeRowsWord::Removed, rows),
        RowsNotice::Undone(rows) => (NoticeRowsWord::Undone, rows),
        RowsNotice::Redone(rows) => (NoticeRowsWord::Redone, rows),
        RowsNotice::TooMany => (NoticeRowsWord::TooMany, MAX_COPY_ROWS),
        RowsNotice::Unread => return say(language, NoticeWord::Rows(NoticeRowsWord::Unread), &[]),
        RowsNotice::AwaitIndex => {
            return say(language, NoticeWord::Rows(NoticeRowsWord::AwaitIndex), &[]);
        }
    };
    say(language, NoticeWord::Rows(word), &[&group_digits(rows)])
}

/// 列の足し消しの知らせの文言。
fn columns_status(language: Language, notice: ColumnsNotice) -> String {
    let (word, columns) = match notice {
        ColumnsNotice::Inserted(columns) => (NoticeColumnsWord::Inserted, columns),
        ColumnsNotice::Removed(columns) => (NoticeColumnsWord::Removed, columns),
        ColumnsNotice::Undone(columns) => (NoticeColumnsWord::Undone, columns),
        ColumnsNotice::Redone(columns) => (NoticeColumnsWord::Redone, columns),
        ColumnsNotice::Moved(columns) => (NoticeColumnsWord::Moved, columns),
        ColumnsNotice::Duplicated(columns) => (NoticeColumnsWord::Duplicated, columns),
        ColumnsNotice::Split(columns) => (NoticeColumnsWord::Split, columns),
        ColumnsNotice::Joined(columns) => (NoticeColumnsWord::Joined, columns),
        ColumnsNotice::Reordered => return plain_columns(language, NoticeColumnsWord::Reordered),
        ColumnsNotice::KeepOne => return plain_columns(language, NoticeColumnsWord::KeepOne),
        ColumnsNotice::FormulaAwaitIndex => {
            return plain_columns(language, NoticeColumnsWord::FormulaAwaitIndex);
        }
        ColumnsNotice::FormulaView => {
            return plain_columns(language, NoticeColumnsWord::FormulaView);
        }
        ColumnsNotice::FormulaLimit(rows) => return formula_limit(language, rows),
        ColumnsNotice::AwaitIndex => return plain_columns(language, NoticeColumnsWord::AwaitIndex),
        ColumnsNotice::SplitNeedsOne => {
            return plain_columns(language, NoticeColumnsWord::SplitNeedsOne);
        }
        ColumnsNotice::JoinNeedsTwo => {
            return plain_columns(language, NoticeColumnsWord::JoinNeedsTwo);
        }
        ColumnsNotice::UnreadableSplit => {
            return plain_columns(language, NoticeColumnsWord::UnreadableSplit);
        }
        ColumnsNotice::NothingSplits => {
            return plain_columns(language, NoticeColumnsWord::NothingSplits);
        }
        ColumnsNotice::UnreadableFormula => {
            return plain_columns(language, NoticeColumnsWord::UnreadableFormula);
        }
        ColumnsNotice::FormulaNameTaken => {
            return plain_columns(language, NoticeColumnsWord::FormulaNameTaken);
        }
        ColumnsNotice::Sheet(notice) => return sheet_status(language, notice),
        ColumnsNotice::Formula(tally) => return formula_status(language, (tally, false), ""),
        ColumnsNotice::Reformula(tally) => return formula_status(language, (tally, true), ""),
    };
    counted(language, NoticeWord::Columns(word), columns)
}

/// 式のファイルの知らせ（ADR 0046 の補足 3）。行の番号は 1 から数える。
fn sheet_status(language: Language, notice: SheetNotice) -> String {
    let sheet = |word, arguments: &[&str]| say(language, NoticeWord::Sheet(word), arguments);
    match notice {
        SheetNotice::NoFormulas => sheet(NoticeSheetWord::NoFormulas, &[]),
        SheetNotice::Empty => sheet(NoticeSheetWord::Empty, &[]),
        SheetNotice::Form(line) => sheet(NoticeSheetWord::Form, &[&format!("{line}")]),
        SheetNotice::Name(line) => sheet(NoticeSheetWord::Name, &[&format!("{line}")]),
        SheetNotice::Formula(line, fault) => sheet(
            NoticeSheetWord::Formula,
            &[
                &format!("{line}"),
                wording::text(language, Word::Palette(PaletteWord::Fault(fault))),
            ],
        ),
        SheetNotice::Cycle(line) => sheet(NoticeSheetWord::Cycle, &[&format!("{line}")]),
        SheetNotice::Read(count) => sheet(NoticeSheetWord::Read, &[&format!("{count}")]),
        SheetNotice::Written(count) => sheet(NoticeSheetWord::Written, &[&format!("{count}")]),
        SheetNotice::Unwritable => sheet(NoticeSheetWord::Unwritable, &[]),
        SheetNotice::TooLarge => sheet(NoticeSheetWord::TooLarge, &[]),
        SheetNotice::Unreadable => sheet(NoticeSheetWord::Unreadable, &[]),
        SheetNotice::Source => sheet(NoticeSheetWord::Source, &[]),
    }
}

/// 式で列を作った（`rewritten` なら、式で作った列を書き直した）後の知らせ（ADR 0046 の決定 5）。書いた行の数に、結果が
/// 空になった行（理由ごと）・列の値の `%` を数に読み替えた行・書いた式 `formula`（空なら添えない）を、あるものだけ続ける。
#[must_use]
pub fn formula_status(
    language: Language,
    (tally, rewritten): (FormulaTally, bool),
    formula: &str,
) -> String {
    let columns = |word, arguments: &[&str]| say(language, NoticeWord::Columns(word), arguments);
    let done = if rewritten {
        NoticeColumnsWord::FormulaRewritten
    } else {
        NoticeColumnsWord::FormulaWritten
    };
    let mut parts = Vec::from([columns(done, &[&group_digits(tally.written())])]);
    parts.extend(formula_counts(language, tally));
    if !formula.is_empty() {
        parts.push(columns(NoticeColumnsWord::FormulaText, &[formula]));
    }
    parts.join(" · ")
}

/// 式の結果の数 `tally` のうち、結果が空になった行（理由ごと）と、`%` を数に読み替えた行の文（無ければ出さない）。
/// 段の見本の上と、書いた後の知らせの両方に出す。
#[must_use]
pub fn formula_counts(language: Language, tally: FormulaTally) -> Vec<String> {
    let columns = |word, arguments: &[&str]| say(language, NoticeWord::Columns(word), arguments);
    let reasons: Vec<String> = FormulaBlank::ALL
        .into_iter()
        .filter(|&reason| tally.blank(reason) > 0)
        .map(|reason| {
            let name = wording::text(language, Word::Palette(PaletteWord::Blank(reason)));
            columns(
                NoticeColumnsWord::FormulaReason,
                &[name, &group_digits(tally.blank(reason))],
            )
        })
        .collect();
    let mut parts = Vec::new();
    if !reasons.is_empty() {
        parts.push(columns(
            NoticeColumnsWord::FormulaBlank,
            &[&group_digits(tally.blanks()), &reasons.join(" · ")],
        ));
    }
    if tally.percent() > 0 {
        parts.push(columns(
            NoticeColumnsWord::FormulaPercent,
            &[&group_digits(tally.percent())],
        ));
    }
    parts
}

/// 列の知らせのうち、数を含まない文。
fn plain_columns(language: Language, word: NoticeColumnsWord) -> String {
    say(language, NoticeWord::Columns(word), &[])
}

/// バイト数 `bytes` を、人が比べやすい単位で（1,024 の倍数・小数 1 桁。空きの知らせで要る量と並べる）。
fn size_status(language: Language, bytes: u64) -> String {
    const UNITS: [(&str, u64); 3] = [("GB", 1 << 30), ("MB", 1 << 20), ("KB", 1 << 10)];
    UNITS
        .into_iter()
        .find(|&(_, unit)| bytes >= unit)
        .map_or_else(
            || {
                counted(
                    language,
                    NoticeWord::SaveProblem(NoticeSaveProblemWord::Bytes),
                    bytes,
                )
            },
            |(name, unit)| {
                let tenths = bytes.saturating_mul(10) / unit;
                format!("{}.{} {name}", group_digits(tenths / 10), tenths % 10)
            },
        )
}

/// 外からの変更と読み直しの知らせの文言（ADR 0039）。何が起きて、何をすればよいかを言う（FR-023）。
#[must_use]
pub fn outside_status(language: Language, notice: OutsideNotice) -> String {
    let word = match notice {
        OutsideNotice::Stale {
            change: OutsideChange::Changed,
            edited: false,
        } => NoticeOutsideWord::Changed,
        OutsideNotice::Stale {
            change: OutsideChange::Changed,
            edited: true,
        } => NoticeOutsideWord::ChangedEdited,
        OutsideNotice::Stale {
            change: OutsideChange::Missing,
            edited: false,
        } => NoticeOutsideWord::Missing,
        OutsideNotice::Stale {
            change: OutsideChange::Missing,
            edited: true,
        } => NoticeOutsideWord::MissingEdited,
        OutsideNotice::DiscardToReload => NoticeOutsideWord::DiscardToReload,
        OutsideNotice::Reloaded => NoticeOutsideWord::Reloaded,
        OutsideNotice::ReloadFailed => NoticeOutsideWord::ReloadFailed,
        OutsideNotice::NothingToReload => NoticeOutsideWord::NothingToReload,
    };
    say(language, NoticeWord::Outside(word), &[])
}

/// 書き出しの知らせの文言（ADR 0036）。今のファイルと書き換えは変えていないことを、失敗のときに添える。
fn export_status(language: Language, notice: ExportNotice) -> String {
    let export = |word, arguments: &[&str]| say(language, NoticeWord::Export(word), arguments);
    match notice {
        ExportNotice::Written(format) => {
            export(NoticeExportWord::Written, &[&format.describe_in(language)])
        }
        ExportNotice::Busy => export(NoticeExportWord::Busy, &[]),
        ExportNotice::Unrepresentable { encoding, cells } => export(
            NoticeExportWord::Unrepresentable,
            &[encoding_name(encoding), &group_digits(cells)],
        ),
        ExportNotice::SameFile => export(NoticeExportWord::SameFile, &[]),
        ExportNotice::Failed(problem) => export_problem_status(language, problem),
    }
}

/// 書き出せなかった理由の文言。
fn export_problem_status(language: Language, problem: SaveProblem) -> String {
    let word = match problem {
        SaveProblem::Cancelled => NoticeExportWord::Cancelled,
        SaveProblem::NoSpace { needed, free } => {
            return say(
                language,
                NoticeWord::Export(NoticeExportWord::NoSpace),
                &[&size_status(language, needed), &size_status(language, free)],
            );
        }
        SaveProblem::Locked => NoticeExportWord::Locked,
        SaveProblem::ChangedOutside => NoticeExportWord::ChangedOutside,
        SaveProblem::Unplannable => NoticeExportWord::Unplannable,
        SaveProblem::Unrepresentable(_)
        | SaveProblem::HardLinked
        | SaveProblem::Interrupted
        | SaveProblem::Untitled
        | SaveProblem::Other => NoticeExportWord::Failed,
    };
    say(language, NoticeWord::Export(word), &[])
}

/// 保存できなかった理由（書き換えは残っていることを添える前の文）。
fn save_problem_reason(language: Language, problem: SaveProblem) -> String {
    let reason = |word, arguments: &[&str]| say(language, NoticeWord::SaveProblem(word), arguments);
    match problem {
        SaveProblem::ChangedOutside => reason(NoticeSaveProblemWord::ChangedOutside, &[]),
        SaveProblem::Locked => reason(NoticeSaveProblemWord::Locked, &[]),
        SaveProblem::Unrepresentable(character) => reason(
            NoticeSaveProblemWord::Unrepresentable,
            &[&String::from(character)],
        ),
        SaveProblem::HardLinked => reason(NoticeSaveProblemWord::HardLinked, &[]),
        SaveProblem::NoSpace { needed, free } => reason(
            NoticeSaveProblemWord::NoSpace,
            &[&size_status(language, needed), &size_status(language, free)],
        ),
        SaveProblem::Interrupted => reason(NoticeSaveProblemWord::Interrupted, &[]),
        SaveProblem::Unplannable => reason(NoticeSaveProblemWord::Unplannable, &[]),
        SaveProblem::Cancelled => reason(NoticeSaveProblemWord::Cancelled, &[]),
        SaveProblem::Untitled => reason(NoticeSaveProblemWord::Untitled, &[]),
        SaveProblem::Other => reason(NoticeSaveProblemWord::Other, &[]),
    }
}

/// 保存できなかった理由の文言。書き換えは残っていることを添える。
fn save_problem_status(language: Language, problem: SaveProblem) -> String {
    let reason = save_problem_reason(language, problem);
    // ほかのアプリが開いているなら、どうすればよいか（閉じてからもう一度・別名で保存）を添える（ADR 0025 の施主の判断 3
    // 「再試行・別名で保存・やめるを選ばせる」・FILE-04・GitHub Issue #336）。
    let word = match problem {
        SaveProblem::Locked => NoticeSaveProblemWord::KeptLocked,
        SaveProblem::ChangedOutside
        | SaveProblem::Unrepresentable(_)
        | SaveProblem::HardLinked
        | SaveProblem::NoSpace { .. }
        | SaveProblem::Interrupted
        | SaveProblem::Unplannable
        | SaveProblem::Cancelled
        | SaveProblem::Untitled
        | SaveProblem::Other => NoticeSaveProblemWord::Kept,
    };
    say(language, NoticeWord::SaveProblem(word), &[&reason])
}

/// 選んだ範囲の集計の文言。出さないなら `None`。数として読めないセルの数は必ず出す。
#[must_use]
pub fn totals_status(language: Language, totals: SelectionTotals) -> Option<String> {
    let total = |word, arguments: &[&str]| say(language, NoticeWord::Totals(word), arguments);
    match totals {
        SelectionTotals::Hidden => None,
        SelectionTotals::Counted(stats) => Some(stats_status(language, stats, None)),
        SelectionTotals::Counting(progress) => Some(total(
            NoticeTotalsWord::Counting,
            &[&format!("{}", progress.percent())],
        )),
        SelectionTotals::Stopped => Some(total(NoticeTotalsWord::Stopped, &[])),
        SelectionTotals::Failed => Some(total(NoticeTotalsWord::Failed, &[])),
        SelectionTotals::Truncated => Some(total(NoticeTotalsWord::Truncated, &[])),
    }
}

/// 範囲に列の数が見出しと違う行があるときの、集計の頭の言葉（状態の行はこれで始まる集計を注意の色にする・GitHub Issue #329）。
/// どの言語でも、列の数が違う行を含む集計の文はこの言葉で始まる（試験で固定する）。
#[must_use]
pub const fn ragged_totals(language: Language) -> &'static str {
    wording::text(
        language,
        Word::Notice(NoticeWord::Totals(NoticeTotalsWord::RaggedHead)),
    )
}

/// 数えた集計の文言（件数 · 合計 · 平均 · 表記を読み替えた数 · 数でない）。数が 1 つも無ければ合計と平均を出さない。
pub(crate) fn stats_status(
    language: Language,
    stats: SelectionStats,
    column: Option<(&str, bool)>,
) -> String {
    let total = |word, arguments: &[&str]| say(language, NoticeWord::Totals(word), arguments);
    let mut parts = alloc::vec::Vec::new();
    // 列の数が見出しと違う行が範囲にあれば、ずれた値を足しているかもしれないので頭に言う（GitHub Issue #329）。
    if stats.ragged_rows() > 0 {
        let rows = group_digits(stats.ragged_rows());
        parts.push(total(NoticeTotalsWord::RaggedRows, &[&rows]));
    }
    if let Some((name, projected)) = column {
        let scope = if projected {
            NoticeTotalsWord::VisibleRows
        } else {
            NoticeTotalsWord::AllRows
        };
        parts.push(total(scope, &[name]));
        if stats.numbers() == 0 {
            parts.push(total(NoticeTotalsWord::NoNumbers, &[]));
        } else {
            parts.push(total(
                NoticeTotalsWord::Numbers,
                &[&group_digits(stats.numbers())],
            ));
        }
    } else {
        parts.push(total(
            NoticeTotalsWord::Count,
            &[&group_digits(stats.cells())],
        ));
    }
    if stats.numbers() > 0 {
        parts.extend(number_parts(language, stats));
    }
    // 書き方を読み替えて数にしたセルがあれば、その数を添える（¥・桁区切り・指数・全角など・GitHub Issue #319）。
    if stats.rewritten() > 0 {
        let rewritten = group_digits(stats.rewritten());
        parts.push(total(NoticeTotalsWord::Rewritten, &[&rewritten]));
    }
    let not_numbers = group_digits(stats.not_numbers());
    parts.push(total(NoticeTotalsWord::NotNumbers, &[&not_numbers]));
    // 空のセルがあれば数える（欠損に気づく・GitHub Issue #389）。
    if stats.empties() > 0 {
        let empties = group_digits(stats.empties());
        parts.push(total(NoticeTotalsWord::Empties, &[&empties]));
    }
    parts.join(" · ")
}

/// 集計のうち、数のセルから出す部分（合計 · 平均 · 範囲）。
fn number_parts(language: Language, stats: SelectionStats) -> alloc::vec::Vec<String> {
    let total = |word, arguments: &[&str]| say(language, NoticeWord::Totals(word), arguments);
    let sum = stats
        .sum()
        .map_or_else(|| total(NoticeTotalsWord::Overflow, &[]), decimal_status);
    let mut parts = alloc::vec::Vec::new();
    // 単位の違う数を足していれば、合計より前に言う（GitHub Issue #1455）。
    if stats.mixes_currencies() {
        parts.push(total(NoticeTotalsWord::MixedCurrencies, &[]));
    }
    parts.push(total(NoticeTotalsWord::Sum, &[&sum]));
    parts.extend(
        stats
            .average()
            .map(|average| total(NoticeTotalsWord::Average, &[&decimal_status(average)])),
    );
    // 数が 2 つ以上で、すべて同じでなければ最小〜最大（外れ値や桁の違いに気づく・GitHub Issue #389）。
    let spread = stats
        .extremes()
        .filter(|&(low, high)| low.total_cmp(high).is_ne());
    parts.extend(spread.map(|(low, high)| {
        total(
            NoticeTotalsWord::Range,
            &[&decimal_status(low), &decimal_status(high)],
        )
    }));
    parts
}

/// 10 進の数を、整数の部分を 3 桁ごとにカンマで区切って見せる（-1,234.50）。
#[must_use]
pub fn decimal_status(number: Decimal) -> String {
    let plain = number.to_plain();
    let (sign, unsigned) = match plain.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", plain.as_str()),
    };
    let (whole, fraction) = match unsigned.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (unsigned, None),
    };
    let mut out = String::from(sign);
    push_grouped(&mut out, whole);
    if let Some(fraction) = fraction {
        out.push('.');
        out.push_str(fraction);
    }
    out
}

/// 文字コードの名前。BOM があれば添える。
pub(crate) fn encoding_name(encoding: TextEncoding) -> &'static str {
    match encoding {
        TextEncoding::Utf8 => "UTF-8",
        TextEncoding::Utf8WithBom => "UTF-8（BOM）",
        TextEncoding::Utf16LeWithBom => "UTF-16LE（BOM）",
        TextEncoding::Utf16BeWithBom => "UTF-16BE（BOM）",
        TextEncoding::Utf16Le => "UTF-16LE",
        TextEncoding::Utf16Be => "UTF-16BE",
        TextEncoding::ShiftJis => "Shift_JIS（CP932）",
        TextEncoding::JisShift => "Shift_JIS（JIS X 0201/0208）",
        TextEncoding::EucJp => "EUC-JP",
        TextEncoding::Windows1252 => "Windows-1252",
    }
}

/// セルの値のバイト数に添える文字コードの名前（BOM はセルに関わらないので添えない）。
pub(crate) fn byte_encoding_name(encoding: TextEncoding) -> &'static str {
    match encoding {
        TextEncoding::Utf8 | TextEncoding::Utf8WithBom => "UTF-8",
        TextEncoding::Utf16LeWithBom | TextEncoding::Utf16Le => "UTF-16LE",
        TextEncoding::Utf16BeWithBom | TextEncoding::Utf16Be => "UTF-16BE",
        TextEncoding::ShiftJis => "Shift_JIS",
        TextEncoding::JisShift => "Shift_JIS (JIS X 0201/0208)",
        TextEncoding::EucJp => "EUC-JP",
        TextEncoding::Windows1252 => "Windows-1252",
    }
}

/// 区切りの名前。名前の無い区切りは字をそのまま見せる。
pub(crate) fn delimiter_name(language: Language, byte: u8) -> String {
    let word = match byte {
        b',' => StatusWord::Comma,
        b'\t' => StatusWord::Tab,
        b';' => StatusWord::Semicolon,
        b'|' => StatusWord::Pipe,
        b' ' => StatusWord::Space,
        other => {
            let mark = String::from(char::from(other));
            return status(language, StatusWord::OtherDelimiter, &[&mark]);
        }
    };
    status(language, word, &[])
}

/// 改行の名前。混ざっていれば内訳を見せる。標本に改行が無ければそう言う。
fn line_ending_name(language: Language, counts: LineEndingCounts) -> String {
    let grouped = |count: usize| group_digits(u64::try_from(count).unwrap_or(u64::MAX));
    if counts.mixed() {
        return status(
            language,
            StatusWord::MixedLineEndings,
            &[
                &grouped(counts.crlf()),
                &grouped(counts.lf()),
                &grouped(counts.cr()),
            ],
        );
    }
    if counts.crlf() > 0 {
        String::from("CRLF")
    } else if counts.lf() > 0 {
        String::from("LF")
    } else if counts.cr() > 0 {
        String::from("CR")
    } else {
        status(language, StatusWord::NoLineEnding, &[])
    }
}

/// 式の列の行の上限の知らせ（表の行の数 `rows` と上限。見出しと前書きを含む）。状態の行と、手順の確かめ（#1476）が使う。
#[must_use]
pub fn formula_limit(language: Language, rows: u64) -> String {
    say(
        language,
        NoticeWord::Columns(NoticeColumnsWord::FormulaLimit),
        &[&group_digits(rows), &group_digits(MAX_COPY_ROWS)],
    )
}

/// 3 桁ごとにカンマで区切る（1,234,567）。
#[must_use]
pub fn group_digits(number: u64) -> String {
    let mut out = String::new();
    push_grouped(&mut out, &format!("{number}"));
    out
}

/// 数字の並び `digits` を、3 桁ごとにカンマで区切って `out` に足す。
fn push_grouped(out: &mut String, digits: &str) {
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len().saturating_sub(index)).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
}

/// 表示言語の希望 `choice` の、言語 `shown` での名前。言語はその言語の自分の名前（どの表示言語でも読める）、OS に従うは
/// 文言の表から。
#[must_use]
pub fn language_choice_name(shown: Language, choice: LanguageChoice) -> &'static str {
    match choice {
        LanguageChoice::System => wording::text(shown, Word::FollowSystem),
        LanguageChoice::Fixed(language) => language.native_name(),
    }
}

/// 表示言語を替えた知らせ（替えた後の言語で出す・ADR 0011）。
fn language_status(shown: Language, choice: LanguageChoice) -> String {
    format!(
        "{}: {}",
        wording::text(shown, Word::DisplayLanguage),
        language_choice_name(shown, choice)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index_summary::IndexSummary;
    use crate::job_progress::JobProgress;

    #[test]
    fn digits_are_grouped_by_three() {
        assert_eq!(group_digits(0), "0");
        assert_eq!(group_digits(999), "999");
        assert_eq!(group_digits(1_000), "1,000");
        assert_eq!(group_digits(1_234_567), "1,234,567");
        assert_eq!(group_digits(u64::MAX), "18,446,744,073,709,551,615");
    }

    #[test]
    fn decimals_are_grouped_in_the_whole_part_only() {
        assert_eq!(decimal_status(Decimal::new(-123_450, 2)), "-1,234.50");
        assert_eq!(decimal_status(Decimal::new(1_234_567, 0)), "1,234,567");
        assert_eq!(decimal_status(Decimal::new(5, 3)), "0.005");
    }

    fn stats_of(cells: &[&str]) -> SelectionStats {
        let rows: alloc::vec::Vec<alloc::vec::Vec<String>> = cells
            .iter()
            .map(|&cell| alloc::vec![String::from(cell)])
            .collect();
        let slices: alloc::vec::Vec<&[String]> =
            rows.iter().map(alloc::vec::Vec::as_slice).collect();
        SelectionStats::of(&slices, &(0..=0))
    }

    /// 書き方を読み替えて数にしたセル（¥・桁区切り・指数）は、その数を添える。素の数だけなら添えない（GitHub Issue #319）。
    #[test]
    fn totals_say_how_many_values_were_read_as_numbers_by_rewriting() {
        assert_eq!(
            totals_status(
                Language::Japanese,
                SelectionTotals::Counted(stats_of(&["0012", "¥3", "1.5e3", "1"]))
            )
            .as_deref(),
            Some(
                "件数 4 · 合計 1,516 · 平均 379 · 範囲 1〜1,500 · 表記を読み替えた 2 · 数でない 0"
            )
        );
        assert_eq!(
            totals_status(
                Language::Japanese,
                SelectionTotals::Counted(stats_of(&["0012", "-3.5"]))
            )
            .as_deref(),
            Some("件数 2 · 合計 8.5 · 平均 4.25 · 範囲 -3.5〜12 · 数でない 0")
        );
    }

    /// 円とドルの印が両方ある範囲は、合計より前に知らせる（GitHub Issue #1455）。
    #[test]
    fn totals_say_that_yen_and_dollars_are_mixed_before_the_sum() {
        assert_eq!(
            totals_status(
                Language::Japanese,
                SelectionTotals::Counted(stats_of(&["¥100", "$100"]))
            )
            .as_deref(),
            Some(
                "件数 2 · ⚠ 円とドルが混ざっています · 合計 200 · 平均 100 · 表記を読み替えた 2 · 数でない 0"
            )
        );
    }

    #[test]
    fn totals_keep_extremes_when_the_sum_overflows() {
        let tiny = alloc::format!("0.{}1", "0".repeat(37));
        for row in [
            ["2", "1e-38"],
            ["1e-38", "2"],
            ["-2", "-1e-38"],
            ["-1e-38", "-2"],
        ] {
            let text = totals_status(Language::Japanese, SelectionTotals::Counted(stats_of(&row)))
                .unwrap();
            let expected = if row.first().is_some_and(|x| x.starts_with('-')) {
                alloc::format!("範囲 -2〜-{tiny}")
            } else {
                alloc::format!("範囲 {tiny}〜2")
            };
            assert!(text.contains("合計 桁あふれ"), "{text}");
            assert!(text.contains(&expected), "{text}");
        }
    }

    /// 範囲の空のセルを数え、数の最小〜最大を添える。すべて同じ数なら範囲は言わない（GitHub Issue #389）。
    #[test]
    fn totals_count_empty_cells_and_show_the_spread() {
        assert_eq!(
            totals_status(
                Language::Japanese,
                SelectionTotals::Counted(stats_of(&["1", "", "30", ""]))
            )
            .as_deref(),
            Some("件数 2 · 合計 31 · 平均 15.5 · 範囲 1〜30 · 数でない 0 · 空 2")
        );
        assert_eq!(
            totals_status(
                Language::Japanese,
                SelectionTotals::Counted(stats_of(&["5", "5.0"]))
            )
            .as_deref(),
            Some("件数 2 · 合計 10.0 · 平均 5 · 数でない 0")
        );
    }

    /// 範囲に列の数が見出しと違う行があれば、集計の頭にその数を言う（GitHub Issue #329）。
    #[test]
    fn totals_say_first_that_rows_with_another_number_of_cells_are_included() {
        let mut stats = stats_of(&["1", "2"]);
        stats.add_shape(3, 3);
        assert!(
            !totals_status(Language::Japanese, SelectionTotals::Counted(stats))
                .unwrap()
                .starts_with(ragged_totals(Language::Japanese))
        );
        stats.add_shape(4, 3);
        stats.add_shape(2, 3);
        assert_eq!(
            totals_status(Language::Japanese, SelectionTotals::Counted(stats)).as_deref(),
            Some("列の数が違う行 2 を含む · 件数 2 · 合計 3 · 平均 1.5 · 範囲 1〜2 · 数でない 0")
        );
    }

    /// ほかのアプリが開いていて保存できなければ、閉じてからもう一度・別名で保存のキーを添える。ほかの理由は値が残ることだけ
    /// （ADR 0025 の施主の判断 3・GitHub Issue #336）。
    #[test]
    fn a_locked_save_says_how_to_retry_or_save_elsewhere() {
        use crate::notice::Notice;
        use crate::save_problem::SaveProblem;
        assert_eq!(
            notice_status(Language::Japanese, Notice::SaveFailed(SaveProblem::Locked)),
            "ほかのアプリがファイルを開いているので保存できませんでした（直した値は残っています · そのアプリを閉じてから Ctrl+S · 名前を付けて保存は Ctrl+Shift+S）"
        );
        assert_eq!(
            notice_status(
                Language::Japanese,
                Notice::SaveFailed(SaveProblem::NoSpace {
                    needed: 1_288_490_189,
                    free: 314_572_800
                })
            ),
            "保存先の空きが足りないので保存しませんでした（必要 1.2 GB・空き 300.0 MB）（直した値は残っています）"
        );
        assert_eq!(size_status(Language::Japanese, 900), "900 バイト");
        assert_eq!(size_status(Language::Japanese, 2_048), "2.0 KB");
        assert_eq!(
            notice_status(Language::Japanese, Notice::SaveFailed(SaveProblem::Other)),
            "保存できませんでした（直した値は残っています）"
        );
    }

    #[test]
    fn totals_show_the_count_of_cells_that_are_not_numbers() {
        assert_eq!(
            totals_status(Language::Japanese, SelectionTotals::Hidden),
            None
        );
        assert_eq!(
            totals_status(
                Language::Japanese,
                SelectionTotals::Counted(stats_of(&["1000.5", "2", "x"]))
            )
            .as_deref(),
            Some("件数 3 · 合計 1,002.5 · 平均 501.25 · 範囲 2〜1,000.5 · 数でない 1")
        );
        assert_eq!(
            totals_status(
                Language::Japanese,
                SelectionTotals::Counted(stats_of(&["a", "b"]))
            )
            .as_deref(),
            Some("件数 2 · 数でない 2")
        );
        let huge = "9".repeat(38);
        assert_eq!(
            totals_status(
                Language::Japanese,
                SelectionTotals::Counted(stats_of(&[&huge, &huge]))
            )
            .as_deref(),
            Some("件数 2 · 合計 桁あふれ · 数でない 0")
        );
        let counting = SelectionTotals::Counting(JobProgress::new(37, 100, None));
        assert_eq!(
            totals_status(Language::Japanese, counting).as_deref(),
            Some("合計を計算しています 37%（Esc でやめる）")
        );
        assert_eq!(
            totals_status(Language::Japanese, SelectionTotals::Stopped).as_deref(),
            Some("合計の計算をやめました")
        );
        assert_eq!(
            totals_status(Language::Japanese, SelectionTotals::Failed).as_deref(),
            Some("合計を出せませんでした")
        );
    }

    #[test]
    fn each_state_has_a_line() {
        assert_eq!(
            index_status(Language::Japanese, JobState::Waiting, None),
            "索引を作る準備をしています"
        );
        let running = JobState::Running(JobProgress::new(45, 100, None));
        assert_eq!(
            index_status(Language::Japanese, running, None),
            "索引を作っています 45%"
        );
        let suspicious = JobState::Running(JobProgress::new(50, 100, Some(1_048_577)));
        assert_eq!(
            index_status(Language::Japanese, suspicious, None),
            "索引を作っています 50% · 1,048,577 バイト目の引用符が閉じていないかもしれません"
        );
        let stopping = JobState::CancelRequested(JobProgress::new(30, 100, None));
        assert_eq!(
            index_status(Language::Japanese, stopping, None),
            "索引を作るのをやめています（30% まで）"
        );
        let finished = JobState::Finished(IndexSummary::new(1_234_567, None));
        assert_eq!(
            index_status(Language::Japanese, finished, None),
            "1,234,567 行"
        );
        let unclosed = JobState::Finished(IndexSummary::new(2, Some(4)));
        assert_eq!(
            index_status(Language::Japanese, unclosed, None),
            "2 行 · 4 バイト目の引用符が閉じていません（最後の行）"
        );
        assert_eq!(
            index_status(Language::Japanese, JobState::Failed, None),
            "索引を作れませんでした"
        );
        assert_eq!(
            index_status(Language::Japanese, JobState::Cancelled, None),
            "索引を作るのをやめました"
        );
    }

    /// 見出しがあれば、データの行の数を見出しと前書きと分けて言う（GitHub Issue #383）。
    #[test]
    fn data_rows_are_counted_apart_from_the_header() {
        let finished = JobState::Finished(IndexSummary::new(5_001, None));
        assert_eq!(
            index_status(Language::Japanese, finished, Some(HeaderRows::single(0))),
            "データ 5,000 行（見出し 1 行）"
        );
        assert_eq!(
            index_status(Language::Japanese, finished, HeaderRows::new(2, 2)),
            "データ 4,997 行（見出し 2 行・前書き 2 行）"
        );
        let unclosed = JobState::Finished(IndexSummary::new(3, Some(4)));
        assert_eq!(
            index_status(Language::Japanese, unclosed, Some(HeaderRows::single(0))),
            "データ 2 行（見出し 1 行） · 4 バイト目の引用符が閉じていません（最後の行）"
        );
        // 作っている間は数えた行の数を言わないので、見出しは関わらない。
        assert_eq!(
            index_status(
                Language::Japanese,
                JobState::Waiting,
                Some(HeaderRows::single(0))
            ),
            "索引を作る準備をしています"
        );
    }

    /// 見出しより多い列の行があれば、見出しの列の数と最大を分ける（GitHub Issue #383）。
    #[test]
    fn the_column_count_follows_the_header() {
        assert_eq!(
            width_status(Language::Japanese, 6, Some(5)),
            "5 列（最大 6）"
        );
        assert_eq!(width_status(Language::Japanese, 5, Some(5)), "5 列");
        assert_eq!(width_status(Language::Japanese, 5, None), "5 列");
        assert_eq!(width_status(Language::Japanese, 5, Some(6)), "5 列");
    }

    use alloc::vec;
    use alloc::vec::Vec;
    use nene_ledger_core::delimiter::Delimiter;
    use nene_ledger_core::dialect::Dialect;
    use nene_ledger_core::line_ending::LineEnding;
    use nene_ledger_core::quoting::Quoting;
    use nene_ledger_core::text_format::TextFormat;

    fn summary(encoding: TextEncoding, delimiter: u8, endings: &[LineEnding]) -> FormatSummary {
        let dialect =
            Dialect::new(Delimiter::new(delimiter).unwrap(), Quoting::Doubled, b'"').unwrap();
        FormatSummary::new(
            TextFormat::new(encoding, dialect),
            LineEndingCounts::tally(endings.iter().copied()),
        )
    }

    /// 閉じない引用符を文字として読んでいる間は、読み方に出す（利用者が選んだ・既定でない読み方・ADR 0018 の決定 3）。
    #[test]
    fn the_format_line_says_when_unclosed_quotes_are_read_as_text() {
        let literal = TextFormat::new(
            TextEncoding::Utf8,
            Dialect::rfc4180().with_unclosed_quote(UnclosedQuote::Literal),
        );
        let line = format_status(
            Language::Japanese,
            FormatSummary::new(
                literal,
                LineEndingCounts::tally([LineEnding::Lf].into_iter()),
            ),
        );
        assert!(
            line.contains("カンマ区切り · 閉じていない引用符は文字 · "),
            "{line}"
        );
    }

    /// 行が分かっていれば、行で言う（バイトの位置は正本の読み方のときだけ添える）。
    #[test]
    fn an_unclosed_quote_is_named_by_its_row_when_the_index_knows_it() {
        let unclosed =
            JobState::Finished(IndexSummary::new(4, Some(27)).with_unclosed_record(Some(2)));
        assert_eq!(
            reading_index_status(Language::Japanese, unclosed, None, UnclosedQuote::ToEnd),
            "4 行 · 3 行目の引用符が閉じていません（27 バイト目）"
        );
        assert_eq!(
            reading_index_status(Language::Japanese, unclosed, None, UnclosedQuote::Literal),
            "4 行 · 3 行目の閉じていない引用符を文字として読んでいます"
        );
    }

    #[test]
    fn an_unclosed_quote_read_as_text_says_so_instead_of_pointing_at_the_last_row() {
        let unclosed = JobState::Finished(IndexSummary::new(4, Some(27)));
        assert_eq!(
            reading_index_status(Language::Japanese, unclosed, None, UnclosedQuote::Literal),
            "4 行 · 27 バイト目の閉じていない引用符を文字として読んでいます"
        );
        assert_eq!(
            reading_index_status(Language::Japanese, unclosed, None, UnclosedQuote::ToEnd),
            index_status(Language::Japanese, unclosed, None)
        );
    }

    #[test]
    fn the_format_line_names_the_quoting_only_when_it_is_not_rfc4180() {
        let with = |quoting, quote| {
            let dialect = Dialect::new(Delimiter::TAB, quoting, quote).unwrap();
            format_status(
                Language::Japanese,
                FormatSummary::new(
                    TextFormat::new(TextEncoding::Utf8, dialect),
                    LineEndingCounts::tally([LineEnding::Lf].into_iter()),
                ),
            )
        };
        assert_eq!(with(Quoting::Doubled, b'"'), "UTF-8 · タブ区切り · LF");
        assert_eq!(
            with(Quoting::Doubled, b'\''),
            "UTF-8 · タブ区切り · ' で引用 · LF"
        );
        assert_eq!(
            with(Quoting::QuotedBackslash, b'"'),
            "UTF-8 · タブ区切り · \" で引用・中は \\ で逃がす · LF"
        );
        assert_eq!(
            with(Quoting::Backslash, b'"'),
            "UTF-8 · タブ区切り · \\ で逃がす · LF"
        );
        assert_eq!(
            with(Quoting::Plain, b'"'),
            "UTF-8 · タブ区切り · 引用符なし · LF"
        );
    }

    #[test]
    fn the_format_line_names_encoding_delimiter_and_line_ending() {
        let crlf = [LineEnding::CrLf, LineEnding::CrLf];
        assert_eq!(
            format_status(
                Language::Japanese,
                summary(TextEncoding::Utf8WithBom, b',', &crlf)
            ),
            "UTF-8（BOM） · カンマ区切り · CRLF"
        );
        assert_eq!(
            format_status(
                Language::Japanese,
                summary(TextEncoding::ShiftJis, b'\t', &[LineEnding::Lf])
            ),
            "Shift_JIS（CP932） · タブ区切り · LF"
        );
        assert_eq!(
            format_status(
                Language::Japanese,
                summary(TextEncoding::Utf8, b':', &[LineEnding::Cr])
            ),
            "UTF-8 · 「:」区切り · CR"
        );
        let mixed = [LineEnding::CrLf, LineEnding::Lf, LineEnding::Lf];
        assert_eq!(
            format_status(
                Language::Japanese,
                summary(TextEncoding::EucJp, b';', &mixed)
            ),
            "EUC-JP · セミコロン区切り · 改行が混在（CRLF 1 · LF 2 · CR 0）"
        );
        assert_eq!(
            format_status(
                Language::Japanese,
                summary(TextEncoding::Windows1252, b'|', &[])
            ),
            "Windows-1252 · 縦棒区切り · 改行なし"
        );
    }

    #[test]
    fn every_encoding_and_named_delimiter_has_a_name() {
        let names: Vec<&str> = [
            TextEncoding::Utf16LeWithBom,
            TextEncoding::Utf16BeWithBom,
            TextEncoding::Utf16Le,
            TextEncoding::Utf16Be,
        ]
        .into_iter()
        .map(encoding_name)
        .collect();
        assert_eq!(
            names,
            vec!["UTF-16LE（BOM）", "UTF-16BE（BOM）", "UTF-16LE", "UTF-16BE"]
        );
        assert_eq!(delimiter_name(Language::Japanese, b' '), "空白区切り");
    }

    /// コピーしなかった理由の文言（GitHub Issue #39）。
    #[test]
    fn copy_refusals_have_lines() {
        assert_eq!(
            notice_status(Language::Japanese, Notice::CopyAwaitsIndex),
            "ファイルの終わりまでの行を数え終えてからコピーしてください（索引を作っています）"
        );
        assert_eq!(
            notice_status(Language::Japanese, Notice::NothingToCopy),
            "コピーする行がありません"
        );
    }

    #[test]
    fn notices_have_lines() {
        assert_eq!(
            notice_status(
                Language::Japanese,
                Notice::Copied {
                    rows: 12_345,
                    columns: 3,
                    cut: 0
                }
            ),
            "12,345 行 × 3 列をコピーしました"
        );
        assert_eq!(
            notice_status(
                Language::Japanese,
                Notice::Copied {
                    rows: 10,
                    columns: 2,
                    cut: 1
                }
            ),
            "10 行 × 2 列をコピーしました（うち 1 行は 1 MiB で切り詰めた値）"
        );
        assert_eq!(
            notice_status(
                Language::Japanese,
                Notice::Theme {
                    name: "neutral-light",
                    position: 1
                }
            ),
            "配色 neutral-light（2 / 125）"
        );
        assert_eq!(
            notice_status(
                Language::Japanese,
                Notice::Zoom(crate::zoom_level::ZoomLevel::hundred())
            ),
            "文字の大きさ 100%"
        );
        assert_eq!(
            notice_status(Language::Japanese, Notice::SettingsUnsaved),
            "設定を保存できませんでした（この起動の間だけ有効です）"
        );
        assert_eq!(
            notice_status(Language::Japanese, Notice::TooLargeToCopy),
            "選択が大きすぎるのでコピーしませんでした"
        );
        assert_eq!(
            notice_status(Language::Japanese, Notice::Frozen { columns: 2 }),
            "左の 2 列を固定しました（横に動いても残ります）"
        );
        assert_eq!(
            notice_status(Language::Japanese, Notice::Frozen { columns: 0 }),
            "列の固定を外しました"
        );
    }

    /// 文字コードで表せない字は、どのセルかとその字のセルの数を言う（GitHub Issue #393）。
    #[test]
    fn an_unrepresentable_character_is_placed() {
        let notice = |cells| {
            notice_status(
                Language::Japanese,
                Notice::Unrepresentable(UnrepresentableNotice {
                    character: '𠮷',
                    encoding: TextEncoding::ShiftJis,
                    line: 4,
                    column: 1,
                    cells,
                }),
            )
        };
        assert_eq!(
            notice(3),
            "5 行目 · 2 列目 の「𠮷」U+20BB7 は Shift_JIS（CP932） で表せないので保存できませんでした（この字のセル 3 · 字を替えてから Ctrl+S · 直した値は残っています）"
        );
        assert!(!notice(1).contains("この字のセル"));
    }

    #[test]
    fn encoding_uncertainty_names_the_opened_encoding_and_picker() {
        assert_eq!(
            notice_status(
                Language::Japanese,
                Notice::ReadingUnsure(ReadingDoubt::Encoding(TextEncoding::ShiftJis))
            ),
            "文字コードの判別が確かではありません（Shift_JIS（CP932） で開きました）· 選び直すのは Ctrl+Shift+P →「文字コード」"
        );
        let message = notice_status(
            Language::Japanese,
            Notice::ReadingUnsure(ReadingDoubt::Dialect {
                top: Dialect::rfc4180(),
                rival: None,
                encoding: Some(TextEncoding::EucJp),
            }),
        );
        assert!(message.contains("EUC-JP で開きました"));
        assert!(message.contains("→「文字コード」"));
        assert!(message.contains("/「判別」"));
        assert!(message.starts_with("文字コードと区切りの判別が確かではありません"));
    }

    /// 判別に確信が無い知らせは、迷った 2 つの読み方の名前を出す（GitHub Issue #381）。
    #[test]
    fn an_unsure_detection_names_both_readings() {
        assert_eq!(
            notice_status(
                Language::Japanese,
                Notice::ReadingUnsure(ReadingDoubt::Dialect {
                    encoding: None,
                    top: Dialect::new(Delimiter::COMMA, Quoting::Doubled, b'"').unwrap(),
                    rival: Some(
                        Dialect::new(Delimiter::new(b';').unwrap(), Quoting::Doubled, b'"')
                            .unwrap()
                    ),
                })
            ),
            "区切りと引用符の判別が確かではありません（カンマ区切り・\"\" で引用符（RFC 4180） で開きました・セミコロン区切り・\"\" で引用符（RFC 4180） もありえます）· 選び直すのは Ctrl+Shift+P →「判別」"
        );
        // 区切りが同じなら区切りは疑わせない（GitHub Issue #381）。
        assert_eq!(
            notice_status(
                Language::Japanese,
                Notice::ReadingUnsure(ReadingDoubt::Dialect {
                    encoding: None,
                    top: Dialect::new(Delimiter::TAB, Quoting::Doubled, b'"').unwrap(),
                    rival: Some(Dialect::new(Delimiter::TAB, Quoting::Backslash, b'"').unwrap()),
                })
            ),
            "タブ区切りは確かです。引用符の扱いが決まりません（\"\" で引用符（RFC 4180） で開きました・\\ で逃がす もありえます）· 選び直すのは Ctrl+Shift+P →「判別」"
        );
        assert_eq!(
            notice_status(
                Language::Japanese,
                Notice::ReadingUnsure(ReadingDoubt::Dialect {
                    encoding: None,
                    top: Dialect::new(Delimiter::TAB, Quoting::Doubled, b'"').unwrap(),
                    rival: None,
                })
            ),
            "区切りと引用符の判別が確かではありません（タブ区切り・\"\" で引用符（RFC 4180） で開きました）· 選び直すのは Ctrl+Shift+P →「判別」"
        );
    }

    #[test]
    fn the_cursor_line_counts_from_one() {
        assert_eq!(cursor_status(Language::Japanese, 0, 0), "1 行目 · 1 列目");
        assert_eq!(
            cursor_status(Language::Japanese, 1_233, 8),
            "1,234 行目 · 9 列目"
        );
    }

    /// 表示言語を替えた知らせは、替えた後の言語で出す。言語の名前はその言語の自分の名前（GitHub Issue #784）。
    #[test]
    fn the_language_notice_is_written_in_the_new_language() {
        let notice =
            |shown, choice| notice_status(Language::Japanese, Notice::Language { shown, choice });
        assert_eq!(
            notice(Language::English, LanguageChoice::Fixed(Language::English)),
            "Display language: English"
        );
        assert_eq!(
            notice(Language::Japanese, LanguageChoice::System),
            "表示言語: OS に従う"
        );
        assert_eq!(
            notice(Language::Korean, LanguageChoice::Fixed(Language::Korean)),
            "표시 언어: 한국어"
        );
    }

    /// 状態の行の基本の文は、表示言語の型紙で組む。数の位置は言語ごとに違う（GitHub Issue #789）。
    #[test]
    fn the_base_status_follows_the_language() {
        assert_eq!(cursor_status(Language::English, 11, 2), "Row 12 · Column 3");
        assert_eq!(
            width_status(Language::Spanish, 5, Some(3)),
            "Columnas: 3 (máx. 5)"
        );
        assert_eq!(
            delimiter_name(Language::TraditionalChinese, b'#'),
            "以「#」分隔"
        );
        assert_eq!(
            quoting_short_name(Language::Korean, Quoting::Plain, b'"'),
            "인용 없음"
        );
        assert_eq!(
            index_status(Language::SimplifiedChinese, JobState::Waiting, None),
            "正在准备建立索引"
        );
        assert_eq!(
            quoting_short_name(Language::English, Quoting::QuotedBackslash, b'\''),
            "quoted with ' · \\ escapes inside"
        );
    }

    /// 知らせは表示言語の型紙で組む。数や名前の位置は言語ごとに違う（GitHub Issue #793）。
    #[test]
    fn the_notices_follow_the_language() {
        let copied = Notice::Copied {
            rows: 12_345,
            columns: 3,
            cut: 0,
        };
        assert_eq!(
            notice_status(Language::English, copied),
            "Copied rows × columns: 12,345 × 3"
        );
        assert_eq!(
            notice_status(Language::Korean, copied),
            "12,345행 × 3열을 복사했습니다"
        );
        assert_eq!(
            notice_status(Language::Spanish, Notice::Find(FindNotice::NotFound)),
            "No se encontraron coincidencias"
        );
        assert_eq!(
            notice_status(
                Language::English,
                Notice::Find(FindNotice::HeaderProblem(1))
            ),
            "There is a problem in header row 2 (F8 for the next)"
        );
        assert_eq!(
            notice_status(Language::TraditionalChinese, Notice::Frozen { columns: 2 }),
            "已凍結左側 2 欄（水平捲動時保持顯示）"
        );
        assert_eq!(
            notice_status(Language::English, Notice::Undone(4)),
            "Undone (cells: 4)"
        );
        assert_eq!(
            notice_status(
                Language::SimplifiedChinese,
                Notice::ReadOnly(ReadOnlyNotice::Off)
            ),
            "已取消只读"
        );
        assert_eq!(
            notice_status(Language::English, Notice::SettingsUnsaved),
            "Couldn't save the settings (they apply to this session only)"
        );
    }

    /// 行・列・貼り付け・置き換えの知らせも表示言語で出す。添え書きは言語ごとの型紙の位置に入る（GitHub Issue #793）。
    #[test]
    fn the_edit_notices_follow_the_language() {
        let pasted = Notice::Paste(PasteNotice::Pasted {
            rows: 2,
            columns: 3,
            added_rows: 1,
            added_columns: 0,
            moved: false,
        });
        assert_eq!(
            notice_status(Language::Japanese, pasted),
            "2 行 × 3 列を貼りました（1 行を足しました）"
        );
        assert_eq!(
            notice_status(Language::English, pasted),
            "Pasted rows × columns: 2 × 3 (rows added: 1)"
        );
        assert_eq!(
            notice_status(Language::TraditionalChinese, pasted),
            "已貼上 2 列 × 3 欄（已新增 1 列）"
        );
        let replaced = Notice::Replace(ReplaceNotice::Replaced {
            cells: 1_200,
            skipped: 2,
        });
        assert_eq!(
            notice_status(Language::Japanese, replaced),
            "1,200 セルを置き換えました・1 MiB で切り詰めた 2 行は値の全体が見えないので飛ばしました（Ctrl+Z で戻す）"
        );
        assert_eq!(
            notice_status(Language::English, replaced),
            "Cells replaced: 1,200; skipped rows cut off at 1 MiB, whose full values can't be seen: 2 (Ctrl+Z to undo)"
        );
        assert_eq!(
            notice_status(Language::Spanish, Notice::Rows(RowsNotice::Removed(3))),
            "Filas eliminadas: 3 (Ctrl+Z para deshacer)"
        );
        assert_eq!(
            notice_status(Language::Korean, Notice::Columns(ColumnsNotice::KeepOne)),
            "모든 열을 지울 수는 없습니다"
        );
        assert_eq!(
            notice_status(Language::English, Notice::Columns(ColumnsNotice::Split(2))),
            "Split the column; columns added to the right: 2 (the original column is kept · Ctrl+Z to undo)"
        );
    }

    /// 保存・書き出し・外からの変更・読み方の知らせも表示言語で出す（GitHub Issue #793）。
    #[test]
    fn the_file_notices_follow_the_language() {
        assert_eq!(
            notice_status(Language::English, Notice::SaveFailed(SaveProblem::Locked)),
            "Another app has the file open, so it couldn't be saved (your edits are kept · close it, then Ctrl+S · Ctrl+Shift+S to save under another name)"
        );
        let no_space = SaveProblem::NoSpace {
            needed: 900,
            free: 2_048,
        };
        assert_eq!(
            notice_status(Language::SimplifiedChinese, Notice::SaveFailed(no_space)),
            "保存位置的可用空间不足，因此没有保存（需要 900 字节，可用 2.0 KB）（已修改的值仍保留）"
        );
        assert_eq!(
            notice_status(
                Language::Spanish,
                Notice::Export(ExportNotice::Failed(no_space))
            ),
            "No se exportó nada porque no hay espacio libre suficiente en el destino (necesario: 900 B · libre: 2.0 KB)"
        );
        assert_eq!(
            outside_status(Language::English, OutsideNotice::Reloaded),
            "Reloaded (same reading)"
        );
        assert_eq!(
            outside_status(Language::Korean, OutsideNotice::NothingToReload),
            "새 표에는 다시 읽을 파일이 없습니다"
        );
        let unsure = Notice::ReadingUnsure(ReadingDoubt::Dialect {
            encoding: None,
            top: Dialect::new(Delimiter::TAB, Quoting::Doubled, b'"').unwrap(),
            rival: Some(Dialect::new(Delimiter::TAB, Quoting::Backslash, b'"').unwrap()),
        });
        assert_eq!(
            notice_status(Language::English, unsure),
            "Tab-separated is certain, but the quoting isn't (opened as \"\" quotes (RFC 4180) · \\ escapes is also possible) · Ctrl+Shift+P → “detect” to choose again"
        );
        assert_eq!(
            notice_status(
                Language::TraditionalChinese,
                Notice::ReadingUnsure(ReadingDoubt::Encoding(TextEncoding::ShiftJis))
            ),
            "編碼不確定（以 Shift_JIS（CP932） 開啟）· 按 Ctrl+Shift+P →「編碼」重新選擇"
        );
    }

    /// 集計も表示言語で出す。列の数が違う行を含む集計は、どの言語でも頭の言葉で始まる（状態の行が注意の色にする手がかり・
    /// GitHub Issue #329・#793）。
    #[test]
    fn the_totals_follow_the_language_and_keep_the_ragged_head() {
        assert_eq!(
            totals_status(
                Language::English,
                SelectionTotals::Counted(stats_of(&["1", "", "30", "x"]))
            )
            .as_deref(),
            Some("Count 3 · Sum 31 · Average 15.5 · Range 1 to 30 · Non-numeric 1 · Empty 1")
        );
        assert_eq!(
            totals_status(Language::Spanish, SelectionTotals::Stopped).as_deref(),
            Some("Se detuvo el cálculo de los totales")
        );
        assert_eq!(ragged_totals(Language::Japanese), "列の数が違う行");
        for language in Language::ALL {
            let ragged = say(
                language,
                NoticeWord::Totals(NoticeTotalsWord::RaggedRows),
                &["2"],
            );
            assert!(ragged.starts_with(ragged_totals(language)), "{language:?}");
            // ほかの集計の文は、頭の言葉では始まらない（注意の色を誤って付けない）。
            let plain = totals_status(language, SelectionTotals::Counted(stats_of(&["1"])));
            assert!(
                !plain.unwrap().starts_with(ragged_totals(language)),
                "{language:?}"
            );
        }
    }
}
