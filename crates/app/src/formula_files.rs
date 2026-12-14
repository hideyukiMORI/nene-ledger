//! 式のファイル（式を書き出す・式を読み込む）の置き場と読み書き（ADR 0046 の補足 3）。
//!
//! Windows は OS の画面でファイルを選ばせる。X11 は選ぶ画面が無いので、今のファイルのフォルダの `元の名前.formulas.txt`。

use std::path::{Path, PathBuf};

#[cfg(windows)]
use nene_ledger_adapters_windows::formula_file;
#[cfg(not(windows))]
use nene_ledger_adapters_x11::formula_file;
use nene_ledger_application::sheet_notice::SheetNotice;
use nene_ledger_core::desktop_word::DesktopWord;
use nene_ledger_core::language::Language;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::file_locations::same_file;

/// 式のファイルの初めの名前：`元の名前.formulas.txt`。まだファイルの無い表は `無題.formulas.txt`。
pub(crate) fn file_name(current: Option<&Path>, language: Language) -> String {
    let stem = current.and_then(Path::file_stem).map_or_else(
        || {
            String::from(wording::text(
                language,
                Word::Desktop(DesktopWord::Untitled),
            ))
        },
        |stem| stem.to_string_lossy().into_owned(),
    );
    format!("{stem}.formulas.txt")
}

/// 式を書き出す先を、OS の画面で選ばせる（初めは今のファイルのフォルダと [`file_name`]）。やめれば `None`。
#[cfg(windows)]
pub(crate) fn target(current: Option<&Path>, language: Language) -> Option<PathBuf> {
    nene_ledger_ui_win32::desktop::choose_formula_save(
        current.and_then(Path::parent),
        &file_name(current, language),
        language,
    )
}

/// 読み込む式のファイルを、OS の画面で選ばせる。やめれば `None`。
#[cfg(windows)]
pub(crate) fn source(language: Language) -> Option<PathBuf> {
    nene_ledger_ui_win32::desktop::choose_formula_file(language)
}

/// 式のファイルの道（X11・書き出す先も読み込む元も同じ）：今のファイルのフォルダの [`file_name`]。
#[cfg(not(windows))]
pub(crate) fn beside(current: Option<&Path>, language: Language) -> PathBuf {
    nene_ledger_store::locating::folder_of(current).join(file_name(current, language))
}

/// 式 `count` 本の中身 `text` を道 `path` に書いて、結果の知らせを返す。開いている表のファイル `current` そのものには
/// 書かない（原本を書くのは保存の経路だけ・ADR 0005）。
pub(crate) fn write(
    current: Option<&Path>,
    path: &Path,
    (count, text): (usize, &str),
) -> SheetNotice {
    if same_file(current, path) {
        SheetNotice::Source
    } else {
        match formula_file::write(path, text) {
            Ok(()) => SheetNotice::Written(count),
            Err(error) if error.kind() == std::io::ErrorKind::FileTooLarge => SheetNotice::TooLarge,
            Err(_) => SheetNotice::Unwritable,
        }
    }
}

/// 道 `path` の式のファイルの中身。読めなければ（無い・大きすぎる・UTF-8 でない）`None`。
pub(crate) fn read(path: &Path) -> Option<String> {
    formula_file::read(path).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 試しの置き場。リポジトリの `target/` の下に作る（プロジェクトの外に書かない）。
    fn scratch(name: &str) -> PathBuf {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/app-formula-files")
            .join(name);
        if root.exists() {
            std::fs::remove_dir_all(&root).unwrap();
        }
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn the_first_name_follows_the_table_and_a_new_table_is_untitled() {
        let table = Path::new("data").join("売上.2026.csv");
        assert_eq!(
            file_name(Some(&table), Language::Japanese),
            "売上.2026.formulas.txt"
        );
        assert_eq!(file_name(None, Language::Japanese), "無題.formulas.txt");
    }

    #[test]
    fn formula_output_over_the_read_limit_keeps_the_previous_file() {
        let root = scratch("limit");
        let sheet = root.join("table.formulas.txt");
        let absent = root.join("new.formulas.txt");
        let limit = usize::try_from(formula_file::LIMIT).unwrap();
        let mut text = String::from("税込 = [単価]*1.1\n#");
        text.push_str(&"a".repeat(limit - text.len()));
        assert_eq!(write(None, &sheet, (1, &text)), SheetNotice::Written(1));
        assert_eq!(read(&sheet).as_deref(), Some(text.as_str()));
        text.push('b');
        let result = write(None, &sheet, (1, &text));
        assert_eq!(
            std::fs::metadata(&sheet).unwrap().len(),
            formula_file::LIMIT
        );
        assert_eq!(result, SheetNotice::TooLarge);
        assert_eq!(write(None, &absent, (1, &text)), result);
        assert!(!absent.exists());
        text.pop();
        assert_eq!(read(&sheet), Some(text));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn formula_write_refuses_a_second_name_for_the_table() {
        let root = scratch("linked");
        let table = root.join("sales.csv");
        let sheet = root.join(file_name(Some(&table), Language::Japanese));
        let original = "単価\n100\n";
        std::fs::write(&table, original).unwrap();
        std::fs::hard_link(&table, &sheet).unwrap();
        let result = write(Some(&table), &sheet, (1, "税込 = [単価]*1.1\n"));
        assert_eq!(std::fs::read_to_string(&table).unwrap(), original);
        assert_eq!(std::fs::read_to_string(&sheet).unwrap(), original);
        assert_eq!(result, SheetNotice::Unwritable);
        std::fs::remove_file(&sheet).unwrap();
        std::fs::write(&sheet, "old formula file\n").unwrap();
        assert_eq!(
            write(Some(&table), &sheet, (1, "n = 1\n")),
            SheetNotice::Written(1)
        );
        assert_eq!(read(&sheet).as_deref(), Some("n = 1\n"));
        assert_eq!(std::fs::read_to_string(&table).unwrap(), original);
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// 書いた式は読み戻せる。開いている表のファイルそのものには書かず、中身も変えない。
    #[test]
    fn formulas_are_written_beside_the_table_but_never_over_it() {
        let root = scratch("write");
        let table = root.join("売上.csv");
        std::fs::write(&table, "単価\n100\n").unwrap();
        let sheet = root.join(file_name(Some(&table), Language::Japanese));
        let text = "# NeNe Ledger formulas 1\n税込 = [単価]*1.1\n";
        assert_eq!(
            write(Some(&table), &sheet, (1, text)),
            SheetNotice::Written(1)
        );
        assert_eq!(read(&sheet).as_deref(), Some(text));
        assert_eq!(write(Some(&table), &table, (1, text)), SheetNotice::Source);
        assert_eq!(std::fs::read_to_string(&table).unwrap(), "単価\n100\n");
        let missing = root.join("none").join("x.txt");
        assert_eq!(
            write(Some(&table), &missing, (1, text)),
            SheetNotice::Unwritable
        );
        assert_eq!(read(&missing), None);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
