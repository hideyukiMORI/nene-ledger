//! 利用者が指定した列の規則に合わない理由（FR-027）。

/// 値を変えずに見つけた、最初に直す箇所。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellFault {
    /// 必須の列までセルが無い。
    Missing,
    /// 必須のセルが空文字。
    Blank,
    /// 先頭または末尾に空白がある。
    OuterSpace,
    /// 半角数字以外を含む。
    NotDigits,
    /// 指定した文字数（半角数字の桁数）に合わない。
    Digits(usize),
    /// 文字数の上限を超える。
    Characters(usize),
    /// 全角を2と数える長さの上限を超える。
    Width(usize),
    /// 半角カタカナを含む。
    HalfKana,
    /// 絵文字表示の文字または列を含む。
    Emoji,
    /// JIS X 0201 の図形文字と空白に含まれない先頭の字。
    OutsideJis0201(char),
    /// CP932 で書けない先頭の字。
    OutsideCp932(char),
    /// 正規表現に一致しない。
    Pattern,
    /// 数値として読めない。
    UnreadableNumber,
    /// 日付として読めない。
    UnreadableDate,
    /// 選択肢にない値。
    NotListed,
    /// 同じ列に同じ値が複数ある。
    Duplicate,
}

impl CellFault {
    /// 実行の記録（ADR 0054）に書く、理由の固定の名前。画面の言語で変えず、規則の値や先頭の字（セルの値）を含めない。
    /// 一度書いた名前は変えない（前の記録と比べるため）。
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Blank => "blank",
            Self::OuterSpace => "outer_space",
            Self::NotDigits => "not_digits",
            Self::Digits(_) => "digits",
            Self::Characters(_) => "characters",
            Self::Width(_) => "width",
            Self::HalfKana => "half_kana",
            Self::Emoji => "emoji",
            Self::OutsideJis0201(_) => "outside_jis0201",
            Self::OutsideCp932(_) => "outside_cp932",
            Self::Pattern => "pattern",
            Self::UnreadableNumber => "unreadable_number",
            Self::UnreadableDate => "unreadable_date",
            Self::NotListed => "not_listed",
            Self::Duplicate => "duplicate",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_distinct_lower_case_and_carry_no_cell_value() {
        let faults = [
            CellFault::Missing,
            CellFault::Blank,
            CellFault::OuterSpace,
            CellFault::NotDigits,
            CellFault::Digits(3),
            CellFault::Characters(10),
            CellFault::Width(20),
            CellFault::HalfKana,
            CellFault::Emoji,
            CellFault::OutsideJis0201('漢'),
            CellFault::OutsideCp932('😀'),
            CellFault::Pattern,
            CellFault::UnreadableNumber,
            CellFault::UnreadableDate,
            CellFault::NotListed,
            CellFault::Duplicate,
        ];
        let keys: alloc::vec::Vec<&str> = faults.iter().map(|fault| fault.key()).collect();
        for (index, key) in keys.iter().enumerate() {
            assert!(
                key.bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_'),
                "{key}"
            );
            assert!(!keys[index + 1..].contains(key), "{key}");
        }
        assert_eq!(CellFault::Digits(3).key(), CellFault::Digits(8).key());
        assert_eq!(CellFault::OutsideCp932('a').key(), "outside_cp932");
    }
}
