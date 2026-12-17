//! 窓の外の Windows の画面の部品（Issue #56）。ファイルを選ぶ画面・失敗を知らせるメッセージの窓・親のコンソールへの結び付け。

use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use nene_ledger_core::desktop_word::DesktopWord;
use nene_ledger_core::language::Language;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR,
    OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    IDYES, MB_DEFBUTTON2, MB_ICONERROR, MB_ICONWARNING, MB_OK, MB_YESNO, MessageBoxW,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

/// 選ぶファイルの道の長さの上限（UTF-16 の単位・長い道も入る）。
const PATH_LIMIT: usize = 32_768;

/// 「ファイルを開く」画面で、開くファイルを選ばせる（CSV・TSV・テキスト・すべてのファイル）。やめれば `None`。
#[must_use]
pub fn choose_file(language: Language) -> Option<PathBuf> {
    let filter = format!(
        "{} (*.csv;*.tsv;*.txt)\0*.csv;*.tsv;*.txt\0{} (*.*)\0*.*\0",
        word(language, DesktopWord::FilterTables),
        word(language, DesktopWord::FilterAll),
    );
    open_dialog(language, DesktopWord::OpenTitle, (&filter, HWND::default()))
}

/// 読み込む式のファイルを選ばせる（テキスト・すべてのファイル・ADR 0046 の補足 3）。やめれば `None`。持ち主は今の窓。
#[must_use]
pub fn choose_formula_file(language: Language) -> Option<PathBuf> {
    choose_text(language, DesktopWord::FormulaImportTitle)
}

/// 検査規則のテキストを選ぶ。取消なら何も開かない。
#[must_use]
pub fn choose_checks_file(language: Language) -> Option<PathBuf> {
    choose_text(language, DesktopWord::ChecksOpenTitle)
}

/// 比べる実行の記録を選ばせる（実行の記録・すべてのファイル・ADR 0054 の決定 7）。やめれば `None`。持ち主は今の窓。
#[must_use]
pub fn choose_run_record(language: Language) -> Option<PathBuf> {
    let filter = format!(
        "{} (*.run.csv)\0*.run.csv\0{} (*.*)\0*.*\0",
        word(language, DesktopWord::FilterRunRecords),
        word(language, DesktopWord::FilterAll),
    );
    choose_owned(language, DesktopWord::RunRecordOpenTitle, &filter)
}

/// 当てる手順のファイルを選ばせる（手順・すべてのファイル・ADR 0052 の決定 9）。やめれば `None`。持ち主は今の窓。
#[must_use]
pub fn choose_recipe_file(language: Language) -> Option<PathBuf> {
    choose_owned(
        language,
        DesktopWord::RecipeOpenTitle,
        &recipe_filter(language),
    )
}

/// 手順の種類の名前（`.nlrecipe`・すべてのファイル）。
fn recipe_filter(language: Language) -> String {
    format!(
        "{} (*.nlrecipe)\0*.nlrecipe\0{} (*.*)\0*.*\0",
        word(language, DesktopWord::FilterRecipes),
        word(language, DesktopWord::FilterAll),
    )
}

fn choose_text(language: Language, title: DesktopWord) -> Option<PathBuf> {
    choose_owned(language, title, &text_filter(language, title))
}

/// 今の窓を持ち主にして、開くファイルを選ばせる（題は語 `title`・種類の名前 `filter`）。
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 の GetActiveWindow を呼ぶ（ADR 0002 の 4）"
)]
fn choose_owned(language: Language, title: DesktopWord, filter: &str) -> Option<PathBuf> {
    // SAFETY: 呼んだスレッドの今の窓を尋ねるだけ。
    let owner = unsafe { GetActiveWindow() };
    open_dialog(language, title, (filter, owner))
}

/// テキストファイルの種類の名前（テキスト・すべてのファイル。ヌルで区切り、終わりのヌルは [`wide`] が足す）。
fn text_filter(language: Language, title: DesktopWord) -> String {
    let label = if matches!(
        title,
        DesktopWord::ChecksSaveTitle | DesktopWord::ChecksOpenTitle
    ) {
        DesktopWord::FilterChecks
    } else {
        DesktopWord::FilterFormulas
    };
    format!(
        "{} (*.txt)\0*.txt\0{} (*.*)\0*.*\0",
        word(language, label),
        word(language, DesktopWord::FilterAll),
    )
}

