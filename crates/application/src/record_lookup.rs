//! 原本のレコードを番号で引くポート（ADR 0025 の決定 1）。

use alloc::vec::Vec;

use crate::located_record::LocatedRecord;

/// 保存と書き出しでまとめて読む原本の最大行数。
pub(crate) const CHUNK_RECORDS: usize = 4_096;

/// 読み取りを区切る原本バイト数。最後の1行だけは超過できる。
pub(crate) const CHUNK_BYTES: usize = 1024 * 1024;

/// 原本のレコードを番号で引くポート（scan が実装し、合成ルートが結ぶ）。
pub trait RecordLookup {
    /// 読み出しの失敗。
    type Failure;

    /// 列変換用の復号。壊れたバイトは上書きしない。既定は UTF-8 の原本用。
    fn decode_cell(&self, bytes: &[u8]) -> Option<alloc::string::String> {
        core::str::from_utf8(bytes)
            .ok()
            .map(alloc::string::String::from)
    }

    /// 原本のレコード `number`（前書きと見出しも数える）。ファイルの外なら `None`。
    ///
    /// # Errors
    ///
    /// 読み出しの失敗。
    fn record(&mut self, number: u64) -> Result<Option<LocatedRecord>, Self::Failure>;

    /// 原本のレコード `first` から続いた `count` 個（ファイルの終わりで短くなる）。列を足し消しした表の保存は
    /// 全部の行を組み立て直すので、続いた行をまとめて読める実装はこれを上書きする（既定は 1 つずつ引く）。
    ///
    /// # Errors
    ///
    /// 読み出しの失敗。
    fn records(&mut self, first: u64, count: usize) -> Result<Vec<LocatedRecord>, Self::Failure> {
        let mut found = Vec::new();
        for number in (first..).take(count) {
            match self.record(number)? {
                Some(record) => found.push(record),
                None => break,
            }
        }
        Ok(found)
    }
    /// 続いた原本行の先頭部分を、保持する原本バイト数でも区切って読む。
    /// `count` 未満でも終端とは限らない。`count > 0` で取消がなければ空は終端を示し、
    /// 行があれば少なくとも1行は返す。`count == 0` なら空を返す。
    /// 合計が `byte_limit` 以上になった行で止める（超過は最後の1行だけ）。
    /// 取消対応の読み口は取消時にも空を返せるので、呼び出し側は取消を別途確認する。
    ///
    /// # Errors
    ///
    /// 読み出しの失敗。
    fn records_prefix(
        &mut self,
        first: u64,
        count: usize,
        byte_limit: usize,
    ) -> Result<Vec<LocatedRecord>, Self::Failure> {
        let mut found = Vec::new();
        let mut bytes = 0_usize;
        for number in (first..).take(count) {
            let Some(record) = self.record(number)? else {
                break;
            };
            bytes = bytes.saturating_add(record.bytes().len());
            found.push(record);
            if bytes >= byte_limit {
                break;
            }
        }
        Ok(found)
    }
}
