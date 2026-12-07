//! 文言の表: Españolの状態の行（ADR 0011 の決定 2）。

use crate::status_word::StatusWord;

/// 状態の行の語 `word` のEspañolの型紙。
pub(crate) const fn text(word: StatusWord) -> &'static str {
    match word {
        StatusWord::IndexWaiting => "Preparando el índice",
        StatusWord::IndexRunning => "Indexando {0}%",
        StatusWord::IndexRunningQuote => {
            "Indexando {0}% · puede que la comilla del byte {1} no esté cerrada"
        }
        StatusWord::IndexStopping => "Deteniendo la indexación (en {0}%)",
        StatusWord::IndexFailed => "No se pudo crear el índice",
        StatusWord::IndexCancelled => "Indexación cancelada",
        StatusWord::UnclosedRow => "La comilla de la fila {0} no está cerrada (byte {1})",
        StatusWord::UnclosedRowLiteral => "La comilla sin cerrar de la fila {0} se lee como texto",
        StatusWord::UnclosedByte => "La comilla del byte {0} no está cerrada (última fila)",
        StatusWord::UnclosedByteLiteral => "La comilla sin cerrar del byte {0} se lee como texto",
        StatusWord::Records => "Filas: {0}",
        StatusWord::DataRecords => "Filas de datos: {0} (encabezado: {1})",
        StatusWord::DataRecordsPreamble => "Filas de datos: {0} (encabezado: {1} · preámbulo: {2})",
        StatusWord::Columns => "Columnas: {0}",
        StatusWord::ColumnsMax => "Columnas: {0} (máx. {1})",
        StatusWord::UnclosedIsLiteral => "comillas sin cerrar leídas como texto",
        StatusWord::QuoteRfc => "comillas con \"\" (RFC 4180)",
        StatusWord::QuoteWith => "entrecomillado con {0}",
        StatusWord::QuoteBackslashInside => "entrecomillado con {0} · escape con \\ dentro",
        StatusWord::BackslashEscape => "escape con \\",
        StatusWord::NoQuote => "sin comillas",
        StatusWord::Cursor => "Fila {0} · Columna {1}",
        StatusWord::Comma => "Separado por comas",
        StatusWord::Tab => "Separado por tabulaciones",
        StatusWord::Semicolon => "Separado por punto y coma",
        StatusWord::Pipe => "Separado por barras verticales",
        StatusWord::Space => "Separado por espacios",
        StatusWord::OtherDelimiter => "Separado por «{0}»",
        StatusWord::MixedLineEndings => "Saltos de línea mezclados (CRLF {0} · LF {1} · CR {2})",
        StatusWord::NoLineEnding => "Sin saltos de línea",
    }
}
