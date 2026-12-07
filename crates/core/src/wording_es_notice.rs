//! 文言の表: Españolの知らせ（操作の結果・状態の行の右側）（ADR 0011 の決定 2）。

use crate::notice_columns_word::NoticeColumnsWord;
use crate::notice_copy_word::NoticeCopyWord;
use crate::notice_edit_word::NoticeEditWord;
use crate::notice_export_word::NoticeExportWord;
use crate::notice_find_word::NoticeFindWord;
use crate::notice_outside_word::NoticeOutsideWord;
use crate::notice_paste_word::NoticePasteWord;
use crate::notice_reading_word::NoticeReadingWord;
use crate::notice_replace_word::NoticeReplaceWord;
use crate::notice_rows_word::NoticeRowsWord;
use crate::notice_save_problem_word::NoticeSaveProblemWord;
use crate::notice_save_word::NoticeSaveWord;
use crate::notice_totals_word::NoticeTotalsWord;
use crate::notice_view_word::NoticeViewWord;
use crate::notice_word::NoticeWord;

/// 語 `word` のEspañolの型紙。
pub(crate) const fn text(word: NoticeWord) -> &'static str {
    match word {
        NoticeWord::SettingsUnsaved => {
            "No se pudo guardar la configuración (solo se aplica a esta sesión)"
        }
        NoticeWord::Find(word) => find(word),
        NoticeWord::Replace(word) => replace(word),
        NoticeWord::Paste(word) => paste(word),
        NoticeWord::Copy(word) => copy(word),
        NoticeWord::View(word) => view(word),
        NoticeWord::Edit(word) => edit(word),
        NoticeWord::Save(word) => save(word),
        NoticeWord::SaveProblem(word) => save_problem(word),
        NoticeWord::Reading(word) => reading(word),
        NoticeWord::Rows(word) => rows(word),
        NoticeWord::Columns(word) => columns(word),
        NoticeWord::Outside(word) => outside(word),
        NoticeWord::Export(word) => export(word),
        NoticeWord::Totals(word) => totals(word),
    }
}

/// 探した結果の知らせ。
const fn find(word: NoticeFindWord) -> &'static str {
    match word {
        NoticeFindWord::HeaderProblemAt => {
            "Hay un problema en la fila {0} del encabezado (F8 para el siguiente)"
        }
        NoticeFindWord::Wrapped => {
            "Se llegó al final de la tabla y se encontró una coincidencia continuando desde el otro extremo"
        }
        NoticeFindWord::NotFound => "No se encontró",
        NoticeFindWord::Stopped => "Se detuvo la búsqueda",
        NoticeFindWord::Failed => "No se pudo leer el archivo, así que se detuvo la búsqueda",
        NoticeFindWord::NothingToRepeat => "No hay nada que seguir buscando (Ctrl+F para buscar)",
        NoticeFindWord::BrokenPattern => {
            "No se pudo leer la expresión regular, así que no se buscó (Alt+R para texto literal)"
        }
        NoticeFindWord::EditedStructure => {
            "Hay cambios sin guardar. Se volverá a comprobar después de guardar"
        }
        NoticeFindWord::NoRagged => "No se encontraron filas que coincidan",
        NoticeFindWord::NoShape => {
            "No se puede determinar el número de columnas del encabezado, así que no se pueden comparar"
        }
        NoticeFindWord::NoUnclosedQuote => {
            "No se ha encontrado ninguna comilla sin cerrar (se sabrá cuando termine el índice)"
        }
    }
}

/// 置き換えた結果の知らせ。
const fn replace(word: NoticeReplaceWord) -> &'static str {
    match word {
        NoticeReplaceWord::Replaced => "Celdas reemplazadas: {0}{1} (Ctrl+Z para deshacer)",
        NoticeReplaceWord::NothingToReplace => "No había celdas que reemplazar{0}",
        NoticeReplaceWord::TooMany => {
            "Cambiarían más de 1.000.000 de celdas, así que no se reemplazó nada (reduzca el rango o la condición)"
        }
        NoticeReplaceWord::Changed => {
            "La tabla cambió durante el recuento, así que no se reemplazó nada (vuelva a contar)"
        }
        NoticeReplaceWord::Stopped => "Se detuvo el reemplazo",
        NoticeReplaceWord::Failed => "No se pudo leer el archivo, así que se detuvo el reemplazo",
        NoticeReplaceWord::SkippedNote => {
            "; se omitieron las filas cortadas en 1 MiB, cuyos valores completos no se ven: {0}"
        }
    }
}

