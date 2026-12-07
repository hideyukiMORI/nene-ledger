//! 連の 1 件（ADR 0041 の決定 2）。
//!
//! 連は、鍵の順に並べた「鍵のバイト列 ＋ 行の位置」の列。鍵は [`crate::sort_spec::SortSpec::encode`] のバイト列で、
//! 辞書順がそのまま並べる順になる。等しい鍵は行の位置で順が決まる（決定 9）。

use alloc::vec::Vec;

/// 連の 1 件。順は、鍵のバイト列の辞書順・等しければ行の位置（宣言の順がそのまま比べる順）。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RunEntry {
    /// 鍵（バイト列の大小で比べられる形）。
    pub key: Vec<u8>,
    /// 行の位置（0 始まり）。
    pub position: u64,
}

/// 鍵の長さを書くバイト数。
const LENGTH_BYTES: usize = 4;
/// 行の位置を書くバイト数。
const POSITION_BYTES: usize = 8;

impl RunEntry {
    /// 一時ファイルに書く形を `out` の後ろに足す: 鍵の長さ（4 バイト・大きい桁が先）・鍵・行の位置（8 バイト・同じ）。
    ///
    /// 鍵が 4 バイトで書けない長さ（4 GiB 以上）なら何も足さずに `false`。
    #[must_use]
    pub fn write(&self, out: &mut Vec<u8>) -> bool {
        let Ok(length) = u32::try_from(self.key.len()) else {
            return false;
        };
        out.extend_from_slice(&length.to_be_bytes());
        out.extend_from_slice(&self.key);
        out.extend_from_slice(&self.position.to_be_bytes());
        true
    }

    /// `bytes` の頭から 1 件を読む。読めた 1 件と、使ったバイト数。1 件に足りなければ `None`（続きを読み足してから呼ぶ）。
    ///
    /// 🔴 `None` は、頭の長さが壊れていて大きすぎるときにも返る（足りないのと見分けられない）。ファイルから読む側は、
    /// 頭の長さをファイルの残りと比べてから読み足す（store の `RunReader`）。
    #[must_use]
    pub fn read(bytes: &[u8]) -> Option<(Self, usize)> {
        let (head, rest) = bytes.split_first_chunk::<LENGTH_BYTES>()?;
        let length = usize::try_from(u32::from_be_bytes(*head)).ok()?;
        let (key, rest) = rest.split_at_checked(length)?;
        let (tail, _) = rest.split_first_chunk::<POSITION_BYTES>()?;
        let used = LENGTH_BYTES
            .checked_add(length)?
            .checked_add(POSITION_BYTES)?;
        Some((
            Self {
                key: key.to_vec(),
                position: u64::from_be_bytes(*tail),
            },
            used,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(key: &[u8], position: u64) -> RunEntry {
        RunEntry {
            key: key.to_vec(),
            position,
        }
    }

    #[test]
    fn entries_order_by_the_key_then_by_the_position() {
        let mut list = [
            entry(b"b", 0_u64),
            entry(b"a", 9_u64),
            entry(b"a", 2_u64),
            entry(b"", 5_u64),
            entry(b"ab", 1_u64),
        ];
        list.sort();
        let order: Vec<u64> = list.iter().map(|one| one.position).collect();
        assert_eq!(order, [5_u64, 2_u64, 9_u64, 1_u64, 0_u64]);
    }

    #[test]
    fn the_written_form_is_as_documented() {
        let mut out = Vec::new();
        assert!(entry(&[1_u8, 0_u8, 255_u8], 258_u64).write(&mut out));
        assert_eq!(
            out,
            [
                0_u8, 0_u8, 0_u8, 3_u8, 1_u8, 0_u8, 255_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
                1_u8, 2_u8
            ]
        );
    }

    #[test]
    fn written_entries_read_back_one_by_one_and_a_short_tail_reads_as_nothing() {
        let list = [
            entry(b"", 0_u64),
            entry(b"key", u64::MAX),
            entry(&[0_u8; 300], 7_u64),
        ];
        let mut bytes = Vec::new();
        for one in &list {
            assert!(one.write(&mut bytes));
        }
        let mut rest = bytes.as_slice();
        let mut back = Vec::new();
        while let Some((one, used)) = RunEntry::read(rest) {
            back.push(one);
            rest = rest.get(used..).unwrap_or(&[]);
        }
        assert_eq!(back, list);
        assert!(rest.is_empty());
        // どこで切れていても、足りない 1 件は読まない（途中まで書かれたファイル・読み足す前の端）。
        let whole = bytes.len();
        let start = whole.saturating_sub(312_usize);
        for cut in start..whole {
            let partial = bytes.get(start..cut).unwrap_or(&[]);
            assert_eq!(RunEntry::read(partial), None, "{cut}");
        }
    }
}
