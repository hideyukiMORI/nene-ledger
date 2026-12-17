//! 文言の表: Españolのパレット（見出し・欄の案内・段の文）（ADR 0011 の決定 2）。

use crate::column_menu_word::ColumnMenuWord;
use crate::formula_blank::FormulaBlank;
use crate::formula_fault::FormulaFault;
use crate::palette_about_word::PaletteAboutWord;
use crate::palette_aspect_word::PaletteAspectWord;
use crate::palette_columns_word::PaletteColumnsWord;
use crate::palette_compare_word::PaletteCompareWord;
use crate::palette_encoding_word::PaletteEncodingWord;
use crate::palette_export_word::PaletteExportWord;
use crate::palette_field_word::PaletteFieldWord;
use crate::palette_find_word::PaletteFindWord;
use crate::palette_formula_word::PaletteFormulaWord;
use crate::palette_group_word::PaletteGroupWord;
use crate::palette_heading_word::PaletteHeadingWord;
use crate::palette_hint_word::PaletteHintWord;
use crate::palette_key_word::PaletteKeyWord;
use crate::palette_procedure_fault_word::PaletteProcedureFaultWord;
use crate::palette_procedure_word::PaletteProcedureWord;
use crate::palette_reading_word::PaletteReadingWord;
use crate::palette_repair_word::PaletteRepairWord;
use crate::palette_row_word::PaletteRowWord;
use crate::palette_run_item_word::PaletteRunItemWord;
use crate::palette_split_word::PaletteSplitWord;
use crate::palette_structure_word::PaletteStructureWord;
use crate::palette_sum_word::PaletteSumWord;
use crate::palette_word::PaletteWord;
use crate::validation_word::ValidationWord;
use crate::vim_help_word::VimHelpWord;

/// 語 `word` のEspañolの型紙。
pub(crate) const fn text(word: PaletteWord) -> &'static str {
    match word {
        PaletteWord::ColumnMenu(word) => column_menu(word),
        PaletteWord::Validation(word) => validation(word),
        PaletteWord::Theme => "tema",
        PaletteWord::Heading(word) => heading(word),
        PaletteWord::Field(word) => field(word),
        PaletteWord::Columns(word) => columns(word),
        PaletteWord::Formula(word) => formula(word),
        PaletteWord::Fault(word) => fault(word),
        PaletteWord::Blank(word) => blank(word),
        PaletteWord::Find(word) => find(word),
        PaletteWord::Hint(word) => hint(word),
        PaletteWord::Vim(word) => vim_help(word),
        PaletteWord::Row(word) => row(word),
        PaletteWord::Reading(word) => reading(word),
        PaletteWord::Aspect(word) => aspect(word),
        PaletteWord::Export(word) => export(word),
        PaletteWord::Key(word) => key(word),
        PaletteWord::About(word) => about(word),
        PaletteWord::Encoding(word) => encoding(word),
        PaletteWord::Repair(word) => repair(word),
        PaletteWord::Structure(word) => structure(word),
        PaletteWord::Split(word) => split(word),
        PaletteWord::Sum(word) => sum(word),
        PaletteWord::Compare(word) => compare(word),
        PaletteWord::RunItem(word) => run_item(word),
        PaletteWord::Procedure(word) => procedure(word),
        PaletteWord::ProcedureFault(word) => procedure_fault(word),
        PaletteWord::Group(word) => group(word),
    }
}

/// 何も打っていない操作の一覧の見出し。
const fn heading(word: PaletteHeadingWord) -> &'static str {
    match word {
        PaletteHeadingWord::Recent => "Usados recientemente",
        PaletteHeadingWord::Frequent => "Usados con frecuencia",
        PaletteHeadingWord::File => "Archivo",
        PaletteHeadingWord::Find => "Buscar y reemplazar",
        PaletteHeadingWord::Edit => "Edición",
        PaletteHeadingWord::RowsColumns => "Filas y columnas",
        PaletteHeadingWord::MoveSelect => "Desplazamiento y selección",
        PaletteHeadingWord::Reading => "Lectura y codificación (si el texto sale ilegible)",
        PaletteHeadingWord::View => "Ver",
        PaletteHeadingWord::Help => "Ayuda",
        PaletteHeadingWord::Categories => "Elegir por categoría",
    }
}

/// 欄が空のときの案内。
const fn field(word: PaletteFieldWord) -> &'static str {
    match word {
        PaletteFieldWord::Commands => {
            "Escriba lo que desea hacer (p. ej.: guardar, reemplazar, codificación)"
        }
        PaletteFieldWord::GoTo => "Número de fila (p. ej.: 1200; con columna: 1200,3)",
        PaletteFieldWord::Find => "Texto a buscar (Enter: siguiente, Shift+Enter: anterior)",
        PaletteFieldWord::SavePath => "Ruta del archivo de destino (p. ej.: /srv/data/tabla.csv)",
        PaletteFieldWord::ExportPath => {
            "Ruta del archivo de exportación (p. ej.: /srv/data/tabla-export.csv)"
        }
        PaletteFieldWord::RoundtripSave => {
            "¿Continuar guardando? (↑ ↓ para elegir, Enter para confirmar)"
        }
        PaletteFieldWord::RoundtripExport => {
            "¿Continuar exportando? (↑ ↓ para elegir, Enter para confirmar)"
        }
        PaletteFieldWord::Export => "Elija el formato de exportación (↑ ↓ línea · ← → valor)",
        PaletteFieldWord::Keys => {
            "Filtrar por tecla o nombre de comando (p. ej.: ctrl, shift, copiar)"
        }
        PaletteFieldWord::About => "Acerca de esta aplicación (Esc para cerrar)",
        PaletteFieldWord::Problems => "Problemas (Enter para ir a la primera fila)",
        PaletteFieldWord::EncodingIssues => {
            "Problemas de codificación (Enter para ir, Esc para detener)"
        }
        PaletteFieldWord::Themes => "Nombre del tema en letras latinas (p. ej.: solarized)",
        PaletteFieldWord::Candidates => {
            "Filtrar con letras latinas (p. ej.: tab, comma). Mejor puntuación primero"
        }
    }
}

/// 式で列を作る段の文。
const fn formula(word: PaletteFormulaWord) -> &'static str {
    match word {
        PaletteFormulaWord::Argument => "{0} · Argumento {1} · {2}",
        PaletteFormulaWord::Condition => "Condición",
        PaletteFormulaWord::WhenTrue => "Valor si es verdadero",
        PaletteFormulaWord::WhenFalse => "Valor si es falso",
        PaletteFormulaWord::Number => "Número",
        PaletteFormulaWord::Digits => "Dígitos de redondeo",
        PaletteFormulaWord::Value => "Valor",
        PaletteFormulaWord::Fallback => "Valor si está vacío (opcional)",
        PaletteFormulaWord::TextValue => "Texto",
        PaletteFormulaWord::Characters => "Caracteres (opcional)",
        PaletteFormulaWord::WithTax => "Añadir impuesto · {0}",
        PaletteFormulaWord::Multiply => "Multiplicar por tasa · {0}",
        PaletteFormulaWord::JoinColumns => "Unir dos columnas · {0}",
        PaletteFormulaWord::Complete => "Tab para insertar · {0}",
        PaletteFormulaWord::RewriteHint => "Enter reescribe esta columna · Tab: columna nueva",
        PaletteFormulaWord::BesideHint => "Enter añade una columna nueva · Tab: reescribir esta",
        PaletteFormulaWord::Field => "Fórmula, p. ej. Total = ROUNDDOWN([Precio]*110%, 0)",
        PaletteFormulaWord::Hint => {
            "Enter añade una columna a la derecha · Vacío no es 0: NZ([Col])"
        }
        PaletteFormulaWord::Empty => {
            "Vista previa al escribir · ↑ Historial · [Columna]? Plantillas"
        }
        PaletteFormulaWord::Name => "Cálculo {0}",
        PaletteFormulaWord::At => "En el carácter {0}: {1}",
        PaletteFormulaWord::Blank => "(vacío: {0})",
    }
}

