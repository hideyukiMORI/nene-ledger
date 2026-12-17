//! 元のファイルが同じ中身かを確かめる SHA-256（FIPS 180-4・ADR 0054）。
//!
//! 記録に書く値なので、ほかの道具（`sha256sum`・`certutil`）と同じ値になる形だけを置く。依存は増やさない（ADR 0054）。

use alloc::string::String;
use core::fmt::Write as _;

/// 1 度に混ぜる塊の大きさ（バイト）。
const BLOCK: usize = 64;

/// 終わりに付ける長さ（ビット数）の置き場を除いた、塊の大きさ。
const BEFORE_LENGTH: usize = 56;

/// 最初の状態（最初の 8 つの素数の平方根の小数部）。
const INITIAL: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

/// 段ごとの定数（最初の 64 個の素数の立方根の小数部）。
const ROUNDS: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// 塊に分けて渡されたバイト列の SHA-256 を求める。分け方に依らず同じ値になる。
#[derive(Debug, Clone)]
pub struct Sha256 {
    state: [u32; 8],
    pending: [u8; BLOCK],
    filled: usize,
    length: u64,
}

impl Sha256 {
    /// まだ何も渡していない状態。
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            state: INITIAL,
            pending: [0; BLOCK],
            filled: 0,
            length: 0,
        }
    }

    /// 続きのバイト列 `bytes` を混ぜる。
    pub fn feed(&mut self, bytes: &[u8]) {
        self.length = self
            .length
            .wrapping_add(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
        let room = BLOCK.saturating_sub(self.filled);
        if self.filled > 0 && bytes.len() >= room {
            let (head, rest) = bytes.split_at(room);
            self.keep(head);
            self.state = mixed(self.state, &self.pending);
            self.filled = 0;
            self.feed_blocks(rest);
        } else if self.filled > 0 {
            self.keep(bytes);
        } else {
            self.feed_blocks(bytes);
        }
    }

    /// 塊の頭にそろっているバイト列を混ぜ、余りを取っておく。
    fn feed_blocks(&mut self, bytes: &[u8]) {
        let (blocks, rest) = bytes.as_chunks::<BLOCK>();
        for block in blocks {
            self.state = mixed(self.state, block);
        }
        self.keep(rest);
    }

    /// 塊に満たないバイト列 `bytes` を取っておく。
    fn keep(&mut self, bytes: &[u8]) {
        let slots = self.pending.iter_mut().skip(self.filled);
        for (slot, &byte) in slots.zip(bytes) {
            *slot = byte;
        }
        self.filled = self.filled.saturating_add(bytes.len());
    }

    /// ここまでのバイト列の値（小文字の 16 進 64 桁）。
    #[must_use]
    pub fn finish(mut self) -> String {
        let bits = self.length.wrapping_mul(8).to_be_bytes();
        let used = self.filled.saturating_add(1);
        let target = if used > BEFORE_LENGTH {
            BEFORE_LENGTH.saturating_add(BLOCK)
        } else {
            BEFORE_LENGTH
        };
        self.feed(&[0x80]);
        for _padding in used..target {
            self.feed(&[0]);
        }
        self.feed(&bits);
        let mut text = String::with_capacity(BLOCK);
        for word in self.state {
            // String への書き込みは失敗しない。
            let written = write!(text, "{word:08x}");
            debug_assert!(written.is_ok());
        }
        text
    }
}

/// 状態 `state` に 1 つの塊 `block` を混ぜた状態。
fn mixed(state: [u32; 8], block: &[u8; BLOCK]) -> [u32; 8] {
    let mut next = state;
    for (constant, word) in ROUNDS.into_iter().zip(schedule(block)) {
        next = stepped(next, constant.wrapping_add(word));
    }
    for (word, before) in next.iter_mut().zip(state) {
        *word = word.wrapping_add(before);
    }
    next
}

/// 塊 `block` の 16 語を、段の数の 64 語へ広げる。
fn schedule(block: &[u8; BLOCK]) -> [u32; 64] {
    let mut words = [0_u32; 64];
    let (quads, _rest) = block.as_chunks::<4>();
    for (word, &quad) in words.iter_mut().zip(quads) {
        *word = u32::from_be_bytes(quad);
    }
    for at in 16..words.len() {
        let (done, rest) = words.split_at_mut(at);
        if let (Some(&[word, near, _, _, _, _, _, _, _, middle, _, _, _, _, far, _]), Some(slot)) =
            (done.last_chunk::<16>(), rest.first_mut())
        {
            *slot = word
                .wrapping_add(near.rotate_right(7) ^ near.rotate_right(18) ^ (near >> 3))
                .wrapping_add(middle)
                .wrapping_add(far.rotate_right(17) ^ far.rotate_right(19) ^ (far >> 10));
        }
    }
    words
}

/// 1 段。`input` は段の定数と塊の語の和。状態の 8 語は、規格の a〜h の順。
fn stepped(state: [u32; 8], input: u32) -> [u32; 8] {
    let [top, second, third, fourth, pivot, left, right, carried] = state;
    let choice = (pivot & left) ^ (!pivot & right);
    let mixed_low = carried
        .wrapping_add(pivot.rotate_right(6) ^ pivot.rotate_right(11) ^ pivot.rotate_right(25))
        .wrapping_add(choice)
        .wrapping_add(input);
    let majority = (top & second) ^ (top & third) ^ (second & third);
    let mixed_high =
        (top.rotate_right(2) ^ top.rotate_right(13) ^ top.rotate_right(22)).wrapping_add(majority);
    [
        mixed_low.wrapping_add(mixed_high),
        top,
        second,
        third,
        fourth.wrapping_add(mixed_low),
        pivot,
        left,
        right,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use alloc::vec::Vec;

    fn hashed(bytes: &[u8]) -> String {
        let mut hash = Sha256::empty();
        hash.feed(bytes);
        hash.finish()
    }

    /// FIPS 180-4 の例（空・1 塊・2 塊・100 万文字）。
    #[test]
    fn sha256_matches_the_published_examples() {
        assert_eq!(
            hashed(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hashed(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hashed(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        assert_eq!(
            hashed(&vec![b'a'; 1_000_000]),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    /// 0〜200 バイトの全部の長さの値をつないだものの値が、Python の `hashlib` と同じ（塊の境の前後の詰め方）。
    #[test]
    fn sha256_pads_every_length_like_another_tool() {
        let bytes: Vec<u8> = (0_u8..=250).take(200).collect();
        let joined: String = (0..=200_usize)
            .map(|length| hashed(&bytes[..length]))
            .collect();
        assert_eq!(
            hashed(joined.as_bytes()),
            "b367ea311264aae50e6260b96a10761169ce3eec5d5f8f2258351f82c7252776"
        );
    }

    /// どう分けて渡しても、1 度に渡したのと同じ値になる。
    #[test]
    fn sha256_does_not_depend_on_how_the_bytes_are_split() {
        let bytes: Vec<u8> = (0_u8..=250).take(200).collect();
        let whole = hashed(&bytes);
        for size in 1..=200 {
            let mut hash = Sha256::empty();
            for piece in bytes.chunks(size) {
                hash.feed(piece);
            }
            assert_eq!(hash.finish(), whole, "{size}");
        }
    }
}
