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
use crate::notice_sheet_word::NoticeSheetWord;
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
        NoticeWord::Sheet(word) => sheet(word),
    }
}

/// 探した結果の知らせ。
const fn find(word: NoticeFindWord) -> &'static str {
    match word {
        NoticeFindWord::HeaderProblemAt => {
            "Hay un problema en la fila {0} del encabezado (F8 para el siguiente)"
        }
        NoticeFindWord::Wrapped => {
            "Se llegó al final de la tabla y se encontró una coincidencia al continuar desde el otro extremo"
        }
        NoticeFindWord::NotFound => "No se encontraron coincidencias",
        NoticeFindWord::Stopped => "Se detuvo la búsqueda",
        NoticeFindWord::Failed => "No se pudo leer el archivo; se detuvo la búsqueda",
        NoticeFindWord::NothingToRepeat => "No hay nada que seguir buscando (Ctrl+F para buscar)",
        NoticeFindWord::BrokenPattern => {
            "La expresión regular no es válida; no se buscó (Alt+R para buscar como texto literal)"
        }
        NoticeFindWord::EditedStructure => {
            "Hay cambios sin guardar. Se volverá a comprobar después de guardar"
        }
        NoticeFindWord::NoRagged => "No se encontraron filas que coincidan",
        NoticeFindWord::NoShape => {
            "No se puede comparar el número de columnas porque se desconoce el del encabezado"
        }
        NoticeFindWord::NoUnclosedQuote => {
            "No se han encontrado comillas sin cerrar (se sabrá con certeza cuando termine la indexación)"
        }
    }
}

/// 置き換えた結果の知らせ。
const fn replace(word: NoticeReplaceWord) -> &'static str {
    match word {
        NoticeReplaceWord::Replaced => "Celdas reemplazadas: {0}{1} (Ctrl+Z para deshacer)",
        NoticeReplaceWord::NothingToReplace => "No había celdas que reemplazar{0}",
        NoticeReplaceWord::TooMany => {
            "Cambiaría más de un millón de celdas; no se reemplazó nada (reduzca el rango o las condiciones)"
        }
        NoticeReplaceWord::Changed => {
            "La tabla cambió durante el recuento; no se reemplazó nada (vuelva a contar)"
        }
        NoticeReplaceWord::Stopped => "Se detuvo el reemplazo",
        NoticeReplaceWord::Failed => "No se pudo leer el archivo; se detuvo el reemplazo",
        NoticeReplaceWord::SkippedNote => {
            "; se omitieron las filas truncadas en 1 MiB, cuyos valores no se ven completos: {0}"
        }
    }
}

/// 貼り付けと切り取りの知らせ。
const fn paste(word: NoticePasteWord) -> &'static str {
    match word {
        NoticePasteWord::Cut => {
            "Cortado: {0}F × {1}C (el original se conserva hasta pegar · Esc para cancelar)"
        }
        NoticePasteWord::Unread => {
            "No se pegó nada porque no se pudieron leer del archivo las filas de destino"
        }
        NoticePasteWord::CutManyRanges => {
            "No se pueden cortar rangos separados (seleccione un solo rango)"
        }
        NoticePasteWord::TooLarge => {
            "El contenido es demasiado grande; no se pegó nada (máximo: un millón de celdas · 64 MiB)"
        }
        NoticePasteWord::AwaitIndex => {
            "El pegado podría sobrepasar el final de la tabla; pegue cuando se hayan contado las filas (por ahora solo se ha contado la parte visible)"
        }
        NoticePasteWord::Pasted => "Pegado: {0}F × {1}C",
        NoticePasteWord::Moved => "Movido: {0}F × {1}C",
        NoticePasteWord::AddedColumns => "{0} (columnas agregadas: {1})",
        NoticePasteWord::AddedRows => "{0} (filas agregadas: {1})",
        NoticePasteWord::AddedBoth => "{0} (filas agregadas: {1} · columnas agregadas: {2})",
    }
}