/// 式が読めなかった理由。
const fn fault(word: FormulaFault) -> &'static str {
    match word {
        FormulaFault::Empty => "Escriba una fórmula",
        FormulaFault::TooLong => "La fórmula es demasiado larga (hasta 1000 caracteres)",
        FormulaFault::TooDeep => "Demasiados niveles de paréntesis o funciones (hasta 32)",
        FormulaFault::Unexpected => "Carácter inesperado o fórmula incompleta",
        FormulaFault::UnclosedText => "Falta la \" de cierre del texto",
        FormulaFault::UnclosedColumn => "Falta el ] de cierre de la columna",
        FormulaFault::UnknownColumn => "No hay ninguna columna con ese nombre (también vale [#3])",
        FormulaFault::AmbiguousColumn => "Hay más de una columna con ese nombre (escriba [#3])",
        FormulaFault::UnknownFunction => {
            "Función desconocida (IF, AND, OR, NOT, ROUND, ROUNDDOWN, ROUNDUP, NZ, LEFT)"
        }
        FormulaFault::Arguments => "Número de argumentos incorrecto",
        FormulaFault::BadNumber => "No es un número válido",
        FormulaFault::Percent => "% solo puede ir tras un número, como 110%",
        FormulaFault::Power => "^ (potencia) no está disponible",
        FormulaFault::Chain => "Las comparaciones no se pueden encadenar (use AND)",
        FormulaFault::Truth => {
            "Una condición (TRUE/FALSE) no puede ser número ni texto; donde va una condición, ponga una comparación"
        }
        FormulaFault::Compare => "No se pueden comparar (texto con número, o texto con < y >)",
    }
}

/// 式の結果が空になる理由の呼び名。
const fn blank(word: FormulaBlank) -> &'static str {
    match word {
        FormulaBlank::Empty => "celdas vacías",
        FormulaBlank::Unreadable => "no numérico",
        FormulaBlank::DivideByZero => "división entre cero",
        FormulaBlank::Overflow => "demasiados dígitos",
        FormulaBlank::Argument => "argumento no válido",
    }
}

/// 列の分割と結合の段の文。
const fn columns(word: PaletteColumnsWord) -> &'static str {
    match word {
        PaletteColumnsWord::SplitLiteral => {
            "Texto delimitador para dividir (p. ej.: - o un espacio)"
        }
        PaletteColumnsWord::SplitPattern => {
            "Expresión regular del punto de división (p. ej.: [-/.])"
        }
        PaletteColumnsWord::SplitWidths => {
            "Números de caracteres separados por comas (p. ej.: 3,5,2)"
        }
        PaletteColumnsWord::Join => "Texto delimitador para unir (puede quedar vacío)",
        PaletteColumnsWord::SplitHint => {
            "Enter: agrega columnas a la derecha (la original se conserva) · Tab: {0}"
        }
        PaletteColumnsWord::JoinHint => {
            "Enter: agrega a la derecha la unión de las columnas elegidas (las originales se conservan)"
        }
        PaletteColumnsWord::SplitEmpty => {
            "Escriba para ver aquí cómo se dividen las filas visibles"
        }
        PaletteColumnsWord::JoinEmpty => {
            "Si no escribe un delimitador, las columnas se unen tal cual"
        }
    }
}

/// 探す段と置換の段の文。
const fn find(word: PaletteFindWord) -> &'static str {
    match word {
        PaletteFindWord::MatchCase => "Mayúsculas",
        PaletteFindWord::WholeCell => "Celda entera",
        PaletteFindWord::Regex => "Regex",
        PaletteFindWord::MatchWidth => "Distinguir ancho",
        PaletteFindWord::MatchKana => "Distinguir kana",
        PaletteFindWord::FindLabel => "Buscar",
        PaletteFindWord::ReplaceLabel => "Reemplazar por",
        PaletteFindWord::FindText => "Texto a buscar",
        PaletteFindWord::ReplaceText => "Texto de reemplazo (vacío para borrar las coincidencias)",
        PaletteFindWord::BrokenRegex => "Expresión regular no válida",
        PaletteFindWord::ReplaceScoped => "{0} · Enter: reemplazar y seguir · Alt+A: todo",
        PaletteFindWord::ReplaceKeys => {
            "Enter: reemplazar y seguir · Alt+A: todo · Tab: cambiar de campo"
        }
    }
}

/// 欄の下の案内と、候補の所に出す 1 行。
const fn hint(word: PaletteHintWord) -> &'static str {
    match word {
        PaletteHintWord::Print => "Imprimir",
        PaletteHintWord::TryTheme => "Enter para aplicar · Esc para volver · Probando: {0}",
        PaletteHintWord::TryReopen => "Enter para reabrir · Esc para volver · Probando: {0}",
        PaletteHintWord::ExportTurn => {
            "Enter o ← → cambian el valor · El archivo actual no se modifica"
        }
        PaletteHintWord::ExportChoose => {
            "Enter elige dónde exportar · El archivo actual no se modifica"
        }
        PaletteHintWord::RoundtripCells => {
            "Celdas que pueden cambiar al releer: {0} (yen, línea superior, etc.)"
        }
        PaletteHintWord::GoToHelp => "Escriba el número de fila (con columna: 1200,3)",
        PaletteHintWord::GoToRow => "Enter para ir a la fila {0}",
        PaletteHintWord::GoToCell => "Enter para ir a la fila {0} · columna {1}",
        PaletteHintWord::Overwrite => {
            "El archivo ya existe. Enter de nuevo: sobrescribir · Esc: cancelar"
        }
        PaletteHintWord::SaveHere => {
            "Enter para guardar en esta ruta (el formato y la codificación no cambian)"
        }
        PaletteHintWord::ExportHere => "Enter para exportar ({0})",
        PaletteHintWord::NoMatch => "No hay {1} que coincida con «{0}»",
        PaletteHintWord::Planned => {
            "«{0}» aún no está disponible (previsto para una versión futura)"
        }
    }
}

/// 候補の行の名前・右の字・候補の呼び名。
const fn row(word: PaletteRowWord) -> &'static str {
    match word {
        PaletteRowWord::Command => "comando",
        PaletteRowWord::Key => "tecla",
        PaletteRowWord::Line => "línea",
        PaletteRowWord::Kind => "tipo",
        PaletteRowWord::Problem => "problema",
        PaletteRowWord::Language => "idioma",
        PaletteRowWord::Candidate => "opción",
        PaletteRowWord::Light => "Claro",
        PaletteRowWord::Dark => "Oscuro",
        PaletteRowWord::CurrentTheme => "Tema actual · {0}",
        PaletteRowWord::Count => "Total: {0}",
        PaletteRowWord::InspectEncoding => "Cancelar y abrir la lista de problemas",
        PaletteRowWord::EnterToGo => "Enter para ir",
        PaletteRowWord::Score => "{0}% · Columnas: {1}",
        PaletteRowWord::RoundtripSave => "Guardar aceptando que algunos caracteres pueden cambiar",
        PaletteRowWord::RoundtripSaveStop => "Cancelar el guardado",
        PaletteRowWord::RoundtripExport => {
            "Exportar aceptando que algunos caracteres pueden cambiar"
        }
        PaletteRowWord::RoundtripExportStop => "Cancelar la exportación",
        PaletteRowWord::Back => "Volver",
    }
}

