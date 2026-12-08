//! 失敗の文を、表示言語の文言の表から引く（ADR 0011 の決定 2）。app に文を直に書かないための 1 つの口。

use nene_ledger_core::failure_check_word::FailureCheckWord;
use nene_ledger_core::failure_save_word::FailureSaveWord;
use nene_ledger_core::failure_start_word::FailureStartWord;
use nene_ledger_core::failure_word::FailureWord;
use nene_ledger_core::language::Language;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 保存と書き出しができなかった理由の文。`arguments` は型紙の穴に入れる中身。
pub(crate) fn save(language: Language, word: FailureSaveWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Failure(FailureWord::Save(word)), arguments)
}

/// 開く・窓を出すことができなかった理由の文。`arguments` は型紙の穴に入れる中身。
pub(crate) fn start(language: Language, word: FailureStartWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Failure(FailureWord::Start(word)), arguments)
}

/// 文字コードの問題の一覧の検査ができなかった理由の文。`arguments` は型紙の穴に入れる中身。
pub(crate) fn check(language: Language, word: FailureCheckWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Failure(FailureWord::Check(word)), arguments)
}
