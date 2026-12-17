//! 文言の表: Españolの表・詳細ペイン・セルの編集（ADR 0011 の決定 2）。まとまりごとに 1 関数。

use crate::table_detail_word::TableDetailWord;
use crate::table_find_word::TableFindWord;
use crate::table_hint_word::TableHintWord;
use crate::table_mark_word::TableMarkWord;
use crate::table_record_word::TableRecordWord;
use crate::table_replace_word::TableReplaceWord;
use crate::table_start_word::TableStartWord;
use crate::table_word::TableWord;

/// 語 `word` のEspañolの型紙。
pub(crate) const fn text(word: TableWord) -> &'static str {
    match word {
        TableWord::RowNumber => "Fila {0}",
        TableWord::ColumnNumber => "Columna {0}",
        TableWord::ListJoin => "{0}, {1}",
        TableWord::Hint(word) => hint(word),
        TableWord::Find(word) => find(word),
        TableWord::Replace(word) => replace(word),
        TableWord::Detail(word) => detail(word),
        TableWord::Mark(word) => mark(word),
        TableWord::Record(word) => record(word),
        TableWord::Start(word) => start(word),
    }
}

/// 状態の行の右側・窓の飾り・行へ飛ぶ段の案内。
const fn hint(word: TableHintWord) -> &'static str {
    match word {
        TableHintWord::PaletteHint => "F1 · Ctrl+Shift+P: lista de comandos",
        TableHintWord::Entering => {
            "Escribiendo · Enter: confirmar · Esc: cancelar · F2: modo edición"
        }
        TableHintWord::Editing => {
            "Editando · Enter: confirmar · Esc: cancelar · F2: modo escritura"
        }
        TableHintWord::MenuLabel => "≡ Menú",
        TableHintWord::ReadOnly => "{0} (solo lectura)",
        TableHintWord::MoveColumns => "Suelte para mover las columnas aquí (Esc para cancelar)",
        TableHintWord::MoveRows => "Suelte para mover las filas aquí (Esc para cancelar)",
        TableHintWord::DragSize => "{0}F × {1}C",
        TableHintWord::SaveThenClose => "Guardando antes de cerrar…",
        TableHintWord::StructureProblems => "Problemas de estructura: {0} (Problemas)",
        TableHintWord::StructureProblemsPartial => {
            "Problemas de estructura: {0} · comprobación parcial (Problemas)"
        }
        TableHintWord::Saving => "Guardando… (Esc para cancelar)",
        TableHintWord::SavingPercent => "Guardando… {0}% (Esc para cancelar)",
        TableHintWord::Exporting => "Exportando… (Esc para cancelar)",
        TableHintWord::ExportingPercent => "Exportando… {0}% (Esc para cancelar)",
        TableHintWord::CountingRows => "Contando las filas",
        TableHintWord::RowRange => "Filas 1–{0}",
        TableHintWord::GoToRange => "{0} · Columnas 1–{1}",
        TableHintWord::RowsUpTo => "La última fila es la {0} (Enter va a la última fila)",
        TableHintWord::ColumnsUpTo => "La última columna es la {0} (Enter va a la última columna)",
    }
}