/// 読み方の候補の名前。
const fn reading(word: PaletteReadingWord) -> &'static str {
    match word {
        PaletteReadingWord::UnclosedToEnd => {
            "Leer hasta el final como una sola celda (predeterminado, RFC 4180)"
        }
        PaletteReadingWord::UnclosedLiteral => {
            "Leer las comillas sin cerrar como texto (después se divide con normalidad)"
        }
        PaletteReadingWord::NoHeader => "Sin encabezado",
        PaletteReadingWord::HeaderOne => "La fila {0} es el encabezado",
        PaletteReadingWord::HeaderRange => "Las filas {0}–{1} son el encabezado",
        PaletteReadingWord::QuoteRfc => "\"\" dentro de comillas representa una comilla (RFC 4180)",
        PaletteReadingWord::QuoteSingle => "Encerrar entre comillas simples (')",
        PaletteReadingWord::QuoteOther => "Encerrar entre {0}; {0}{0} escribe {0}",
        PaletteReadingWord::QuoteBackslash => "Escapar con \\ dentro de comillas",
        PaletteReadingWord::QuoteOtherBackslash => "Encerrar entre {0}; escapar con \\ dentro",
        PaletteReadingWord::NoQuoteBackslash => "Sin comillas, escapar con \\",
        PaletteReadingWord::Plain => "Sin comillas ni escapes",
        PaletteReadingWord::Dialect => "{0}, {1}",
        PaletteReadingWord::Current => "Lectura actual",
    }
}

/// 読み方の面ごとの欄の案内・呼び名と、文字コードの注。
const fn aspect(word: PaletteAspectWord) -> &'static str {
    match word {
        PaletteAspectWord::NoteJis => "JIS X 0201/0208 sin extensiones",
        PaletteAspectWord::FilterDelimiter => {
            "Filtrar con letras latinas o escribir un delimitador (p. ej.: tab, #)"
        }
        PaletteAspectWord::FilterEncoding => "Filtrar con letras latinas (p. ej.: sjis, utf8)",
        PaletteAspectWord::FilterQuoting => "Filtrar con letras latinas (p. ej.: single)",
        PaletteAspectWord::FilterHeader => "Filtrar por número de fila (p. ej.: 2, 2-3)",
        PaletteAspectWord::FilterUnclosed => "Filtrar con letras latinas (p. ej.: literal)",
        PaletteAspectWord::Encoding => "codificación",
        PaletteAspectWord::Delimiter => "delimitador",
        PaletteAspectWord::Quoting => "tratamiento de las comillas",
        PaletteAspectWord::HeaderRow => "fila de encabezado",
        PaletteAspectWord::UnclosedQuote => "lectura de las comillas sin cerrar",
        PaletteAspectWord::NoteUtf8 => "Estándar en la mayoría de las herramientas",
        PaletteAspectWord::NoteUtf8Bom => "UTF-8 que Excel puede abrir",
        PaletteAspectWord::NoteShiftJis => "Japonés de Windows y Excel",
        PaletteAspectWord::NoteEucJp => "Japonés de Unix antiguos",
        PaletteAspectWord::NoteWindows1252 => "Windows de Europa occidental",
        PaletteAspectWord::NoteUtf16 => "Texto Unicode de Excel",
    }
}

/// 書き出しの段の文。
const fn export(word: PaletteExportWord) -> &'static str {
    match word {
        PaletteExportWord::Template => {
            "Seleccionar a la izquierda en este orden y abrir la exportación"
        }
        PaletteExportWord::TemplateRepeated => "Nombre repetido en la posición {0}",
        PaletteExportWord::TemplateAmbiguous => "Varias columnas coinciden con el nombre {0}",
        PaletteExportWord::TemplateMissing => "Falta la columna del nombre {0}",
        PaletteExportWord::SaveCount => "Salida {0} filas   Añadidas {1}   Eliminadas {2}",
        PaletteExportWord::SaveOrder => "Orden de filas modificado",
        PaletteExportWord::SaveSchema => "Columnas modificadas",
        PaletteExportWord::SaveCells => "Cambios en {0} filas ({1} ocultas)   {2} celdas",
        PaletteExportWord::SaveExamples => "Fila y columna originales  {0}",
        PaletteExportWord::SaveBreaks => "Saltos originales {0}   Filas nuevas {1}",
        PaletteExportWord::MatchScope => "Todas las filas con cambios sin guardar   Izq. / Der.",
        PaletteExportWord::MatchEqual => "Iguales",
        PaletteExportWord::MatchChanged => "Cambios",
        PaletteExportWord::MatchLeft => "Solo izquierda",
        PaletteExportWord::MatchRight => "Solo derecha",
        PaletteExportWord::MatchDuplicate => "Duplicados · revisar",
        PaletteExportWord::MatchMissing => "Falta clave",
        PaletteExportWord::MatchLimit => "Límite de comparación superado",
        PaletteExportWord::MatchHelp => "Abra otra tabla e indique columnas en orden de archivo",
        PaletteExportWord::MatchTotal => "Filas de entrada",
        PaletteExportWord::MatchKeys => "↓ Excepciones   Ctrl+Shift+S CSV",
        PaletteExportWord::MatchJump => "↑↓ Excepciones   ← Izq.   → Der.   Tab Campo",
        PaletteExportWord::MatchSave => "Crear CSV de excepciones   Enter / Esc",
        PaletteExportWord::MatchSaved => "Exportado",
        PaletteExportWord::MatchFailed => "Error al exportar. Archivos existentes sin cambios",
        PaletteExportWord::MatchAdded => "Fila nueva",
        PaletteExportWord::MatchAbsent => "Ausente",
        PaletteExportWord::TemplateWait => "Comprueba encabezados, filas visibles e índice",
        PaletteExportWord::Tab => "Tabulación",
        PaletteExportWord::Semicolon => "Punto y coma",
        PaletteExportWord::Pipe => "Barra vertical",
        PaletteExportWord::Comma => "Coma",
        PaletteExportWord::AsNeeded => "Solo cuando haga falta",
        PaletteExportWord::AllCells => "Todas las celdas",
        PaletteExportWord::Describe => "{0} · {1} · {2} · Comillas: {3}",
        PaletteExportWord::Encoding => "Codificación",
        PaletteExportWord::Delimiter => "Delimitador",
        PaletteExportWord::LineBreak => "Salto de línea",
        PaletteExportWord::Quotes => "Comillas",
        PaletteExportWord::Rows => "Filas",
        PaletteExportWord::AllRows => "Todas · orden de archivo",
        PaletteExportWord::Selection => "Selección",
        PaletteExportWord::SelectedColumns => "Columnas con encabezado",
        PaletteExportWord::VisibleRows => "Visibles · orden de vista",
        PaletteExportWord::Write => "Exportar en este formato…",
    }
}

