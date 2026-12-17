//! 2 つのファイルへの書き出しの命令 `:check-split` の指定（集計の列・ADR 0053 の追記 1、計算の規則・ADR 0055 の決定 1、
//! 実行の記録・ADR 0054 の決定 1）。

use alloc::vec::Vec;

use crate::check_split::COMMAND;
use crate::sum_column::{SumColumn, split_outside_quotes};
use crate::sum_refusal::SumRefusal;

/// 実行の記録を付ける節。
const RECORD: &str = "record";

/// 1 つの命令に書ける節の数（`:check` の節と同じ上限）。
const MAX_CLAUSES: usize = 32;

/// `:check-split` に続く節（`sum 4; sum 6 by 5; record`）。節の順は問わない。`record` は 1 度だけ書ける。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckSplitCommand {
    sums: Vec<SumColumn>,
    record: bool,
}

impl CheckSplitCommand {
    /// 欄 `input` が書き出しの命令（`:check-split` だけか、空白を挟んで続きがある）か。
    #[must_use]
    pub fn is_command(input: &str) -> bool {
        Self::parse(input, 0).is_some()
    }

    /// 命令 `input` の指定。列は `:check` と同じく 1 始まりの番号で、幅 `width` の表に無い番号と、形の誤り
    /// （`record` を 2 度・`record` に続く語など）は、黙って捨てずに断る。`:check-split` だけなら集計も記録も無い。
    /// 命令でなければ `None`。
    #[must_use]
    pub fn parse(input: &str, width: usize) -> Option<Result<Self, SumRefusal>> {
        let rest = input.strip_prefix(COMMAND)?;
        let mut command = Self {
            sums: Vec::new(),
            record: false,
        };
        if rest.trim().is_empty() {
            return Some(Ok(command));
        }
        let text = rest.strip_prefix(' ')?;
        // 引用符の中の `;` では切らない（名前の `;` は節の読み方が断る・ADR 0055 の決定 1 の 7）。
        let Some(clauses) = split_outside_quotes(text, |character| character == ';') else {
            return Some(Err(SumRefusal::Name));
        };
        if clauses.len() > MAX_CLAUSES {
            return Some(Err(SumRefusal::Malformed));
        }
        Some(
            clauses
                .into_iter()
                .try_for_each(|clause| command.clause(clause, width))
                .map(|()| command),
        )
    }

    /// 1 つの節 `record` か、集計の節。
    fn clause(&mut self, clause: &str, width: usize) -> Result<(), SumRefusal> {
        if clause.trim() == RECORD {
            if self.record {
                return Err(SumRefusal::Malformed);
            }
            self.record = true;
            return Ok(());
        }
        let sum = SumColumn::clause(clause, width)?;
        // 規則の無い節は、実行の記録の項目が列と `by` の列で決まる。重なれば記録を比べで読めないので断る（#1491）。
        let plain = |other: &SumColumn| {
            other.rules().is_empty() && (other.column(), other.unit()) == (sum.column(), sum.unit())
        };
        if plain(&sum) && self.sums.iter().any(plain) {
            return Err(SumRefusal::SameSum(sum.column().saturating_add(1)));
        }
        self.sums.push(sum);
        Ok(())
    }

    /// 正常と要確認を別に集計する列（書いた順）。
    #[must_use]
    pub fn sums(&self) -> &[SumColumn] {
        &self.sums
    }

