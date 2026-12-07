//! 窓の下の状態の行の文言。

use alloc::format;
use alloc::string::String;

use nene_ledger_core::dialect::Dialect;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::language::Language;
use nene_ledger_core::language_choice::LanguageChoice;
use nene_ledger_core::line_ending_counts::LineEndingCounts;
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
use crate::unrepresentable_notice::UnrepresentableNotice;
use nene_ledger_core::decimal::Decimal;

/// 検索の知らせ。
fn find_status(notice: FindNotice) -> String {
    if let FindNotice::HeaderProblem(record) = notice {
        return format!(
            "見出しの {} 行目に問題があります（F8 で次へ）",
            record.saturating_add(1)
        );
    }
    String::from(match notice {
        FindNotice::HeaderProblem(_) => "見出しに問題があります",
        FindNotice::Wrapped => "表の端まで探して、反対の端から続けて見つけました",
        FindNotice::NotFound => "見つかりませんでした",
        FindNotice::Stopped => "探すのをやめました",
        FindNotice::Failed => "ファイルを読めなかったので、探すのをやめました",
        FindNotice::NothingToRepeat => "続けて探すものがありません（Ctrl+F で探す）",
        FindNotice::BrokenPattern => {
            "正規表現の式が読めないので探しませんでした（Alt+R で文字どおりに）"
        }
        FindNotice::EditedStructure => "未保存の変更があります。保存後に検査し直します",
        FindNotice::NoRagged => "該当する行は見つかりませんでした",
        FindNotice::NoShape => "見出しの列数を確定できないため、列の数を比べられません",
        FindNotice::NoUnclosedQuote => {
            "閉じていない引用符は見つかっていません（索引を作り終えると分かります）"
        }
    })
}

/// 置換の知らせ。
fn replace_status(notice: ReplaceNotice) -> String {
    match notice {
        ReplaceNotice::Replaced { cells, skipped } => format!(
            "{} セルを置き換えました{}（Ctrl+Z で戻す）",
            group_digits(u64::try_from(cells).unwrap_or(u64::MAX)),
            skipped_note(skipped)
        ),
        ReplaceNotice::NothingToReplace { skipped } => {
            format!("置き換えるセルがありませんでした{}", skipped_note(skipped))
        }
        ReplaceNotice::TooMany => {
            String::from("100 万セルを越えるので置き換えませんでした（範囲や条件を狭めてください）")
        }
        ReplaceNotice::Changed => String::from(
            "数えている間に表が変わったので置き換えませんでした（もう一度数えてください）",
        ),
        ReplaceNotice::Stopped => String::from("置き換えるのをやめました"),
        ReplaceNotice::Failed => {
            String::from("ファイルを読めなかったので、置き換えるのをやめました")
        }
    }
}

/// 全部の置換が 1 MiB で切り詰めたレコードを飛ばしたなら、その数（無ければ空）。
pub(crate) fn skipped_note(skipped: u64) -> String {
    if skipped == 0 {
        return String::new();
    }
    format!(
        "・1 MiB で切り詰めた {} 行は値の全体が見えないので飛ばしました",
        group_digits(skipped)
    )
}

/// 表への貼り付けの知らせ。
fn paste_status(notice: PasteNotice) -> String {
    match notice {
        PasteNotice::Pasted {
            rows,
            columns,
            added_rows,
            added_columns,
            moved,
        } => pasted_status(rows, columns, (added_rows, added_columns), moved),
        PasteNotice::Cut { rows, columns } => format!(
            "{} 行 × {columns} 列を切り取りました（貼るまで元は残ります・Esc でやめる）",
            group_digits(rows)
        ),
        PasteNotice::Unread => {
            String::from("貼る所の行をファイルから読めなかったので貼りませんでした")
        }
        PasteNotice::CutManyRanges => {
            String::from("離れた範囲は切り取れません（1 つの範囲を選んでください）")
        }
        PasteNotice::TooLarge => {
            String::from("貼り付けが大きすぎるので貼りませんでした（100 万セル・64 MiB まで）")
        }
        PasteNotice::AwaitIndex => String::from(
            "表の終わりを越えるかもしれないので、行を数え終えてから貼ってください（今は見えている所までしか数えていません）",
        ),
    }
}

