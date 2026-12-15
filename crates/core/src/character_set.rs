//! 列の規則で指定する文字の集合（VALD-07）。

/// 保存時の文字コードとは独立に、セルの文字を検査する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CharacterSet {
    /// 文字の集合を制限しない。
    Unrestricted,
    /// JIS X 0201 の図形文字と空白。カナは半角で照合する。
    Jis0201,
    /// 保存時の符号化で表せる字の表。基本多言語面の符号位置あたり1ビット。
    Cp932(alloc::sync::Arc<[u64; 1024]>),
}

impl CharacterSet {
    /// 指定された符号化判定を1回の検査で共有する。CP932 は BMP 外の字を表せない（ADR 0015）。
    #[must_use]
    pub fn cp932(encodable: fn(char) -> bool) -> Self {
        let mut words = [0_u64; 1024];
        for code in 0..=u16::MAX {
            if char::from_u32(u32::from(code)).is_some_and(encodable)
                && let Some(word) = words.get_mut(usize::from(code / 64))
            {
                *word |= 1_u64 << (code % 64);
            }
        }
        Self::Cp932(alloc::sync::Arc::new(words))
    }

    /// この集合で表せない先頭の文字。
    #[must_use]
    pub fn first_outside(&self, text: &str) -> Option<crate::cell_fault::CellFault> {
        use crate::cell_fault::CellFault;
        match self {
            Self::Unrestricted => None,
            Self::Jis0201 => text
                .chars()
                .find(|&ch| !jis0201(ch))
                .map(CellFault::OutsideJis0201),
            Self::Cp932(words) => text
                .chars()
                .find(|&ch| {
                    let Ok(code) = u16::try_from(u32::from(ch)) else {
                        return true;
                    };
                    words
                        .get(usize::from(code / 64))
                        .is_none_or(|word| word & (1_u64 << (code % 64)) == 0)
                })
                .map(CellFault::OutsideCp932),
        }
    }
}
// Unicode JIS0201.TXT の図形文字と空白。逆斜線・チルダを円記号・上線に読み替えない。
pub(crate) fn jis0201(ch: char) -> bool {
    matches!(ch,' '..='[' | ']'..='}' | '¥' | '‾' | '\u{FF61}'..='\u{FF9F}')
}