/// コピーの知らせ。
const fn copy(word: NoticeCopyWord) -> &'static str {
    match word {
        NoticeCopyWord::Copied => "Copiado: {0}F × {1}C",
        NoticeCopyWord::CopiedCut => {
            "Copiado: {0}F × {1}C (filas con valores truncados en 1 MiB: {2})"
        }
        NoticeCopyWord::TooLarge => "La selección es demasiado grande; no se copió nada",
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
        NoticeViewWord::Zoom => "Tamaño del texto: {0}%",
        NoticeViewWord::FocusMotionOn => "Animación del cursor: activada",
        NoticeViewWord::FocusMotionOff => "Animación del cursor: desactivada",
        NoticeViewWord::Theme => "Tema: {0} ({1} / {2})",
        NoticeViewWord::FrozenOff => "Las columnas ya no están inmovilizadas",
        NoticeViewWord::Frozen => {
            "Columnas inmovilizadas a la izquierda: {0} (permanecen al desplazarse en horizontal)"
        }
        NoticeViewWord::NewWindowFailed => "No se pudo abrir la ventana de la tabla nueva",
        NoticeViewWord::DropInPane => "Suelta un archivo aquí para abrirlo en el otro panel",
        NoticeViewWord::NoFileChooser => {
            "Aquí no se puede mostrar el cuadro para elegir archivos. Arrastre el archivo a la ventana o indíquelo al iniciar la aplicación"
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
            "No se pueden editar las celdas de una fila truncada en 1 MiB (la fila no se puede leer entera, por lo que no se podría reconstruir al guardar)"
        }
        NoticeEditWord::MissingCell => "Esta fila no tiene celda en esta columna",
        NoticeEditWord::NoHeaderToRename => {
            "No hay fila de encabezado, por lo que no se pueden editar los nombres de las columnas (defínala con «Elegir las filas de encabezado…» en la paleta)"
        }
        NoticeEditWord::TrimNoShape => {
            "No se pueden determinar las celdas sobrantes porque se desconoce el número de columnas del encabezado"
        }
        NoticeEditWord::TrimNone => "Esta fila no tiene celdas sobrantes más allá del encabezado",
        NoticeEditWord::Trimmed => {
            "Celdas sobrantes eliminadas: {0} (Ctrl+Z para deshacer · al guardar, la fila será más corta)"
        }
        NoticeEditWord::ReadOnlyOn => {
            "Solo lectura activado (no se permiten operaciones que modifiquen la tabla)"
        }
        NoticeEditWord::ReadOnlyOff => "Solo lectura desactivado",
        NoticeEditWord::ReadOnlyRefused => {
            "La tabla está en solo lectura. Para editar, desactívelo con «Alternar solo lectura» (Ctrl+Shift+P)"
        }
        NoticeEditWord::OpenedLocked => {
            "El archivo se abrió en solo lectura porque otra aplicación (como Excel) lo tiene abierto"
        }
        NoticeEditWord::OpenedDenied => {
            "El archivo se abrió en solo lectura porque no hay permiso de escritura"
        }
    }
}

/// 保存の知らせ。
const fn save(word: NoticeSaveWord) -> &'static str {
    match word {
        NoticeSaveWord::NothingToSave => "No hay cambios que guardar",
        NoticeSaveWord::StillSaving => "Guardando. No se puede editar hasta que termine",
        NoticeSaveWord::ReopenFailed => {
            "Guardado. No se pudo volver a abrir el archivo; la vista sigue siendo la anterior al guardado"
        }
        NoticeSaveWord::Saved => "Guardado (celdas: {0} · se mantiene {1})",
        NoticeSaveWord::SavedArranged => {
            "Guardado (celdas: {0} · también el orden de filas y columnas · se mantiene {1})"
        }
        NoticeSaveWord::SavedPlain => "Guardado",
        NoticeSaveWord::Unrepresentable => {
            "No se pudo guardar: «{1}» U+{2} en {0} no se puede representar en {3} (corríjalo y presione Ctrl+S · sus cambios se conservan)"
        }
        NoticeSaveWord::UnrepresentableMany => {
            "No se pudo guardar: «{1}» U+{2} en {0} no se puede representar en {3} (celdas con este carácter: {4} · corríjalas y presione Ctrl+S · sus cambios se conservan)"
        }
    }
}