/// 開くファイルを選ばせる OS の画面（題は言語 `language` の語 `title`・種類の名前 `filter`・持ち主の窓 `owner`）。
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 の GetOpenFileNameW を呼ぶ（ADR 0002 の 4）"
)]
fn open_dialog(
    language: Language,
    title: DesktopWord,
    (filter, owner): (&str, HWND),
) -> Option<PathBuf> {
    let mut buffer = vec![0_u16; PATH_LIMIT];
    let filter = wide(filter);
    let title = wide(word(language, title));
    let mut dialog = OPENFILENAMEW {
        lStructSize: u32::try_from(size_of::<OPENFILENAMEW>()).ok()?,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(buffer.as_mut_ptr()),
        nMaxFile: u32::try_from(buffer.len()).ok()?,
        lpstrTitle: PCWSTR(title.as_ptr()),
        Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..OPENFILENAMEW::default()
    };
    // SAFETY: dialog はこの関数の局所で、選んだ道を buffer（長さ nMaxFile）に書く。種類の名前 filter（ヌル 2 つで終わる）と
    // 題 title（ヌルで終わる）も局所。どれも呼び出しの間生きている。
    let chosen = unsafe { GetOpenFileNameW(&raw mut dialog) }.as_bool();
    chosen.then(|| path_in(&buffer)).flatten()
}

/// 「名前を付けて保存」の画面で、保存先を選ばせる（ADR 0028 の決定 4）。初めはフォルダ `folder`・名前 `name`。
/// 既にあるファイルを選べば、OS の画面が上書きしてよいかを尋ねる（`OFN_OVERWRITEPROMPT`・決定 5）。やめれば `None`。
/// 拡張子を打たなければ `.csv` を付ける。
#[must_use]
pub fn choose_save_file(folder: Option<&Path>, name: &str, language: Language) -> Option<PathBuf> {
    save_dialog(folder, name, (language, DesktopWord::SaveAsTitle))
}

/// 「書き出す先」の画面で、書き出す先を選ばせる（ADR 0036 の決定 2）。受け方は [`choose_save_file`] と同じ。
#[must_use]
pub fn choose_export_file(
    folder: Option<&Path>,
    name: &str,
    language: Language,
) -> Option<PathBuf> {
    save_dialog(folder, name, (language, DesktopWord::ExportTitle))
}

/// 式を書き出す先を選ばせる（ADR 0046 の補足 3）。初めはフォルダ `folder`・名前 `name`。既にあるファイルなら OS の画面が
/// 上書きを尋ねる。拡張子を打たなければ `.txt` を付ける。やめれば `None`。
#[must_use]
pub fn choose_formula_save(
    folder: Option<&Path>,
    name: &str,
    language: Language,
) -> Option<PathBuf> {
    save_dialog(folder, name, (language, DesktopWord::FormulaExportTitle))
}

/// 規則を保存する新しい名前を選ぶ。既存ファイルへの上書きはできない。
#[must_use]
pub fn choose_checks_save(
    folder: Option<&Path>,
    name: &str,
    language: Language,
) -> Option<PathBuf> {
    save_dialog(folder, name, (language, DesktopWord::ChecksSaveTitle))
}

/// 手順を保存する新しい名前を選ばせる（ADR 0052 の決定 9）。既にあるファイルは置き換えない（書くときに断る）ので、
/// 上書きを尋ねない。拡張子を打たなければ `.nlrecipe` を付ける。やめれば `None`。
#[must_use]
pub fn choose_recipe_save(
    folder: Option<&Path>,
    name: &str,
    language: Language,
) -> Option<PathBuf> {
    save_dialog(folder, name, (language, DesktopWord::RecipeSaveTitle))
}

/// 保存の画面の種類の名前・打たなかったときの拡張子・上書きを尋ねるか（題 `title` で決まる）。
fn save_kind(language: Language, title: DesktopWord) -> (String, PCWSTR, bool) {
    if title == DesktopWord::RecipeSaveTitle {
        (recipe_filter(language), w!("nlrecipe"), false)
    } else if title == DesktopWord::ChecksSaveTitle {
        (text_filter(language, title), w!("txt"), false)
    } else if title == DesktopWord::FormulaExportTitle {
        (text_filter(language, title), w!("txt"), true)
    } else {
        let filter = format!(
            "CSV (*.csv)\0*.csv\0{} (*.tsv;*.txt)\0*.tsv;*.txt\0{} (*.*)\0*.*\0",
            word(language, DesktopWord::FilterTsvText),
            word(language, DesktopWord::FilterAll),
        );
        (filter, w!("csv"), true)
    }
}

