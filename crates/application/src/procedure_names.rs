//! 手順の見出しを今の表の列へ読み替える（ADR 0052 の決定 2・7）。読み替えは `:template` と照合の条件ファイルと同じ
//! [`resolve`] で行い、名前は「今の見出し ＋ それまでの式の段階が作る列」に完全一致で当てる。

use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::palette_procedure_fault_word::PaletteProcedureFaultWord as Word;

use crate::column_template_error::{ColumnTemplateError, resolve};
use crate::document::Document;
use crate::procedure::quote;

/// 読み替えの相手（表と、前の段階の式が足す列の名前）。
#[derive(Debug)]
pub(crate) struct ProcedureNames<'a> {
    document: &'a Document,
    width: usize,
    added: Vec<String>,
}

impl<'a> ProcedureNames<'a> {
    /// 見出しの行がちょうど 1 行の表 `document` の名前。見出しが無いか 2 行以上なら断る。
    pub(crate) fn new(document: &'a Document) -> Result<Self, (Word, String)> {
        if document
            .file_header()
            .is_none_or(|header| header.count() != 1)
        {
            return Err((Word::NoHeader, String::new()));
        }
        Ok(Self {
            document,
            width: document.widths().columns().len(),
            added: Vec::new(),
        })
    }

    /// 読み替える表。
    pub(crate) const fn document(&self) -> &'a Document {
        self.document
    }

    /// 今の表の列の数（式の列を除く）。
    pub(crate) const fn base_width(&self) -> usize {
        self.width
    }

    /// 式の列を含めた列の数。
    pub(crate) fn width(&self) -> usize {
        self.width.saturating_add(self.added.len())
    }

    /// 式の段階が作る列の名前を、後の段階から指せるようにする。
    pub(crate) fn add(&mut self, name: &str) {
        self.added.push(String::from(name));
    }

    /// 列 `column`（0 から・式の列は表の右に続く）の名前。
    fn name_at(&self, column: usize) -> Option<String> {
        match column.checked_sub(self.width) {
            None => self.document.checked_column_name(column),
            Some(index) => self.added.get(index).cloned(),
        }
    }

    /// 見出し `name` の列（0 から）。
    pub(crate) fn find(&self, name: &str) -> Result<usize, (Word, String)> {
        self.find_all(&[String::from(name)]).and_then(|columns| {
            columns
                .first()
                .copied()
                .ok_or((Word::Unknown, String::new()))
        })
    }

    /// 見出し `names` の列（0 から・同じ順）。見つからない・複数ある名前は、その名前を示して断る。
    pub(crate) fn find_all(&self, names: &[String]) -> Result<Vec<usize>, (Word, String)> {
        let input: Vec<String> = names.iter().map(|name| quote(name)).collect();
        resolve(&input.join(","), self.width(), |column| {
            self.name_at(column)
        })
        .map_err(|error| {
            let at = |number: usize| {
                names
                    .get(number.saturating_sub(1))
                    .cloned()
                    .unwrap_or_default()
            };
            match error {
                ColumnTemplateError::Missing(number) => (Word::Missing, at(number)),
                ColumnTemplateError::Ambiguous(number) => (Word::Ambiguous, at(number)),
                ColumnTemplateError::Repeated(number) => (Word::Unknown, at(number)),
                ColumnTemplateError::Invalid => (Word::Unknown, input.join(",")),
                ColumnTemplateError::Unavailable => (Word::NoHeader, String::new()),
            }
        })
    }
}