/// キーの一覧に出す、パレットに無い操作の名前。
const fn key(word: PaletteKeyWord) -> &'static str {
    match word {
        PaletteKeyWord::MoveCursor => "Mover el cursor",
        PaletteKeyWord::ExtendSelection => "Ampliar la selección",
        PaletteKeyWord::Page => "Desplazarse una pantalla",
        PaletteKeyWord::RowEnds => "Ir a los extremos de la fila",
        PaletteKeyWord::ExtendClick => "Ampliar la selección hasta la celda en la que se hace clic",
        PaletteKeyWord::AddRange => "Agregar un rango separado",
        PaletteKeyWord::Sideways => "Desplazarse en horizontal",
        PaletteKeyWord::WheelZoom => "Cambiar el tamaño del texto",
        PaletteKeyWord::NextTheme => "Probar el tema siguiente",
        PaletteKeyWord::PreviousTheme => "Probar el tema anterior",
        PaletteKeyWord::Palette => "Abrir la paleta de comandos",
        PaletteKeyWord::Cancel => "Cancelar o volver",
        PaletteKeyWord::EditCell => {
            "Editar la celda desde el final (alternar entre escribir y editar)"
        }
        PaletteKeyWord::SwitchTyping => {
            "Alternar la escritura entre la celda y el panel de detalles"
        }
        PaletteKeyWord::ClearCell => "Vaciar la celda",
        PaletteKeyWord::BreakLine => "Insertar un salto de línea en la celda",
        PaletteKeyWord::FillSelection => "Escribir en todas las celdas de la selección",
        PaletteKeyWord::Advance => "Confirmar e ir a la derecha, a la izquierda o arriba",
    }
}

/// 「このアプリについて」の行。
const fn about(word: PaletteAboutWord) -> &'static str {
    match word {
        PaletteAboutWord::License => "Uso libre · Modificaciones con atribución obligatoria",
        PaletteAboutWord::Distribution => "Distribución solo gratuita · Venta prohibida",
        PaletteAboutWord::Warranty => "Sin garantía · NeNe Ledger License 1.0",
        PaletteAboutWord::Notices => "Licencia: LICENSE · Terceros: THIRD-PARTY-NOTICES.txt",
    }
}

/// 文字コードの問題の一覧の文。
const fn encoding(word: PaletteEncodingWord) -> &'static str {
    match word {
        PaletteEncodingWord::ScopeSave => "Celdas editadas que se guardarán",
        PaletteEncodingWord::ScopeExport => "Toda la tabla que se exportará",
        PaletteEncodingWord::Counting => "Comprobando · Celdas comprobadas: {0} · Esc para detener",
        PaletteEncodingWord::NoIssues => "No se encontraron problemas de codificación",
        PaletteEncodingWord::PageSummary => {
            "Celdas {0}–{1} / {2} · No se escribe: {3} · Cambia: {4}"
        }
        PaletteEncodingWord::IssueUnrepresentable => {
            "Fila {0} · Col. {1} · No se escribe: «{2}» U+{3}"
        }
        PaletteEncodingWord::IssueRoundtrip => "Fila {0} · Col. {1} · Cambia: «{2}» U+{3}",
        PaletteEncodingWord::FirstPage => "Ir a los 100 primeros",
        PaletteEncodingWord::PreviousPage => "Ir a los 100 anteriores",
        PaletteEncodingWord::NextPage => "Ir a los 100 siguientes",
        PaletteEncodingWord::LastPage => "Ir a los 100 últimos",
        PaletteEncodingWord::ContinueSave => {
            "¿Continuar guardando como {0}? (↑ ↓ · Enter para confirmar)"
        }
        PaletteEncodingWord::ContinueExport => {
            "¿Continuar exportando como {0}? (↑ ↓ · Enter para confirmar)"
        }
        PaletteEncodingWord::HiddenRow => "Fila {1}, columna {2} oculta · {0}",
        PaletteEncodingWord::InHeader => "{0} · Encabezado: fila {1}, columna {2}",
        PaletteEncodingWord::InTable => "{0} · Tabla: fila {1}, columna {2}",
    }
}

/// 文字コードの問題の字の、置き換えの候補の案内。
const fn repair(word: PaletteRepairWord) -> &'static str {
    match word {
        PaletteRepairWord::Readback => "Reemplazo sugerido «{0}» U+{1} · relectura",
        PaletteRepairWord::Mapping => "Reemplazo sugerido «{0}» U+{1} · diferencia de asignación",
        PaletteRepairWord::NoCandidate => "Sin reemplazo sugerido",
        PaletteRepairWord::DifferentCharacter => {
            "Es un carácter distinto. Compruebe que signifique lo mismo"
        }
        PaletteRepairWord::KeepWithUtf8 => {
            "Para conservar el carácter, exporte en otro formato con UTF-8"
        }
        PaletteRepairWord::ReceiverDiffers => {
            "Tenga en cuenta que el carácter puede variar según el destinatario"
        }
        PaletteRepairWord::FirstOnly => "Solo el primer error por celda. Revise antes de guardar.",
        PaletteRepairWord::CopyCandidate => {
            "Ctrl+C copia la sugerencia · Para editar o reemplazar, primero Esc"
        }
        PaletteRepairWord::MoveOnly => {
            "Enter solo va a la celda. Para editar o reemplazar, primero Esc"
        }
    }
}

/// 構造の問題の一覧の文。
const fn structure(word: PaletteStructureWord) -> &'static str {
    match word {
        PaletteStructureWord::Columns => "El número de columnas difiere del encabezado",
        PaletteStructureWord::UnclosedQuote => "Comillas sin cerrar",
        PaletteStructureWord::InvalidEncoding => "Bytes ilegibles con la codificación",
        PaletteStructureWord::TrailingQuote => "Texto después de las comillas de cierre",
        PaletteStructureWord::Unasked => "La estructura se comprobará cuando el índice esté listo",
        PaletteStructureWord::Counting => "Comprobando la estructura…",
        PaletteStructureWord::Stale => {
            "El archivo cambió fuera de la aplicación. Presione F5 para recargarlo"
        }
        PaletteStructureWord::Failed => {
            "No se pudo comprobar la estructura. Recargue el archivo e inténtelo de nuevo"
        }
        PaletteStructureWord::Edited => {
            "Hay cambios sin guardar. La estructura se comprobará tras guardar"
        }
        PaletteStructureWord::PartialUnknown => {
            "Comprobación parcial · Columnas del encabezado desconocidas, sin comparar"
        }
        PaletteStructureWord::PartialUnknownSkipped => {
            "Comprobación parcial · Columnas del encabezado desconocidas, sin comparar · Filas sin leer: {0}"
        }
        PaletteStructureWord::PartialLong => {
            "Comprobación parcial · Filas largas no leídas por completo: {0}"
        }
        PaletteStructureWord::NoProblems => "No se encontraron problemas de estructura",
        PaletteStructureWord::Keys => {
            "Enter: primera fila · F8 / Shift+F8: siguiente / anterior del mismo tipo"
        }
    }
}

