//! 文言の表: スペイン語の失敗の文と OS の画面の語（ADR 0011 の決定 2）。

use crate::desktop_word::DesktopWord;
use crate::failure_check_word::FailureCheckWord;
use crate::failure_save_word::FailureSaveWord;
use crate::failure_start_word::FailureStartWord;
use crate::failure_word::FailureWord;

/// 失敗の文の語 `word` のスペイン語の型紙。
pub(crate) const fn text(word: FailureWord) -> &'static str {
    match word {
        FailureWord::Save(word) => save(word),
        FailureWord::Start(word) => start(word),
        FailureWord::Check(word) => check(word),
    }
}

/// 保存と書き出しができなかった理由の文（Windows はメッセージの窓・X11 は端末）。
const fn save(word: FailureSaveWord) -> &'static str {
    match word {
        FailureSaveWord::SourceUnreadable => {
            "No se pudo leer el archivo. El archivo no se ha modificado (detalles: {0})"
        }
        FailureSaveWord::WriteFailed => "No se pudo escribir la salida (detalles: {0})",
        FailureSaveWord::PlanFailed => {
            "No se pudo preparar el guardado. El archivo no ha cambiado (detalles: {0})"
        }
        FailureSaveWord::NoFileYet => {
            "La tabla nueva aún no tiene archivo. Presione Ctrl+Shift+S para guardarla con un nombre"
        }
        FailureSaveWord::Unrepresentable => {
            "No se pudo guardar porque «{0}» no se puede representar en la codificación del archivo. El archivo no ha cambiado"
        }
        FailureSaveWord::ReplaceInterrupted => {
            "La sustitución del archivo se interrumpió. El contenido nuevo se conserva en {0}"
        }
        FailureSaveWord::ReplaceFailed => {
            "No se pudo sustituir el archivo. El archivo no ha cambiado (detalles: {0})"
        }
        FailureSaveWord::ChangedOutside => {
            "No se sobrescribió el archivo porque otra aplicación lo modificó después de abrirlo"
        }
        FailureSaveWord::Blocked => {
            "No se guardó porque otra aplicación tiene abierto el archivo. El archivo no ha cambiado"
        }
        FailureSaveWord::Cancelled => "Se canceló el guardado. El archivo no ha cambiado",
        FailureSaveWord::NoSpace => {
            "No se guardó porque no hay espacio libre suficiente en el destino (necesario: {0} bytes · libre: {1} bytes). El archivo no ha cambiado"
        }
        FailureSaveWord::UnrepresentableCells => {
            "No se exportó porque {0} celdas contienen caracteres que no se pueden representar en la codificación elegida (primera: fila {1}, columna {2})"
        }
        FailureSaveWord::SameAsSource => "No se exportó porque el destino es el archivo actual",
        FailureSaveWord::Other => "No se pudo guardar (detalles: {0})",
    }
}

/// 開く・窓を出すことができなかった理由の文と、開く前の問い（Windows はメッセージの窓・X11 は端末）。
const fn start(word: FailureStartWord) -> &'static str {
    match word {
        FailureStartWord::FileUnreadable => {
            "No se pudo abrir el archivo. El archivo no se ha modificado (detalles: {0})"
        }
        FailureStartWord::NoSuchTheme => {
            "No hay ningún tema llamado «{0}» (elija uno de los 125 nombres integrados)"
        }
        FailureStartWord::WindowFailed => {
            "No se pudo iniciar (no se pudo abrir la ventana). El archivo no se ha modificado (detalles: {0})"
        }
        FailureStartWord::IndexFailed => {
            "No se pudo empezar a leer el archivo. El archivo no se ha modificado (detalles: {0})"
        }
        FailureStartWord::TickerFailed => {
            "No se pudo iniciar (no se pudo iniciar el temporizador interno). El archivo no se ha modificado (detalles: {0})"
        }
        FailureStartWord::WindowStopped => {
            "La aplicación se cierra porque la ventana dejó de responder (detalles: {0})"
        }
        FailureStartWord::LooksBinary => {
            "{0} no parece un archivo de texto (contiene bytes NUL · puede ser un libro de Excel o una imagen).\n¿Abrirlo como tabla de todos modos? (El archivo no se modificará)."
        }
        FailureStartWord::SettingsUnreadable => {
            "No se pudo leer la configuración, así que se usan los valores predeterminados (el archivo de configuración no se modifica · detalles: {0})"
        }
        FailureStartWord::NoSettingsPlace => {
            "No hay dónde guardar la configuración, así que los cambios de esta sesión no se guardarán (detalles: {0})"
        }
        FailureStartWord::NewWindowFailed => {
            "No se pudo abrir una ventana para la tabla nueva: {0}"
        }
        FailureStartWord::ReopenAfterSaveAsFailed => {
            "No se pudo abrir el archivo después de guardarlo con otro nombre: {0}"
        }
        FailureStartWord::ReopenAfterSaveFailed => {
            "No se pudo volver a abrir el archivo después de guardar: {0}"
        }
        FailureStartWord::DroppedWindowFailed => {
            "No se pudo abrir una ventana para el archivo soltado: {0}: {1}"
        }
    }
}

