//! 実行の記録の 1 つの項目の、画面での呼び名（ADR 0054 の決定 7）。
//!
//! 記録の項目の名前は英小文字で固定し（追記 2）、画面ではそれを言語の語で呼ぶ。違反と集計の項目は、項目の名前から列の
//! 番号・列の名前・理由・単位・区分を取り出して呼ぶ。列の名前と単位の値は `:`・`]`・`=` を含みうるので、形の決まった
//! 頭（列の番号）と尻（理由・印・区分）から外して取り出す。比べるのは項目の名前そのもので、呼び名は見せるためだけに使う。

use alloc::string::String;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_run_item_word::PaletteRunItemWord;
use nene_ledger_core::palette_sum_word::PaletteSumWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::validation_word::ValidationWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

/// 記録の 1 つの項目の種類と、呼ぶのに要る部分。閉じた集合。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunItem {
    /// 違いを並べない項目（記録の形の版・アプリの版・元のファイルの SHA-256・出力のファイル）。版と SHA-256 は判定に使い、
    /// 出力のファイルは書かずに求め直せないので比べない。
    Unlisted,
    /// 呼び名の決まった項目。
    Named(PaletteRunItemWord),
    /// 列と理由ごとの違反の数（`faults[列の番号:列の名前:理由]`）。
    Fault {
        /// 列の番号（1 始まり）。
        column: String,
        /// 列の名前。
        label: String,
        /// 理由の固定の名前。
        reason: String,
    },
    /// 集計の項目（`sum[列の番号:列の名前:単位:印:ok|review]` と、その件数。規則のある集計は尻に `:rule=N`）。
    Sum {
        /// 合計・集計した件数・除外した件数（規則のある集計はゼロ・空欄などの件数も）のどれか。
        word: PaletteRunItemWord,
        /// 列の番号（1 始まり）。
        column: String,
        /// 列の名前。
        label: String,
        /// 単位（`by` の列の値。単位の列が無ければ `None`）と通貨の印。
        unit: (Option<String>, &'static str),
        /// 正常か要確認か。
        class: PaletteRunItemWord,
        /// 規則のある集計の、集計の指定の何番目か（1 始まり）。規則が無ければ `None`。
        clause: Option<String>,
    },
    /// 式で作った列の式（`formula[作った順の番号:列の名前]`・ADR 0054 の追記 #1410）。
    Formula {
        /// 作った順の番号（1 始まり）。
        number: String,
        /// 列の名前。
        label: String,
    },
    /// このアプリの知らない項目（版 1 の後の版が足した項目など）。
    Unknown,
}

impl RunItem {
    /// 項目の名前 `key` の種類。
    #[must_use]
    pub fn of(key: &str) -> Self {
        if let Some(word) = named(key) {
            return Self::Named(word);
        }
        if UNLISTED.contains(&key) {
            return Self::Unlisted;
        }
        fault(key)
            .or_else(|| sum(key))
            .or_else(|| formula(key))
            .unwrap_or(Self::Unknown)
    }

    /// 件数・違反・集計の項目か（判定で「結果が違う」と数える項目）。
    #[must_use]
    pub const fn is_result(&self) -> bool {
        match self {
            Self::Named(word) => matches!(
                word,
                PaletteRunItemWord::RowsTotal
                    | PaletteRunItemWord::RowsOutside
                    | PaletteRunItemWord::RowsOk
                    | PaletteRunItemWord::RowsReview
            ),
            Self::Fault { .. } | Self::Sum { .. } => true,
            Self::Formula { .. } | Self::Unlisted | Self::Unknown => false,
        }
    }

    /// 結果の作り方の項目か（式の列の式と、当てた手順の版・SHA-256・当てた後の変更）。違えば、同じ入力と条件で結果が
    /// 違う理由になりうる。手順の名前だけの違いは、作り方の違いに数えない（中身は SHA-256 が言う）。
    #[must_use]
    pub const fn is_method(&self) -> bool {
        match self {
            Self::Named(word) => matches!(
                word,
                PaletteRunItemWord::RecipeVersion
                    | PaletteRunItemWord::RecipeSha256
                    | PaletteRunItemWord::RecipeChanged
            ),
            Self::Formula { .. } => true,
            Self::Fault { .. } | Self::Sum { .. } | Self::Unlisted | Self::Unknown => false,
        }
    }