    /// 実行の記録のファイルを付けるか。
    #[must_use]
    pub const fn record(&self) -> bool {
        self.record
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 読んだ列の番号（0 始まり）の組と、記録を付けるか。
    type Parsed = Option<Result<(Vec<(usize, Option<usize>)>, bool), SumRefusal>>;

    fn parsed(input: &str) -> Parsed {
        CheckSplitCommand::parse(input, 6).map(|parsed| {
            parsed.map(|command| {
                let sums = command
                    .sums()
                    .iter()
                    .map(|sum| (sum.column(), sum.unit()))
                    .collect();
                (sums, command.record())
            })
        })
    }

    #[test]
    fn the_plain_command_sums_nothing_and_other_queries_are_not_the_command() {
        assert_eq!(parsed(":check-split"), Some(Ok((Vec::new(), false))));
        assert_eq!(parsed(":check-split  "), Some(Ok((Vec::new(), false))));
        assert_eq!(parsed(":check-splits"), None);
        assert_eq!(parsed(":check 1 required"), None);
        assert!(CheckSplitCommand::is_command(":check-split record"));
        assert!(!CheckSplitCommand::is_command(":check-splitrecord"));
    }

    #[test]
    fn columns_are_one_based_like_check_and_take_an_optional_unit() {
        assert_eq!(
            parsed(":check-split sum 4; sum 6 by 5"),
            Some(Ok((alloc::vec![(3, None), (5, Some(4))], false)))
        );
        assert_eq!(
            parsed(":check-split  sum 1 ;sum 2  by 1 "),
            Some(Ok((alloc::vec![(0, None), (1, Some(0))], false)))
        );
    }

    #[test]
    fn record_is_one_clause_in_any_order() {
        assert_eq!(parsed(":check-split record"), Some(Ok((Vec::new(), true))));
        assert_eq!(
            parsed(":check-split sum 4 by 3; record"),
            Some(Ok((alloc::vec![(3, Some(2))], true)))
        );
        assert_eq!(
            parsed(":check-split  record ; sum 4"),
            Some(Ok((alloc::vec![(3, None)], true)))
        );
    }

    #[test]
    fn bad_columns_and_forms_are_refused_with_the_reason() {
        for (input, refusal) in [
            (":check-split sum 7", SumRefusal::NoColumn(7)),
            (":check-split sum 0", SumRefusal::NoColumn(0)),
            (":check-split sum 2 by 9", SumRefusal::NoColumn(9)),
            (":check-split record; sum 9", SumRefusal::NoColumn(9)),
            (":check-split sum", SumRefusal::Malformed),
            (":check-split sum x", SumRefusal::Malformed),
            (":check-split sum -1", SumRefusal::Malformed),
            (":check-split total 2", SumRefusal::Malformed),
            (":check-split sum 2 by", SumRefusal::Malformed),
            (":check-split sum 2 per 3", SumRefusal::Malformed),
            (":check-split sum 2;", SumRefusal::Malformed),
            (":check-split sum 2 3", SumRefusal::Malformed),
            (":check-split record record", SumRefusal::Malformed),
            (":check-split record; record", SumRefusal::Malformed),
            (":check-split record 1", SumRefusal::Malformed),
            (":check-split records", SumRefusal::Malformed),
            (":check-split RECORD", SumRefusal::Malformed),
            (":check-split record;", SumRefusal::Malformed),
        ] {
            assert_eq!(parsed(input), Some(Err(refusal)), "{input}");
        }
    }

    /// 規則の無い同じ集計（列と `by` の列）を 2 度書けば、実行の記録の項目が重なるので断る。`by` の違う節・規則のある節は
    /// 項目が重ならないので通す（#1491）。
    #[test]
    fn the_same_plain_sum_twice_is_refused() {
        assert_eq!(
            parsed(":check-split sum 2; sum 2; record"),
            Some(Err(SumRefusal::SameSum(2)))
        );
        assert_eq!(
            parsed(":check-split sum 4 by 3; sum 4 by 3"),
            Some(Err(SumRefusal::SameSum(4)))
        );
        assert_eq!(
            parsed(":check-split sum 2; sum 2 by 3; record"),
            Some(Ok((Vec::from([(1, None), (1, Some(2))]), true)))
        );
        assert!(matches!(
            parsed(":check-split sum 2; sum 2 round 0 half each"),
            Some(Ok(_))
        ));
        assert!(matches!(
            parsed(":check-split sum 2 round 0 half each; sum 2 round 0 half each"),
            Some(Ok(_))
        ));
    }
}
