//! 文言の表（FR-034・ADR 0011 の決定 2）。6 言語 × [`Word`]。画面はここからだけ文字列を得る。
//!
//! 言語ごとに 1 関数（`Word` の `match`）。語か言語を足して表に抜けがあれば、コンパイルが落ちる。
//! 利用者のデータ（セル・見出し・ファイル名）は訳さない（決定 7）。

use crate::language::Language;
use crate::word::Word;
use crate::{wording_en, wording_es, wording_ja, wording_ko, wording_zh_hans, wording_zh_hant};

/// 言語 `language` での、語 `word` の文字列。
#[must_use]
pub const fn text(language: Language, word: Word) -> &'static str {
    match language {
        Language::Japanese => wording_ja::text(word),
        Language::English => wording_en::text(word),
        Language::SimplifiedChinese => wording_zh_hans::text(word),
        Language::TraditionalChinese => wording_zh_hant::text(word),
        Language::Korean => wording_ko::text(word),
        Language::Spanish => wording_es::text(word),
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;
    use crate::close_word::CloseWord;
    use crate::command_word::CommandWord;
    use crate::edit_command_word::EditCommandWord;
    use crate::file_command_word::FileCommandWord;
    use crate::find_command_word::FindCommandWord;
    use crate::help_command_word::HelpCommandWord;
    use crate::move_command_word::MoveCommandWord;
    use crate::reading_command_word::ReadingCommandWord;
    use crate::rows_columns_command_word::RowsColumnsCommandWord;
    use crate::split_kind::SplitKind;
    use crate::view_command_word::ViewCommandWord;

    /// 全部の語（まとまりごとの `ALL` をつなぐ。まとまりを足したら、ここにも足す）。
    fn words() -> Vec<Word> {
        let mut all = Vec::from([Word::FollowSystem, Word::TryHint, Word::DisplayLanguage]);
        all.extend(CloseWord::ALL.map(Word::Close));
        all.extend(SplitKind::ALL.map(Word::Split));
        all.extend(FileCommandWord::ALL.map(|word| Word::Command(CommandWord::File(word))));
        all.extend(FindCommandWord::ALL.map(|word| Word::Command(CommandWord::Find(word))));
        all.extend(EditCommandWord::ALL.map(|word| Word::Command(CommandWord::Edit(word))));
        all.extend(
            RowsColumnsCommandWord::ALL.map(|word| Word::Command(CommandWord::RowsColumns(word))),
        );
        all.extend(MoveCommandWord::ALL.map(|word| Word::Command(CommandWord::MoveSelect(word))));
        all.extend(ReadingCommandWord::ALL.map(|word| Word::Command(CommandWord::Reading(word))));
        all.extend(ViewCommandWord::ALL.map(|word| Word::Command(CommandWord::View(word))));
        all.extend(HelpCommandWord::ALL.map(|word| Word::Command(CommandWord::Help(word))));
        all
    }

    #[test]
    fn every_word_has_a_text_in_every_language() {
        for language in Language::ALL {
            for word in words() {
                let shown = text(language, word);
                assert!(!shown.trim().is_empty(), "{language:?} {word:?}");
                assert_eq!(shown, shown.trim(), "{language:?} {word:?}");
            }
        }
    }

    #[test]
    fn the_japanese_texts_are_the_ones_the_screen_shows_today() {
        let japanese = |word| text(Language::Japanese, word);
        assert_eq!(
            japanese(Word::Close(CloseWord::Unsaved)),
            "変えた所が保存されていません。閉じる前に保存しますか？"
        );
        assert_eq!(japanese(Word::Close(CloseWord::Cancel)), "やめる (Esc)");
        assert_eq!(japanese(Word::Split(SplitKind::Widths)), "固定幅");
    }

    #[test]
    fn the_keys_in_the_buttons_are_the_same_in_every_language() {
        // 押すキーは言語で変わらない（文言だけを訳す）。
        let buttons = [
            (CloseWord::Save, "(S)"),
            (CloseWord::Discard, "(D)"),
            (CloseWord::Cancel, "(Esc)"),
            (CloseWord::SaveAs, "(S)"),
            (CloseWord::Reload, "(D)"),
        ];
        for language in Language::ALL {
            for (word, key) in buttons {
                assert!(
                    text(language, Word::Close(word)).ends_with(key),
                    "{language:?} {word:?}"
                );
            }
        }
    }

    #[test]
    fn a_language_does_not_show_another_languages_sentence() {
        // 訳し忘れ（日本語の文をそのまま写した行）を拾う: 長い文は、言語が違えば文字列も違う。
        for word in CloseWord::ALL.map(Word::Close) {
            let shown: Vec<&str> = Language::ALL.map(|language| text(language, word)).to_vec();
            let japanese = shown.first().copied().unwrap_or("");
            let others = shown.iter().skip(1).filter(|one| **one == japanese).count();
            assert_eq!(others, 0_usize, "{word:?}");
        }
    }

    #[test]
    fn a_command_that_opens_a_list_ends_with_an_ellipsis_in_every_language() {
        // 次に選ぶものがある操作は「…」で終わる。どの言語でも同じ。
        let commands = words()
            .into_iter()
            .filter(|word| matches!(word, Word::Command(_)));
        for word in commands {
            let opens = text(Language::Japanese, word).ends_with('…');
            for language in Language::ALL {
                assert_eq!(
                    text(language, word).ends_with('…'),
                    opens,
                    "{language:?} {word:?}"
                );
            }
        }
    }
}
