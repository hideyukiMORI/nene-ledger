//! 全部の置換の内訳（何が何に変わるか・GitHub Issue #289）。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::ops::ControlFlow;

use nene_ledger_core::cell_change::CellChange;
use nene_ledger_core::display_width::char_columns;
use nene_ledger_core::find_query::FindQuery;
use nene_ledger_core::language::Language;
use nene_ledger_core::table_replace_word::TableReplaceWord;
use nene_ledger_core::table_word::TableWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::pair_group::PairGroup;
use crate::status_line::group_digits;

/// 確かめの行で、値を切る桁（全角 = 2）。いちばん長い行（組・100 万セル・残りの組の数）が案内の幅（64 桁）に収まる長さ。
const VALUE_COLUMNS: u32 = 7;

/// 表記の違いの行で、当たった字を切る桁。組が 1 つの値だけなので、`VALUE_COLUMNS` より長く見せても案内の幅に収まる。
const VARIANT_COLUMNS: u32 = 16;

/// 全部の置換で、セルの値が「前 → 後」にどう変わるか。**セル全体が変わる組**（後の値が置き換える文字そのもの）と、
/// **一部だけ変わる組**（部分一致で、当たった所がセルの全体でない）に分ける。980 → 990 の部分一致で 1980 → 1990 が
/// 混ざる事故は、一部だけの組として必ず見える（多い順に並べると「ほか」に埋もれた・GitHub Issue #289・#299）。
/// 答えは書き換えの並びに依らない。
///
/// 探す文字と**表記の違う所**（全角半角・ひら/カタ・大小を区別しない条件で当たった `Ｎｏ．１` など）で当たったセルも
/// 別に数える。型番やコードの直しで、区別の札を入れ忘れて意図しないセルまで変える事故を、全部の置換の前に見せる
/// （業界のペルソナの相談・GitHub Issue #385）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplaceBreakdown {
    whole: Option<PairGroup>,
    partial: Option<PairGroup>,
    variant: Option<(String, usize)>,
}

impl ReplaceBreakdown {
    /// 問い `query` の書き換え `changes` の内訳。後の値が置き換える文字 `replacement` と違うセルを一部だけの組にする。
    /// 正規表現は `$1` などで後の値が変わるので、すべてセル全体の組に数え、表記の違いも見ない（当たる形が決まっていない）。
    #[must_use]
    pub fn of(changes: &[(CellChange, String)], replacement: &str, query: &FindQuery) -> Self {
        Self::of_checked(changes, (replacement, query), &mut || false)
            .continue_value()
            .unwrap_or(Self {
                whole: None,
                partial: None,
                variant: None,
            })
    }

    /// 内訳の準備中にも中止を照会する。完成していない分類や代表値は返さない。
    pub fn of_checked<F: FnMut() -> bool>(
        changes: &[(CellChange, String)],
        (replacement, query): (&str, &FindQuery),
        stopped: &mut F,
    ) -> ControlFlow<(), Self> {
        Self::pairs(
            changes
                .iter()
                .map(|(change, _)| (change.before(), change.after())),
            (replacement, query),
            stopped,
        )
    }