const fn vim_help(word: VimHelpWord) -> &'static str {
    match word {
        VimHelpWord::Search => "Vim  Buscar tecla o acción",
        VimHelpWord::Practice => "Primeros pasos con Vim en una tabla de ejemplo",
        VimHelpWord::Toggle => "Cambiar entre Basic y Vim",
        VimHelpWord::Move => "Izquierda, abajo, arriba, derecha",
        VimHelpWord::Down => "Bajar dos filas",
        VimHelpWord::Top => "Ir a la primera fila",
        VimHelpWord::Bottom => "Última fila / fila indicada",
        VimHelpWord::Cell => "Fila visible 5, columna 5",
        VimHelpWord::Original => "Fila original 5 con cabecera, col. 5",
        VimHelpWord::Address => "Ir a una fila o al final del rango",
        VimHelpWord::Relative => "Bajar 2 / subir 1 / última fila",
        VimHelpWord::Ends => "Primera / última columna",
        VimHelpWord::Nonblank => "Primera / última celda no vacía",
        VimHelpWord::Next => "Celda no vacía siguiente / anterior",
        VimHelpWord::Lines => "Primer valor abajo / arriba",
        VimHelpWord::Screen => "Arriba, centro, abajo",
        VimHelpWord::Scroll => "Alinear arriba, al centro, abajo",
        VimHelpWord::Page => "Media página abajo / arriba",
        VimHelpWord::Find => "Buscar adelante / atrás",
        VimHelpWord::Again => "Siguiente / inversa / tercera",
        VimHelpWord::Exact => "Buscar el valor exacto",
        VimHelpWord::Partial => "Buscar celdas que lo contienen",
        VimHelpWord::Edit => "Editar al inicio / final",
        VimHelpWord::Escape => "Confirmar y volver a NORMAL",
        VimHelpWord::Replace => "Abrir reemplazo",
        VimHelpWord::One => "Primera A por B en esta celda",
        VimHelpWord::All => "Toda la tabla. Confirmar cantidad",
        VimHelpWord::Undo => "Deshacer / rehacer",
        VimHelpWord::Mark => "Marcar / volver a la celda",
        VimHelpWord::Jump => "Salto anterior / siguiente",
        VimHelpWord::Scan => "Buscar X a la derecha / antes",
        VimHelpWord::Blank => "Fila vacía anterior / siguiente",
        VimHelpWord::Labels => "Saltar con etiquetas de fila y columna",
        VimHelpWord::Task => "Escribe aquí con el teclado en inglés",
        VimHelpWord::Type => "Pulsa",
        VimHelpWord::Retry => "Retroceso para corregir o clic aquí para borrar",
        VimHelpWord::Osaka => "Busca Osaka",
        VimHelpWord::Nara => "Cambia Osaka por Nara. Luego lo desharemos.",
        VimHelpWord::Restore => "Deshacer para recuperar Osaka",
        VimHelpWord::Done => "¡Listo! Tu tabla no ha cambiado",
        VimHelpWord::Intro => "En Vim, las letras mueven la selección",
        VimHelpWord::Mode => "Abajo a la izquierda, Vim para empezar y Basic para volver",
        VimHelpWord::Normal => "Al navegar, las letras son órdenes",
        VimHelpWord::Safe => "Tabla de práctica · Tu archivo no cambia",
        VimHelpWord::Below => "Baja de Tokyo a Osaka",
        VimHelpWord::Above => "Sube a Tokyo",
        VimHelpWord::Arrow => "Como la flecha. No hace falta pulsar Enter.",
        VimHelpWord::Twice => "Pulsa 2 y luego j para bajar dos filas",
        VimHelpWord::First => "Pulsa la g minúscula dos veces",
        VimHelpWord::Slash => "Como Ctrl+F. Escribe / y el texto que buscas",
        VimHelpWord::Swap => ":s/antes/después/ cambia la celda actual",
        VimHelpWord::Revert => "Como Ctrl+Z, deshace el último cambio",
        VimHelpWord::Quiz => "Tu turno · Busca Kyoto",
        VimHelpWord::Reveal => "Ver pista",
        VimHelpWord::Demo => "Clic para ver",
        VimHelpWord::AgainLesson => "Volver a practicar",
        VimHelpWord::Back => "Volver a la guía",
    }
}

const fn column_menu(word: ColumnMenuWord) -> &'static str {
    match word {
        ColumnMenuWord::EstimatedDistinct => "Valores distintos (estimación)",
        ColumnMenuWord::KeepFirst => "Conservar la primera y mostrar las posteriores",
        ColumnMenuWord::KeepLast => "Conservar la última y mostrar las anteriores",
        ColumnMenuWord::RecheckDuplicates => "Repite :duplicates después de editar",
        ColumnMenuWord::ReplaceLimit => "superan 1 MiB · No se puede aplicar",
        ColumnMenuWord::ReplaceSkipped => "Al editar después se omiten resultados de más de 1 MiB",
        ColumnMenuWord::UnreadDates => "Fechas no interpretadas sin cambios",
        ColumnMenuWord::TransformEffect => "Afecta a cambios futuros · Guardar borra el historial",
        ColumnMenuWord::TransformConfirm => "Enter para aplicar a la columna · Esc para cancelar",
        ColumnMenuWord::TransformPreview => {
            "Cambios / filas de datos incluidas las ocultas · Vista previa"
        }
        ColumnMenuWord::Text => "Texto",
        ColumnMenuWord::Number => "Número",
        ColumnMenuWord::Empty => "Celdas vacías",
        ColumnMenuWord::Clear => "Quitar orden y filtros",
        ColumnMenuWord::Prompt => "Escribe un valor para filtrar",
        ColumnMenuWord::Select => "Seleccionar valores",
        ColumnMenuWord::Search => "Buscar valores",
        ColumnMenuWord::SelectAll => "Seleccionar todo",
        ColumnMenuWord::Apply => "Aplicar",
        ColumnMenuWord::Cancel => "Cancelar",
        ColumnMenuWord::Contains => "contiene",
        ColumnMenuWord::Equal => "igual a",
        ColumnMenuWord::ClearColumn => "Quitar filtro de columna",
        ColumnMenuWord::Blank => "Vacío",
        ColumnMenuWord::Limit => "Valores largos o numerosos. Escriba condición",
        ColumnMenuWord::Scope => "Total de filas",
        ColumnMenuWord::Summary => "Resumen de columna",
        ColumnMenuWord::Visible => "Filas visibles",
        ColumnMenuWord::All => "Todas las filas",
        ColumnMenuWord::DeleteFiltered => "Eliminar filas filtradas · Intro para ver cantidad",
        ColumnMenuWord::DeleteCount => {
            "¿Borrar {0} filas visibles? Teclea {0} + Intro · Esc cancela"
        }
        ColumnMenuWord::DeleteLimit => "Filtra parte de las filas (máximo {0} de datos)",
        ColumnMenuWord::SaveVisible => "Copiar cabeceras y filas visibles en el formato original",
        ColumnMenuWord::SaveVisibleLimit => "Filtra, ordena u oculta filas · 1–{0} filas visibles",
        ColumnMenuWord::ColumnView => "Comparación de la columna sin cambiar valores",
        ColumnMenuWord::ApplySort => "Aplicar orden · Ctrl+Z deshacer · Ctrl+S guardar",
        ColumnMenuWord::ApplySortLimit => "Ordena todas las filas (máximo {0} de datos)",
        ColumnMenuWord::CompareSort => "Comparar opciones de orden",
        ColumnMenuWord::Date => "Fecha",
        ColumnMenuWord::UnreadableLast => "Valores no válidos al final",
        ColumnMenuWord::Nonempty => "Celdas no vacías",
        ColumnMenuWord::Singletons => "Valores que aparecen una vez",
        ColumnMenuWord::DuplicateRows => "Filas duplicadas",
        ColumnMenuWord::BlankRows => "Vacías",
        ColumnMenuWord::Missing => "Ausentes",
        ColumnMenuWord::Distinct => "Valores distintos",
        ColumnMenuWord::Repeated => "Valores repetidos",
        ColumnMenuWord::Length => "Longitud",
        ColumnMenuWord::InvalidDates => "Fechas no válidas",
        ColumnMenuWord::AsNumbers => "Ver como números",
        ColumnMenuWord::Minimum => "Mínimo",
        ColumnMenuWord::Top => "Top 5 · Celdas no vacías",
        ColumnMenuWord::Maximum => "Máximo",
        ColumnMenuWord::SummaryLimit => "Límite · duplicados y frecuencias no disponibles",
    }
}