    /// 画面での呼び名。呼び名の無い項目（並べない項目・知らない項目）は、項目の名前 `key` のまま。
    #[must_use]
    pub fn label(&self, language: Language, key: &str) -> String {
        match self {
            Self::Named(word) => String::from(item(language, *word)),
            Self::Fault {
                column,
                label,
                reason,
            } => fill(
                language,
                PaletteRunItemWord::Fault,
                &[
                    &column_text(language, column, label),
                    &reason_text(language, reason),
                ],
            ),
            Self::Sum {
                word,
                column,
                label,
                unit,
                class,
                clause,
            } => sum_label(
                language,
                (*word, column, label),
                unit,
                (*class, clause.as_deref()),
            ),
            Self::Formula { number, label } => {
                fill(language, PaletteRunItemWord::Formula, &[number, label])
            }
            Self::Unlisted | Self::Unknown => String::from(key),
        }
    }

    /// 値 `raw` の見え。決まった値（`yes`・`no`・`all`・`filtered`・`overflow`）は言語の語で、ほかはそのまま。
    #[must_use]
    pub fn shown(&self, language: Language, raw: &str) -> String {
        let word = match (self, raw) {
            (
                Self::Named(PaletteRunItemWord::Unsaved | PaletteRunItemWord::RecipeChanged),
                "yes",
            ) => PaletteRunItemWord::Yes,
            (
                Self::Named(PaletteRunItemWord::Unsaved | PaletteRunItemWord::RecipeChanged),
                "no",
            ) => PaletteRunItemWord::No,
            (Self::Named(PaletteRunItemWord::Scope), "all") => PaletteRunItemWord::ScopeAll,
            (Self::Named(PaletteRunItemWord::Scope), "filtered") => {
                PaletteRunItemWord::ScopeFiltered
            }
            (
                Self::Sum {
                    word: PaletteRunItemWord::SumTotal,
                    ..
                },
                "overflow",
            ) => {
                return String::from(wording::text(
                    language,
                    Word::Palette(PaletteWord::Sum(PaletteSumWord::Uncountable)),
                ));
            }
            _ => return String::from(raw),
        };
        String::from(item(language, word))
    }
}

/// 違いを並べない項目の名前。
const UNLISTED: [&str; 9] = [
    "record_version",
    "app_version",
    "source_sha256",
    "ok_name",
    "ok_bytes",
    "ok_sha256",
    "review_name",
    "review_bytes",
    "review_sha256",
];

/// 呼び名の決まった項目の名前と語。
const NAMED: [(&str, PaletteRunItemWord); 14] = [
    ("source_name", PaletteRunItemWord::SourceName),
    ("source_bytes", PaletteRunItemWord::SourceBytes),
    ("unsaved_edits", PaletteRunItemWord::Unsaved),
    ("conditions", PaletteRunItemWord::Conditions),
    ("scope", PaletteRunItemWord::Scope),
    ("totals", PaletteRunItemWord::Totals),
    ("recipe_name", PaletteRunItemWord::RecipeName),
    ("recipe_version", PaletteRunItemWord::RecipeVersion),
    ("recipe_sha256", PaletteRunItemWord::RecipeSha256),
    ("recipe_changed_after", PaletteRunItemWord::RecipeChanged),
    ("rows_total", PaletteRunItemWord::RowsTotal),
    ("rows_out_of_scope", PaletteRunItemWord::RowsOutside),
    ("rows_ok", PaletteRunItemWord::RowsOk),
    ("rows_review", PaletteRunItemWord::RowsReview),
];

/// 集計の項目の頭と語。
const SUMS: [(&str, PaletteRunItemWord); 8] = [
    ("sum[", PaletteRunItemWord::SumTotal),
    ("sum_rows[", PaletteRunItemWord::SumRows),
    ("sum_excluded[", PaletteRunItemWord::SumExcluded),
    ("sum_zero[", PaletteRunItemWord::SumZero),
    ("sum_blank[", PaletteRunItemWord::SumBlank),
    ("sum_blank_zero[", PaletteRunItemWord::SumBlankZero),
    ("sum_unmeasured[", PaletteRunItemWord::SumUnmeasured),
    ("sum_unreadable[", PaletteRunItemWord::SumUnreadable),
];

