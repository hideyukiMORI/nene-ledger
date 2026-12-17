//! 文言の表: Españolの操作の名前（ADR 0011 の決定 2）。

use crate::command_word::CommandWord;
use crate::edit_command_word::EditCommandWord;
use crate::file_command_word::FileCommandWord;
use crate::find_command_word::FindCommandWord;
use crate::help_command_word::HelpCommandWord;
use crate::move_command_word::MoveCommandWord;
use crate::reading_command_word::ReadingCommandWord;
use crate::rows_columns_command_word::RowsColumnsCommandWord;
use crate::view_command_word::ViewCommandWord;

/// 操作の語 `word` のEspañolの名前。
pub(crate) const fn text(word: CommandWord) -> &'static str {
    match word {
        CommandWord::File(word) => file(word),
        CommandWord::Find(word) => find(word),
        CommandWord::Edit(word) => edit(word),
        CommandWord::RowsColumns(word) => rows_columns(word),
        CommandWord::MoveSelect(word) => moving(word),
        CommandWord::Reading(word) => reading(word),
        CommandWord::View(word) => view(word),
        CommandWord::Help(word) => help(word),
    }
}

/// 「ファイル」の区分の操作の名前。
const fn file(word: FileCommandWord) -> &'static str {
    match word {
        FileCommandWord::OpenFile => "Abrir archivo…",
        FileCommandWord::Save => "Guardar cambios",
        FileCommandWord::Reload => "Recargar archivo",
        FileCommandWord::SaveAs => "Guardar como",
        FileCommandWord::ExportAs => "Exportar en otro formato…",
        FileCommandWord::NewTable => "Nueva tabla",
    }
}

/// 「探す・置き換える」の区分の操作の名前。
const fn find(word: FindCommandWord) -> &'static str {
    match word {
        FindCommandWord::Find => "Buscar (en los valores mostrados)",
        FindCommandWord::FindNext => "Buscar siguiente",
        FindCommandWord::FindPrevious => "Buscar anterior",
        FindCommandWord::Replace => "Buscar y reemplazar",
        FindCommandWord::NextRaggedRow => "Ir a la fila siguiente con problemas",
        FindCommandWord::PreviousRaggedRow => "Ir a la fila anterior con problemas",
        FindCommandWord::EncodingIssues => "Problemas de codificación…",
        FindCommandWord::Problems => "Problemas…",
        FindCommandWord::GoToUnclosedQuote => "Ir a la fila con comillas sin cerrar",
    }
}

/// 「編集」の区分の操作の名前。
const fn edit(word: EditCommandWord) -> &'static str {
    match word {
        EditCommandWord::Undo => "Deshacer",
        EditCommandWord::Redo => "Rehacer",
        EditCommandWord::Copy => "Copiar la selección",
        EditCommandWord::Cut => "Cortar la selección (se conserva hasta pegar)",
        EditCommandWord::ToggleReadOnly => "Alternar solo lectura",
    }
}

/// 「行と列」の区分の操作の名前。
const fn rows_columns(word: RowsColumnsCommandWord) -> &'static str {
    match word {
        RowsColumnsCommandWord::InsertRowsAbove => "Insertar fila arriba",
        RowsColumnsCommandWord::InsertRowsBelow => "Insertar fila abajo",
        RowsColumnsCommandWord::AppendRow => "Agregar fila al final",
        RowsColumnsCommandWord::DuplicateRows => "Duplicar filas (agrega copias justo debajo)",
        RowsColumnsCommandWord::DuplicateColumns => {
            "Duplicar columnas (agrega copias justo a la derecha)"
        }
        RowsColumnsCommandWord::RenameColumn => {
            "Cambiar el nombre de la columna (editar el encabezado)"
        }
        RowsColumnsCommandWord::SplitColumn => "Dividir columna…",
        RowsColumnsCommandWord::JoinColumns => "Unir columnas…",
        RowsColumnsCommandWord::FormulaColumn => "Nueva columna con fórmula…",
        RowsColumnsCommandWord::ExportFormulas => "Exportar fórmulas…",
        RowsColumnsCommandWord::ImportFormulas => "Importar fórmulas…",
        RowsColumnsCommandWord::RemoveRows => "Eliminar filas",
        RowsColumnsCommandWord::InsertColumnsLeft => "Insertar columna a la izquierda",
        RowsColumnsCommandWord::InsertColumnsRight => "Insertar columna a la derecha",
        RowsColumnsCommandWord::RemoveColumns => "Eliminar columnas",
        RowsColumnsCommandWord::EditRecord => "Editar esta fila como texto sin procesar",
        RowsColumnsCommandWord::SplitCheckResult => {
            "Escribir el resultado de la validación en dos archivos…"
        }
        RowsColumnsCommandWord::LoadRecipe => "Cargar y aplicar un procedimiento…",
        RowsColumnsCommandWord::SaveRecipe => "Guardar el procedimiento actual…",
        RowsColumnsCommandWord::GroupRows => "Agrupar filas por columnas y totalizar…",
        RowsColumnsCommandWord::CompareRunRecord => {
            "Comparar con un registro de ejecución anterior…"
        }
        RowsColumnsCommandWord::TrimExtraCells => {
            "Eliminar las celdas sobrantes de esta fila (más allá del encabezado)"
        }
        RowsColumnsCommandWord::MoveColumnsLeft => "Mover las columnas a la izquierda",
        RowsColumnsCommandWord::MoveColumnsRight => "Mover las columnas a la derecha",
        RowsColumnsCommandWord::ResetColumns => "Restablecer el orden de las columnas",
        RowsColumnsCommandWord::ResetWidths => "Restablecer el ancho de las columnas",
        RowsColumnsCommandWord::FreezeColumns => "Inmovilizar columnas hasta la del cursor",
        RowsColumnsCommandWord::UnfreezeColumns => "Movilizar columnas",
    }
}

