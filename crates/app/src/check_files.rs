//! 検査規則を新しいファイルへ書く。存在する名前・別名は一切置き換えない（FR-027）。
#[cfg(windows)]
use nene_ledger_adapters_windows::check_text;
#[cfg(not(windows))]
use nene_ledger_adapters_x11::check_text;
use nene_ledger_application::cp932::Cp932;
use nene_ledger_application::{
    check_file::{self, CheckFile},
    check_source::CheckSource,
};
use std::io::ErrorKind;
use std::path::Path;

/// ファイルの失敗と検査内容の失敗。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CheckFailure {
    /// 道や読み書きの問題。既存の名前は `AlreadyExists`。
    File(ErrorKind),
    /// 規則の形式、版またはサイズが合わない。
    Rules(CheckFile),
}

impl From<std::io::Error> for CheckFailure {
    fn from(error: std::io::Error) -> Self {
        Self::File(error.kind())
    }
}

/// 通常のファイルだけを読み、対象表で使える検査欄にする。
///
/// # Errors
/// 読めない、UTF-8 以外、上限超過、未対応の版、規則の誤り。
pub(crate) fn read(
    path: &Path,
    width: usize,
    encoder: Option<&Cp932>,
) -> Result<(String, Option<CheckSource>), CheckFailure> {
    let text = check_text::read(path).map_err(|error| {
        if error.kind() == ErrorKind::FileTooLarge {
            CheckFailure::Rules(CheckFile::TooLarge)
        } else {
            CheckFailure::File(error.kind())
        }
    })?;
    check_file::decode_with_source(&text, width, encoder).map_err(CheckFailure::Rules)
}

/// 一時ファイルを同期してから同じフォルダに新しい名前を付ける。
///
/// # Errors
/// 規則が不正、既存の名前、書き込み・同期・ハードリンクの作成に失敗。
pub(crate) fn create(
    path: &Path,
    editor: &str,
    width: usize,
    encoder: Option<&Cp932>,
) -> Result<(), CheckFailure> {
    let text = check_file::encode(editor, width, encoder).map_err(CheckFailure::Rules)?;
    check_text::create(path, &text).map_err(CheckFailure::from)
}

use nene_ledger_application::{command_palette::CommandPalette, document::Document};
use nene_ledger_core::{language::Language, validation_word::ValidationWord};
#[cfg(windows)]
use std::path::PathBuf;

fn default_name(current: Option<&Path>, language: Language) -> std::ffi::OsString {
    let mut name = current.and_then(Path::file_stem).map_or_else(
        || {
            use nene_ledger_core::{desktop_word::DesktopWord, word::Word, wording};
            std::ffi::OsString::from(wording::text(
                language,
                Word::Desktop(DesktopWord::Untitled),
            ))
        },
        std::ffi::OsStr::to_os_string,
    );
    name.push(".checks.txt");
    name
}

#[cfg(windows)]
fn choose(current: Option<&Path>, language: Language, save: bool) -> Option<PathBuf> {
    if !save {
        return nene_ledger_ui_win32::desktop::choose_checks_file(language);
    }
    nene_ledger_ui_win32::desktop::choose_checks_save(
        current.and_then(Path::parent),
        &default_name(current, language).to_string_lossy(),
        language,
    )
}

fn failure(problem: CheckFailure, save: bool) -> ValidationWord {
    match problem {
        CheckFailure::Rules(CheckFile::Version) => ValidationWord::BadVersion,
        CheckFailure::Rules(CheckFile::Invalid) => ValidationWord::BadFile,
        CheckFailure::Rules(CheckFile::TooLarge) => ValidationWord::FileLimit,
        CheckFailure::File(ErrorKind::AlreadyExists) => ValidationWord::Exists,
        CheckFailure::File(_kind) if save => ValidationWord::WriteFailed,
        CheckFailure::File(_kind) => ValidationWord::ReadFailed,
    }
}

fn notify(
    state: &mut CommandPalette,
    language: Language,
    key: ValidationWord,
    path: Option<&Path>,
) {
    use nene_ledger_core::{palette_word::PaletteWord, word::Word, wording};
    let label = wording::text(language, Word::Palette(PaletteWord::Validation(key)));
    let note = path.and_then(Path::file_name).map_or_else(
        || String::from(label),
        |name| format!("{label} · {}", name.to_string_lossy()),
    );
    state.query_note(note);
}

fn show_origin(state: &mut CommandPalette, language: Language, origin: CheckSource) {
    use nene_ledger_core::{palette_word::PaletteWord, word::Word, wording};
    let label = wording::text(
        language,
        Word::Palette(PaletteWord::Validation(ValidationWord::Verified)),
    );
    let mut lines = state.preview().to_vec();
    lines.push(format!("{label}  {}", origin.verified));
    lines.push(origin.url);
    state.set_preview(lines);
}

