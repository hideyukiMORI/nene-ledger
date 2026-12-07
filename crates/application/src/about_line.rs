//! 「このアプリについて」の行（ADR 0032 の決定 6・`DEVELOPMENT_WORKFLOW` 第 10 節）。

use alloc::format;
use alloc::string::String;

use nene_ledger_core::language::Language;
use nene_ledger_core::palette_about_word::PaletteAboutWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 製品の版。`Cargo.toml` の `[workspace.package] version` から導く（版の入力はそこだけ・`DEVELOPMENT_WORKFLOW` 第 10 節）。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 「このアプリについて」の画面に、読むだけで出す行。閉じた集合で、この順に出す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AboutLine {
    /// 名前と版。
    Version,
    /// 著作権。
    Copyright,
    /// ライセンスの要旨の前半（ADR 0009・使うことと改変）。
    License,
    /// ライセンスの要旨の後半（配布と販売）。
    Distribution,
    /// 保証が無いこと。
    Warranty,
    /// ライセンスの全文と、外部クレートの著作権表示のありか。
    Notices,
    /// ソースの置き場。
    Repository,
}

impl AboutLine {
    /// 出す順の全部。
    pub const ALL: [Self; 7] = [
        Self::Version,
        Self::Copyright,
        Self::License,
        Self::Distribution,
        Self::Warranty,
        Self::Notices,
        Self::Repository,
    ];

    /// 言語 `language` での行の文。名前・版・著作権の表示・URL は訳さない。
    #[must_use]
    pub fn text(self, language: Language) -> String {
        let word = match self {
            Self::Version => return format!("NeNe Ledger {VERSION}"),
            Self::Copyright => return String::from("Copyright (c) 2026 Hideyuki Mori"),
            Self::License => PaletteAboutWord::License,
            Self::Distribution => PaletteAboutWord::Distribution,
            Self::Warranty => PaletteAboutWord::Warranty,
            Self::Notices => PaletteAboutWord::Notices,
            Self::Repository => {
                return String::from("https://github.com/hideyukiMORI/nene-ledger");
            }
        };
        String::from(wording::text(
            language,
            Word::Palette(PaletteWord::About(word)),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 版は `Cargo.toml` の版そのもの（第 2 の版の入力を作らない）。
    #[test]
    fn the_version_line_carries_the_package_version() {
        assert!(!VERSION.is_empty());
        assert_eq!(
            AboutLine::Version.text(Language::Japanese),
            format!("NeNe Ledger {}", env!("CARGO_PKG_VERSION"))
        );
    }
}
