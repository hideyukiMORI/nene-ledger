//! 単独字の配置と実際のrunが一致するときだけ、欠落字を差し替えられる。

use cairo::{Error, Glyph, ScaledFont};
use std::collections::BTreeMap;

pub(crate) fn is_simple(
    font: &ScaledFont,
    text: &str,
    glyphs: &[Glyph],
    width: f64,
) -> Result<bool, Error> {
    let mut cache = BTreeMap::new();
    matches_text(text, (glyphs, width), |character| {
        if let Some(single) = cache.get(&character) {
            return Ok(*single);
        }
        let single = single_glyph(font, character)?;
        cache.insert(character, single);
        Ok(single)
    })
}

fn single_glyph(font: &ScaledFont, character: char) -> Result<Option<(Glyph, f64)>, Error> {
    let (glyphs, _clusters) =
        font.text_to_glyphs(0.0_f64, 0.0_f64, character.encode_utf8(&mut [0_u8; 4]))?;
    if glyphs.len() != 1 {
        return Ok(None);
    }
    Ok(glyphs
        .first()
        .copied()
        .map(|glyph| (glyph, font.glyph_extents(&glyphs).x_advance())))
}

fn matches_text<G>(
    text: &str,
    (glyphs, width): (&[Glyph], f64),
    mut single: G,
) -> Result<bool, Error>
where
    G: FnMut(char) -> Result<Option<(Glyph, f64)>, Error>,
{
    if text.chars().count() != glyphs.len() {
        return Ok(false);
    }
    let mut at = 0.0_f64;
    for (character, glyph) in text.chars().zip(glyphs) {
        let Some((expected, advance)) = single(character)? else {
            return Ok(false);
        };
        if glyph.index() != expected.index()
            || !near(glyph.x(), at + expected.x())
            || !near(glyph.y(), expected.y())
        {
            return Ok(false);
        }
        at += advance;
    }
    Ok(near(at, width))
}

fn near(left: f64, right: f64) -> bool {
    (left - right).abs() < 0.000_001_f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn single(character: char) -> Option<(Glyph, f64)> {
        match character {
            '甲' => Some((Glyph::new(11, 0.0_f64, 0.0_f64), 5.0_f64)),
            '乙' => Some((Glyph::new(12, 0.0_f64, 0.0_f64), 7.0_f64)),
            _ => None,
        }
    }

    #[test]
    fn simple_mapping_rejects_reverse_order_adjusted_positions_and_wrong_advance() {
        let straight = [
            Glyph::new(11, 0.0_f64, 0.0_f64),
            Glyph::new(12, 5.0_f64, 0.0_f64),
        ];
        assert!(matches_text("甲乙", (&straight, 12.0_f64), |ch| Ok(single(ch))).unwrap());
        let reverse = [
            Glyph::new(12, 0.0_f64, 0.0_f64),
            Glyph::new(11, 7.0_f64, 0.0_f64),
        ];
        assert!(!matches_text("甲乙", (&reverse, 12.0_f64), |ch| Ok(single(ch))).unwrap());
        for (x, y) in [(4.0_f64, 0.0_f64), (5.0_f64, -1.0_f64)] {
            let adjusted = [straight[0], Glyph::new(12, x, y)];
            assert!(!matches_text("甲乙", (&adjusted, 12.0_f64), |ch| Ok(single(ch))).unwrap());
        }
        assert!(!matches_text("甲乙", (&straight, 13.0_f64), |ch| Ok(single(ch))).unwrap());
        assert!(!matches_text("甲乙", (&straight[..1], 5.0_f64), |ch| Ok(single(ch))).unwrap());
        assert!(!matches_text("甲乙", (&straight, 12.0_f64), |_ch| Ok(None)).unwrap());
    }
}
