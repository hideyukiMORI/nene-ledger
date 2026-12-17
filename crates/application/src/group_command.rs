//! 複数の列でまとめて集計する命令 `:group by 列,…; sum …` の指定（ADR 0055 の決定 2）。`sum` の節は `:check-split` と
//! 同じ読み方（`SumColumn::clause`・計算の規則も同じ）で読む。

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use nene_ledger_core::group_part::GroupPart;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_group_word::PaletteGroupWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::sum_column::{SumColumn, split_outside_quotes};
use crate::sum_draft::column_at;
use crate::sum_refusal::SumRefusal;

/// 命令の頭。
pub const COMMAND: &str = ":group";

/// 操作の一覧から選んだときに欄に入れる書き始め。
pub const COMMAND_START: &str = ":group by ";

/// 組の列の数の上限。
pub const MAX_KEYS: usize = 8;

/// 1 つの命令に書ける節の数（`:check` の節と同じ上限）。
const MAX_CLAUSES: usize = 32;

/// 組の列（表の列の位置と見方）と集計の列。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupCommand {
    keys: Vec<(usize, GroupPart)>,
    sums: Vec<SumColumn>,
}

impl GroupCommand {
    /// 欄 `input` がこの命令か（`:group` に続けて空白か終わり）。
    #[must_use]
    pub fn is_command(input: &str) -> bool {
        input
            .strip_prefix(COMMAND)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
    }

    /// 命令 `input` を幅 `width` の表に向けて読む。列は 1 始まりの番号。命令でなければ `None`。形の誤り・無い列・
    /// 集計の節の誤りは、黙って捨てずに断る（[`refusal_sentence`] が文にする）。
    #[must_use]
    pub fn parse(input: &str, width: usize) -> Option<Result<Self, SumRefusal>> {
        if !Self::is_command(input) {
            return None;
        }
        let text = input.get(COMMAND.len()..).unwrap_or_default();
        let Some(clauses) = split_outside_quotes(text, |character| character == ';') else {
            return Some(Err(SumRefusal::Name));
        };
        if clauses.len() > MAX_CLAUSES {
            return Some(Err(SumRefusal::Malformed));
        }
        let mut clauses = clauses.into_iter();
        let keys = match clauses.next().map(|first| keys(first, width)) {
            Some(Ok(keys)) => keys,
            Some(Err(refusal)) => return Some(Err(refusal)),
            None => return Some(Err(SumRefusal::Malformed)),
        };
        Some(
            clauses
                .map(|clause| SumColumn::clause(clause, width))
                .collect::<Result<Vec<_>, _>>()
                .map(|sums| Self { keys, sums }),
        )
    }

    /// 組の列（表の列の位置・0 始まり）と見方（書いた順）。
    #[must_use]
    pub fn keys(&self) -> &[(usize, GroupPart)] {
        &self.keys
    }

    /// 集計の列（書いた順）。
    #[must_use]
    pub fn sums(&self) -> &[SumColumn] {
        &self.sums
    }

    /// 決まった形の命令の文（`:group by 2, 3 month; sum 5 …`）。打った空白の違いを除いて読み戻すと同じ指定になる。
    #[must_use]
    pub fn text(&self) -> String {
        let keys: Vec<String> = self
            .keys
            .iter()
            .map(|(column, part)| {
                let number = column.saturating_add(1).to_string();
                match part {
                    GroupPart::Text => number,
                    GroupPart::Year | GroupPart::Month | GroupPart::Day => {
                        alloc::format!("{number} {}", part.word())
                    }
                }
            })
            .collect();
        let mut clauses = Vec::from([alloc::format!("{COMMAND} by {}", keys.join(", "))]);
        clauses.extend(self.sums.iter().map(SumColumn::text));
        clauses.join("; ")
    }
}