/// 保存できなかった理由の知らせ。
const fn save_problem(word: NoticeSaveProblemWord) -> &'static str {
    match word {
        NoticeSaveProblemWord::ChangedOutside => {
            "No se sobrescribió el archivo porque otra aplicación lo modificó después de abrirlo"
        }
        NoticeSaveProblemWord::Locked => {
            "No se pudo guardar porque otra aplicación tiene abierto el archivo"
        }
        NoticeSaveProblemWord::Unrepresentable => {
            "No se pudo guardar porque «{0}» no se puede representar en la codificación del archivo"
        }
        NoticeSaveProblemWord::HardLinked => {
            "No se guardó porque el archivo tiene vínculos físicos (hard links)"
        }
        NoticeSaveProblemWord::NoSpace => {
            "No se guardó porque no hay espacio libre suficiente en el destino (necesario: {0} · libre: {1})"
        }
        NoticeSaveProblemWord::Interrupted => {
            "La sustitución del archivo se interrumpió. El contenido nuevo quedó en .nene-ledger-*.tmp, en la misma carpeta"
        }
        NoticeSaveProblemWord::Unplannable => {
            "No se pudo guardar porque no se pudieron leer las filas editadas"
        }
        NoticeSaveProblemWord::Cancelled => "Se canceló el guardado. El archivo no ha cambiado",
        NoticeSaveProblemWord::Untitled => {
            "La tabla nueva aún no tiene archivo. Presione Ctrl+Shift+S para guardarla con un nombre"
        }
        NoticeSaveProblemWord::Other => "No se pudo guardar",
        NoticeSaveProblemWord::Kept => "{0} (sus cambios se conservan)",
        NoticeSaveProblemWord::KeptLocked => {
            "{0} (sus cambios se conservan · ciérrelo y presione Ctrl+S · Ctrl+Shift+S para guardar con otro nombre)"
        }
        NoticeSaveProblemWord::Bytes => "{0} B",
    }
}

/// 読み方と判別の知らせ。
const fn reading(word: NoticeReadingWord) -> &'static str {
    match word {
        NoticeReadingWord::NeedsFile => {
            "No se pueden cambiar las opciones de lectura de una tabla nueva (guárdela antes con un nombre)"
        }
        NoticeReadingWord::NeedsSave => {
            "No se pueden cambiar las opciones de lectura mientras haya cambios sin guardar (guarde antes con Ctrl+S)"
        }
        NoticeReadingWord::MemoryChanged => {
            "El archivo original cambió; no se usaron las opciones de lectura recordadas y se detectaron automáticamente"
        }
        NoticeReadingWord::MemoryUnavailable => {
            "No se pudieron leer las opciones de lectura recordadas; se detectaron automáticamente (la configuración no se modifica)"
        }
        NoticeReadingWord::MemoryUnsaved => {
            "No se pudieron recordar las opciones de lectura (la operación sobre la tabla se completó)"
        }
        NoticeReadingWord::BothUnsure => {
            "Codificación y formato dudosos (abierto como {0}) · Ctrl+Shift+P → «codificación» / «detectado»"
        }
        NoticeReadingWord::EncodingUnsure => {
            "Codificación dudosa (abierto como {0}) · Ctrl+Shift+P → «codificación» para volver a elegir"
        }
        NoticeReadingWord::QuotingUnsure => {
            "{0}: seguro. No se pudo determinar la lectura de las comillas (abierto como {1} · también puede ser {2}) · Ctrl+Shift+P → «detectado» para volver a elegir"
        }
        NoticeReadingWord::DialectUnsureRival => {
            "Formato dudoso (abierto como {0} · también puede ser {1}) · Ctrl+Shift+P → «detectado» para volver a elegir"
        }
        NoticeReadingWord::DialectUnsure => {
            "Formato dudoso (abierto como {0}) · Ctrl+Shift+P → «detectado» para volver a elegir"
        }
        NoticeReadingWord::DialectName => "{0}, {1}",
    }
}

/// 行の足し消しの知らせ。
const fn rows(word: NoticeRowsWord) -> &'static str {
    match word {
        NoticeRowsWord::Inserted => "Filas insertadas: {0}",
        NoticeRowsWord::Duplicated => "Filas duplicadas: {0} (Ctrl+Z para deshacer)",
        NoticeRowsWord::Moved => "Filas movidas: {0} (Ctrl+Z para deshacer)",
        NoticeRowsWord::Removed => "Filas eliminadas: {0} (Ctrl+Z para deshacer)",
        NoticeRowsWord::Undone => "Deshecho (filas: {0})",
        NoticeRowsWord::Redone => "Rehecho (filas: {0})",
        NoticeRowsWord::Unread => "No se pudieron leer las filas; se canceló la operación",
        NoticeRowsWord::TooMany => {
            "Hay demasiadas filas para esta operación (máximo de filas: {0})"
        }
        NoticeRowsWord::AwaitIndex => {
            "El final de la tabla se podrá usar cuando se conozca el número de filas (se está creando el índice)"
        }
    }
}

