//! この表に当てた手順（`.nlrecipe`）と、当てた直後の印（ADR 0054 の決定 9・追記 #1410）。
//!
//! 実行の記録に、当てた手順の名前・版・SHA-256 と、当てた後に表の中身か検査の条件が変わったかを書くために持つ。
//! SHA-256 は当てるために読んだバイト列から求め、後で読み直さない。表（[`crate::document::Document`]）の履歴が持つ
//! ので、別のファイルを開く・読み直す・新しい表では無くなり、途中でやめた適用は当てる前の表ごと前の状態に戻る。

use alloc::string::String;
use nene_ledger_core::sha256::Sha256;

use crate::edit_history::EditHistory;

/// 当てた手順と、当てた直後の履歴の印。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedRecipe {
    name: String,
    version: String,
    sha256: String,
    /// 当てた直後の戻せる手の数。
    depth: usize,
    /// 当てたことで履歴に 1 手を積んだか（式の段階）。積んだなら、その手を戻すと当てる前に戻る。
    stepped: bool,
    /// 当てた直後の検査の条件の文。
    conditions: Option<String>,
    /// 履歴を捨てる保存の前に、当てた後の変更があったか。
    changed: bool,
}

impl AppliedRecipe {
    /// 手順のファイルの名前 `name`（フォルダを含まない）と、当てるために読んだ中身 `text`。
    #[must_use]
    pub fn read(name: String, text: &str) -> Self {
        let mut digest = Sha256::empty();
        digest.feed(text.as_bytes());
        Self {
            name,
            version: String::from(crate::procedure::version_of(text).unwrap_or_default()),
            sha256: digest.finish(),
            depth: 0,
            stepped: false,
            conditions: None,
            changed: false,
        }
    }

    /// 名前（フォルダを含まない）。
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 手順のファイルの形の版。
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// 読んだバイト列の SHA-256（小文字の 16 進）。
    #[must_use]
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// 当て終えた直後の印を付ける。`before` は当てる前の戻せる手の数、`history` は当てた直後の履歴（印を付ける）、
    /// `conditions` は当てた直後の検査の条件の文。
    pub(crate) fn marked(
        self,
        before: usize,
        history: &mut EditHistory,
        conditions: Option<String>,
    ) -> Self {
        history.mark();
        let depth = history.undo_count();
        Self {
            depth,
            stepped: depth > before,
            conditions,
            changed: false,
            ..self
        }
    }

    /// 今の履歴 `history` と検査の条件の文 `conditions` での状態。当てた手を戻した（か、戻した後に別の手を積んで
    /// 無くした）なら `None`。ほかは、当てた直後から表の中身か検査の条件が変わったか。
    #[must_use]
    pub(crate) fn changed_after(
        &self,
        history: &EditHistory,
        conditions: Option<&str>,
    ) -> Option<bool> {
        let depth = history.undo_count();
        // 当てた直後より低い所に新しい手を積んだら、当てた直後の手の並びはもう無い。
        let replaced = history.floor() < self.depth;
        if self.stepped && (depth < self.depth || replaced) {
            return None;
        }
        Some(
            self.changed
                || depth != self.depth
                || replaced
                || conditions != self.conditions.as_deref(),
        )
    }

    /// 履歴を捨てる保存の後に引き継ぐ。`changed` は捨てる直前の [`Self::changed_after`]、`history` は捨てた後の
    /// 履歴（印を付け直す）。保存の後は当てた手を戻せないので、印の手の数を今に合わせる。
    pub(crate) fn after_clear(self, changed: bool, history: &mut EditHistory) -> Self {
        history.mark();
        Self {
            depth: history.undo_count(),
            stepped: false,
            changed,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SHA-256 は読んだ中身のバイト列そのもの（BOM も含む）から求め、公開された試験の値と同じ。版は識別の行から取る。
    #[test]
    fn the_digest_is_of_the_bytes_read_and_the_version_of_the_identity_line() {
        let recipe = AppliedRecipe::read(String::from("a.nlrecipe"), "abc");
        assert_eq!(
            recipe.sha256(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(recipe.version(), "");
        let text = "\u{feff}NeNe Ledger procedure 1\r\nrole main\r\n";
        let read = AppliedRecipe::read(String::from("月次.nlrecipe"), text);
        assert_eq!(read.version(), "1");
        assert_eq!(read.name(), "月次.nlrecipe");
        let mut digest = Sha256::empty();
        digest.feed(text.as_bytes());
        assert_eq!(read.sha256(), digest.finish());
        assert_ne!(
            read.sha256(),
            AppliedRecipe::read(String::new(), text.trim_start_matches('\u{feff}')).sha256()
        );
    }
}