/// 文字コードの問題の一覧の検査ができなかった理由の文（一覧の段に出す）。
const fn check(word: FailureCheckWord) -> &'static str {
    match word {
        FailureCheckWord::NumberExhausted => {
            "No se pudo iniciar la comprobación. Reinicie la aplicación"
        }
        FailureCheckWord::Cancelled => "Comprobación cancelada",
        FailureCheckWord::SourceChanged => {
            "El archivo se modificó fuera de la aplicación. Presione F5 para volver a cargarlo y compruébelo de nuevo"
        }
        FailureCheckWord::NotStarted => {
            "No se pudo iniciar la comprobación. Vuelva a abrir la lista (detalles: {0})"
        }
        FailureCheckWord::Incomplete => {
            "No se pudo terminar la comprobación. Vuelva a abrir la lista"
        }
        FailureCheckWord::SourceUnreadableReopen => {
            "No se pudo leer el archivo. Vuelva a abrir la lista"
        }
        FailureCheckWord::RowTooLong => {
            "La fila {0} es demasiado larga para leerla, así que no se pudo comprobar todo el archivo"
        }
        FailureCheckWord::SourceUnreadableReload => {
            "No se pudo leer el archivo. Presione F5 para volver a cargarlo y compruébelo de nuevo"
        }
        FailureCheckWord::ValuesFailed => {
            "No se pudieron comprobar los valores de la tabla. Vuelva a abrir la lista"
        }
        FailureCheckWord::TableChanged => {
            "La tabla cambió durante la comprobación. Vuelva a abrir la lista"
        }
        FailureCheckWord::RowUnreadable => {
            "No se pudo leer la fila. Presione F5 para volver a cargar el archivo y compruébelo de nuevo (detalles: {0})"
        }
    }
}

/// OS の画面（ファイルを選ぶ画面）に渡す語と、まだファイルの無い表の名前。
pub(crate) const fn desktop(word: DesktopWord) -> &'static str {
    match word {
        DesktopWord::ChecksSaveTitle => "Guardar reglas en un archivo nuevo",
        DesktopWord::ChecksOpenTitle => "Abrir reglas",
        DesktopWord::FilterChecks => "Archivos de reglas",
        DesktopWord::RunRecordOpenTitle => "Elegir un registro de ejecución para comparar",
        DesktopWord::RecipeOpenTitle => "Elegir un procedimiento para aplicar",
        DesktopWord::RecipeSaveTitle => "Guardar el procedimiento en un archivo nuevo",
        DesktopWord::FilterRecipes => "Procedimientos",
        DesktopWord::FilterRunRecords => "Registros de ejecución",
        DesktopWord::OpenTitle => "Abrir — NeNe Ledger",
        DesktopWord::SaveAsTitle => "Guardar como — NeNe Ledger",
        DesktopWord::ExportTitle => "Exportar a — NeNe Ledger",
        DesktopWord::FilterTables => "CSV, TSV y texto",
        DesktopWord::FilterTsvText => "TSV y texto",
        DesktopWord::FilterAll => "Todos los archivos",
        DesktopWord::Untitled => "Sin título",
        DesktopWord::ExportSuffix => "exportado",
        DesktopWord::FormulaExportTitle => "Exportar fórmulas a — NeNe Ledger",
        DesktopWord::FormulaImportTitle => "Importar fórmulas — NeNe Ledger",
        DesktopWord::FilterFormulas => "Archivos de fórmulas",
    }
}