/// 「移動と選択」の区分の操作の名前。
const fn moving(word: MoveCommandWord) -> &'static str {
    match word {
        MoveCommandWord::Top => "Ir al inicio de la tabla",
        MoveCommandWord::Bottom => "Ir al final de la tabla",
        MoveCommandWord::GoTo => "Ir a la fila…",
        MoveCommandWord::JumpByLabels => "Saltar con etiquetas",
        MoveCommandWord::SelectAll => "Seleccionar todas las celdas",
        MoveCommandWord::SelectRows => "Seleccionar filas completas",
        MoveCommandWord::SelectColumns => "Seleccionar columnas completas",
    }
}

/// 「読み方・文字コード」の区分の操作の名前。
const fn reading(word: ReadingCommandWord) -> &'static str {
    match word {
        ReadingCommandWord::ChooseDialect => "Reabrir con un formato detectado…",
        ReadingCommandWord::ChooseEncoding => "Reabrir con otra codificación…",
        ReadingCommandWord::ChooseDelimiter => "Reabrir con otro delimitador…",
        ReadingCommandWord::ChooseQuoting => "Reabrir con otro tratamiento de las comillas…",
        ReadingCommandWord::ChooseUnclosedQuote => {
            "Reabrir con otra lectura de las comillas sin cerrar…"
        }
        ReadingCommandWord::ChooseHeader => "Elegir las filas de encabezado…",
    }
}

/// 「表示」の区分の操作の名前。
const fn view(word: ViewCommandWord) -> &'static str {
    match word {
        ViewCommandWord::CloseDetail => "Cerrar el panel de detalles",
        ViewCommandWord::OpenDetail => "Abrir el panel de detalles",
        ViewCommandWord::ZoomIn => "Aumentar el tamaño del texto",
        ViewCommandWord::ZoomOut => "Reducir el tamaño del texto",
        ViewCommandWord::ZoomReset => "Restablecer el tamaño del texto",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::SideBySide) => {
            "Dividir en izquierda y derecha"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Stacked) => {
            "Dividir en superior e inferior"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::OpenOther) => {
            "Abrir otro archivo en el otro panel…"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Switch) => "Cambiar de panel",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::ToggleSync) => {
            "Alternar desplazamiento sincronizado"
        }
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Close) => "Cerrar este panel",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Enlarge) => "Ampliar este panel",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Shrink) => "Reducir este panel",
        ViewCommandWord::Pane(crate::pane_command::PaneCommand::Equalize) => {
            "Igualar el tamaño de los paneles"
        }
        ViewCommandWord::ToggleFullscreen => "Alternar pantalla completa",
        ViewCommandWord::ToggleFocusMotion => "Activar o desactivar la animación del cursor",
        ViewCommandWord::ChooseTheme => "Elegir tema de color…",
        ViewCommandWord::ChooseLanguage => "Elegir idioma (Language)…",
    }
}

/// 「ヘルプ」の区分の操作の名前。
const fn help(word: HelpCommandWord) -> &'static str {
    match word {
        HelpCommandWord::VimHelp => "Guía y tutorial de Vim…",
        HelpCommandWord::ShowKeys => "Ver los atajos de teclado…",
        HelpCommandWord::ShowAbout => "Acerca de esta aplicación…",
    }
}
