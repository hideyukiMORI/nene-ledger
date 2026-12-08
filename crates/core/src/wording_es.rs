//! 文言の表: Español（ADR 0011 の決定 2）。

use crate::close_word::CloseWord;
use crate::split_kind::SplitKind;
use crate::word::Word;
use crate::wording_es_commands;
use crate::wording_es_failure;
use crate::wording_es_notice;
use crate::wording_es_palette;
use crate::wording_es_status;
use crate::wording_es_table;

/// 語 `word` のEspañolの文字列。
pub(crate) const fn text(word: Word) -> &'static str {
    match word {
        Word::FollowSystem => "Según el sistema",
        Word::TryHint => "Enter para aplicar · Esc para volver",
        Word::DisplayLanguage => "Idioma de la interfaz",
        Word::Close(CloseWord::Unsaved) => {
            "Hay cambios sin guardar. ¿Desea guardarlos antes de cerrar?"
        }
        Word::Close(CloseWord::ChangedOutside) => {
            "Otro programa modificó el archivo. ¿Desea guardar la tabla editada con otro nombre?"
        }
        Word::Close(CloseWord::UnreadableSource) => {
            "No se puede leer el archivo original. ¿Desea descartar los cambios y recargarlo?"
        }
        Word::Close(CloseWord::Save) => "Guardar y cerrar (S)",
        Word::Close(CloseWord::Discard) => "Cerrar sin guardar (D)",
        Word::Close(CloseWord::Cancel) => "Cancelar (Esc)",
        Word::Close(CloseWord::SaveAs) => "Guardar como… (S)",
        Word::Close(CloseWord::Reload) => "Descartar y recargar (D)",
        Word::Split(SplitKind::Literal) => "Texto literal",
        Word::Split(SplitKind::Pattern) => "Expresión regular",
        Word::Split(SplitKind::Widths) => "Ancho fijo",
        Word::Command(word) => wording_es_commands::text(word),
        Word::Status(word) => wording_es_status::text(word),
        Word::Notice(word) => wording_es_notice::text(word),
        Word::Table(word) => wording_es_table::text(word),
        Word::Palette(word) => wording_es_palette::text(word),
        Word::Failure(word) => wording_es_failure::text(word),
        Word::Desktop(word) => wording_es_failure::desktop(word),
    }
}