/// 保存先を選ばせる OS の画面（題名は言語 `language` の語 `title`。種類と拡張子と上書きの問いは [`save_kind`]）。
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 の GetSaveFileNameW を呼ぶ（ADR 0002 の 4・ADR 0028 の決定 4）"
)]
fn save_dialog(
    folder: Option<&Path>,
    name: &str,
    (language, title): (Language, DesktopWord),
) -> Option<PathBuf> {
    let mut buffer = vec![0_u16; PATH_LIMIT];
    let (filter, extension, overwrite) = save_kind(language, title);
    let flags = OFN_EXPLORER | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
    let flags = if overwrite {
        flags | OFN_OVERWRITEPROMPT
    } else {
        flags
    };
    let filter = wide(&filter);
    let title = wide(word(language, title));
    for (slot, unit) in buffer.iter_mut().zip(name.encode_utf16()) {
        *slot = unit;
    }
    let initial: Option<Vec<u16>> = folder.map(|folder| {
        folder
            .as_os_str()
            .encode_wide()
            .chain(core::iter::once(0_u16))
            .collect()
    });
    let mut dialog = OPENFILENAMEW {
        lStructSize: u32::try_from(size_of::<OPENFILENAMEW>()).ok()?,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(buffer.as_mut_ptr()),
        nMaxFile: u32::try_from(buffer.len()).ok()?,
        lpstrInitialDir: initial
            .as_ref()
            .map_or(PCWSTR::null(), |initial| PCWSTR(initial.as_ptr())),
        // 持ち主は今の窓（画面を出している間は押せなくなる・閉じられない）。
        // SAFETY: 呼んだスレッドの今の窓を尋ねるだけ。
        hwndOwner: unsafe { GetActiveWindow() },
        lpstrTitle: PCWSTR(title.as_ptr()),
        lpstrDefExt: extension,
        Flags: flags,
        ..OPENFILENAMEW::default()
    };
    // SAFETY: dialog はこの関数の局所。初めの名前と選んだ道は buffer（長さ nMaxFile・ヌルで終わる）、初めのフォルダは
    // initial（ヌルで終わる）、種類の名前は filter（ヌル 2 つで終わる）、題は title（ヌルで終わる）。どれも呼び出しの間生きている。
    let chosen = unsafe { GetSaveFileNameW(&raw mut dialog) }.as_bool();
    chosen.then(|| path_in(&buffer)).flatten()
}

/// OS の画面に渡す語を、言語 `language` の文言の表から引く（ADR 0011）。
fn word(language: Language, word: DesktopWord) -> &'static str {
    wording::text(language, Word::Desktop(word))
}

/// `text` を、ヌルで終わる UTF-16 にする（種類の名前は中にヌルを含み、終わりのヌルと合わせて 2 つで終わる）。
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(core::iter::once(0_u16)).collect()
}

/// 画面が `buffer` に書いた道（最初のヌルまで）。
fn path_in(buffer: &[u16]) -> Option<PathBuf> {
    let length = buffer
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(buffer.len());
    let path = OsString::from_wide(buffer.get(..length)?);
    Some(PathBuf::from(path))
}

/// 失敗を知らせるメッセージの窓（コンソールの無い Windows の exe で、利用者に見える唯一の知らせ）。
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 の MessageBoxW を呼ぶ（ADR 0002 の 4）"
)]
pub fn show_failure(message: &str) {
    let text = HSTRING::from(message);
    // SAFETY: 文と題名はこの関数の間生きている。持ち主の窓は無い。
    let _answer = unsafe { MessageBoxW(None, &text, w!("NeNe Ledger"), MB_OK | MB_ICONERROR) };
}

/// はい / いいえで尋ねるメッセージの窓（既定は「いいえ」）。「はい」なら `true`。
#[must_use]
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 の MessageBoxW を呼ぶ（ADR 0002 の 4）"
)]
pub fn confirm(message: &str) -> bool {
    let text = HSTRING::from(message);
    // SAFETY: 文と題名はこの関数の間生きている。持ち主の窓は無い。
    let answer = unsafe {
        MessageBoxW(
            None,
            &text,
            w!("NeNe Ledger"),
            MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
        )
    };
    answer == IDYES
}

/// 親のコンソール（起動したコマンドプロンプト）に結ぶ。`--dump` の書き出しをそこへ出す。親が無ければ何もしない。
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 の AttachConsole を呼ぶ（ADR 0002 の 4）"
)]
pub fn attach_console() {
    // SAFETY: 値だけを渡す。親が無い・既に結んでいれば失敗するだけ。
    let _attached: Result<(), _> = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
}
