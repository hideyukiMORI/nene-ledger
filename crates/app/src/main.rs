//! `NeNe Ledger` の合成ルート。引数のファイルを開き、読み取り（scan）と画面（ui）を結ぶ。
//!
//! 🔴 端末への出力・引数・終了コードを扱ってよい唯一の場所（ARC-006・RS-014）。判断は持たない。
//! Windows の exe はコンソールを出さない GUI の形で、失敗はメッセージの窓で知らせる（Issue #56）。

#![cfg_attr(windows, windows_subsystem = "windows")]

mod check_compare_task;
mod check_files;
mod check_split_output;
mod check_split_record;
mod check_split_task;
mod dialect_doubt;
mod divider_pointer;
mod dumping;
mod encoding_candidates;
mod encoding_inspection;
mod encoding_snapshot;
mod exporting;
mod failure_text;
mod file_locations;
#[cfg(test)]
mod find_cancellation_tests;
mod find_fold;
mod finding;
mod finishing_job;
mod focus_follow;
mod formula_files;
mod group_output;
mod group_task;
mod guessed;
mod match_output;
mod match_rule_file;
mod open_failure;
mod open_palette;
mod opening;
mod other_pane;
mod pane_pair;
mod preferences;
mod prepared_edits;
mod procedure_file;
mod procedure_run;
mod reader;
mod reading_memory;
mod replace_fold;
mod rows;
mod save_request;
mod saving;
mod scan_bytes;
mod scan_lookup;
mod source_guard;
mod structure_fold;
mod structure_inspection;
#[cfg(test)]
mod structure_tests;
mod table_match;
mod totals_fold;
mod viewer;
mod workers;
mod write_destination;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use nene_ledger_application::about_line::AboutLine;
use nene_ledger_application::file_stamp::FileStamp;
use nene_ledger_application::theme_state::ThemeState;
use nene_ledger_core::failure_save_word::FailureSaveWord;
use nene_ledger_core::failure_start_word::FailureStartWord;
use nene_ledger_core::language::Language;
use nene_ledger_scan::source::Source;

use crate::open_failure::OpenFailure;

fn main() -> ExitCode {
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    // 版を書いて終わる（`Cargo.toml` の版・ADR 0032・DEVELOPMENT_WORKFLOW 第 10 節）。
    if let [flag] = arguments.as_slice()
        && flag == "--version"
    {
        return version_command();
    }
    if let [flag, file] = arguments.as_slice()
        && flag == "--dump"
    {
        return dump_command(&PathBuf::from(file));
    }
    // 測定用: 頭から探し、最初に当たったセルを書く（ADR 0030 の決定 4・QLT-014）。見つからなければ終了コード 1。
    if let [flag, text, file] = arguments.as_slice()
        && flag == "--find"
    {
        return find_command(&text.to_string_lossy(), &PathBuf::from(file));
    }
    // 測定用: 開いて何も変えずに保存する（KEEP-02 の往復の実測・BIG-14・GitHub Issue #58）。
    if let [flag, file] = arguments.as_slice()
        && flag == "--resave"
    {
        return match saving::save_edited(
            &PathBuf::from(file),
            &nene_ledger_core::cell_edits::CellEdits::empty(),
        ) {
            Ok(()) => ExitCode::SUCCESS,
            Err(failure) => {
                report(&saving::describe(&failure, startup_language()));
                ExitCode::FAILURE
            }
        };
    }
    // `--theme <名前>` は、この起動の間だけ組み込みの配色を選ぶ（設定は変えない・無ければ設定の希望・ADR 0012）。
    let (theme, rest) = match arguments.as_slice() {
        [flag, name, rest @ ..] if flag == "--theme" => {
            let Some(theme) = name.to_str().and_then(ThemeState::named) else {
                report(&failure_text::start(
                    startup_language(),
                    FailureStartWord::NoSuchTheme,
                    &[&name.to_string_lossy()],
                ));
                return ExitCode::from(2_u8);
            };
            (Some(theme), rest)
        }
        rest => (None, rest),
    };
    // `--new` は原本の無い新しい表を開く（ADR 0028 の決定 1・2）。
    if let [flag] = rest
        && flag == "--new"
    {
        return show_blank(theme, false);
    }
    // 引数なしはファイル選択より前に、新規作成の入口を出す（ADR 0028）。
    let Some(path) = rest.first().map(PathBuf::from) else {
        return show_blank(theme, true);
    };
    open_and_show(&path, theme)
}