/// 貼り付けと切り取りの知らせ。
const fn paste(word: NoticePasteWord) -> &'static str {
    match word {
        NoticePasteWord::Cut => {
            "Cortado, filas × columnas: {0} × {1} (el original permanece hasta que pegue · Esc para cancelar)"
        }
        NoticePasteWord::Unread => {
            "No se pudieron leer del archivo las filas del lugar de pegado, así que no se pegó nada"
        }
        NoticePasteWord::CutManyRanges => {
            "No se pueden cortar rangos separados (seleccione un solo rango)"
        }
        NoticePasteWord::TooLarge => {
            "El contenido es demasiado grande, así que no se pegó nada (hasta 1.000.000 de celdas · 64 MiB)"
        }
        NoticePasteWord::AwaitIndex => {
            "El pegado podría pasar del final de la tabla; pegue cuando se hayan contado las filas (por ahora solo se ha contado la parte visible)"
        }
        NoticePasteWord::Pasted => "Pegado, filas × columnas: {0} × {1}",
        NoticePasteWord::Moved => "Movido, filas × columnas: {0} × {1}",
        NoticePasteWord::AddedColumns => "{0} (columnas añadidas: {1})",
        NoticePasteWord::AddedRows => "{0} (filas añadidas: {1})",
        NoticePasteWord::AddedBoth => "{0} (filas añadidas: {1} · columnas añadidas: {2})",
    }
}

/// コピーの知らせ。
const fn copy(word: NoticeCopyWord) -> &'static str {
    match word {
        NoticeCopyWord::Copied => "Copiado, filas × columnas: {0} × {1}",
        NoticeCopyWord::CopiedCut => {
            "Copiado, filas × columnas: {0} × {1} (filas con valores cortados en 1 MiB: {2})"
        }
        NoticeCopyWord::TooLarge => "La selección es demasiado grande, así que no se copió nada",
        NoticeCopyWord::LooksBinary => "No parece un archivo de texto (contiene bytes NUL)",
        NoticeCopyWord::RangesNotAligned => {
            "Los rangos separados solo se pueden copiar si sus filas o columnas están alineadas"
        }
        NoticeCopyWord::AwaitsIndex => {
            "Copie cuando se hayan contado las filas hasta el final del archivo (se está creando el índice)"
        }
        NoticeCopyWord::Failed => "No se pudo copiar al portapapeles",
        NoticeCopyWord::Nothing => "No hay filas que copiar",
    }
}

/// 表示と窓の知らせ。
const fn view(word: NoticeViewWord) -> &'static str {
    match word {
        NoticeViewWord::Zoom => "Tamaño del texto {0}%",
        NoticeViewWord::Theme => "Tema {0} ({1} / {2})",
        NoticeViewWord::FrozenOff => "Se dejaron de inmovilizar las columnas",
        NoticeViewWord::Frozen => {
            "Columnas inmovilizadas a la izquierda: {0} (permanecen al desplazarse en horizontal)"
        }
        NoticeViewWord::NewWindowFailed => "No se pudo abrir la ventana de la tabla nueva",
        NoticeViewWord::NoFileChooser => {
            "Aquí no se puede mostrar el selector de archivos. Suelte el archivo en la ventana o indíquelo al iniciar"
        }
    }
}

/// 編集と読み取り専用の知らせ。
const fn edit(word: NoticeEditWord) -> &'static str {
    match word {
        NoticeEditWord::Undone => "Deshecho (celdas: {0})",
        NoticeEditWord::Redone => "Rehecho (celdas: {0})",
        NoticeEditWord::NothingToUndo => "No hay nada que deshacer",
        NoticeEditWord::NothingToRedo => "No hay nada que rehacer",
        NoticeEditWord::CutRecord => {
            "No se pueden editar las celdas de una fila cortada en 1 MiB (no se puede leer la fila entera, así que al guardar no se podría restaurar)"
        }
        NoticeEditWord::MissingCell => "Esta fila no tiene celda en esta columna",
        NoticeEditWord::NoHeaderToRename => {
            "No hay fila de encabezado, así que no se pueden editar los nombres de las columnas (elíjala con «Elegir las filas de encabezado…» en la paleta)"
        }
        NoticeEditWord::TrimNoShape => {
            "No se puede determinar el número de columnas del encabezado, así que no se pueden comparar las celdas sobrantes"
        }
        NoticeEditWord::TrimNone => "Esta fila no tiene celdas más allá del encabezado",
        NoticeEditWord::Trimmed => {
            "Celdas eliminadas más allá del encabezado: {0} (Ctrl+Z para deshacer · al guardar la fila será más corta)"
        }
        NoticeEditWord::ReadOnlyOn => {
            "Solo lectura activado (no se realizan operaciones que cambien la tabla)"
        }
        NoticeEditWord::ReadOnlyOff => "Solo lectura desactivado",
        NoticeEditWord::ReadOnlyRefused => {
            "Solo lectura. Para editar, desactívelo con «Alternar solo lectura» en Ctrl+Shift+P"
        }
        NoticeEditWord::OpenedLocked => {
            "Otra aplicación (como Excel) tiene abierto el archivo, así que se abrió en solo lectura"
        }
        NoticeEditWord::OpenedDenied => {
            "No hay permiso de escritura, así que el archivo se abrió en solo lectura"
        }
    }
}