/// 検索（範囲の名札・結果の知らせ・絞り込む条件）。
const fn find(word: TableFindWord) -> &'static str {
    match word {
        TableFindWord::ScopeColumns => "Rango: {0}",
        TableFindWord::ScopeRow => "Rango: fila {0} × {1}",
        TableFindWord::ScopeRows => "Rango: filas {0}–{1} × {2}",
        TableFindWord::ColumnSpan => "{0}–{1} (columnas: {2})",
        TableFindWord::NotFound => "No se encontraron coincidencias",
        TableFindWord::Wrapped => "Se encontró al continuar desde el otro extremo de la tabla",
        TableFindWord::Stopped => "Búsqueda detenida",
        TableFindWord::Failed => "No se pudo leer el archivo; búsqueda detenida",
        TableFindWord::NothingToRepeat => "No hay nada que seguir buscando",
        TableFindWord::BrokenPattern => "La expresión regular no es válida",
        TableFindWord::HeaderProblem => "Hay un problema en la fila {0} del encabezado",
        TableFindWord::EditedStructure => {
            "Hay cambios sin guardar. Se volverá a comprobar después de guardar"
        }
        TableFindWord::NoRagged => "No se encontraron filas que coincidan",
        TableFindWord::NoShape => "Se desconoce el número de columnas del encabezado",
        TableFindWord::NoUnclosedQuote => "No hay comillas sin cerrar",
        TableFindWord::OptionCase => "distinguir mayúsculas y minúsculas",
        TableFindWord::OptionWholeCell => "celda entera",
        TableFindWord::OptionRegex => "expresión regular",
        TableFindWord::OptionWidth => "distinguir ancho",
        TableFindWord::OptionsOn => "{0} (activado: {1})",
        TableFindWord::Finding => "Buscando… (Esc para cancelar)",
        TableFindWord::FindingPercent => "Buscando… {0}% (Esc para cancelar)",
    }
}

/// 全部の置換（欄の案内・状態の行・確かめの内訳）。
const fn replace(word: TableReplaceWord) -> &'static str {
    match word {
        TableReplaceWord::GuideReady => {
            "Celdas a reemplazar: {0} · Enter: reemplazar · Esc: cancelar"
        }
        TableReplaceWord::GuideCountingPercent => {
            "Contando las celdas a reemplazar… {0}% · Esc: cancelar"
        }
        TableReplaceWord::GuideCounting => "Contando las celdas a reemplazar… · Esc: cancelar",
        TableReplaceWord::GuideReplaced => {
            "Celdas reemplazadas: {0} · Ctrl+Z en la tabla para deshacer"
        }
        TableReplaceWord::NoMatchingCells => "No hay celdas que coincidan",
        TableReplaceWord::TooMany => {
            "Más de un millón de celdas; no se reemplaza (reduzca el rango o las condiciones)"
        }
        TableReplaceWord::Changed => {
            "La tabla cambió durante el recuento (presione Alt+A otra vez)"
        }
        TableReplaceWord::Stopped => "Reemplazo cancelado",
        TableReplaceWord::Failed => "No se pudo leer el archivo; reemplazo cancelado",
        TableReplaceWord::StatusReady => {
            "Celdas a reemplazar: {0}{1} (Enter para reemplazar · Esc para cancelar)"
        }
        TableReplaceWord::StatusCountingPercent => {
            "Contando las celdas a reemplazar… {0}% (Esc para cancelar)"
        }
        TableReplaceWord::StatusCounting => "Contando las celdas a reemplazar… (Esc para cancelar)",
        TableReplaceWord::Variant => "Celdas que también coinciden con variantes como «{0}»: {1}",
        TableReplaceWord::Erase => "El reemplazo está vacío; se borrará el texto coincidente",
        TableReplaceWord::Whole => "«{0}»→«{1}» celdas: {2}",
        TableReplaceWord::WholeOthers => "«{0}»→«{1}» celdas: {2} · otros pares: {3}",
        TableReplaceWord::Partial => "Celdas que cambian solo en parte: {0}, p. ej. «{1}»→«{2}»",
    }
}

/// 詳細ペイン（案内・断り書き・見出しの行の補助の情報）。
const fn detail(word: TableDetailWord) -> &'static str {
    match word {
        TableDetailWord::CloseHint => "Ctrl+Shift+U para cerrar",
        TableDetailWord::EditingHint => {
            "Editando · Enter: confirmar · Alt+Enter: salto de línea · Esc: cancelar"
        }
        TableDetailWord::OriginalRow => "Fila original",
        TableDetailWord::OutOfView => "〈La fila del cursor está fuera del área visible〉",
        TableDetailWord::Missing => "〈Esta fila no tiene celda en esta columna〉",
        TableDetailWord::NoVisibleRows => "〈No hay filas visibles〉",
        TableDetailWord::NoRows => "〈La tabla no tiene filas (solo el encabezado)〉",
        TableDetailWord::EmptyCell => "〈Celda vacía〉",
        TableDetailWord::MoreLines => "〈Más líneas: {0}〉",
        TableDetailWord::RowTooWide => {
            "{0} (columnas: {1} · encabezado: {2} · Ctrl+Shift+P «sobrantes» para eliminarlas)"
        }
        TableDetailWord::RowWidthDiffers => {
            "{0} (el número de columnas difiere: {1} · encabezado: {2})"
        }
        TableDetailWord::Characters => "Caracteres: {0}",
        TableDetailWord::BytesIn => "Bytes en {0}: {1}",
        TableDetailWord::Unrepresentable => {
            "Contiene «{1}» U+{2}, que no se puede representar en {0}"
        }
        TableDetailWord::CheckWidth => "Ancho {0}",
        TableDetailWord::CompactCounts => "{0} car. · {1} B · An. {2}",
        TableDetailWord::JsonPretty => "JSON (con formato)",
    }
}