/// 列の足し消しの知らせ。
const fn columns(word: NoticeColumnsWord) -> &'static str {
    match word {
        NoticeColumnsWord::FormulaRewritten => {
            "Columna con fórmula reescrita ({0} filas · Ctrl+Z para deshacer)"
        }
        NoticeColumnsWord::FormulaReason => "{0}: {1}",
        NoticeColumnsWord::FormulaNameTaken => {
            "Ya existe una columna con ese nombre (elija otro nombre)"
        }
        NoticeColumnsWord::FormulaText => "Fórmula: {0}",
        NoticeColumnsWord::FormulaWritten => {
            "Columna con fórmula añadida ({0} filas · Ctrl+Z para deshacer)"
        }
        NoticeColumnsWord::FormulaBlank => "{0} resultados vacíos ({1})",
        NoticeColumnsWord::FormulaPercent => "{0} filas con % leído como tasa",
        NoticeColumnsWord::UnreadableFormula => {
            "No se puede leer la fórmula (vea la nota bajo el campo)"
        }
        NoticeColumnsWord::Inserted => "Columnas insertadas: {0}",
        NoticeColumnsWord::Removed => "Columnas eliminadas: {0} (Ctrl+Z para deshacer)",
        NoticeColumnsWord::Undone => "Deshecho (columnas: {0})",
        NoticeColumnsWord::Redone => "Rehecho (columnas: {0})",
        NoticeColumnsWord::Reordered => {
            "No se pueden insertar ni eliminar columnas porque las columnas reordenadas no son contiguas (use antes «Restablecer el orden de las columnas»)"
        }
        NoticeColumnsWord::KeepOne => "No se pueden eliminar todas las columnas",
        NoticeColumnsWord::Moved => "Columnas movidas: {0} (Ctrl+Z para deshacer)",
        NoticeColumnsWord::Duplicated => "Columnas duplicadas: {0} (Ctrl+Z para deshacer)",
        NoticeColumnsWord::FormulaAwaitIndex => {
            "Las fórmulas estarán disponibles al terminar la indexación"
        }
        NoticeColumnsWord::FormulaView => {
            "Quita el orden y los filtros y muestra todas las filas para usar fórmulas"
        }
        NoticeColumnsWord::FormulaLimit => {
            "Límite de fórmulas: {1} filas. Hay {0} con cabeceras y preámbulo"
        }
        NoticeColumnsWord::AwaitIndex => {
            "Las columnas se podrán duplicar, dividir o unir cuando se conozca el número de filas (se está creando el índice)"
        }
        NoticeColumnsWord::Split => {
            "Columna dividida; columnas agregadas a la derecha: {0} (la columna original se conserva · Ctrl+Z para deshacer)"
        }
        NoticeColumnsWord::Joined => {
            "Columnas unidas: {0}; se agregó una columna a la derecha (las columnas originales se conservan · Ctrl+Z para deshacer)"
        }
        NoticeColumnsWord::SplitNeedsOne => {
            "Solo se puede dividir una columna a la vez (seleccione una sola columna)"
        }
        NoticeColumnsWord::JoinNeedsTwo => {
            "Seleccione dos o más columnas contiguas para unir (haga clic en un encabezado de columna y luego Shift+clic en la contigua)"
        }
        NoticeColumnsWord::UnreadableSplit => {
            "No se entiende la forma de dividir (escriba los caracteres delimitadores · la expresión regular debe coincidir con el punto de división · anchos fijos, p. ej. 3,5)"
        }
        NoticeColumnsWord::NothingSplits => {
            "Con esa forma de dividir no se divide el valor de ninguna fila (no se agregaron columnas)"
        }
    }
}

/// 外からの変更と読み直しの知らせ。
const fn outside(word: NoticeOutsideWord) -> &'static str {
    match word {
        NoticeOutsideWord::Changed => {
            "El archivo cambió fuera de la aplicación · F5 para recargarlo"
        }
        NoticeOutsideWord::ChangedEdited => {
            "El archivo cambió fuera de la aplicación · sus cambios se conservan · F5 para descartarlos y recargarlo"
        }
        NoticeOutsideWord::Missing => {
            "No se encuentra el archivo (se eliminó o se movió) · devuélvalo a su ubicación y presione F5 para recargarlo"
        }
        NoticeOutsideWord::MissingEdited => {
            "No se encuentra el archivo (se eliminó o se movió) · sus cambios se conservan"
        }
        NoticeOutsideWord::DiscardToReload => {
            "Presione F5 otra vez para descartar sus cambios y recargar el archivo (cualquier otra tecla cancela)"
        }
        NoticeOutsideWord::Reloaded => "Archivo recargado (mismas opciones de lectura)",
        NoticeOutsideWord::ReloadFailed => {
            "No se pudo recargar (no se puede abrir el archivo). La tabla sigue como estaba"
        }
        NoticeOutsideWord::NothingToReload => "Una tabla nueva no tiene archivo que recargar",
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
            "No se exportó nada porque no hay espacio libre suficiente en el destino (necesario: {0} · libre: {1})"
        }
        NoticeExportWord::Locked => {
            "No se pudo exportar porque otra aplicación tiene abierto el archivo de destino (ciérrelo e inténtelo de nuevo)"
        }
        NoticeExportWord::ChangedOutside => {
            "Se detuvo la exportación porque el archivo cambió fuera de la aplicación mientras se exportaba"
        }
        NoticeExportWord::Unplannable => {
            "No se pudo exportar porque hay filas que no se pueden leer o que son demasiado largas"
        }
        NoticeExportWord::Failed => "No se pudo exportar",
    }
}

