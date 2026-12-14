//! 式のファイルの読み書き（ADR 0046 の補足 3）。利用者が選んだ道のテキストを、丸ごと読む・丸ごと書く。
//!
//! 開いている表（原本）には使わない。原本を書くのは保存の置き換えの 1 経路だけ（ADR 0005）。

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

/// 読む式のファイルの大きさの上限（バイト）。間違えて大きな表を選んでも、丸ごと読み込まない。
pub const LIMIT: u64 = nene_ledger_core::formula_sheet::FILE_LIMIT;

/// 道 `path` の式のファイルを、UTF-8 のテキストとして丸ごと読む。
///
/// # Errors
///
/// 開けない・読めない・[`LIMIT`] より大きい・UTF-8 でない。
pub fn read(path: &Path) -> io::Result<String> {
    let mut text = String::new();
    fs::File::open(path)?
        .take(LIMIT.saturating_add(1))
        .read_to_string(&mut text)?;
    if nene_ledger_core::formula_sheet::fits_file(&text) {
        Ok(text)
    } else {
        Err(io::Error::from(io::ErrorKind::InvalidData))
    }
}

/// 道 `path` へ、式のファイルの中身 `text` を丸ごと書く（小さなテキストなので、書き直す）。
///
/// # Errors
///
/// 読み込み上限を超える、書けない、リンク数を確認できない、または別名もある。
pub fn write(path: &Path, text: &str) -> io::Result<()> {
    if !nene_ledger_core::formula_sheet::fits_file(text) {
        return Err(io::Error::from(io::ErrorKind::FileTooLarge));
    }
    // 開いている表の別名かもしれない。調べたハンドルでだけ切り詰めて書く。
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    let links = crate::file_replacing::links_of(&file)
        .map_err(|_failure| io::Error::from(io::ErrorKind::Other))?;
    nene_ledger_application::replacing::check_link_count(links)
        .map_err(|_failure| io::Error::from(io::ErrorKind::PermissionDenied))?;
    file.set_len(0)?;
    file.write_all(text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// 試しの置き場。リポジトリの `target/` の下に作る（プロジェクトの外に書かない）。
    fn scratch(name: &str) -> PathBuf {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/adapters-windows-tests")
            .join(name);
        if root.exists() {
            fs::remove_dir_all(&root).unwrap();
        }
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn a_written_formula_file_comes_back_and_a_missing_one_fails() {
        let root = scratch("formula-file");
        let path = root.join("売上.formulas.txt");
        assert!(read(&path).is_err());
        write(&path, "税込 = [単価]*1.1\n").unwrap();
        assert_eq!(read(&path).unwrap(), "税込 = [単価]*1.1\n");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_file_over_the_limit_or_not_utf8_is_refused() {
        let root = scratch("formula-file-bad");
        let big = root.join("big.txt");
        let length = usize::try_from(LIMIT).unwrap().saturating_add(1);
        fs::write(&big, vec![b'a'; length]).unwrap();
        assert!(read(&big).is_err());
        let sjis = root.join("sjis.txt");
        fs::write(&sjis, [0x90_u8, 0xC5, 0x8D, 0x9E]).unwrap();
        assert!(read(&sjis).is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