/// 呼び名の決まった項目 `key` の語。
fn named(key: &str) -> Option<PaletteRunItemWord> {
    NAMED
        .into_iter()
        .find(|(name, _)| *name == key)
        .map(|(_, word)| word)
}

/// 違反の項目 `faults[列の番号:列の名前:理由]`。理由は `:` を含まないので、最後の `:` の後ろ。
fn fault(key: &str) -> Option<RunItem> {
    let inner = key.strip_prefix("faults[")?.strip_suffix(']')?;
    let (column, rest) = number_head(inner)?;
    let (label, reason) = rest.rsplit_once(':')?;
    Some(RunItem::Fault {
        column,
        label: String::from(label),
        reason: String::from(reason),
    })
}

/// 式の列の項目 `formula[作った順の番号:列の名前]`。番号は頭にあり、名前は残り全部（`:`・`]` を含んでよい）。
fn formula(key: &str) -> Option<RunItem> {
    let inner = key.strip_prefix("formula[")?.strip_suffix(']')?;
    let (number, label) = number_head(inner)?;
    Some(RunItem::Formula {
        number,
        label: String::from(label),
    })
}

/// 集計の項目 `sum[列の番号:列の名前:単位:印:区分]`（規則のある集計は尻に `:rule=N`）と、その件数の項目。
fn sum(key: &str) -> Option<RunItem> {
    let (word, whole) = SUMS
        .into_iter()
        .find_map(|(head, word)| Some((word, key.strip_prefix(head)?.strip_suffix(']')?)))?;
    let (inner, clause) = rule_tail(whole);
    let (column, rest) = number_head(inner)?;
    let (rest, class) = rest.rsplit_once(':')?;
    let (middle, mark) = rest.rsplit_once(':')?;
    let class = match class {
        "ok" => PaletteRunItemWord::ClassOk,
        "review" => PaletteRunItemWord::ClassReview,
        _ => return None,
    };
    let (label, unit) = label_and_unit(middle)?;
    Some(RunItem::Sum {
        word,
        column,
        label: String::from(label),
        unit: (unit.map(String::from), symbol(mark)?),
        class,
        clause: clause.map(String::from),
    })
}

/// 項目の中身 `inner` の尻の `:rule=N`（N は 1 桁以上の数字）を外した残りと N。区分（`ok`・`review`）で終わる中身は
/// そのまま。
fn rule_tail(inner: &str) -> (&str, Option<&str>) {
    inner
        .rsplit_once(":rule=")
        .filter(|(_, number)| {
            !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
        })
        .map_or((inner, None), |(rest, number)| (rest, Some(number)))
}

/// 頭の列の番号（1 桁以上の数字）と、続く `:` の後ろ。
fn number_head(inner: &str) -> Option<(String, &str)> {
    let (column, rest) = inner.split_once(':')?;
    (!column.is_empty() && column.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| (String::from(column), rest))
}

/// `列の名前:単位` を分ける。単位は空（`by` が無い）か `単位の列の番号=値`。名前の後ろの最初の `:` で、その後ろが
/// 単位の形になる所で分ける。単位の値（`by` があれば `Some`。空の値は `Some("")`）。
fn label_and_unit(middle: &str) -> Option<(&str, Option<&str>)> {
    middle.match_indices(':').find_map(|(index, _)| {
        let label = middle.get(..index)?;
        let unit = middle.get(index.saturating_add(1)..)?;
        if unit.is_empty() {
            return Some((label, None));
        }
        let (by, value) = unit.split_once('=')?;
        (!by.is_empty() && by.bytes().all(|byte| byte.is_ascii_digit()))
            .then_some((label, Some(value)))
    })
}

/// 印の固定の名前の、画面に添える印。
fn symbol(mark: &str) -> Option<&'static str> {
    match mark {
        "none" => Some(""),
        "yen" => Some("¥"),
        "dollar" => Some("$"),
        _ => None,
    }
}