    pub(crate) fn pairs<'a, I, F: FnMut() -> bool>(
        changes: I,
        (replacement, query): (&str, &FindQuery),
        stopped: &mut F,
    ) -> ControlFlow<(), Self>
    where
        I: Iterator<Item = (&'a str, &'a str)>,
    {
        check(stopped)?;
        let literal = !query.options().regex();
        let mut whole: BTreeMap<(&str, &str), usize> = BTreeMap::new();
        let mut partial: BTreeMap<(&str, &str), usize> = BTreeMap::new();
        let mut variants: BTreeMap<&str, usize> = BTreeMap::new();
        for (before, after) in changes {
            check(stopped)?;
            if literal && let Some(found) = variant_of_checked(query, before, stopped)? {
                let count = variants.entry(found).or_insert(0);
                *count = count.saturating_add(1);
            }
            let group = if literal && after != replacement {
                &mut partial
            } else {
                &mut whole
            };
            let count = group.entry((before, after)).or_insert(0);
            *count = count.saturating_add(1);
        }
        let variant = variants
            .iter()
            .rev()
            .max_by_key(|&(_, &count)| count)
            .map(|(&found, _)| {
                let cells = variants
                    .values()
                    .fold(0_usize, |sum, &cells| sum.saturating_add(cells));
                (String::from(found), cells)
            });
        check(stopped)?;
        let breakdown = Self {
            whole: PairGroup::of(&whole),
            partial: PairGroup::of(&partial),
            variant,
        };
        check(stopped)?;
        ControlFlow::Continue(breakdown)
    }

    /// 表記の違う所で当たったセル：いちばん多い当たった字と、セルの数。
    #[must_use]
    pub const fn variant(&self) -> Option<&(String, usize)> {
        self.variant.as_ref()
    }

    /// セル全体が変わる組。
    #[must_use]
    pub const fn whole(&self) -> Option<&PairGroup> {
        self.whole.as_ref()
    }

    /// 一部だけ変わる組。
    #[must_use]
    pub const fn partial(&self) -> Option<&PairGroup> {
        self.partial.as_ref()
    }

    /// 確かめの行（多くて 2 行・注意は `true`）。セル全体の組（いちばん多い組と残りの組の数）、一部だけの組（セルの数と
    /// いちばん多い組・強調）、表記の違う所で当たったセル（強調）、置き換える文字 `replacement` が空なら消す注意（強調）。
    /// 3 つ以上あれば、注意を残してセル全体の組を落とし、なお多ければ先の 2 つの注意を残す。文は言語 `language` で。
    #[must_use]
    pub fn lines(&self, language: Language, replacement: &str) -> Vec<(String, bool)> {
        self.lines_checked(language, replacement, &mut || false)
            .continue_value()
            .unwrap_or_default()
    }

    /// 背景で表示用の文字列まで完成させる。零幅文字が長く続く場合も中止を受ける。
    pub fn lines_checked<F: FnMut() -> bool>(
        &self,
        language: Language,
        replacement: &str,
        stopped: &mut F,
    ) -> ControlFlow<(), Vec<(String, bool)>> {
        check(stopped)?;
        let whole = match self.whole.as_ref() {
            Some(group) => Some(whole_line(language, group, stopped)?),
            None => None,
        };
        let partial = match self.partial.as_ref() {
            Some(group) => Some(partial_line(language, group, stopped)?),
            None => None,
        };
        let variant = match self.variant.as_ref() {
            Some((found, cells)) => Some((
                line(
                    language,
                    TableReplaceWord::Variant,
                    &[
                        &clipped_to_checked(found, VARIANT_COLUMNS, stopped)?,
                        &digits(*cells),
                    ],
                ),
                true,
            )),
            None => None,
        };
        let erase = replacement
            .is_empty()
            .then(|| (line(language, TableReplaceWord::Erase, &[]), true));
        let mut lines: Vec<(String, bool)> = [whole, partial, variant, erase]
            .into_iter()
            .flatten()
            .collect();
        if lines.len() > 2 {
            lines.retain(|&(_, warning)| warning);
        }
        lines.truncate(2);
        ControlFlow::Continue(lines)
    }
}

/// セルの値 `cell` で当たった所のうち、探す文字と字が違う最初の所（表記の違いで当たった・畳んで同じになった所）。
fn variant_of_checked<'cell, F: FnMut() -> bool>(
    query: &FindQuery,
    cell: &'cell str,
    stopped: &mut F,
) -> ControlFlow<(), Option<&'cell str>> {
    query
        .first_plain_variant_checked(cell, stopped)
        .map_continue(|range| range.and_then(|range| cell.get(range)))
}

fn check<F: FnMut() -> bool>(stopped: &mut F) -> ControlFlow<()> {
    if stopped() {
        ControlFlow::Break(())
    } else {
        ControlFlow::Continue(())
    }
}

/// 内訳の語 `word` を、言語 `language` の型紙に引数 `arguments` を埋めて文にする。
fn line(language: Language, word: TableReplaceWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Table(TableWord::Replace(word)), arguments)
}

fn whole_line<F: FnMut() -> bool>(
    language: Language,
    group: &PairGroup,
    stopped: &mut F,
) -> ControlFlow<(), (String, bool)> {
    let rest = group.kinds().saturating_sub(1);
    let (before, after, count) = group.top();
    let before = clipped_to_checked(before, VALUE_COLUMNS, stopped)?;
    let after = clipped_to_checked(after, VALUE_COLUMNS, stopped)?;
    let text = if rest > 0 {
        line(
            language,
            TableReplaceWord::WholeOthers,
            &[&before, &after, &digits(*count), &digits(rest)],
        )
    } else {
        line(
            language,
            TableReplaceWord::Whole,
            &[&before, &after, &digits(*count)],
        )
    };
    ControlFlow::Continue((text, false))
}

