//! 型推測や書き換えを伴わない列の検査（FR-027）。

use crate::cell_fault::CellFault;
use core::num::NonZeroUsize;

/// 必須・半角数字の桁数・前後の空白を独立に指定する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRules {
    /// 欠落と空文字を許さない。
    pub required: bool,
    /// 指定された場合、空でない値はちょうどこの桁数の半角数字に限る。
    pub digits: Option<NonZeroUsize>,
    /// 先頭と末尾に Unicode の空白を許さない。
    pub no_outer_space: bool,
}

impl CellRules {
    /// 欠落・空文字、前後空白、文字種、桁数の順で最初の違反を返す。任意の列では空欄を検査しない。
    #[must_use]
    pub fn fault(self, cell: Option<&str>) -> Option<CellFault> {
        let Some(text) = cell else {
            return self.required.then_some(CellFault::Missing);
        };
        if text.is_empty() {
            return self.required.then_some(CellFault::Blank);
        }
        if self.no_outer_space && text.trim() != text {
            return Some(CellFault::OuterSpace);
        }
        let digits = self.digits?;
        if !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Some(CellFault::NotDigits);
        }
        // ここに届く文字は ASCII 数字だけなので、バイト数と文字数は等しい。
        (text.len() != digits.get()).then_some(CellFault::Digits(digits.get()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        column_id::ColumnId, comparison::Comparison, filter_condition::FilterCondition,
        filter_test::FilterTest,
    };

    fn rules() -> CellRules {
        CellRules {
            required: true,
            digits: NonZeroUsize::new(3),
            no_outer_space: true,
        }
    }

    #[test]
    fn cell_rules_preserve_zeroes_and_distinguish_character_kinds() {
        let check = rules();
        let condition = FilterCondition {
            column: ColumnId::Source(0),
            comparison: Comparison::Text,
            test: FilterTest::Invalid(check),
        };
        assert!(!condition.is_broken());
        for (text, reason) in [
            (None, Some(CellFault::Missing)),
            (Some(""), Some(CellFault::Blank)),
            (Some("001"), None),
            (Some("1"), Some(CellFault::Digits(3))),
            (Some("0001"), Some(CellFault::Digits(3))),
            (Some("１２３"), Some(CellFault::NotDigits)),
            (Some("１"), Some(CellFault::NotDigits)),
            (Some("+12"), Some(CellFault::NotDigits)),
            (Some("0 1"), Some(CellFault::NotDigits)),
            (Some(" 001"), Some(CellFault::OuterSpace)),
            (Some("001　"), Some(CellFault::OuterSpace)),
            (Some("001\n"), Some(CellFault::OuterSpace)),
        ] {
            assert_eq!(check.fault(text), reason, "{text:?}");
            assert_eq!(condition.holds(text), reason.is_some());
        }
    }

    #[test]
    fn cell_rules_optional_and_space_checks_do_not_infer_a_type() {
        let optional = CellRules {
            required: false,
            ..rules()
        };
        assert_eq!(optional.fault(None), None);
        assert_eq!(optional.fault(Some("")), None);
        let space = CellRules {
            digits: None,
            ..optional
        };
        assert_eq!(space.fault(Some("名 前")), None);
        assert_eq!(space.fault(Some("\t")), Some(CellFault::OuterSpace));
        let digits = CellRules {
            no_outer_space: false,
            ..optional
        };
        assert_eq!(digits.fault(Some(" 12")), Some(CellFault::NotDigits));
    }
}