/// 保存の知らせ。
const fn save(word: NoticeSaveWord) -> &'static str {
    match word {
        NoticeSaveWord::NothingToSave => "No hay cambios, así que no se guardó nada",
        NoticeSaveWord::StillSaving => "Guardando. No se puede editar hasta que termine",
        NoticeSaveWord::ReopenFailed => {
            "Guardado. No se pudo volver a abrir el archivo, así que la vista sigue siendo la anterior al guardado"
        }
        NoticeSaveWord::Saved => "Guardado (celdas: {0} · se mantiene {1})",
        NoticeSaveWord::SavedArranged => {
            "Guardado (celdas: {0} · también el orden de filas y columnas · se mantiene {1})"
        }
        NoticeSaveWord::SavedPlain => "Guardado",
        NoticeSaveWord::Unrepresentable => {
            "«{1}» U+{2} en {0} no se puede representar en {3}, así que no se pudo guardar (corríjalo y pulse Ctrl+S · sus cambios se conservan)"
        }
        NoticeSaveWord::UnrepresentableMany => {
            "«{1}» U+{2} en {0} no se puede representar en {3}, así que no se pudo guardar (celdas con este carácter: {4} · corríjalas y pulse Ctrl+S · sus cambios se conservan)"
        }
    }
}

/// 保存できなかった理由の知らせ。
const fn save_problem(word: NoticeSaveProblemWord) -> &'static str {
    match word {
        NoticeSaveProblemWord::ChangedOutside => {
            "Otra aplicación cambió el archivo después de abrirlo, así que no se sobrescribió"
        }
        NoticeSaveProblemWord::Locked => {
            "Otra aplicación tiene abierto el archivo, así que no se pudo guardar"
        }
        NoticeSaveProblemWord::Unrepresentable => {
            "«{0}» no se puede representar en la codificación del archivo, así que no se pudo guardar"
        }
        NoticeSaveProblemWord::HardLinked => "El archivo tiene enlaces duros, así que no se guardó",
        NoticeSaveProblemWord::NoSpace => {
            "No hay espacio libre suficiente en el destino, así que no se guardó (necesario {0} · libre {1})"
        }
        NoticeSaveProblemWord::Interrupted => {
            "La sustitución del archivo se detuvo a medias. El contenido nuevo quedó en .nene-ledger-*.tmp, en la misma carpeta"
        }
        NoticeSaveProblemWord::Unplannable => {
            "No se pudieron leer las filas editadas, así que no se pudo guardar"
        }
        NoticeSaveProblemWord::Cancelled => "Se canceló el guardado. El archivo no ha cambiado",
        NoticeSaveProblemWord::Untitled => {
            "La tabla nueva aún no tiene archivo. Pulse Ctrl+Shift+S para guardarla con un nombre"
        }
        NoticeSaveProblemWord::Other => "No se pudo guardar",
        NoticeSaveProblemWord::Kept => "{0} (sus cambios se conservan)",
        NoticeSaveProblemWord::KeptLocked => {
            "{0} (sus cambios se conservan · ciérrelo y pulse Ctrl+S · Ctrl+Shift+S para guardar con otro nombre)"
        }
        NoticeSaveProblemWord::Bytes => "{0} B",
    }
}