/// 貼った（切り取りなら動かした）知らせ。表の端を越えて足した行と列があれば添える。
fn pasted_status(
    rows: u64,
    columns: usize,
    (added_rows, added_columns): (u64, usize),
    moved: bool,
) -> String {
    let verb = if moved {
        "動かしました"
    } else {
        "貼りました"
    };
    let shape = format!("{} 行 × {columns} 列を{verb}", group_digits(rows));
    match (added_rows, added_columns) {
        (0, 0) => shape,
        (0, added) => format!("{shape}（{added} 列を足しました）"),
        (added, 0) => format!("{shape}（{} 行を足しました）", group_digits(added)),
        (rows_added, columns_added) => format!(
            "{shape}（{} 行と {columns_added} 列を足しました）",
            group_digits(rows_added)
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

/// [`index_status`] を、閉じない引用符の読み方 `unclosed` で。規則の正本（終わりまでが 1 つのセル）で読んでいれば、閉じない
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

/// 読み取り専用の知らせ（EDIT-13・GitHub Issue #238）。
const fn read_only_status(notice: ReadOnlyNotice) -> &'static str {
    match notice {
        ReadOnlyNotice::On => "読み取り専用にしました（表を変える操作はしません）",
        ReadOnlyNotice::Off => "読み取り専用を外しました",
        ReadOnlyNotice::Refused => {
            "読み取り専用です。直すには Ctrl+Shift+P の「読み取り専用を切り替える」で外します"
        }
        ReadOnlyNotice::OpenedLocked => {
            "ほかのアプリ（Excel など）が開いているので、読み取り専用で開きました"
        }
        ReadOnlyNotice::OpenedDenied => "書き込みの権限が無いので、読み取り専用で開きました",
    }
}

/// ファイルを選ぶ画面が無いときの知らせ（X11・GitHub Issue #344）。
const NO_FILE_CHOOSER: &str = "ここではファイルを選ぶ画面が出せません。開くファイルは窓に落とすか、起動のときに渡してください";

/// 見出しが無い表で名前を直そうとしたときの案内。
const NO_HEADER_TO_RENAME: &str =
    "見出しの行が無いので、列の名前を直せません（パレットの「見出しの行を選ぶ…」で決められます）";

/// 知らせの文言。
#[must_use]
pub fn notice_status(notice: Notice) -> String {
    match notice {
        Notice::Copied { rows, columns, cut } => copied_status(rows, columns, cut),
        Notice::TooLargeToCopy => String::from("選択が大きすぎるのでコピーしませんでした"),
        Notice::LooksBinary => String::from("文字のファイルではないようです（NUL のバイトがある）"),
        Notice::RangesNotAligned => String::from(RANGES_NOT_ALIGNED),
        Notice::CopyAwaitsIndex => String::from(
            "ファイルの終わりまでの行を数え終えてからコピーしてください（索引を作っています）",
        ),
        Notice::CopyFailed => String::from("クリップボードへコピーできませんでした"),
        Notice::NothingToCopy => String::from("コピーする行がありません"),
        Notice::Zoom(level) => format!("文字の大きさ {}%", level.percent()),
        Notice::ReadingMemory(memory) => reading_memory_status(memory),
        Notice::SettingsUnsaved => {
            String::from("設定を保存できませんでした（この起動の間だけ有効）")
        }
        Notice::Theme { name, position } => theme_status(name, position),
        Notice::Language { shown, choice } => language_status(shown, choice),
        Notice::Frozen { columns: 0 } => String::from("列の固定を外しました"),
        Notice::Frozen { columns } => {
            format!("左の {columns} 列を固定しました（横に動いても残ります）")
        }
        saved @ Notice::Saved { .. } => saved_status(saved),
        Notice::Undone(cells) => format!("元に戻しました（{cells} セル）"),
        Notice::Redone(cells) => format!("やり直しました（{cells} セル）"),
        Notice::NothingToUndo => String::from("元に戻すものがありません"),
        Notice::NothingToRedo => String::from("やり直すものがありません"),
        Notice::NothingToSave => String::from("変えた所が無いので保存しませんでした"),
        Notice::StillSaving => String::from("保存しています。終わるまで直せません"),
        Notice::SaveFailed(problem) => save_problem_status(problem),
        Notice::NewWindowFailed => String::from("新しい表の窓を開けませんでした"),
        Notice::NoFileChooser => String::from(NO_FILE_CHOOSER),
        Notice::ReadOnly(read_only) => String::from(read_only_status(read_only)),
        Notice::Paste(paste) => paste_status(paste),
        Notice::Find(find) => find_status(find),
        Notice::Replace(replace) => replace_status(replace),
        Notice::ReopenFailed => {
            String::from("保存しました。開き直せなかったので、表示は保存の前のままです")
        }
        Notice::ReadingNeedsFile => {
            String::from("新しい表は読み方を変えられません（名前を付けて保存してから）")
        }
        Notice::ReadingNeedsSave => {
            String::from("変えた所がある間は読み方を変えられません（先に Ctrl+S で保存）")
        }
        Notice::Record(notice) => crate::record_text::record_message(notice),
        Notice::EditCut => String::from(
            "1 MiB で切り詰めた行のセルは直せません（行の全体を読めないので、保存で元に戻せない）",
        ),
        Notice::Rows(rows) => rows_status(rows),
        Notice::Columns(columns) => columns_status(columns),
        Notice::EditMissingCell => String::from("この行には、この列のセルがありません"),
        Notice::NoHeaderToRename => String::from(NO_HEADER_TO_RENAME),
        Notice::ReadingUnsure(doubt) => reading_unsure_status(doubt),
        Notice::Unrepresentable(found) => unrepresentable_status(found),
        Notice::Export(export) => export_status(export),
        Notice::Outside(outside) => outside_status(outside),
        Notice::Trim(trimmed) => trim_status(trimmed),
    }
}

/// 配色の名前とカタログ内の位置。
fn theme_status(name: &str, position: usize) -> String {
    format!(
        "配色 {name}（{} / {}）",
        position.saturating_add(1),
        nene_ledger_core::theme_catalog::COUNT
    )
}

/// 読み方の記憶の失敗。原本の操作の成否とは区別する。
fn reading_memory_status(memory: crate::reading_memory_notice::ReadingMemoryNotice) -> String {
    use crate::reading_memory_notice::ReadingMemoryNotice;
    String::from(match memory {
        ReadingMemoryNotice::Changed => {
            "原本が変わったため、記憶した読み方を使わず自動判別しました"
        }
        ReadingMemoryNotice::Unavailable => {
            "読み方の記憶を読めなかったため、自動判別しました（設定は変更しません）"
        }
        ReadingMemoryNotice::Unsaved => "読み方を記憶できませんでした（表の操作は完了しています）",
    })
}

/// 文字コードで表せない字があって保存できなかった文言（どのセルか・その字のセルの数・GitHub Issue #393）。
fn unrepresentable_status(found: UnrepresentableNotice) -> String {
    let others = if found.cells > 1 {
        format!("この字のセル {} · ", group_digits(found.cells))
    } else {
        String::new()
    };
    format!(
        "{} の「{}」U+{:04X} は {} で表せないので保存できませんでした（{others}直してから Ctrl+S · 直した値は残っています）",
        cursor_status(Language::Japanese, found.line, found.column),
        found.character,
        u32::from(found.character),
        encoding_name(found.encoding)
    )
}

/// 行の後ろの余計なセルを消した文言（GitHub Issue #413）。
fn trim_status(trimmed: Option<usize>) -> String {
    match trimmed {
        None => String::from("見出しの列数を確定できないため、余計なセルを比べられません"),
        Some(0) => String::from("この行に見出しより後ろのセルはありません"),
        Some(cells) => format!(
            "見出しより後ろのセル {cells} 個を消しました（Ctrl+Z で戻す · 保存で行が短くなります）"
        ),
    }
}

/// 保存した文言。書き換えたセルの数と、書いた読み方（開いたときのまま）を言う（GitHub Issue #397）。
fn saved_status(notice: Notice) -> String {
    let Notice::Saved {
        cells,
        arranged,
        format,
    } = notice
    else {
        return String::from("保存しました");
    };
    let rows = if arranged {
        " · 行と列の並びも"
    } else {
        ""
    };
    format!(
        "保存しました（{} セル{rows} · {} のまま）",
        group_digits(cells),
        format_status(Language::Japanese, format)
    )
}

/// 文字コードと方言の曖昧さを、同じ通知で示す。
fn reading_unsure_status(doubt: ReadingDoubt) -> String {
    match doubt {
        ReadingDoubt::Encoding(encoding) => encoding_unsure_status(encoding),
        ReadingDoubt::Dialect {
            top,
            rival,
            encoding,
        } => match encoding {
            // 両方の長い説明を連結すると、状態行の端で入口が切れる。候補の詳細は既存の試読画面で示す。
            Some(encoding) => format!(
                "文字コード・方言に確信なし（{} で開いた）· Ctrl+Shift+P →「文字コード」/「判別」",
                encoding_name(encoding)
            ),
            None => dialect_unsure_status(top, rival),
        },
    }
}

/// 文字コードの候補は既存の試読パレットで選ぶ。フォールバック順を、競った候補とは言わない（ADR 0015）。
fn encoding_unsure_status(encoding: TextEncoding) -> String {
    format!(
        "文字コードに確信なし（{} で開いた）· Ctrl+Shift+P →「文字コード」で選び直す",
        encoding_name(encoding)
    )
}

/// 判別に確信が無いときの文言（GitHub Issue #381）。区切りが同じなら区切りは疑わせず、引用の読み方の迷いとして言う。
fn dialect_unsure_status(top: Dialect, rival: Option<Dialect>) -> String {
    let opened = dialect_name(top);
    match rival {
        Some(other) if other.delimiter() == top.delimiter() => format!(
            "{}は確か。引用の読み方が決まらない（{} で開いた・{} もありうる）· {DIALECT_ROUTE}",
            delimiter_name(Language::Japanese, top.delimiter().byte()),
            quoting_short_name(Language::Japanese, top.quoting(), top.quote()),
            quoting_short_name(Language::Japanese, other.quoting(), other.quote())
        ),
        Some(other) => format!(
            "判別に確信なし（{opened} で開いた・{} もありうる）· {DIALECT_ROUTE}",
            dialect_name(other)
        ),
        None => format!("判別に確信なし（{opened} で開いた）· {DIALECT_ROUTE}"),
    }
}

/// 判別の候補から選び直す入口（パレットは漢字でも引ける・ChooseDialect）。
const DIALECT_ROUTE: &str = "選び直すのは Ctrl+Shift+P →「判別」";

/// 方言の短い名前（区切り・引用の読み方）。
fn dialect_name(dialect: Dialect) -> String {
    format!(
        "{}・{}",
        delimiter_name(Language::Japanese, dialect.delimiter().byte()),
        quoting_short_name(Language::Japanese, dialect.quoting(), dialect.quote())
    )
}

/// コピーした知らせの文言（`cut` は 1 MiB で切り詰めた行の数）。
fn copied_status(rows: u64, columns: usize, cut: u64) -> String {
    if cut == 0 {
        format!("{} 行 × {} 列をコピーしました", group_digits(rows), columns)
    } else {
        format!(
            "{} 行 × {} 列をコピーしました（うち {} 行は 1 MiB で切り詰めた値）",
            group_digits(rows),
            columns,
            group_digits(cut)
        )
    }
}

/// 行の足し消しの知らせの文言。
fn rows_status(notice: RowsNotice) -> String {
    match notice {
        RowsNotice::Inserted(rows) => format!("{} 行を足しました", group_digits(rows)),
        RowsNotice::Duplicated(rows) => {
            format!("{} 行を複製しました（Ctrl+Z で戻す）", group_digits(rows))
        }
        RowsNotice::Moved(rows) => {
            format!("{} 行を移しました（Ctrl+Z で戻す）", group_digits(rows))
        }
        RowsNotice::Removed(rows) => {
            format!("{} 行を消しました（Ctrl+Z で戻す）", group_digits(rows))
        }
        RowsNotice::Undone(rows) => format!("元に戻しました（{} 行）", group_digits(rows)),
        RowsNotice::Redone(rows) => format!("やり直しました（{} 行）", group_digits(rows)),
        RowsNotice::Unread => String::from("行を読めなかったので、操作を中止しました"),
        RowsNotice::TooMany => format!(
            "行が多すぎるため、この操作はできません（{} 行まで）",
            group_digits(MAX_COPY_ROWS)
        ),
        RowsNotice::AwaitIndex => {
            String::from("表の末尾は、行の数が分かってから扱えます（索引を作っています）")
        }
    }
}

/// 列の足し消しの知らせの文言。
fn columns_status(notice: ColumnsNotice) -> String {
    match notice {
        ColumnsNotice::Inserted(columns) => format!("{columns} 列を足しました"),
        ColumnsNotice::Removed(columns) => format!("{columns} 列を消しました（Ctrl+Z で戻す）"),
        ColumnsNotice::Undone(columns) => format!("元に戻しました（{columns} 列）"),
        ColumnsNotice::Redone(columns) => format!("やり直しました（{columns} 列）"),
        ColumnsNotice::Reordered => String::from(
            "入れ替えた列が離れているので足し消しできません（先に「列の並びを元に戻す」）",
        ),
        ColumnsNotice::KeepOne => String::from("すべての列は消せません"),
        ColumnsNotice::Moved(columns) => format!("{columns} 列を移しました（Ctrl+Z で戻す）"),
        ColumnsNotice::Duplicated(columns) => {
            format!("{columns} 列を複製しました（Ctrl+Z で戻す）")
        }
        ColumnsNotice::AwaitIndex => String::from(
            "列の複製・分割・結合は、行の数が分かってからできます（索引を作っています）",
        ),
        ColumnsNotice::Split(columns) => {
            format!(
                "列を分けて、右に {columns} 列を足しました（元の列は残っています · Ctrl+Z で戻す）"
            )
        }
        ColumnsNotice::Joined(columns) => {
            format!(
                "{columns} 列をつないで、右に 1 列を足しました（元の列は残っています · Ctrl+Z で戻す）"
            )
        }
        ColumnsNotice::SplitNeedsOne => {
            String::from("分けるのは 1 列だけです（列を 1 つ選んでください）")
        }
        ColumnsNotice::JoinNeedsTwo => String::from(
            "つなぐ列を、続けて 2 列以上選んでください（列の見出しを押してから Shift を押しながら隣を押す）",
        ),
        ColumnsNotice::UnreadableSplit => String::from(
            "分け方を読めません（区切りの字を打つ · 正規表現は切れる式 · 固定幅は 3,5 のように）",
        ),
        ColumnsNotice::NothingSplits => {
            String::from("その分け方では、どの行の値も分かれません（列は足していません）")
        }
    }
}

/// バイト数 `bytes` を、人が比べやすい単位で（1,024 の倍数・小数 1 桁。空きの知らせで要る量と並べる）。
fn size_status(bytes: u64) -> String {
    const UNITS: [(&str, u64); 3] = [("GB", 1 << 30), ("MB", 1 << 20), ("KB", 1 << 10)];
    UNITS
        .into_iter()
        .find(|&(_, unit)| bytes >= unit)
        .map_or_else(
            || format!("{bytes} バイト"),
            |(name, unit)| {
                let tenths = bytes.saturating_mul(10) / unit;
                format!("{}.{} {name}", group_digits(tenths / 10), tenths % 10)
            },
        )
}

/// 外からの変更と読み直しの知らせの文言（ADR 0039）。何が起きて、何をすればよいかを言う（FR-023）。
#[must_use]
pub fn outside_status(notice: OutsideNotice) -> String {
    let text = match notice {
        OutsideNotice::Stale {
            change: OutsideChange::Changed,
            edited: false,
        } => "ファイルが外で変わりました · F5 で読み直す",
        OutsideNotice::Stale {
            change: OutsideChange::Changed,
            edited: true,
        } => "ファイルが外で変わりました · 直した値は残っています · 捨てて読み直すなら F5",
        OutsideNotice::Stale {
            change: OutsideChange::Missing,
            edited: false,
        } => "ファイルが見つかりません（消されたか動かされました）· 戻したら F5 で読み直す",
        OutsideNotice::Stale {
            change: OutsideChange::Missing,
            edited: true,
        } => "ファイルが見つかりません（消されたか動かされました）· 直した値は残っています",
        OutsideNotice::DiscardToReload => {
            "直した値を捨てて読み直すなら、もう一度 F5（ほかのキーでやめる）"
        }
        OutsideNotice::Reloaded => "読み直しました（読み方は同じ）",
        OutsideNotice::ReloadFailed => {
            "読み直せませんでした（ファイルを開けません）。表は前のままです"
        }
        OutsideNotice::NothingToReload => "新しい表には、読み直すファイルがありません",
    };
    String::from(text)
}

/// 離れた範囲をコピーできなかった文言。
const RANGES_NOT_ALIGNED: &str = "離れた範囲は、行か列が揃っていないとコピーできません";

/// 書き出しの知らせの文言（ADR 0036）。今のファイルと書き換えは変えていないことを、失敗のときに添える。
fn export_status(notice: ExportNotice) -> String {
    match notice {
        ExportNotice::Written(format) => {
            format!(
                "書き出しました（{}） · 今のファイルはそのままです",
                format.describe()
            )
        }
        ExportNotice::Busy => String::from("書き出しています。終わるまで直せません"),
        ExportNotice::Unrepresentable { encoding, cells } => format!(
            "{} で表せない字のセルが {} 個あるので、書き出しませんでした（最初のセルへ移りました）",
            encoding_name(encoding),
            group_digits(cells)
        ),
        ExportNotice::SameFile => String::from(
            "書き出す先が今のファイルと同じです。別の名前を選んでください（書き出していません）",
        ),
        ExportNotice::Failed(problem) => export_problem_status(problem),
    }
}

/// 書き出せなかった理由の文言。
fn export_problem_status(problem: SaveProblem) -> String {
    match problem {
        SaveProblem::Cancelled => String::from("書き出しをやめました。書き出す先は作っていません"),
        SaveProblem::NoSpace { needed, free } => format!(
            "書き出す先の空きが足りないので、書き出しませんでした（要る {}・空き {}）",
            size_status(needed),
            size_status(free)
        ),
        SaveProblem::Locked => String::from(
            "書き出す先をほかのアプリが開いているので、書き出せませんでした（閉じてからもう一度）",
        ),
        SaveProblem::ChangedOutside => {
            String::from("書き出しの間にファイルが外で変わったので、書き出しをやめました")
        }
        SaveProblem::Unplannable => {
            String::from("読めない行か長すぎる行があるので、書き出せませんでした")
        }
        SaveProblem::Unrepresentable(_)
        | SaveProblem::HardLinked
        | SaveProblem::Interrupted
        | SaveProblem::Untitled
        | SaveProblem::Other => String::from("書き出せませんでした"),
    }
}

/// 保存できなかった理由の文言。書き換えは残っていることを添える。
fn save_problem_status(problem: SaveProblem) -> String {
    let reason = match problem {
        SaveProblem::ChangedOutside => {
            String::from("開いた後にほかのアプリがファイルを変えたので、上書きしませんでした")
        }
        SaveProblem::Locked => {
            String::from("ほかのアプリがファイルを開いているので保存できませんでした")
        }
        SaveProblem::Unrepresentable(character) => {
            format!("「{character}」はファイルの文字コードで表せないので保存できませんでした")
        }
        SaveProblem::HardLinked => {
            String::from("ハードリンクのあるファイルなので保存しませんでした")
        }
        SaveProblem::NoSpace { needed, free } => format!(
            "保存先の空きが足りないので保存しませんでした（要る {}・空き {}）",
            size_status(needed),
            size_status(free)
        ),
        SaveProblem::Interrupted => String::from(
            "置き換えが途中で止まりました。新しい内容は同じフォルダの .nene-ledger-*.tmp に残しました",
        ),
        SaveProblem::Unplannable => String::from("書き換えた行を読めないので保存できませんでした"),
        SaveProblem::Cancelled => String::from("保存をやめました。ファイルは元のままです"),
        SaveProblem::Untitled => String::from(
            "新しい表にはまだファイルがありません。Ctrl+Shift+S で名前を付けて保存します",
        ),
        SaveProblem::Other => String::from("保存できませんでした"),
    };
    // ほかのアプリが開いているなら、どうすればよいか（閉じてからもう一度・別名で保存）を添える（ADR 0025 の施主の判断 3
    // 「再試行・別名で保存・やめるを選ばせる」・FILE-04・GitHub Issue #336）。
    match problem {
        SaveProblem::Locked => {
            format!("{reason}（直した値は残っています · 閉じてから Ctrl+S · 別名は Ctrl+Shift+S）")
        }
        SaveProblem::ChangedOutside
        | SaveProblem::Unrepresentable(_)
        | SaveProblem::HardLinked
        | SaveProblem::NoSpace { .. }
        | SaveProblem::Interrupted
        | SaveProblem::Unplannable
        | SaveProblem::Cancelled
        | SaveProblem::Untitled
        | SaveProblem::Other => format!("{reason}（直した値は残っています）"),
    }
}

/// 選んだ範囲の集計の文言。出さないなら `None`。数として読めないセルの数は必ず出す。
#[must_use]
pub fn totals_status(totals: SelectionTotals) -> Option<String> {
    match totals {
        SelectionTotals::Hidden => None,
        SelectionTotals::Counted(stats) => Some(stats_status(stats)),
        SelectionTotals::Counting(progress) => Some(format!(
            "合計を計算しています {}%（Esc で止める）",
            progress.percent()
        )),
        SelectionTotals::Stopped => Some(String::from("合計を止めました")),
        SelectionTotals::Failed => Some(String::from("合計を出せませんでした")),
        SelectionTotals::Truncated => {
            Some(String::from("長い行の全体を読めないため、合計を出せません"))
        }
    }
}

/// 範囲に列の数が見出しと違う行があるときの、集計の頭の言葉（状態の行はこれで始まる集計を注意の色にする・GitHub Issue #329）。
pub const RAGGED_TOTALS: &str = "列の数が違う行";

/// 数えた集計の文言（件数 · 合計 · 平均 · 記号や指数を読んだ数 · 数でない）。数が 1 つも無ければ合計と平均を出さない。
fn stats_status(stats: SelectionStats) -> String {
    let mut parts = alloc::vec::Vec::new();
    // 列の数が見出しと違う行が範囲にあれば、ずれた値を足しているかもしれないので頭に言う（GitHub Issue #329）。
    if stats.ragged_rows() > 0 {
        parts.push(format!(
            "{RAGGED_TOTALS} {} を含む",
            group_digits(stats.ragged_rows())
        ));
    }
    parts.push(format!("件数 {}", group_digits(stats.cells())));
    if stats.numbers() > 0 {
        let sum = stats
            .sum()
            .map_or_else(|| String::from("桁あふれ"), decimal_status);
        parts.push(format!("合計 {sum}"));
        parts.extend(
            stats
                .average()
                .map(|average| format!("平均 {}", decimal_status(average))),
        );
        // 数が 2 つ以上で、すべて同じでなければ最小〜最大（外れ値や桁の違いに気づく・GitHub Issue #389）。
        let spread = stats
            .extremes()
            .filter(|&(low, high)| low.checked_cmp(high) != Some(core::cmp::Ordering::Equal));
        parts.extend(
            spread.map(|(low, high)| {
                format!("範囲 {}〜{}", decimal_status(low), decimal_status(high))
            }),
        );
    }
    // 書き方を読み替えて数にしたセルがあれば、その数を添える（¥・桁区切り・指数・全角など・GitHub Issue #319）。
    if stats.rewritten() > 0 {
        parts.push(format!(
            "記号や指数を読んだ {}",
            group_digits(stats.rewritten())
        ));
    }
    parts.push(format!("数でない {}", group_digits(stats.not_numbers())));
    // 空のセルがあれば数える（欠損に気づく・GitHub Issue #389）。
    if stats.empties() > 0 {
        parts.push(format!("空 {}", group_digits(stats.empties())));
    }
    parts.join(" · ")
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
            totals_status(SelectionTotals::Counted(stats_of(&[
                "0012", "¥3", "1.5e3", "1"
            ])))
            .as_deref(),
            Some(
                "件数 4 · 合計 1,516 · 平均 379 · 範囲 1〜1,500 · 記号や指数を読んだ 2 · 数でない 0"
            )
        );
        assert_eq!(
            totals_status(SelectionTotals::Counted(stats_of(&["0012", "-3.5"]))).as_deref(),
            Some("件数 2 · 合計 8.5 · 平均 4.25 · 範囲 -3.5〜12 · 数でない 0")
        );
    }

    /// 範囲の空のセルを数え、数の最小〜最大を添える。すべて同じ数なら範囲は言わない（GitHub Issue #389）。
    #[test]
    fn totals_count_empty_cells_and_show_the_spread() {
        assert_eq!(
            totals_status(SelectionTotals::Counted(stats_of(&["1", "", "30", ""]))).as_deref(),
            Some("件数 2 · 合計 31 · 平均 15.5 · 範囲 1〜30 · 数でない 0 · 空 2")
        );
        assert_eq!(
            totals_status(SelectionTotals::Counted(stats_of(&["5", "5.0"]))).as_deref(),
            Some("件数 2 · 合計 10.0 · 平均 5 · 数でない 0")
        );
    }

    /// 範囲に列の数が見出しと違う行があれば、集計の頭にその数を言う（GitHub Issue #329）。
    #[test]
    fn totals_say_first_that_rows_with_another_number_of_cells_are_included() {
        let mut stats = stats_of(&["1", "2"]);
        stats.add_shape(3, 3);
        assert!(
            !totals_status(SelectionTotals::Counted(stats))
                .unwrap()
                .starts_with(RAGGED_TOTALS)
        );
        stats.add_shape(4, 3);
        stats.add_shape(2, 3);
        assert_eq!(
            totals_status(SelectionTotals::Counted(stats)).as_deref(),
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
            notice_status(Notice::SaveFailed(SaveProblem::Locked)),
            "ほかのアプリがファイルを開いているので保存できませんでした（直した値は残っています · 閉じてから Ctrl+S · 別名は Ctrl+Shift+S）"
        );
        assert_eq!(
            notice_status(Notice::SaveFailed(SaveProblem::NoSpace {
                needed: 1_288_490_189,
                free: 314_572_800
            })),
            "保存先の空きが足りないので保存しませんでした（要る 1.2 GB・空き 300.0 MB）（直した値は残っています）"
        );
        assert_eq!(size_status(900), "900 バイト");
        assert_eq!(size_status(2_048), "2.0 KB");
        assert_eq!(
            notice_status(Notice::SaveFailed(SaveProblem::Other)),
            "保存できませんでした（直した値は残っています）"
        );
    }

    #[test]
    fn totals_show_the_count_of_cells_that_are_not_numbers() {
        assert_eq!(totals_status(SelectionTotals::Hidden), None);
        assert_eq!(
            totals_status(SelectionTotals::Counted(stats_of(&["1000.5", "2", "x"]))).as_deref(),
            Some("件数 3 · 合計 1,002.5 · 平均 501.25 · 範囲 2〜1,000.5 · 数でない 1")
        );
        assert_eq!(
            totals_status(SelectionTotals::Counted(stats_of(&["a", "b"]))).as_deref(),
            Some("件数 2 · 数でない 2")
        );
        let huge = "9".repeat(38);
        assert_eq!(
            totals_status(SelectionTotals::Counted(stats_of(&[&huge, &huge]))).as_deref(),
            Some("件数 2 · 合計 桁あふれ · 数でない 0")
        );
        let counting = SelectionTotals::Counting(JobProgress::new(37, 100, None));
        assert_eq!(
            totals_status(counting).as_deref(),
            Some("合計を計算しています 37%（Esc で止める）")
        );
        assert_eq!(
            totals_status(SelectionTotals::Stopped).as_deref(),
            Some("合計を止めました")
        );
        assert_eq!(
            totals_status(SelectionTotals::Failed).as_deref(),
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
            "索引を止めています（30% まで）"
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
            "索引を中止しました"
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
            line.contains("カンマ区切り · 閉じない引用符は文字 · "),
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
            "4 行 · 3 行目の閉じない引用符を文字として読んでいます"
        );
    }

    #[test]
    fn an_unclosed_quote_read_as_text_says_so_instead_of_pointing_at_the_last_row() {
        let unclosed = JobState::Finished(IndexSummary::new(4, Some(27)));
        assert_eq!(
            reading_index_status(Language::Japanese, unclosed, None, UnclosedQuote::Literal),
            "4 行 · 27 バイト目の閉じない引用符を文字として読んでいます"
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
            "UTF-8 · タブ区切り · 引用なし · LF"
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
            notice_status(Notice::CopyAwaitsIndex),
            "ファイルの終わりまでの行を数え終えてからコピーしてください（索引を作っています）"
        );
        assert_eq!(
            notice_status(Notice::NothingToCopy),
            "コピーする行がありません"
        );
    }

    #[test]
    fn notices_have_lines() {
        assert_eq!(
            notice_status(Notice::Copied {
                rows: 12_345,
                columns: 3,
                cut: 0
            }),
            "12,345 行 × 3 列をコピーしました"
        );
        assert_eq!(
            notice_status(Notice::Copied {
                rows: 10,
                columns: 2,
                cut: 1
            }),
            "10 行 × 2 列をコピーしました（うち 1 行は 1 MiB で切り詰めた値）"
        );
        assert_eq!(
            notice_status(Notice::Theme {
                name: "neutral-light",
                position: 1
            }),
            "配色 neutral-light（2 / 125）"
        );
        assert_eq!(
            notice_status(Notice::Zoom(crate::zoom_level::ZoomLevel::hundred())),
            "文字の大きさ 100%"
        );
        assert_eq!(
            notice_status(Notice::SettingsUnsaved),
            "設定を保存できませんでした（この起動の間だけ有効）"
        );
        assert_eq!(
            notice_status(Notice::TooLargeToCopy),
            "選択が大きすぎるのでコピーしませんでした"
        );
        assert_eq!(
            notice_status(Notice::Frozen { columns: 2 }),
            "左の 2 列を固定しました（横に動いても残ります）"
        );
        assert_eq!(
            notice_status(Notice::Frozen { columns: 0 }),
            "列の固定を外しました"
        );
    }

    /// 文字コードで表せない字は、どのセルかとその字のセルの数を言う（GitHub Issue #393）。
    #[test]
    fn an_unrepresentable_character_is_placed() {
        let notice = |cells| {
            notice_status(Notice::Unrepresentable(UnrepresentableNotice {
                character: '𠮷',
                encoding: TextEncoding::ShiftJis,
                line: 4,
                column: 1,
                cells,
            }))
        };
        assert_eq!(
            notice(3),
            "5 行目 · 2 列目 の「𠮷」U+20BB7 は Shift_JIS（CP932） で表せないので保存できませんでした（この字のセル 3 · 直してから Ctrl+S · 直した値は残っています）"
        );
        assert!(!notice(1).contains("この字のセル"));
    }

    #[test]
    fn encoding_uncertainty_names_the_opened_encoding_and_picker() {
        assert_eq!(
            notice_status(Notice::ReadingUnsure(ReadingDoubt::Encoding(
                TextEncoding::ShiftJis
            ))),
            "文字コードに確信なし（Shift_JIS（CP932） で開いた）· Ctrl+Shift+P →「文字コード」で選び直す"
        );
        let message = notice_status(Notice::ReadingUnsure(ReadingDoubt::Dialect {
            top: Dialect::rfc4180(),
            rival: None,
            encoding: Some(TextEncoding::EucJp),
        }));
        assert!(message.contains("EUC-JP で開いた"));
        assert!(message.contains("→「文字コード」"));
        assert!(message.contains("/「判別」"));
        assert!(message.starts_with("文字コード・方言に確信なし"));
    }

    /// 判別に確信が無い知らせは、迷った 2 つの読み方の名前を出す（GitHub Issue #381）。
    #[test]
    fn an_unsure_detection_names_both_readings() {
        assert_eq!(
            notice_status(Notice::ReadingUnsure(ReadingDoubt::Dialect {
                encoding: None,
                top: Dialect::new(Delimiter::COMMA, Quoting::Doubled, b'"').unwrap(),
                rival: Some(
                    Dialect::new(Delimiter::new(b';').unwrap(), Quoting::Doubled, b'"').unwrap()
                ),
            })),
            "判別に確信なし（カンマ区切り・\"\" で引用符（RFC 4180） で開いた・セミコロン区切り・\"\" で引用符（RFC 4180） もありうる）· 選び直すのは Ctrl+Shift+P →「判別」"
        );
        // 区切りが同じなら区切りは疑わせない（GitHub Issue #381）。
        assert_eq!(
            notice_status(Notice::ReadingUnsure(ReadingDoubt::Dialect {
                encoding: None,
                top: Dialect::new(Delimiter::TAB, Quoting::Doubled, b'"').unwrap(),
                rival: Some(Dialect::new(Delimiter::TAB, Quoting::Backslash, b'"').unwrap()),
            })),
            "タブ区切りは確か。引用の読み方が決まらない（\"\" で引用符（RFC 4180） で開いた・\\ で逃がす もありうる）· 選び直すのは Ctrl+Shift+P →「判別」"
        );
        assert_eq!(
            notice_status(Notice::ReadingUnsure(ReadingDoubt::Dialect {
                encoding: None,
                top: Dialect::new(Delimiter::TAB, Quoting::Doubled, b'"').unwrap(),
                rival: None,
            })),
            "判別に確信なし（タブ区切り・\"\" で引用符（RFC 4180） で開いた）· 選び直すのは Ctrl+Shift+P →「判別」"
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
        let notice = |shown, choice| notice_status(Notice::Language { shown, choice });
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
}