const fn validation(word: ValidationWord) -> &'static str {
    match word {
        ValidationWord::NameMissing => "Ninguna columna tiene el encabezado «{0}»",
        ValidationWord::NameAmbiguous => "Varias columnas tienen el encabezado «{0}»",
        ValidationWord::Moved => "Columna {0} → columna {1}",
        ValidationWord::CheckedAll => "Filas revisadas: {0} · correctas: {1}",
        ValidationWord::CheckedFiltered => "Filas revisadas: {0} de {2} · correctas: {1}",
        ValidationWord::Preset => "Reglas incluidas",
        ValidationWord::Verified => "Fecha de revisión indicada",
        ValidationWord::Duplicate => "Valor duplicado",
        ValidationWord::HeaderExpected => "Encabezado esperado en columna {0}",
        ValidationWord::HeaderActual => "Encabezado actual",
        ValidationWord::OutsideCp932 => "Fuera de CP932 · U+{0}",
        ValidationWord::Emoji => "Contiene emojis",
        ValidationWord::Unchecked => "Pendiente de comprobar",
        ValidationWord::NoCheckRow => "Selecciona una fila de los resultados",
        ValidationWord::Review => "Vista previa · Enter para comprobar · Esc para cancelar",
        ValidationWord::Saved => "Reglas guardadas",
        ValidationWord::Exists => "Mueve o renombra el archivo existente",
        ValidationWord::NoRules => "Ejecuta :check primero",
        ValidationWord::BadFile => "Regla o número de columna no válido",
        ValidationWord::BadVersion => "Archivo de reglas no compatible",
        ValidationWord::FileLimit => "El límite es 1 MiB",
        ValidationWord::ReadFailed => "No se pueden leer las reglas",
        ValidationWord::WriteFailed => "No se pueden guardar las reglas",
        ValidationWord::Check => "Validar columna",
        ValidationWord::Required => "Obligatorio",
        ValidationWord::Digits => "3 dígitos ASCII",
        ValidationWord::Trim => "Sin espacios externos",
        ValidationWord::Combined => "Obligatorio, 3 dígitos, sin espacios",
        ValidationWord::Missing => "Falta el campo obligatorio",
        ValidationWord::Blank => "Campo obligatorio vacío",
        ValidationWord::Space => "Espacios externos",
        ValidationWord::Number => "Carácter distinto de 0–9",
        ValidationWord::Characters => "Más de {0} caracteres",
        ValidationWord::Width => "Ancho superior a {0} (ancho completo = 2)",
        ValidationWord::OutsideJis0201 => "Fuera de JIS X 0201 · U+{0}",
        ValidationWord::Pattern => "No coincide con la expresión regular",
        ValidationWord::NotListed => "Valor fuera de la lista permitida",
        ValidationWord::UnreadableNumber => "Número no válido",
        ValidationWord::UnreadableDate => "Fecha no válida",
        ValidationWord::HalfKana => "Contiene kana de ancho medio",
        ValidationWord::CheckKana => "Comprobar kana de ancho medio",
        ValidationWord::Length => "Se requieren {0} dígitos ASCII",
        ValidationWord::Corrected => "Corregido",
        ValidationWord::Previous => "Última revisión",
        ValidationWord::Hidden => "Ocultas",
    }
}

/// 検査の結果を 2 つのファイルに書き出す段の文（ADR 0053）。
const fn split(word: PaletteSplitWord) -> &'static str {
    match word {
        PaletteSplitWord::Confirm => {
            "Escribir dos archivos junto al original   Enter escribir / Esc cancelar"
        }
        PaletteSplitWord::Counts => {
            "Total {0} filas = fuera de alcance {1} + correctas {2} + por revisar {3}"
        }
        PaletteSplitWord::OkFile => "Filas correctas → {0}",
        PaletteSplitWord::ReviewFile => "Filas por revisar → {0}",
        PaletteSplitWord::Done => "Se escribieron los dos archivos",
        PaletteSplitWord::NoCheck => "Primero ejecute una validación (:check …)",
        PaletteSplitWord::NoFile => {
            "Esta tabla aún no tiene archivo. Guárdela primero con un nombre"
        }
        PaletteSplitWord::Exists => "{0} ya existe. No se escribió nada",
        PaletteSplitWord::NoSpace => "No hay espacio libre suficiente. No se escribió nada",
        PaletteSplitWord::Cancelled => "Cancelado. No se escribió nada",
        PaletteSplitWord::Changed => {
            "El archivo original cambió fuera de la app. No se escribió nada"
        }
        PaletteSplitWord::Unwritable => "No se pudo escribir. No se escribió nada",
        PaletteSplitWord::Unrepresentable => {
            "Algunos valores no se pueden escribir en la codificación original. No se escribió nada"
        }
        PaletteSplitWord::Incomplete => "Incompleto: se creó {0}, pero no {1}",
        PaletteSplitWord::Recounted => {
            "Los recuentos cambiaron. No se escribió nada. Revise los nuevos recuentos y pulse Enter para escribir"
        }
        PaletteSplitWord::Undecodable => {
            "La fila {0} tiene bytes que no se pueden leer con esta codificación. No se escribió nada"
        }
        PaletteSplitWord::ConfirmRecord => {
            "Escribir tres archivos junto al original   Enter escribir / Esc cancelar"
        }
        PaletteSplitWord::RecordFile => "Registro de ejecución → {0}",
        PaletteSplitWord::RecordRecipe => "Procedimiento registrado: {0}",
        PaletteSplitWord::RecordFormula => "Fórmula registrada: «{0}» = {1}",
        PaletteSplitWord::RecordConditions => "Condiciones registradas: {0}",
        PaletteSplitWord::RecordUnsaved => {
            "El SHA-256 del original corresponde al archivo guardado, sin las ediciones no guardadas"
        }
        PaletteSplitWord::DoneRecord => "Se escribieron los tres archivos",
        PaletteSplitWord::ListJoin => "{0}, {1}",
    }
}

/// 書き出しの段の集計の文。
const fn sum(word: PaletteSumWord) -> &'static str {
    match word {
        PaletteSumWord::Line => "{0} [{1}]  {2}",
        PaletteSumWord::LineBare => "{0}  {1}",
        PaletteSumWord::UnitMarked => "{0} {1}",
        PaletteSumWord::NoUnit => "sin unidad",
        PaletteSumWord::Passed => "Correctas {0} (filas: {1})",
        PaletteSumWord::PassedExcluded => "Correctas {0} (filas: {1}, excluidas: {2})",
        PaletteSumWord::Flagged => "A revisar {0} (filas: {1})",
        PaletteSumWord::FlaggedExcluded => "A revisar {0} (filas: {1}, excluidas: {2})",
        PaletteSumWord::Both => "{0} · {1}",
        PaletteSumWord::Uncountable => "no se puede calcular",
        PaletteSumWord::Syntax => {
            "Escríbalo así: :check-split sum 4; sum 6 by 5; record (columnas 1…{0})"
        }
        PaletteSumWord::NoColumn => {
            "No hay columna {0}. Las columnas son 1…{1} (:check-split sum 4; sum 6 by 5; record)"
        }
        PaletteSumWord::TooManyUnits => {
            "{0} tiene más de 20 unidades. Revise la columna de by. No se escribió nada"
        }
        PaletteSumWord::Rule => "Reglas de {0}: {1}",
        PaletteSumWord::OkClass => "Correctas",
        PaletteSumWord::ReviewClass => "A revisar",
        PaletteSumWord::Ruled => {
            "{0} {1} (usadas: {2}, cero: {3}; excluidas: vacías {4}, sin medición {5}, no numéricas {6})"
        }
        PaletteSumWord::RuledZeroed => {
            "{0} {1} (usadas: {2}, cero: {3}, vacías contadas como 0: {4}; excluidas: sin medición {5}, no numéricas {6})"
        }
        PaletteSumWord::Round => {
            "Escriba el redondeo con las tres palabras: round decimales half|down|up each|total (decimales -38…10)"
        }
        PaletteSumWord::Repeated => "{0} solo puede aparecer una vez en una cláusula sum",
        PaletteSumWord::Rate => {
            "Escriba la conversión como rate unidad=factor,… to unidad, junto con by. Los factores son decimales mayores que 0"
        }
        PaletteSumWord::RepeatedUnit => {
            "Cada unidad solo puede aparecer una vez. La unidad de to tiene factor 1 y no va en rate"
        }
        PaletteSumWord::Name => {
            "Los nombres no pueden contener ; ni caracteres de control. Ponga entre \"…\" los nombres con espacios, comas, = o \""
        }
        PaletteSumWord::SameSum => {
            "La columna {0} se suma dos veces sin reglas. Escríbela una sola vez"
        }
    }
}