fn partial_line<F: FnMut() -> bool>(
    language: Language,
    group: &PairGroup,
    stopped: &mut F,
) -> ControlFlow<(), (String, bool)> {
    ControlFlow::Continue((
        line(
            language,
            TableReplaceWord::Partial,
            &[
                &digits(group.cells()),
                &clipped_to_checked(&group.top().0, VALUE_COLUMNS, stopped)?,
                &clipped_to_checked(&group.top().1, VALUE_COLUMNS, stopped)?,
            ],
        ),
        true,
    ))
}

fn digits(number: usize) -> String {
    group_digits(u64::try_from(number).unwrap_or(u64::MAX))
}

/// 幅を超えたら残りは読まない。零幅文字列も抜粋ごとに先頭 1024 文字までに制限する。
fn clipped_to_checked<F: FnMut() -> bool>(
    value: &str,
    columns: u32,
    stopped: &mut F,
) -> ControlFlow<(), String> {
    check(stopped)?;
    let mut flat = String::new();
    let mut width = 0_u32;
    let mut cut = None;
    for (index, character) in value.chars().enumerate() {
        if index.is_multiple_of(1024) {
            check(stopped)?;
        }
        let character = if character.is_control() {
            ' '
        } else {
            character
        };
        width = width.saturating_add(char_columns(character));
        if cut.is_none() && width > columns.saturating_sub(1) {
            cut = Some(flat.len());
        }
        if width > columns || index >= 1024 {
            flat.truncate(cut.unwrap_or(flat.len()));
            flat.push('…');
            return ControlFlow::Continue(flat);
        }
        flat.push(character);
    }
    ControlFlow::Continue(flat)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::format;
    use alloc::vec;
    use nene_ledger_core::column_id::ColumnId;
    use nene_ledger_core::display_width::display_columns;
    use nene_ledger_core::find_options::FindOptions;
    use nene_ledger_core::row_id::RowId;

    fn literal(text: &str) -> FindQuery {
        FindQuery::new(text, FindOptions::standard())
    }

    fn regex(text: &str) -> FindQuery {
        FindQuery::new(text, FindOptions::standard().toggled_regex())
    }

    fn change(row: u64, before: &str, after: &str) -> (CellChange, String) {
        (
            CellChange::new(
                RowId::Source(row),
                ColumnId::Source(0),
                String::from(before),
                String::from(after),
            ),
            String::from(before),
        )
    }

    /// 980 → 990 を部分一致で置き換えると 1980 も 29800 も変わる。一部だけの組は、少なくても必ず強調の行に出る
    /// （#285 の 2 巡目：多い順の 2 組では 1980→1990 が「ほか」に埋もれた）。
    /// 変更前の短縮を参照にして、境界・制御文字・零幅文字の意味を固定する。
    fn reference_clip(value: &str, columns: u32) -> String {
        let flat: String = value
            .chars()
            .map(|character| {
                if character.is_control() {
                    ' '
                } else {
                    character
                }
            })
            .collect();
        if display_columns(&flat) <= columns {
            return flat;
        }
        let mut kept = String::new();
        for character in flat.chars() {
            let mut one = [0_u8; 4];
            let next = display_columns(&kept)
                .saturating_add(display_columns(character.encode_utf8(&mut one)));
            if next > columns.saturating_sub(1) {
                break;
            }
            kept.push(character);
        }
        kept.push('…');
        kept
    }

    #[test]
    fn bounded_clipping_preserves_exact_width_controls_and_zero_width_characters() {
        let values = [
            "",
            "abc",
            "abcd",
            "界a",
            "界ab",
            "a\nb\tc",
            "a\u{301}bc",
            "abc\u{301}d",
            "\u{301}\u{301}",
            "\u{301}a",
            "🙂\u{fe0f}b",
        ];
        for columns in 0..18 {
            for value in values {
                assert_eq!(
                    clipped_to_checked(value, columns, &mut || false),
                    ControlFlow::Continue(reference_clip(value, columns))
                );
            }
        }
    }

    #[test]
    fn long_values_stop_clipping_early_and_zero_width_values_can_cancel() {
        let mut calls = 0_usize;
        assert_eq!(
            clipped_to_checked(&"漢".repeat(65536), 7, &mut || {
                calls += 1;
                false
            }),
            ControlFlow::Continue(String::from("漢漢漢…"))
        );
        assert_eq!(calls, 2);
        let marks = "\u{301}".repeat(1024);
        assert_eq!(
            clipped_to_checked(&marks, 7, &mut || false),
            ControlFlow::Continue(marks.clone())
        );
        assert_eq!(
            clipped_to_checked(&marks.repeat(8), 7, &mut || false),
            ControlFlow::Continue(alloc::format!("{marks}…"))
        );
        let mut checks = 0_usize;
        assert_eq!(
            clipped_to_checked(&"\u{301}".repeat(8192), 7, &mut || {
                checks += 1;
                checks == 3
            }),
            ControlFlow::Break(())
        );
    }

    #[test]
    fn breakdown_cancellation_during_variant_detection_returns_no_partial_groups() {
        let changes = [change(0, &"漢".repeat(16384), "字")];
        let mut checks = 0_usize;
        let result = ReplaceBreakdown::of_checked(&changes, ("字", &literal("漢")), &mut || {
            checks += 1;
            checks == 8
        });
        assert_eq!(result, ControlFlow::Break(()));
        assert_eq!(checks, 8);
        assert_eq!(
            ReplaceBreakdown::of_checked(&[], ("", &literal("a")), &mut || true),
            ControlFlow::Break(())
        );
    }

    #[test]
    fn partial_pairs_are_always_shown_apart_from_whole_cell_pairs() {
        let mut changes = vec![change(1, "1980", "1990")];
        changes.extend((2..5).map(|row| change(row, "980", "990")));
        changes.extend((5..7).map(|row| change(row, "29800", "29900")));
        let breakdown = ReplaceBreakdown::of(&changes, "990", &literal("980"));
        let whole = breakdown.whole().unwrap();
        assert_eq!((whole.kinds(), whole.cells()), (1, 3));
        let partial = breakdown.partial().unwrap();
        assert_eq!((partial.kinds(), partial.cells()), (2, 3));
        assert_eq!(
            partial.top(),
            &(String::from("29800"), String::from("29900"), 2)
        );
        assert_eq!(
            breakdown.lines(Language::Japanese, "990"),
            vec![
                (String::from("“980”→“990” 3 セル"), false),
                (
                    String::from("一部だけ変わる 3 セル: “29800”→“29900” など"),
                    true
                ),
            ]
        );
        // 確かめの行は、表示言語で替わる（値と数は替わらない）。
        assert_eq!(
            breakdown.lines(Language::English, "990"),
            vec![
                (String::from("“980”→“990” cells: 3"), false),
                (
                    String::from("Cells only partly changed: 3, e.g. “29800”→“29900”"),
                    true
                ),
            ]
        );
        assert_eq!(
            breakdown.lines(Language::Korean, "990").first(),
            Some(&(String::from("“980”→“990” 셀 3개"), false))
        );
        // 正規表現は一部だけを見ない（後の値が $1 などで変わる）。
        assert!(
            ReplaceBreakdown::of(&changes, "990", &regex("980"))
                .partial()
                .is_none()
        );
    }

    /// 置き換える文字が空なら消すと言い、3 行になるならセル全体の組を落とす。同じ数の組は前の値の順で先のもの。答えは
    /// 書き換えの並びに依らない。
    #[test]
    fn an_empty_replacement_warns_and_ties_are_stable() {
        let changes = vec![
            change(1, "b", ""),
            change(2, "a", ""),
            change(3, "xa", "x"),
            change(4, "c", ""),
        ];
        let breakdown = ReplaceBreakdown::of(&changes, "", &literal("a"));
        assert_eq!(
            breakdown.whole().unwrap().top(),
            &(String::from("a"), String::new(), 1)
        );
        assert_eq!(breakdown.whole().unwrap().kinds(), 3);
        let lines = breakdown.lines(Language::Japanese, "");
        assert_eq!(lines.len(), 2);
        assert!(lines[0].0.starts_with("一部だけ変わる 1 セル"));
        assert_eq!(
            lines[1],
            (
                String::from("置き換え後が空なので、当たった所を消します"),
                true
            )
        );
        let mut reversed = changes;
        reversed.reverse();
        assert_eq!(
            ReplaceBreakdown::of(&reversed, "", &literal("a")),
            breakdown
        );
        // 一部だけの組が無ければ、セル全体の組と消す注意。
        let simple = ReplaceBreakdown::of(&[change(1, "a", "")], "", &literal("a"))
            .lines(Language::Japanese, "");
        assert_eq!(simple[0], (String::from("“a”→“” 1 セル"), false));
    }

    /// 内訳の行の長さの上限（表示の桁）。案内の上限（`palette_painter` の 64・Xvfb の画面写しで測った）と同じ。
    const LINE_COLUMNS: u32 = 64;

    /// 長い値と改行は切って 1 行に収め、どの組でも内訳の行の上限に収まる。
    #[test]
    fn long_values_are_clipped_to_fit_the_guide() {
        let long = "とても長いセルの値がここに入ります";
        let changes = vec![
            change(1, long, "x\ny"),
            change(2, "1,000,000,000", long),
            change(3, "1,000,000,000", long),
        ];
        // 3 つとも一部だけ変わる（後の値が y でない）。
        let lines =
            ReplaceBreakdown::of(&changes, "y", &literal("1,000")).lines(Language::Japanese, "y");
        assert_eq!(
            lines[0].0,
            "一部だけ変わる 3 セル: “1,000,…”→“とても…” など"
        );
        for (line, _) in lines {
            assert!(display_columns(&line) <= LINE_COLUMNS, "{line}");
        }
        // いちばん長い行（残りの組の数とセルの数が大きいとき・空の置換）も収まる。
        let many: Vec<(CellChange, String)> = (0..2_000)
            .flat_map(|row| {
                [
                    change(row, &format!("{long}{row}"), ""),
                    change(row + 10_000, &format!("1{long}"), "1"),
                ]
            })
            .collect();
        for (line, _) in
            ReplaceBreakdown::of(&many, "", &literal("a")).lines(Language::Japanese, "")
        {
            assert!(display_columns(&line) <= LINE_COLUMNS, "{line}");
        }
        let wide: Vec<(CellChange, String)> = (0..2_000)
            .map(|row| change(row, &format!("{long}{row}"), "y"))
            .collect();
        for (line, _) in
            ReplaceBreakdown::of(&wide, "y", &literal("1,000")).lines(Language::Japanese, "y")
        {
            assert!(display_columns(&line) <= LINE_COLUMNS, "{line}");
        }
    }

    /// 表記の違いの行も、長い当たりと多いセルで案内の幅に収まる。
    #[test]
    fn a_long_match_in_another_form_fits_the_guide() {
        let folded: Vec<(CellChange, String)> = (0..2_000)
            .map(|row| change(row, "ＡＢＣＤＥＦＧＨＩＪＫＬ", "y"))
            .collect();
        let variant = ReplaceBreakdown::of(&folded, "", &literal("ABCDEFGHIJKL"))
            .lines(Language::Japanese, "");
        assert!(
            variant
                .iter()
                .any(|(line, _)| line.starts_with("表記の違う"))
        );
        for (line, _) in variant {
            assert!(display_columns(&line) <= LINE_COLUMNS, "{line}");
        }
    }

    /// 全角半角・大小を区別せずに探すと、表記の違う所（`Ｎｏ．１`・`no.1`）でも当たる。全部の置換の前に、強調の行で必ず見せる
    /// （業界のペルソナの相談・GitHub Issue #385）。区別の札を入れれば当たらず、正規表現では見ない。
    #[test]
    fn matches_in_another_form_are_flagged_before_replacing() {
        let changes = vec![
            change(1, "No.1", "No.01"),
            change(2, "型 Ｎｏ．１", "型 No.01"),
            change(3, "Ｎｏ．１", "No.01"),
            change(4, "no.1", "No.01"),
        ];
        let breakdown = ReplaceBreakdown::of(&changes, "No.01", &literal("No.1"));
        assert_eq!(breakdown.variant(), Some(&(String::from("Ｎｏ．１"), 3)));
        assert_eq!(
            breakdown.lines(Language::Japanese, "No.01"),
            vec![
                (
                    String::from("一部だけ変わる 1 セル: “型 Ｎ…”→“型 No.…” など"),
                    true
                ),
                (
                    String::from("表記の違う “Ｎｏ．１” などにも当たる 3 セル"),
                    true
                ),
            ]
        );
        let exact = FindQuery::new(
            "No.1",
            FindOptions::standard().toggled_width().toggled_case(),
        );
        assert_eq!(
            ReplaceBreakdown::of(&changes[..1], "No.01", &exact).variant(),
            None
        );
        assert_eq!(
            ReplaceBreakdown::of(&changes, "No.01", &regex("No.1")).variant(),
            None
        );
    }
}