/// 選んだ範囲の集計の文。
const fn totals(word: NoticeTotalsWord) -> &'static str {
    match word {
        NoticeTotalsWord::Estimate => "Estimación",
        NoticeTotalsWord::DetailLimit => "Límite de cálculo superado",
        NoticeTotalsWord::Selection => "Selección",
        NoticeTotalsWord::ChooseCells => "Selecciona un rango o una columna",
        NoticeTotalsWord::Counting => "Calculando los totales {0}% (Esc para detener)",
        NoticeTotalsWord::Stopped => "Se detuvo el cálculo de los totales",
        NoticeTotalsWord::Failed => "No se pudieron calcular los totales",
        NoticeTotalsWord::Truncated => {
            "No se pueden calcular los totales porque una fila larga no se puede leer entera"
        }
        NoticeTotalsWord::RaggedHead => "Filas con otro número de columnas",
        NoticeTotalsWord::RaggedRows => "Filas con otro número de columnas: {0}",
        NoticeTotalsWord::Count => "Recuento: {0}",
        NoticeTotalsWord::AllRows => "{0} (todas las filas)",
        NoticeTotalsWord::VisibleRows => "{0} (filas visibles)",
        NoticeTotalsWord::Numbers => "Números: {0}",
        NoticeTotalsWord::NoNumbers => "Sin números",
        NoticeTotalsWord::MixedCurrencies => "⚠ Hay yenes y dólares mezclados",
        NoticeTotalsWord::Sum => "Suma: {0}",
        NoticeTotalsWord::Overflow => "desbordamiento",
        NoticeTotalsWord::Median => "Mediana {0}",
        NoticeTotalsWord::Quartile => "Cuartil {0}  {1}",
        NoticeTotalsWord::Histogram => "Histograma",
        NoticeTotalsWord::QuartileLimit => "Cuartiles exactos e histograma hasta {0} números",
        NoticeTotalsWord::Average => "Promedio: {0}",
        NoticeTotalsWord::Range => "Mín. a máx.: {0} a {1}",
        NoticeTotalsWord::Rewritten => "Formatos numéricos no estándar {0}",
        NoticeTotalsWord::NotNumbers => "No numéricas: {0}",
        NoticeTotalsWord::Empties => "Vacías: {0}",
    }
}

/// 式のファイルの知らせ。
const fn sheet(word: NoticeSheetWord) -> &'static str {
    match word {
        NoticeSheetWord::NoFormulas => "No hay columnas creadas con una fórmula",
        NoticeSheetWord::Empty => "El archivo de fórmulas no contiene fórmulas",
        NoticeSheetWord::Form => {
            "No se puede leer la línea {0} del archivo de fórmulas (escriba nombre = fórmula)"
        }
        NoticeSheetWord::Name => {
            "Línea {0} del archivo de fórmulas: ya existe una columna con ese nombre"
        }
        NoticeSheetWord::Formula => {
            "No se puede leer la fórmula de la línea {0} del archivo de fórmulas: {1}"
        }
        NoticeSheetWord::Cycle => "Referencia circular en la línea {0} del archivo de fórmulas",
        NoticeSheetWord::Read => {
            "Columnas añadidas desde el archivo de fórmulas: {0} (Ctrl+Z para deshacer)"
        }
        NoticeSheetWord::Written => "Fórmulas exportadas: {0}",
        NoticeSheetWord::Unwritable => "No se pudo escribir el archivo de fórmulas",
        NoticeSheetWord::TooLarge => "El archivo de fórmulas es demasiado grande para exportarlo",
        NoticeSheetWord::Unreadable => {
            "No se pudo leer el archivo de fórmulas (texto UTF-8, hasta 1 MB)"
        }
        NoticeSheetWord::Source => "No se pueden exportar fórmulas al archivo de la tabla abierta",
    }
}