/// `--version`：名前と版を標準出力に書く。
fn version_command() -> ExitCode {
    // コンソールの無い Windows の exe は、起動したコマンドプロンプトに結んで書く。
    #[cfg(windows)]
    nene_ledger_ui_win32::desktop::attach_console();
    let mut out = std::io::stdout().lock();
    // 名前と版の行は、どの表示言語でも同じ。
    let line = AboutLine::Version.text(nene_ledger_core::language::Language::English);
    match writeln!(out, "{line}") {
        Ok(()) => ExitCode::SUCCESS,
        Err(_failure) => ExitCode::FAILURE,
    }
}

/// `--dump`：`path` を表として読み、タブ区切りで標準出力に書く。
fn dump_command(path: &Path) -> ExitCode {
    // コンソールの無い Windows の exe は、起動したコマンドプロンプトに結んで書く。
    #[cfg(windows)]
    nene_ledger_ui_win32::desktop::attach_console();
    match dumping::dump(path) {
        Ok(cuts) => {
            if let Some((count, first)) = cuts.summary() {
                warn(&format!(
                    "1 MiB を超えるレコード {count} 件は先頭の 1 MiB だけを書いた（最初は {} 行目）",
                    first.saturating_add(1)
                ));
            }
            ExitCode::SUCCESS
        }
        Err(failure) => {
            report(&describe(&failure, startup_language()));
            ExitCode::FAILURE
        }
    }
}

/// `--find`：`path` を頭から `text` で探し、最初に当たったセルを標準出力に書く。見つからなければ終了コード 1。
fn find_command(text: &str, path: &Path) -> ExitCode {
    // コンソールの無い Windows の exe は、起動したコマンドプロンプトに結んで書く。
    #[cfg(windows)]
    nene_ledger_ui_win32::desktop::attach_console();
    match finding::find_first(path, text) {
        Ok(Some((record, column))) => {
            let mut out = std::io::stdout().lock();
            match writeln!(out, "{record} 行目 {column} 列目") {
                Ok(()) => ExitCode::SUCCESS,
                Err(_failure) => ExitCode::FAILURE,
            }
        }
        Ok(None) => ExitCode::from(1_u8),
        Err(failure) => {
            report(&describe(&failure, startup_language()));
            ExitCode::FAILURE
        }
    }
}

/// `path` を開いて窓に出す。文字のファイルでないようなら、開くかを尋ねる。
fn open_and_show(path: &Path, theme: Option<ThemeState>) -> ExitCode {
    match prepare_file(path) {
        Ok(Some((start, source))) => {
            let opened = run_window(
                start,
                || {
                    source.try_clone().map_err(|failure| {
                        describe(&OpenFailure::Scan(failure), startup_language())
                    })
                },
                theme,
            );
            match opened {
                Ok(()) => ExitCode::SUCCESS,
                Err(message) => {
                    report(&message);
                    ExitCode::FAILURE
                }
            }
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(failure) => {
            report(&describe(&failure, startup_language()));
            ExitCode::FAILURE
        }
    }
}

/// 引数起動と起動入口が共用する読込の正典。取消は何も置き換えない。
fn prepare_file(path: &Path) -> Result<Option<(Start, Source)>, OpenFailure> {
    let stamp = nene_ledger_store::stamping::stamp_of(path).ok();
    let mut memory = reading_memory::ReadingMemory::load();
    let source = Source::open(path)?;
    let profile = memory.restore(path, &source, stamp);
    let mut opened = opening::open_source(path, &source, profile)?;
    if opened.looks_binary() && !open_anyway(path) {
        return Ok(None);
    }
    let mut document = first_document(&mut opened);
    if let Some(notice) = memory.notice() {
        document.notify(notice);
    }
    document.start_read_only_if_blocked(nene_ledger_store::write_access::write_blocker(path));
    Ok(Some((
        Start {
            document,
            format: opened.summary().format(),
            path: Some(path.to_path_buf()),
            stamp,
            memory,
            startup: false,
        },
        source,
    )))
}

/// 原本の無い新しい表（1 行 × 3 列・ADR 0028）を窓に出す。
fn show_blank(theme: Option<ThemeState>, startup: bool) -> ExitCode {
    let summary = opening::blank_summary();
    let document = nene_ledger_application::document::Document::blank(startup_language(), summary);
    let start = Start {
        document,
        format: summary.format(),
        path: None,
        stamp: None,
        memory: reading_memory::ReadingMemory::load(),
        startup,
    };
    match run_window(start, || Ok(opening::blank_source()), theme) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            report(&message);
            ExitCode::FAILURE
        }
    }
}