/// 集計の項目の呼び名（`2 列目「金額」[JPY ¥] 正常の合計`）。
fn sum_label(
    language: Language,
    (word, column, label): (PaletteRunItemWord, &str, &str),
    (unit, symbol): &(Option<String>, &'static str),
    (class, clause): (PaletteRunItemWord, Option<&str>),
) -> String {
    let named = column_text(language, column, label);
    let marked = |value: &str| {
        if symbol.is_empty() {
            String::from(value)
        } else {
            sum_word(language, PaletteSumWord::UnitMarked, &[value, symbol])
        }
    };
    let unit_text = match unit.as_deref() {
        Some("") => Some(marked(wording::text(
            language,
            Word::Palette(PaletteWord::Sum(PaletteSumWord::NoUnit)),
        ))),
        Some(value) => Some(marked(value)),
        None => (!symbol.is_empty()).then(|| String::from(*symbol)),
    };
    let unit_described = match unit_text {
        Some(text) => fill(language, PaletteRunItemWord::ColumnUnit, &[&named, &text]),
        None => named,
    };
    let described = match clause {
        Some(number) => fill(
            language,
            PaletteRunItemWord::SumClause,
            &[&unit_described, number],
        ),
        None => unit_described,
    };
    fill(language, word, &[&described, item(language, class)])
}

/// 列の呼び名（`3 列目「金額」`）。
fn column_text(language: Language, column: &str, label: &str) -> String {
    fill(language, PaletteRunItemWord::Column, &[column, label])
}

/// 理由の固定の名前 `reason` の呼び名。このアプリの知らない理由は、名前のまま。
fn reason_text(language: Language, reason: &str) -> String {
    let word = match reason {
        "missing" => Word::Palette(PaletteWord::Validation(ValidationWord::Missing)),
        "blank" => Word::Palette(PaletteWord::Validation(ValidationWord::Blank)),
        "outer_space" => Word::Palette(PaletteWord::Validation(ValidationWord::Space)),
        "not_digits" => Word::Palette(PaletteWord::Validation(ValidationWord::Number)),
        "half_kana" => Word::Palette(PaletteWord::Validation(ValidationWord::HalfKana)),
        "emoji" => Word::Palette(PaletteWord::Validation(ValidationWord::Emoji)),
        "pattern" => Word::Palette(PaletteWord::Validation(ValidationWord::Pattern)),
        "unreadable_number" => {
            Word::Palette(PaletteWord::Validation(ValidationWord::UnreadableNumber))
        }
        "unreadable_date" => Word::Palette(PaletteWord::Validation(ValidationWord::UnreadableDate)),
        "not_listed" => Word::Palette(PaletteWord::Validation(ValidationWord::NotListed)),
        "duplicate" => Word::Palette(PaletteWord::Validation(ValidationWord::Duplicate)),
        "digits" => Word::Palette(PaletteWord::RunItem(PaletteRunItemWord::ReasonDigits)),
        "characters" => Word::Palette(PaletteWord::RunItem(PaletteRunItemWord::ReasonCharacters)),
        "width" => Word::Palette(PaletteWord::RunItem(PaletteRunItemWord::ReasonWidth)),
        "outside_jis0201" => Word::Palette(PaletteWord::RunItem(PaletteRunItemWord::ReasonJis0201)),
        "outside_cp932" => Word::Palette(PaletteWord::RunItem(PaletteRunItemWord::ReasonCp932)),
        _ => return String::from(reason),
    };
    String::from(wording::text(language, word))
}

/// 項目の語 `word` の文。
fn item(language: Language, word: PaletteRunItemWord) -> &'static str {
    wording::text(language, Word::Palette(PaletteWord::RunItem(word)))
}

/// 項目の語 `word` を `arguments` で埋めた文。
fn fill(language: Language, word: PaletteRunItemWord, arguments: &[&str]) -> String {
    wording::fill(
        language,
        Word::Palette(PaletteWord::RunItem(word)),
        arguments,
    )
}