/// 読み方と判別の知らせ。
const fn reading(word: NoticeReadingWord) -> &'static str {
    match word {
        NoticeReadingWord::NeedsFile => {
            "No se puede cambiar la lectura de una tabla nueva (guárdela antes con un nombre)"
        }
        NoticeReadingWord::NeedsSave => {
            "No se puede cambiar la lectura mientras haya cambios (guarde antes con Ctrl+S)"
        }
        NoticeReadingWord::MemoryChanged => {
            "El archivo original ha cambiado, así que no se usó la lectura recordada y se detectó automáticamente"
        }
        NoticeReadingWord::MemoryUnavailable => {
            "No se pudieron leer las lecturas recordadas, así que se detectó automáticamente (la configuración no se cambia)"
        }
        NoticeReadingWord::MemoryUnsaved => {
            "No se pudo recordar la lectura (la operación sobre la tabla se completó)"
        }
        NoticeReadingWord::BothUnsure => {
            "Codificación y formato dudosos (abierto como {0}) · Ctrl+Shift+P → «encoding» / «detect»"
        }
        NoticeReadingWord::EncodingUnsure => {
            "Codificación dudosa (abierto como {0}) · Ctrl+Shift+P → «encoding» para volver a elegir"
        }
        NoticeReadingWord::QuotingUnsure => {
            "{0}: seguro. La lectura de las comillas no está decidida (abierto como {1} · también puede ser {2}) · Ctrl+Shift+P → «detect» para volver a elegir"
        }
        NoticeReadingWord::DialectUnsureRival => {
            "Formato dudoso (abierto como {0} · también puede ser {1}) · Ctrl+Shift+P → «detect» para volver a elegir"
        }
        NoticeReadingWord::DialectUnsure => {
            "Formato dudoso (abierto como {0}) · Ctrl+Shift+P → «detect» para volver a elegir"
        }
        NoticeReadingWord::DialectName => "{0}, {1}",
    }
}

/// 行の足し消しの知らせ。
const fn rows(word: NoticeRowsWord) -> &'static str {
    match word {
        NoticeRowsWord::Inserted => "Filas añadidas: {0}",
        NoticeRowsWord::Duplicated => "Filas duplicadas: {0} (Ctrl+Z para deshacer)",
        NoticeRowsWord::Moved => "Filas movidas: {0} (Ctrl+Z para deshacer)",
        NoticeRowsWord::Removed => "Filas eliminadas: {0} (Ctrl+Z para deshacer)",
        NoticeRowsWord::Undone => "Deshecho (filas: {0})",
        NoticeRowsWord::Redone => "Rehecho (filas: {0})",
        NoticeRowsWord::Unread => "No se pudieron leer las filas, así que se canceló la operación",
        NoticeRowsWord::TooMany => {
            "Hay demasiadas filas para esta operación (máximo de filas: {0})"
        }
        NoticeRowsWord::AwaitIndex => {
            "El final de la tabla se puede usar cuando se conozca el número de filas (se está creando el índice)"
        }
    }
}

/// 列の足し消しの知らせ。
const fn columns(word: NoticeColumnsWord) -> &'static str {
    match word {
        NoticeColumnsWord::Inserted => "Columnas añadidas: {0}",
        NoticeColumnsWord::Removed => "Columnas eliminadas: {0} (Ctrl+Z para deshacer)",
        NoticeColumnsWord::Undone => "Deshecho (columnas: {0})",
        NoticeColumnsWord::Redone => "Rehecho (columnas: {0})",
        NoticeColumnsWord::Reordered => {
            "Las columnas reordenadas están separadas, así que no se pueden añadir ni eliminar columnas (use antes «Restablecer el orden de las columnas»)"
        }
        NoticeColumnsWord::KeepOne => "No se pueden eliminar todas las columnas",
        NoticeColumnsWord::Moved => "Columnas movidas: {0} (Ctrl+Z para deshacer)",
        NoticeColumnsWord::Duplicated => "Columnas duplicadas: {0} (Ctrl+Z para deshacer)",
        NoticeColumnsWord::AwaitIndex => {
            "Las columnas se pueden duplicar, dividir o unir cuando se conozca el número de filas (se está creando el índice)"
        }
        NoticeColumnsWord::Split => {
            "Columna dividida; columnas añadidas a la derecha: {0} (la columna original se conserva · Ctrl+Z para deshacer)"
        }
        NoticeColumnsWord::Joined => {
            "Columnas unidas: {0}; se añadió una columna a la derecha (las columnas originales se conservan · Ctrl+Z para deshacer)"
        }
        NoticeColumnsWord::SplitNeedsOne => {
            "Solo se puede dividir una columna a la vez (seleccione una sola columna)"
        }
        NoticeColumnsWord::JoinNeedsTwo => {
            "Seleccione dos o más columnas contiguas para unir (haga clic en un encabezado de columna y luego Shift+clic en la contigua)"
        }
        NoticeColumnsWord::UnreadableSplit => {
            "No se pudo leer la forma de dividir (escriba los caracteres delimitadores · la expresión regular debe poder dividir · anchos fijos como 3,5)"
        }
        NoticeColumnsWord::NothingSplits => {
            "Con esa forma de dividir no se divide el valor de ninguna fila (no se añadieron columnas)"
        }
    }
}