/// 窓に出す表と、その原本の読み方・道筋（新しい表は無い）・開く前に取った印。
struct Start {
    document: nene_ledger_application::document::Document,
    format: nene_ledger_core::text_format::TextFormat,
    path: Option<PathBuf>,
    stamp: Option<FileStamp>,
    memory: reading_memory::ReadingMemory,
    startup: bool,
}

/// 窓を開いて画面を結ぶ。窓（ui）と時計は OS ごとに取り替え、画面の状態と仕事の結び方は 1 つ（Issue #55）。
/// 原本は `open_source` で開く（索引の仕事と画面のスレッドとで別に開く）。
fn run_window(
    start: Start,
    open_source: impl Fn() -> Result<Source, String>,
    theme: Option<ThemeState>,
) -> Result<(), String> {
    use nene_ledger_application::ticker::Ticker;
    use nene_ledger_scan::block_size::BlockSize;
    use nene_ledger_scan::index_job::IndexJob;
    #[cfg(windows)]
    use nene_ledger_ui_win32::ui::Ui;
    #[cfg(not(windows))]
    use nene_ledger_ui_x11::ui::Ui;

    let Start {
        document,
        format,
        path,
        stamp,
        memory,
        startup,
    } = start;
    let language = startup_language();
    let failed = |word, detail: String| failure_text::start(language, word, &[&detail]);
    let ui = Ui::open(document.title())
        .map_err(|failure| failed(FailureStartWord::WindowFailed, format!("{failure:?}")))?;
    // 入力メソッド（XIM サーバ）に名乗るロケールは、アダプタが環境から読んで渡す（RS-015・GitHub Issue #749）。
    #[cfg(not(windows))]
    let ui = ui.with_input_locale(&nene_ledger_adapters_x11::input_locale::input_locale());
    let job = IndexJob::spawn(open_source()?, format, BlockSize::MEBIBYTE, ui.wakeup())
        .map_err(|failure| failed(FailureStartWord::IndexFailed, format!("{failure:?}")))?;
    // 画面のスレッドが範囲を読むための原本は、索引の仕事とは別に開く（位置を指定して読むので共有しなくてよい）。
    let reader = reader::Reader::new((open_source()?, path, stamp), format, ui.wakeup());
    // 押し続けとドラッグの時計。X11 はアダプタのスレッド、Windows は窓のタイマー（SetTimer）。
    #[cfg(not(windows))]
    let ticker: Box<dyn Ticker> = Box::new(
        nene_ledger_adapters_x11::thread_ticker::ThreadTicker::spawn(ui.wakeup())
            .map_err(|failure| failed(FailureStartWord::TickerFailed, format!("{failure:?}")))?,
    );
    #[cfg(windows)]
    let ticker: Box<dyn Ticker> = ui.ticker();
    // カーソルの枠の動きの時計（ADR 0045）。描く刻みは X11 がアダプタのスレッド、Windows が窓のタイマー。
    #[cfg(not(windows))]
    let follow = focus_follow::FocusFollow::spawn(ui.wakeup())
        .map_err(|failure| failed(FailureStartWord::TickerFailed, format!("{failure:?}")))?;
    #[cfg(windows)]
    let follow = focus_follow::FocusFollow::on_timer(ui.frame_ticker());
    let (preferences, warning) = preferences::Preferences::load(theme);
    if let Some(message) = warning {
        report(&message);
    }
    // OS の文字の大きさ（Windows の「テキストを大きくする」・X11 の `Xft.dpi`）を起動時に読む（A11Y-03・GitHub Issue #263）。
    #[cfg(windows)]
    let text_scale = nene_ledger_adapters_windows::text_scale::read();
    #[cfg(not(windows))]
    let text_scale = ui.text_scale();
    let mut viewer = viewer::Viewer::new(
        document,
        workers::Workers::new(job, ticker),
        reader,
        preferences,
    )
    .with_text_scale(text_scale)
    .with_focus_follow(follow)
    .with_reading_memory(memory)
    .with_startup(startup);
    ui.run(&mut viewer)
        .map_err(|failure| failed(FailureStartWord::WindowStopped, format!("{failure:?}")))
}