/// 前の実行の記録と比べる段の文（ADR 0054 の決定 7）。
const fn compare(word: PaletteCompareWord) -> &'static str {
    match word {
        PaletteCompareWord::Same => "Los resultados son los mismos que antes",
        PaletteCompareWord::SourceChanged => "El archivo de origen ha cambiado",
        PaletteCompareWord::CountsSame => "Los recuentos y los totales son los mismos",
        PaletteCompareWord::UnsavedNow => {
            "La diferencia puede deberse a ediciones sin guardar en la tabla actual"
        }
        PaletteCompareWord::UnsavedBefore => {
            "La diferencia puede deberse a ediciones sin guardar al crear el registro"
        }
        PaletteCompareWord::UnsavedBoth => {
            "La diferencia puede deberse a ediciones sin guardar, al crear el registro y ahora"
        }
        PaletteCompareWord::Unexplained => {
            "La misma entrada y las mismas condiciones dieron resultados distintos"
        }
        PaletteCompareWord::MadeDifferently => {
            "El procedimiento o una fórmula difiere de antes, lo que puede explicar los resultados distintos"
        }
        PaletteCompareWord::Versions => "Versión de la aplicación: antes {0} → ahora {1}",
        PaletteCompareWord::OtherConditions => {
            "Se comparó con las condiciones del registro, no con la validación en pantalla"
        }
        PaletteCompareWord::Conditions => "Condiciones registradas: {0}",
        PaletteCompareWord::Totals => "Totales registrados: {0}",
        PaletteCompareWord::Change => "{0}: {1} → {2}",
        PaletteCompareWord::Unknown => "Elemento desconocido para esta versión {0}: {1}",
        PaletteCompareWord::NoFile => {
            "No se puede comparar una tabla sin archivo. Guárdela primero con un nombre"
        }
        PaletteCompareWord::NotRecord => "{0} no es un registro de ejecución. No se comparó nada",
        PaletteCompareWord::BadRow => {
            "La línea {1} de {0} no es un elemento y un valor. No se comparó nada"
        }
        PaletteCompareWord::MissingKey => "{0} no tiene el elemento {1}. No se comparó nada",
        PaletteCompareWord::RepeatedKey => {
            "{0} tiene el elemento {1} dos veces. No se comparó nada"
        }
        PaletteCompareWord::BadValue => {
            "No se puede leer el valor del elemento {1} en {0}. No se comparó nada"
        }
        PaletteCompareWord::Version => {
            "{0} tiene la versión de formato {1}, que esta aplicación no puede comparar"
        }
        PaletteCompareWord::Inapplicable => {
            "Las condiciones o los totales registrados no encajan en la tabla actual. No se comparó nada"
        }
        PaletteCompareWord::TooLarge => "{0} supera 1 MiB y no se leyó. No se comparó nada",
        PaletteCompareWord::Unreadable => "No se pudo leer {0}. No se comparó nada",
        PaletteCompareWord::Cancelled => "Comparación cancelada",
        PaletteCompareWord::Changed => {
            "El archivo de origen cambió fuera de la aplicación. No se comparó nada"
        }
    }
}

/// 前の実行の記録と比べる段に出す、記録の項目の呼び名と値。
const fn run_item(word: PaletteRunItemWord) -> &'static str {
    match word {
        PaletteRunItemWord::RecipeName => "Nombre del procedimiento aplicado",
        PaletteRunItemWord::RecipeVersion => "Versión del formato del procedimiento aplicado",
        PaletteRunItemWord::RecipeSha256 => "SHA-256 del procedimiento aplicado",
        PaletteRunItemWord::RecipeChanged => "Cambios tras aplicar el procedimiento",
        PaletteRunItemWord::Formula => "Fórmula de la columna de fórmula {0} «{1}»",
        PaletteRunItemWord::SourceName => "Nombre del archivo de origen",
        PaletteRunItemWord::SourceBytes => "Tamaño del archivo de origen (bytes)",
        PaletteRunItemWord::Unsaved => "Ediciones sin guardar",
        PaletteRunItemWord::Conditions => "Condiciones de validación",
        PaletteRunItemWord::Scope => "Alcance",
        PaletteRunItemWord::Totals => "Totales",
        PaletteRunItemWord::RowsTotal => "Todas las filas",
        PaletteRunItemWord::RowsOutside => "Filas fuera de alcance",
        PaletteRunItemWord::RowsOk => "Filas correctas",
        PaletteRunItemWord::RowsReview => "Filas por revisar",
        PaletteRunItemWord::Fault => "Errores en {0} ({1})",
        PaletteRunItemWord::Column => "columna {0} «{1}»",
        PaletteRunItemWord::ColumnUnit => "{0} [{1}]",
        PaletteRunItemWord::SumTotal => "Total {1} de {0}",
        PaletteRunItemWord::SumRows => "Filas {1} sumadas de {0}",
        PaletteRunItemWord::SumExcluded => "Filas {1} excluidas de {0}",
        PaletteRunItemWord::ClassOk => "correctas",
        PaletteRunItemWord::ClassReview => "por revisar",
        PaletteRunItemWord::Yes => "sí",
        PaletteRunItemWord::No => "no",
        PaletteRunItemWord::ScopeAll => "todas las filas",
        PaletteRunItemWord::ScopeFiltered => "filas filtradas",
        PaletteRunItemWord::Absent => "(ninguno)",
        PaletteRunItemWord::ReasonDigits => "número de dígitos",
        PaletteRunItemWord::ReasonCharacters => "límite de caracteres",
        PaletteRunItemWord::ReasonWidth => "límite de ancho",
        PaletteRunItemWord::ReasonJis0201 => "fuera de JIS X 0201",
        PaletteRunItemWord::ReasonCp932 => "fuera de CP932",
        PaletteRunItemWord::SumZero => "Valores cero {1} de {0}",
        PaletteRunItemWord::SumBlank => "Valores vacíos {1} de {0}",
        PaletteRunItemWord::SumBlankZero => "Vacíos {1} contados como 0 de {0}",
        PaletteRunItemWord::SumUnmeasured => "Valores sin medición {1} de {0}",
        PaletteRunItemWord::SumUnreadable => "Valores no numéricos {1} de {0}",
        PaletteRunItemWord::SumClause => "{0} (cláusula sum {1})",
    }
}