/// 外からの変更と読み直しの知らせ。
const fn outside(word: NoticeOutsideWord) -> &'static str {
    match word {
        NoticeOutsideWord::Changed => {
            "El archivo cambió fuera de la aplicación · F5 para volver a leerlo"
        }
        NoticeOutsideWord::ChangedEdited => {
            "El archivo cambió fuera de la aplicación · sus cambios se conservan · F5 para descartarlos y volver a leerlo"
        }
        NoticeOutsideWord::Missing => {
            "No se encuentra el archivo (se eliminó o se movió) · devuélvalo a su sitio y pulse F5 para volver a leerlo"
        }
        NoticeOutsideWord::MissingEdited => {
            "No se encuentra el archivo (se eliminó o se movió) · sus cambios se conservan"
        }
        NoticeOutsideWord::DiscardToReload => {
            "Pulse F5 otra vez para descartar sus cambios y volver a leer (cualquier otra tecla cancela)"
        }
        NoticeOutsideWord::Reloaded => "Se volvió a leer (misma lectura)",
        NoticeOutsideWord::ReloadFailed => {
            "No se pudo volver a leer (no se puede abrir el archivo). La tabla sigue como estaba"
        }
        NoticeOutsideWord::NothingToReload => "Una tabla nueva no tiene archivo que volver a leer",
    }
}

/// 書き出しの知らせ。
const fn export(word: NoticeExportWord) -> &'static str {
    match word {
        NoticeExportWord::Written => "Exportado ({0}) · el archivo actual no ha cambiado",
        NoticeExportWord::Busy => "Exportando. No se puede editar hasta que termine",
        NoticeExportWord::Unrepresentable => {
            "Celdas con caracteres que no se pueden representar en {0}: {1}; no se exportó nada (se pasó a la primera de esas celdas)"
        }
        NoticeExportWord::SameFile => {
            "El destino de la exportación es el mismo que el archivo actual. Elija otro nombre (no se exportó nada)"
        }
        NoticeExportWord::Cancelled => {
            "Se canceló la exportación. No se creó el archivo de destino"
        }
        NoticeExportWord::NoSpace => {
            "No hay espacio libre suficiente en el destino, así que no se exportó nada (necesario {0} · libre {1})"
        }
        NoticeExportWord::Locked => {
            "Otra aplicación tiene abierto el destino, así que no se pudo exportar (ciérrelo e inténtelo de nuevo)"
        }
        NoticeExportWord::ChangedOutside => {
            "El archivo cambió fuera de la aplicación durante la exportación, así que se detuvo"
        }
        NoticeExportWord::Unplannable => {
            "Hay filas que no se pueden leer o que son demasiado largas, así que no se pudo exportar"
        }
        NoticeExportWord::Failed => "No se pudo exportar",
    }
}

/// 選んだ範囲の集計の文。
const fn totals(word: NoticeTotalsWord) -> &'static str {
    match word {
        NoticeTotalsWord::Counting => "Calculando los totales {0}% (Esc para detener)",
        NoticeTotalsWord::Stopped => "Se detuvo el cálculo de los totales",
        NoticeTotalsWord::Failed => "No se pudieron calcular los totales",
        NoticeTotalsWord::Truncated => {
            "No se puede leer entera una fila larga, así que no se pueden calcular los totales"
        }
        NoticeTotalsWord::RaggedHead => "Filas con otro número de columnas",
        NoticeTotalsWord::RaggedRows => "Filas con otro número de columnas: {0}",
        NoticeTotalsWord::Count => "Recuento {0}",
        NoticeTotalsWord::Sum => "Suma {0}",
        NoticeTotalsWord::Overflow => "desbordamiento",
        NoticeTotalsWord::Average => "Promedio {0}",
        NoticeTotalsWord::Range => "Rango {0} a {1}",
        NoticeTotalsWord::Rewritten => "Leídos con símbolos o exponentes {0}",
        NoticeTotalsWord::NotNumbers => "No numéricos {0}",
        NoticeTotalsWord::Empties => "Vacías {0}",
    }
}
