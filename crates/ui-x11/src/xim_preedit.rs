//! XIM サーバの書き換えを重ねて、今の確定前の文字列を持つ（ADR 0026・GitHub Issue #749）。X を呼ばない。

use nene_ledger_core::preedit::Preedit;

use crate::xim_caret::XimCaret;

/// 今の確定前の文字列（字の並び）とカーソル。サーバは差分（何字目から何字を何に）で寄こすので、こちらで重ねる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct XimPreedit {
    chars: Vec<char>,
    caret: usize,
}

/// 負の数を 0 に、大きすぎる数を `limit` に丸めた添字。
fn clamped(value: i32, limit: usize) -> usize {
    usize::try_from(value).unwrap_or(0).min(limit)
}

impl XimPreedit {
    /// 空（確定前の文字列が無い）。
    pub(crate) const fn new() -> Self {
        Self {
            chars: Vec::new(),
            caret: 0,
        }
    }

    /// `first` 字目から `length` 字を `text` に置き換え、カーソルを `caret` 字目に置く。範囲は今の長さに丸める。
    pub(crate) fn draw(&mut self, (first, length): (i32, i32), text: &str, caret: i32) {
        let start = clamped(first, self.chars.len());
        let end = start
            .saturating_add(clamped(length, self.chars.len()))
            .min(self.chars.len());
        let _removed: Vec<char> = self.chars.splice(start..end, text.chars()).collect();
        self.caret = clamped(caret, self.chars.len());
    }

    /// カーソルを動かす。今の長さに丸める。
    pub(crate) fn move_caret(&mut self, motion: XimCaret) {
        self.caret = match motion {
            XimCaret::Forward => self.caret.saturating_add(1).min(self.chars.len()),
            XimCaret::Backward => self.caret.saturating_sub(1),
            XimCaret::Start => 0,
            XimCaret::End => self.chars.len(),
            XimCaret::Absolute(position) => clamped(position, self.chars.len()),
            XimCaret::Keep => self.caret,
        };
    }

    /// 消す（確定前の文字列が終わった）。
    pub(crate) fn clear(&mut self) {
        self.chars.clear();
        self.caret = 0;
    }

    /// カーソルの位置（字）。
    pub(crate) const fn caret(&self) -> usize {
        self.caret
    }

    /// 編集の欄に渡す形。空なら `None`（確定前の文字列を消す）。
    pub(crate) fn shown(&self) -> Option<Preedit> {
        (!self.chars.is_empty()).then(|| {
            let text: String = self.chars.iter().collect();
            Preedit::new(&text, self.caret)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_are_layered_as_character_ranges() {
        let mut preedit = XimPreedit::new();
        assert_eq!(preedit.shown(), None);
        preedit.draw((0_i32, 0_i32), "にほ", 2);
        preedit.draw((2_i32, 0_i32), "んご", 4);
        assert_eq!(preedit.shown(), Some(Preedit::new("にほんご", 4)));
        // 変換: 全部を置き換える。
        preedit.draw((0_i32, 4_i32), "日本語", 3);
        assert_eq!(preedit.shown(), Some(Preedit::new("日本語", 3)));
        // 真ん中の 1 字だけ。
        preedit.draw((1_i32, 1_i32), "😀", 1);
        assert_eq!(preedit.shown(), Some(Preedit::new("日😀語", 1)));
        assert_eq!(preedit.caret(), 1);
        // 文字列なしの書き換えは、その範囲を消す。
        preedit.draw((0_i32, 3_i32), "", 0);
        assert_eq!(preedit.shown(), None);
    }

    #[test]
    fn out_of_range_numbers_are_clamped() {
        let mut preedit = XimPreedit::new();
        preedit.draw((-5_i32, 99_i32), "あい", 99);
        assert_eq!(preedit.shown(), Some(Preedit::new("あい", 2)));
        preedit.draw((9_i32, -1_i32), "う", -4);
        assert_eq!(preedit.shown(), Some(Preedit::new("あいう", 0)));
        preedit.clear();
        assert_eq!(preedit.shown(), None);
        assert_eq!(preedit.caret(), 0);
    }

    #[test]
    fn the_caret_moves_within_the_text() {
        let mut preedit = XimPreedit::new();
        preedit.draw((0_i32, 0_i32), "あいう", 1);
        let steps = [
            (XimCaret::Forward, 2_usize),
            (XimCaret::End, 3),
            (XimCaret::Forward, 3),
            (XimCaret::Backward, 2),
            (XimCaret::Start, 0),
            (XimCaret::Backward, 0),
            (XimCaret::Absolute(2), 2),
            (XimCaret::Absolute(99), 3),
            (XimCaret::Absolute(-1), 0),
            (XimCaret::of(10, 1), 1),
            (XimCaret::of(4, 3), 1),
            (XimCaret::Keep, 1),
        ];
        let reached: Vec<usize> = steps
            .iter()
            .map(|(motion, _)| {
                preedit.move_caret(*motion);
                preedit.caret()
            })
            .collect();
        let expected: Vec<usize> = steps.iter().map(|(_, caret)| *caret).collect();
        assert_eq!(reached, expected);
        assert_eq!(
            [
                XimCaret::of(0, 0),
                XimCaret::of(1, 0),
                XimCaret::of(8, 5),
                XimCaret::of(9, 5)
            ],
            [
                XimCaret::Forward,
                XimCaret::Backward,
                XimCaret::Start,
                XimCaret::End
            ]
        );
    }
}