/// 表の印（見えない字）の名前。
const fn mark(word: TableMarkWord) -> &'static str {
    match word {
        TableMarkWord::LineBreak => "salto de línea",
        TableMarkWord::Tab => "tabulación",
        TableMarkWord::IdeographicSpace => "espacio de ancho completo",
        TableMarkWord::NoBreakSpace => "espacio de no separación",
        TableMarkWord::ZeroWidth => "carácter de ancho cero",
        TableMarkWord::Control => "carácter de control",
    }
}

/// 元の行の編集（分け直しの見え・知らせ）と切り詰めた行。
const fn record(word: TableRecordWord) -> &'static str {
    match word {
        TableRecordWord::PreviewOne => "Celdas en esta fila: {0}",
        TableRecordWord::PreviewSplit => "Dividida en filas: {0} · celdas: {1}",
        TableRecordWord::PreviewExpected => "{0} (encabezado: {1})",
        TableRecordWord::CellRange => "{0}–{1}",
        TableRecordWord::ClosedOnSave => {
            "Se cierran al final al guardar; la fila siguiente no cambia"
        }
        TableRecordWord::KeptAsText => "Se guardan como texto; la fila siguiente no cambia",
        TableRecordWord::ClosedOnSaveLast => "Se cierran al final al guardar",
        TableRecordWord::KeptAsTextLast => "Se guardan como texto",
        TableRecordWord::PreviousRow => "Fila anterior ({0})",
        TableRecordWord::NextRow => "Fila siguiente ({0})",
        TableRecordWord::FileLine => "{0} (línea {1} del archivo)",
        TableRecordWord::FileLines => "{0} (líneas {1}–{2} del archivo)",
        TableRecordWord::CutWithTotal => "Truncada en 1 MiB (fila completa: {0})",
        TableRecordWord::CutUnknown => "Truncada en 1 MiB (la fila supera 1 MiB)",
        TableRecordWord::NoSource => {
            "Una fila agregada no tiene texto original. Guarde primero y edítela después"
        }
        TableRecordWord::NeedsSave => {
            "Esta fila o el orden de las columnas tienen cambios. Guarde primero y edite después la fila original"
        }
        TableRecordWord::Unread => "No se pudo leer la fila original",
        TableRecordWord::TooLong => {
            "Una fila tan larga no se puede editar entera. Si hay comillas sin cerrar, reabra el archivo leyéndolas como texto"
        }
        TableRecordWord::Malformed => {
            "Hay bytes ilegibles. Vuelva a elegir la codificación antes de editar"
        }
        TableRecordWord::Applied => {
            "Se volvió a leer la fila original (filas: {0}) · Ctrl+Z para deshacer"
        }
    }
}

/// 引数なしの起動の入口。
const fn start(word: TableStartWord) -> &'static str {
    match word {
        TableStartWord::Heading => "¿Cómo desea empezar?",
        TableStartWord::NewTable => "Crear una tabla nueva",
        TableStartWord::OpenFile => "Abrir un archivo…",
        TableStartWord::Keys => "Tab: elegir · Enter: confirmar · Esc: tabla nueva",
        TableStartWord::ArgumentHint => "Para abrir un archivo, indíquelo como argumento",
    }
}