/// 集計の語 `word` を `arguments` で埋めた文。
fn sum_word(language: Language, word: PaletteSumWord, arguments: &[&str]) -> String {
    wording::fill(language, Word::Palette(PaletteWord::Sum(word)), arguments)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fault_and_sum_keys_are_taken_apart_from_the_fixed_head_and_tail() {
        assert_eq!(
            RunItem::of("faults[12:a:b]:c=d:digits]"),
            RunItem::Fault {
                column: String::from("12"),
                label: String::from("a:b]:c=d"),
                reason: String::from("digits"),
            }
        );
        assert_eq!(
            RunItem::of("sum_rows[2:金額:税込]:3=J:P]Y=,x:yen:review]"),
            RunItem::Sum {
                word: PaletteRunItemWord::SumRows,
                column: String::from("2"),
                label: String::from("金額:税込]"),
                unit: (Some(String::from("J:P]Y=,x")), "¥"),
                class: PaletteRunItemWord::ClassReview,
                clause: None,
            }
        );
        assert_eq!(
            RunItem::of("sum[2:a:::none:ok]"),
            RunItem::Sum {
                word: PaletteRunItemWord::SumTotal,
                column: String::from("2"),
                label: String::from("a:"),
                unit: (None, ""),
                class: PaletteRunItemWord::ClassOk,
                clause: None,
            }
        );
        // 規則のある集計の項目は、尻の `:rule=N` で集計の指定の何番目かを持つ（名前の中の `:rule=` は尻でない）。
        assert_eq!(
            RunItem::of("sum_blank_zero[8:測定:rule=x:7=個:none:review:rule=12]"),
            RunItem::Sum {
                word: PaletteRunItemWord::SumBlankZero,
                column: String::from("8"),
                label: String::from("測定:rule=x"),
                unit: (Some(String::from("個")), ""),
                class: PaletteRunItemWord::ClassReview,
                clause: Some(String::from("12")),
            }
        );
        assert_eq!(
            RunItem::of("sum_zero[2:a::none:ok:rule=]"),
            RunItem::Unknown
        );
        for unknown in [
            "faults[x:a:blank]",
            "faults[1:blank]",
            "sum[2:a::euro:ok]",
            "sum[2:a::none:fine]",
            "sum[2:a:x:none:ok]",
            "rows_skipped",
        ] {
            assert_eq!(RunItem::of(unknown), RunItem::Unknown, "{unknown}");
        }
        for unlisted in ["app_version", "source_sha256", "ok_sha256", "review_name"] {
            assert_eq!(RunItem::of(unlisted), RunItem::Unlisted);
        }
    }

    #[test]
    fn items_are_called_by_words_of_the_screen_language() {
        let ja = Language::Japanese;
        for (key, expected) in [
            ("rows_review", "要確認の行"),
            ("faults[3:金額:digits]", "3 列目「金額」の違反（桁数）"),
            (
                "faults[1:id:outside_cp932]",
                "1 列目「id」の違反（CP932 で表せない字）",
            ),
            ("faults[1:id:future]", "1 列目「id」の違反（future）"),
            (
                "sum[3:金額:4=JPY:yen:ok]",
                "3 列目「金額」 [JPY ¥] 正常の合計",
            ),
            (
                "sum_excluded[3:金額:4=:none:review]",
                "3 列目「金額」 [単位なし] 要確認の除外した件数",
            ),
            (
                "sum_rows[3:金額::none:ok]",
                "3 列目「金額」 正常の集計した件数",
            ),
            ("sum[3:金額::dollar:ok]", "3 列目「金額」 [$] 正常の合計"),
            (
                "sum_unmeasured[8:濃度::none:ok:rule=3]",
                "8 列目「濃度」（3 番目の sum） 正常の測定不能の件数",
            ),
            (
                "sum[6:数量:7=個:none:review:rule=2]",
                "6 列目「数量」 [個]（2 番目の sum） 要確認の合計",
            ),
        ] {
            assert_eq!(RunItem::of(key).label(ja, key), expected, "{key}");
        }
        let en = Language::English;
        let item = RunItem::of("sum[3:Amount::none:review]");
        assert_eq!(
            item.label(en, ""),
            "needs review total of column 3 “Amount”"
        );
        assert_eq!(item.shown(en, "overflow"), "cannot be calculated");
        let zeroed = "sum_blank_zero[8:Level::none:ok:rule=1]";
        assert_eq!(
            RunItem::of(zeroed).label(en, zeroed),
            "OK blanks counted as 0 in column 8 “Level” (sum clause 1)"
        );
        for (key, raw, expected) in [
            ("unsaved_edits", "yes", "あり"),
            ("scope", "filtered", "絞り込んだ中"),
            ("rows_ok", "12", "12"),
        ] {
            assert_eq!(RunItem::of(key).shown(ja, raw), expected);
        }
    }
}