/// 最初の節 `by 列[ 見方], …`。
fn keys(clause: &str, width: usize) -> Result<Vec<(usize, GroupPart)>, SumRefusal> {
    let list = clause
        .trim()
        .strip_prefix("by ")
        .ok_or(SumRefusal::Malformed)?;
    let keys = list
        .split(',')
        .map(|part| key(part, width))
        .collect::<Result<Vec<_>, _>>()?;
    if keys.len() > MAX_KEYS {
        return Err(SumRefusal::Malformed);
    }
    Ok(keys)
}

/// 組の列 1 つ（`3` か `3 month`）。
fn key(part: &str, width: usize) -> Result<(usize, GroupPart), SumRefusal> {
    let mut words = part.split_ascii_whitespace();
    let column = column_at(words.next().ok_or(SumRefusal::Malformed)?, width)?;
    let shape = match words.next() {
        None => GroupPart::Text,
        Some(word) => GroupPart::from_word(word).ok_or(SumRefusal::Malformed)?,
    };
    if words.next().is_some() {
        return Err(SumRefusal::Malformed);
    }
    Ok((column, shape))
}

/// 断りの文。形の誤りと無い列はこの命令の書き方を添え、集計の節の誤りは `:check-split` と同じ文。
#[must_use]
pub fn refusal_sentence(refusal: SumRefusal, language: Language, width: usize) -> String {
    let fill = |word, arguments: &[&str]| {
        wording::fill(language, Word::Palette(PaletteWord::Group(word)), arguments)
    };
    let columns = width.to_string();
    match refusal {
        SumRefusal::Malformed => fill(PaletteGroupWord::Syntax, &[&columns]),
        SumRefusal::NoColumn(number) => {
            fill(PaletteGroupWord::NoColumn, &[&number.to_string(), &columns])
        }
        SumRefusal::Round
        | SumRefusal::Repeated(_)
        | SumRefusal::Rate
        | SumRefusal::RepeatedUnit
        | SumRefusal::Name
        | SumRefusal::SameSum(_) => refusal.sentence(language, width),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(input: &str) -> Option<Result<GroupCommand, SumRefusal>> {
        GroupCommand::parse(input, 8)
    }

    #[test]
    fn keys_take_an_optional_date_part_and_sums_reuse_the_sum_clause() {
        let command =
            parsed(":group by 2, 3 month; sum 5 round 0 half each; sum 6 by 7 rate 箱=12 to 個")
                .unwrap()
                .unwrap();
        assert_eq!(
            command.keys(),
            [(1, GroupPart::Text), (2, GroupPart::Month)]
        );
        assert_eq!(command.sums().len(), 2);
        assert_eq!(
            command.text(),
            ":group by 2, 3 month; sum 5 round 0 half each; sum 6 by 7 rate 箱=12 to 個"
        );
        let again = parsed(&command.text()).unwrap().unwrap();
        assert_eq!(again, command);
        assert!(parsed(":group by 1").unwrap().unwrap().sums().is_empty());
    }

    #[test]
    fn other_input_is_not_the_command_and_mistakes_are_refused() {
        assert!(parsed(":groups by 1").is_none());
        assert!(parsed(":filter 1 = a").is_none());
        assert!(GroupCommand::is_command(":group"));
        for (input, refusal) in [
            (":group", SumRefusal::Malformed),
            (":group by", SumRefusal::Malformed),
            (":group 1", SumRefusal::Malformed),
            (":group by 1 week", SumRefusal::Malformed),
            (":group by 1 month day", SumRefusal::Malformed),
            (":group by 1,", SumRefusal::Malformed),
            (":group by 9", SumRefusal::NoColumn(9)),
            (":group by 1,2,3,4,5,6,7,8,1", SumRefusal::Malformed),
            (":group by 1; sum 2 round 0", SumRefusal::Round),
            (":group by 1; sum 12", SumRefusal::NoColumn(12)),
        ] {
            assert_eq!(parsed(input), Some(Err(refusal)), "{input}");
        }
        let sentence = refusal_sentence(SumRefusal::NoColumn(9), Language::English, 8);
        assert!(
            sentence.contains("column 9") && sentence.contains("1…8"),
            "{sentence}"
        );
    }
}