pub(crate) fn handle(
    state: &mut CommandPalette,
    (doc, encoder): (&Document, &Cp932),
    current: Option<&Path>,
    language: Language,
) -> bool {
    let save = match state.query() {
        ":save-checks" => true,
        ":open-checks" => false,
        _ => return false,
    };
    let width = doc.widths().columns().len();
    let editor = if save {
        let Some(editor) = doc.check_editor() else {
            notify(state, language, ValidationWord::NoRules, None);
            return true;
        };
        Some(editor)
    } else {
        None
    };
    #[cfg(not(windows))]
    let path =
        nene_ledger_store::locating::folder_of(current).join(default_name(current, language));
    #[cfg(windows)]
    let Some(path) = choose(current, language, save) else {
        return true;
    };
    let mut source = None;
    let outcome = if let Some(input) = editor {
        create(&path, &input, width, Some(encoder)).map(|()| ValidationWord::Saved)
    } else {
        read(&path, width, Some(encoder)).map(|(input, origin)| {
            source = origin;
            state.edit_checks(input);
            ValidationWord::Review
        })
    };
    notify(
        state,
        language,
        outcome.unwrap_or_else(|error| failure(error, save)),
        Some(&path),
    );
    if let Some(origin) = source {
        show_origin(state, language, origin);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    const EDITOR: &str = ":checks 1 required; check 2 one-of=東京,大阪";

    fn scratch(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("ledger-checks-{}-{name}", std::process::id()));
        fs::create_dir(&root).unwrap();
        root
    }

    #[test]
    fn check_files_preset_source_is_shown_only_for_review() {
        let root = scratch("source");
        let path = root.join("test.checks.txt");
        fs::write(&path,"NeNe Ledger checks 2\nverified 2026-12-15\nsource https://example.org/help\nfield 1 required\n").unwrap();
        let (input, source) = read(&path, 1, None).unwrap();
        let mut state = CommandPalette::open();
        state.edit_checks(input);
        notify(
            &mut state,
            Language::Japanese,
            ValidationWord::Review,
            Some(&path),
        );
        show_origin(&mut state, Language::Japanese, source.unwrap());
        assert_eq!(state.query(), ":checks 1 required");
        assert!(state.preview()[0].contains("Enter"));
        assert!(state.preview()[1].contains("2026-12-15"));
        assert_eq!(state.preview()[2], "https://example.org/help");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn check_files_cp932_survives_sharing() {
        let root = scratch("cp932");
        let path = root.join("jp.txt");
        let encoder = Cp932::new(nene_ledger_store::encoding::cp932_encodable);
        let editor = ":checks 1 cp932; check 2 required cp932";
        create(&path, editor, 2, Some(&encoder)).unwrap();
        assert_eq!(read(&path, 2, Some(&encoder)).unwrap().0, editor);
        assert_eq!(
            read(&path, 2, None),
            Err(CheckFailure::Rules(CheckFile::Invalid))
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn check_files_do_not_overwrite_existing_names_or_links() {
        let root = scratch("create");
        let path = root.join("商品.checks.txt");
        create(&path, EDITOR, 2, None).unwrap();
        assert_eq!(read(&path, 2, None).unwrap().0, EDITOR);
        let alias = root.join("alias");
        fs::hard_link(&path, &alias).unwrap();
        for target in [&path, &alias] {
            assert_eq!(
                create(target, ":checks 1 date", 2, None),
                Err(CheckFailure::File(ErrorKind::AlreadyExists))
            );
        }
        assert_eq!(read(&path, 2, None).unwrap().0, EDITOR);
        assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn check_files_fail_before_creating_and_bound_input() {
        let root = scratch("invalid");
        let path = root.join("rules.txt");
        assert_eq!(
            create(&path, EDITOR, 1, None),
            Err(CheckFailure::Rules(CheckFile::Invalid))
        );
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        assert_eq!(
            read(&path, 2, None),
            Err(CheckFailure::File(ErrorKind::NotFound))
        );
        assert_eq!(
            read(&root, 2, None),
            Err(CheckFailure::File(ErrorKind::InvalidInput))
        );
        fs::write(&path, [255_u8]).unwrap();
        assert_eq!(
            read(&path, 2, None),
            Err(CheckFailure::File(ErrorKind::InvalidData))
        );
        fs::write(&path, "NeNe Ledger checks 3\nfield 1 num").unwrap();
        assert_eq!(
            read(&path, 2, None),
            Err(CheckFailure::Rules(CheckFile::Version))
        );
        fs::write(&path, vec![0_u8; check_file::LIMIT + 1]).unwrap();
        assert_eq!(
            read(&path, 2, None),
            Err(CheckFailure::Rules(CheckFile::TooLarge))
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn check_files_one_winner_for_concurrent_creates() {
        let root = scratch("race");
        let path = root.join("rules.txt");
        let barrier = std::sync::Barrier::new(2);
        let attempt = |editor: &str| {
            barrier.wait();
            create(&path, editor, 2, None)
        };
        let other = ":checks 1 date";
        let (first, second) = std::thread::scope(|scope| {
            let job = scope.spawn(|| attempt(EDITOR));
            let result = attempt(other);
            (job.join().unwrap(), result)
        });
        let conflict = Err(CheckFailure::File(ErrorKind::AlreadyExists));
        let winner = if first.is_ok() {
            assert_eq!(second, conflict);
            EDITOR
        } else {
            assert_eq!(first, conflict);
            second.unwrap();
            other
        };
        assert_eq!(read(&path, 2, None).unwrap().0, winner);
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        fs::remove_dir_all(root).unwrap();
    }
}