/// 版付きの手順（レシピ）を確かめ・当て・保存する段の文（ADR 0052）。
const fn procedure(word: PaletteProcedureWord) -> &'static str {
    match word {
        PaletteProcedureWord::LoadReady => {
            "Procedimiento comprobado. La tabla no ha cambiado. Pulse Enter otra vez para aplicarlo (Esc para parar)"
        }
        PaletteProcedureWord::ResetDisplay => {
            "Primero se quitan el filtro, el orden, las filas ocultas y el orden de columnas actuales"
        }
        PaletteProcedureWord::SaveReady => {
            "Este procedimiento se escribirá en un archivo nuevo. Pulse Enter otra vez para escribirlo (Esc para parar)"
        }
        PaletteProcedureWord::Step => "Paso {0}: {1}",
        PaletteProcedureWord::Column => "«{0}» → columna {1}",
        PaletteProcedureWord::AddColumns => "Añade columnas a las {0} filas",
        PaletteProcedureWord::Counting => "Contando filas…",
        PaletteProcedureWord::Shown => "{0} filas visibles, {1} excluidas (de {2})",
        PaletteProcedureWord::Checked => "{1} de {0} filas comprobadas requieren revisión",
        PaletteProcedureWord::CountLater => {
            "Usa una columna de fórmula; las filas se cuentan al aplicar"
        }
        PaletteProcedureWord::MatchLater => {
            "Se cruza con la otra tabla; las filas se cuentan al aplicar"
        }
        PaletteProcedureWord::Output => "Salida prevista: {0}",
        PaletteProcedureWord::NoOutput => {
            "No se escribió ningún paso de salida (aún no se ha exportado nada de esta tabla)"
        }
        PaletteProcedureWord::Saved => "Procedimiento guardado",
        PaletteProcedureWord::Applied => {
            "Procedimiento aplicado. Un Ctrl+Z quita las columnas de fórmula"
        }
        PaletteProcedureWord::OutputReady => {
            "Pulse Enter para ejecutar la orden de exportación del campo"
        }
        PaletteProcedureWord::Cancelled => "Detenido. La tabla está como antes de aplicar",
        PaletteProcedureWord::Stopped => {
            "Detenido en el paso {0}: {1}. La tabla está como antes de aplicar"
        }
        PaletteProcedureWord::Changed => "La tabla cambió fuera de la aplicación",
        PaletteProcedureWord::Unapplied => "No se pudo aplicar a la tabla",
    }
}

/// 手順を読まない・当てない理由（ADR 0052）。
const fn procedure_fault(word: PaletteProcedureFaultWord) -> &'static str {
    match word {
        PaletteProcedureFaultWord::NotProcedure => {
            "{0} no es un archivo de procedimiento (la línea 1 no es NeNe Ledger procedure 1)"
        }
        PaletteProcedureFaultWord::Version => {
            "{0} es la versión {1} de procedimiento, que esta aplicación no puede leer"
        }
        PaletteProcedureFaultWord::Unknown => "No se puede leer esta línea: {0}",
        PaletteProcedureFaultWord::Number => {
            "Las columnas se escriben por el nombre del encabezado, no por número: {0}"
        }
        PaletteProcedureFaultWord::Missing => "Ninguna columna tiene el encabezado «{0}»",
        PaletteProcedureFaultWord::Ambiguous => "Más de una columna tiene el encabezado «{0}»",
        PaletteProcedureFaultWord::Repeated => "Este tipo de paso solo puede escribirse una vez",
        PaletteProcedureFaultWord::NameTaken => {
            "El nombre de columna de fórmula «{0}» ya es un encabezado"
        }
        PaletteProcedureFaultWord::Formula => "No se puede leer la fórmula: {0}",
        PaletteProcedureFaultWord::NoHeader => {
            "Solo se aplica a una tabla con exactamente una fila de encabezado"
        }
        PaletteProcedureFaultWord::NoOther => {
            "La otra tabla para cruzar no está abierta. Abra antes dos tablas una al lado de otra"
        }
        PaletteProcedureFaultWord::NeedsChecks => {
            "Escribir dos archivos requiere un paso de comprobaciones"
        }
        PaletteProcedureFaultWord::ReadOnly => {
            "No se pueden añadir columnas de fórmula a una tabla de solo lectura"
        }
        PaletteProcedureFaultWord::Busy => {
            "La tabla aún se está cargando o editando. Espere un momento y pulse Enter"
        }
        PaletteProcedureFaultWord::Empty => "{0} no tiene pasos",
        PaletteProcedureFaultWord::NothingToSave => {
            "Aún no hay nada que guardar. Primero haga una comprobación, un filtro, un orden, una columna de fórmula, una comparación o una exportación"
        }
        PaletteProcedureFaultWord::Extension => {
            "Los nombres de archivo de procedimiento terminan en .nlrecipe"
        }
        PaletteProcedureFaultWord::TooLarge => "{0} supera 1 MiB y no se leyó",
        PaletteProcedureFaultWord::Unreadable => "No se pudo leer {0}",
        PaletteProcedureFaultWord::Exists => "{0} ya existe y no se reemplazó",
        PaletteProcedureFaultWord::Unwritable => "No se pudo escribir {0}",
        PaletteProcedureFaultWord::Unsupported => {
            "{0} en pantalla no se puede escribir como procedimiento. No se guardó nada"
        }
        PaletteProcedureFaultWord::FormulaRows => "No se puede añadir la columna de fórmula. {0}",
        PaletteProcedureFaultWord::NoRowsLeft => {
            "No quedan filas tras las condiciones de filas, así que no se puede aplicar el orden de columnas"
        }
        PaletteProcedureFaultWord::OutputScope => {
            "El rango de exportación {0} necesita un paso que lo cree (visible: una comprobación, filtro u orden; selection: un orden de columnas)"
        }
    }
}

/// 複数の列でまとめて集計する段の文（ADR 0055 の決定 2）。
const fn group(word: PaletteGroupWord) -> &'static str {
    match word {
        PaletteGroupWord::Syntax => {
            "Sintaxis: :group by 2, 3 month; sum 5 (1–8 columnas de grupo, columnas 1…{0}, las fechas admiten year|month|day)"
        }
        PaletteGroupWord::NoColumn => {
            "No existe la columna {0}. Las columnas son 1…{1} (:group by 2, 3 month; sum 5)"
        }
        PaletteGroupWord::Scope => "Ámbito: {0} · {1} de {2} filas · {3} grupos",
        PaletteGroupWord::ScopeAll => "todas las filas",
        PaletteGroupWord::ScopeShown => "filas visibles (filtradas)",
        PaletteGroupWord::Export => "Escribir en {0}  ↵",
        PaletteGroupWord::Confirm => {
            "Se creará {0} ({1} grupos, {2} filas). Pulse Enter otra vez para escribir"
        }
        PaletteGroupWord::Exists => "{0} ya existe. No se reemplaza",
        PaletteGroupWord::Written => "Se escribió {0} ({1} filas)",
        PaletteGroupWord::Failed => "No se pudo escribir {0}. No se creó nada",
        PaletteGroupWord::Entry => "{0}  —  {1} filas  ↵",
        PaletteGroupWord::Blank => "(vacía)",
        PaletteGroupWord::Missing => "(sin celda)",
        PaletteGroupWord::Unreadable => "(no es una fecha)",
        PaletteGroupWord::Sum => {
            "total {0} · media {1} (usadas {2}, de ellas cero {3} · excluidas: vacías {4}, no medidas {5}, no numéricas {6})"
        }
        PaletteGroupWord::SumZeroed => {
            "total {0} · media {1} (usadas {2}, de ellas cero {3}, vacías contadas como 0 {4} · excluidas: no medidas {5}, no numéricas {6})"
        }
        PaletteGroupWord::NoAverage => "ninguna",
        PaletteGroupWord::TooManyGroups => {
            "Hay más de 10.000 grupos. Use menos columnas de grupo o filtre antes. No se muestra ningún resultado"
        }
        PaletteGroupWord::TooManyUnits => {
            "{0} tiene más de 20 unidades en un grupo. Revise la columna by. No se muestra ningún resultado"
        }
        PaletteGroupWord::Stale => {
            "La tabla cambió después de contar. Estos recuentos no son de la tabla actual. Pulse Enter para contar de nuevo"
        }
        PaletteGroupWord::NoRows => "No hay filas que contar",
    }
}