/// 開いた先頭の行の画面。判別の曖昧さやバイナリらしさを既存の状態の行で知らせる（FR-023）。
fn first_document(opened: &mut opening::Opened) -> nene_ledger_application::document::Document {
    let mut document = nene_ledger_application::document::Document::open(
        opened.title().to_owned(),
        opened.summary(),
        opened.header(),
        opened.take_rows(),
    );
    document.mark_cut(opened.cuts().to_vec());
    if let Some(notice) = opened.notice() {
        document.notify(notice);
    }
    document
}

/// 開けなかった理由を、利用者に向けた文にする。言語 `language` の文言の表から引く（ADR 0011）。
fn describe(failure: &OpenFailure, language: Language) -> String {
    match failure {
        OpenFailure::Scan(scan) => failure_text::start(
            language,
            FailureStartWord::FileUnreadable,
            &[&format!("{scan:?}")],
        ),
        OpenFailure::Write(error) => failure_text::save(
            language,
            FailureSaveWord::WriteFailed,
            &[&error.to_string()],
        ),
    }
}

/// 窓を出す前の失敗の文に使う表示言語（設定の希望と OS の言語から解く）。
fn startup_language() -> Language {
    preferences::Preferences::startup_language()
}

/// 文字のファイルでないようなファイル `path` を開くか。Windows は尋ねる（既定は「いいえ」）。
#[cfg(windows)]
fn open_anyway(path: &Path) -> bool {
    nene_ledger_ui_win32::desktop::confirm(&failure_text::start(
        startup_language(),
        FailureStartWord::LooksBinary,
        &[&path.display().to_string()],
    ))
}

/// 文字のファイルでないようなファイルを開くか。X11 は尋ねる画面が無いので開く（状態の行で知らせる）。
#[cfg(not(windows))]
fn open_anyway(_path: &Path) -> bool {
    true
}

/// `--dump` の注意を標準エラーに書く（どの OS でも端末に・Windows は `--dump` でコンソールに結んである）。
#[expect(
    clippy::print_stderr,
    reason = "RS-014: 合成ルートは --dump の注意を端末に出してよい（測定で値の欠けを知らせる・GitHub Issue #36）"
)]
pub(crate) fn warn(message: &str) {
    eprintln!("nene-ledger: {message}");
}

/// 利用者への失敗の知らせ。X11 は端末に、Windows はメッセージの窓に（コンソールが無い）。
#[cfg_attr(
    not(windows),
    expect(
        clippy::print_stderr,
        reason = "RS-014: 合成ルートは利用者への失敗の知らせを端末に出してよい唯一の場所"
    )
)]
fn report(message: &str) {
    // メッセージの窓は題に製品の名前があるので、頭に実行ファイルの名前を付けない。
    #[cfg(windows)]
    nene_ledger_ui_win32::desktop::show_failure(message);
    #[cfg(not(windows))]
    eprintln!("nene-ledger: {message}");
}
