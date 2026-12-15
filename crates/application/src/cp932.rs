//! 検査で使う符号化の可否を窓ごとに共有する（VALD-07）。
use core::cell::OnceCell;
use nene_ledger_core::character_set::CharacterSet;

/// 保存側から与えた符号化判定で、最初に規則を指定したときだけ表を作る。
#[derive(Debug)]
pub struct Cp932 {
    encoder: fn(char) -> bool,
    cached: OnceCell<CharacterSet>,
}

impl Cp932 {
    /// 検査の表はまだ作らない。
    #[must_use]
    pub const fn new(encoder: fn(char) -> bool) -> Self {
        Self {
            encoder,
            cached: OnceCell::new(),
        }
    }

    pub(crate) fn characters(&self) -> CharacterSet {
        self.cached
            .get_or_init(|| CharacterSet::cp932(self.encoder))
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row_query::RowQuery;
    #[test]
    fn cp932_is_lazy_and_shared_only_by_the_supplied_instance() {
        let encoder = Cp932::new(|ch| ch.is_ascii());
        let parse = |input: &str| RowQuery::parse_with_cp932(input, 2, Some(&encoder));
        assert!(parse(":check 1 one-of=cp932").is_some());
        assert!(encoder.cached.get().is_none());
        assert!(RowQuery::parse(":check 1 cp932", 2).is_none());
        let query = parse(":check 1 cp932; check 2 cp932").unwrap();
        let CharacterSet::Cp932(words) = encoder.cached.get().unwrap() else {
            panic!("CP932");
        };
        assert!(alloc::sync::Arc::strong_count(words) >= 3);
        drop(query);
        assert_eq!(alloc::sync::Arc::strong_count(words), 1);
        assert!(parse(":check 1 cp932 cp932").is_none());
        assert!(parse(":check 1 jis0201 cp932").is_none());
        assert!(parse(":check 1 cp932 jis0201").is_none());
    }
}
