//! 書いたバイト列の大きさと SHA-256 を、書きながら求める一時ファイル（実行の記録・ADR 0054 の決定 3）。

use std::fs::File;
use std::io::Write;

use nene_ledger_core::sha256::Sha256;

/// 一時ファイルへの書き込み口。測るときだけ、OS が受け取ったバイト列（符号化と BOM の後）を数えて混ぜる。
/// 測らないとき（ふだんの保存）は、書くたびに `None` を 1 度見るだけで、何も足さない。
pub(crate) struct MeasuredFile {
    file: File,
    digest: Option<(Sha256, u64)>,
}

impl MeasuredFile {
    /// 一時ファイル `file`。`measured` なら書いたバイト列を測る。
    pub(crate) const fn new(file: File, measured: bool) -> Self {
        let digest = if measured {
            Some((Sha256::empty(), 0))
        } else {
            None
        };
        Self { file, digest }
    }

    /// 書き終えたファイルと、測っていれば書いたバイト数と SHA-256。
    pub(crate) fn into_parts(self) -> (File, Option<(u64, String)>) {
        let measured = self.digest.map(|(digest, bytes)| (bytes, digest.finish()));
        (self.file, measured)
    }
}

impl Write for MeasuredFile {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        let written = self.file.write(buffer)?;
        if let Some((digest, bytes)) = self.digest.as_mut() {
            let part = buffer.get(..written).unwrap_or_default();
            digest.feed(part);
            *bytes = bytes.saturating_add(u64::try_from(part.len()).unwrap_or(u64::MAX));
        }
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}
