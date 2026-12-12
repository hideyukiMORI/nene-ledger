//! 列の絞り込みで値の入力前に指定できる文字列条件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TextCondition {
    Contains,
    Equal,
}

impl TextCondition {
    pub(crate) const fn operator(self) -> &'static str {
        match self {
            Self::Contains => "text contains",
            Self::Equal => "text =",
        }
    }
}
