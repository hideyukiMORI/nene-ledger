//! 前の実行の記録と、今の表を同じ条件で数え直した項目を比べる（ADR 0054 の決定 7）。
//!
//! 両側の項目は同じ道（[`crate::run_record::RunRecord::entries`]）で作るので、項目の名前の文字列どうしで比べる。判定は
//! 元のファイルの SHA-256・未保存の編集・結果の項目の違いから決め、違う項目だけを `項目: 前 → 今` で並べる。出力の
//! ファイルの名前・大きさ・SHA-256 は書かずに求め直せないので比べない。

use crate::run_record::CONTINUED;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::display_width::display_columns;
use nene_ledger_core::language::Language;
use nene_ledger_core::palette_compare_word::PaletteCompareWord;
use nene_ledger_core::palette_run_item_word::PaletteRunItemWord;
use nene_ledger_core::palette_word::PaletteWord;
use nene_ledger_core::word::Word;
use nene_ledger_core::wording;

use crate::recorded_entries::RecordedEntries;
use crate::run_item::RunItem;
use crate::run_record::Entry;

/// 前の記録と比べる命令。操作の一覧から選んでも、この命令を打っても同じ。
pub const COMMAND: &str = ":check-compare";

/// 比べた結果の画面の 1 行の幅（半角の桁・2 行目からは頭の空きを含む）。操作の一覧の箱の右端で切れない長さ。
const COLUMNS: u32 = 58;

/// 違う 1 つの項目（項目の名前・前の値・今の値。片方に無ければ `None`）。
type Change = (String, Option<String>, Option<String>);

/// 前の記録と今の表の比べた結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunComparison {
    verdict: PaletteCompareWord,
    changes: Vec<Change>,
    unknown: Vec<Entry>,
    results_differ: bool,
    versions: [String; 2],
    other_conditions: bool,
}

impl RunComparison {
    /// 前の記録 `previous` と、その条件で今の表を数え直した項目 `now` を比べる。`screen` は画面に出ている検査の条件の文
    /// （無ければ `None`）で、記録の条件と違えば、記録の条件で比べたことを添える。
    #[must_use]
    pub fn new(previous: &RecordedEntries, now: &[Entry], screen: Option<&str>) -> Self {
        let current: BTreeMap<&str, &str> = now
            .iter()
            .map(|(key, item)| (key.as_str(), item.as_str()))
            .collect();
        let mut changes = Vec::new();
        let mut unknown = Vec::new();
        for (key, item) in previous.entries() {
            match (RunItem::of(key), current.get(key.as_str())) {
                (RunItem::Unlisted, _) => {}
                (RunItem::Unknown, None) => unknown.push((key.clone(), item.clone())),
                (_, Some(value)) if *value == item.as_str() => {}
                (_, value) => changes.push((
                    key.clone(),
                    Some(item.clone()),
                    value.map(|v| String::from(*v)),
                )),
            }
        }
        for (key, item) in now {
            if previous.get(key).is_none() && RunItem::of(key) != RunItem::Unlisted {
                changes.push((key.clone(), None, Some(item.clone())));
            }
        }
        let results_differ = changes
            .iter()
            .any(|(key, _, _)| RunItem::of(key).is_result());
        let made_differ = changes
            .iter()
            .any(|(key, _, _)| RunItem::of(key).is_method());
        let fact = |key| current.get(key).copied().unwrap_or_default();
        let version = |key| String::from(previous.get(key).unwrap_or_default());
        Self {
            verdict: verdict(
                previous.get("source_sha256") == Some(fact("source_sha256")),
                (results_differ, made_differ),
                [
                    previous.unsaved() == Some(true),
                    fact("unsaved_edits") == "yes",
                ],
            ),
            changes,
            unknown,
            results_differ,
            versions: [version("app_version"), String::from(fact("app_version"))],
            other_conditions: screen.is_some_and(|shown| shown != previous.conditions()),
        }
    }

    /// 判定の文の語（同じ・元のファイルが変わった・作り方が違う・未保存の編集のせいかもしれない・説明できない違い）。
    #[must_use]
    pub const fn verdict(&self) -> PaletteCompareWord {
        self.verdict
    }

    /// 違う項目の名前（記録の順・今にだけある項目は後ろ）。
    #[must_use]
    pub fn changed_keys(&self) -> Vec<&str> {
        self.changes
            .iter()
            .map(|(key, _, _)| key.as_str())
            .collect()
    }

    /// 画面の行。判定の文、説明できない違いならアプリの版、画面の検査が記録の条件と違えばその断り、違う項目、
    /// 知らない項目の順。どの行も右端で切れないように折り返す。
    #[must_use]
    pub fn lines(&self, language: Language) -> Vec<String> {
        let mut lines = alloc::vec![sentence(language, self.verdict, &[])];
        if self.verdict == PaletteCompareWord::Unexplained {
            let [before, now] = &self.versions;
            lines.push(sentence(
                language,
                PaletteCompareWord::Versions,
                &[before, now],
            ));
        }
        if self.other_conditions {
            lines.push(sentence(language, PaletteCompareWord::OtherConditions, &[]));
        }
        if self.verdict == PaletteCompareWord::SourceChanged && !self.results_differ {
            lines.push(sentence(language, PaletteCompareWord::CountsSame, &[]));
        }
        lines.extend(
            self.changes
                .iter()
                .map(|change| change_line(language, change)),
        );
        lines.extend(
            self.unknown
                .iter()
                .map(|(key, item)| sentence(language, PaletteCompareWord::Unknown, &[key, item])),
        );
        lines.iter().flat_map(|line| wrapped(line)).collect()
    }
}

/// 判定。元のファイルが同じか `same_source`、結果の項目が違うか `results_differ`、作り方（式・手順）が違うか
/// `made_differ`、前と今に未保存の編集があるか `[before, now]`。作り方が違えば「同じ入力と条件なのに」とは言わない。
const fn verdict(
    same_source: bool,
    (results_differ, made_differ): (bool, bool),
    [before, now]: [bool; 2],
) -> PaletteCompareWord {
    if !same_source {
        return PaletteCompareWord::SourceChanged;
    }
    if !results_differ {
        return PaletteCompareWord::Same;
    }
    if made_differ {
        return PaletteCompareWord::MadeDifferently;
    }
    match (before, now) {
        (true, true) => PaletteCompareWord::UnsavedBoth,
        (true, false) => PaletteCompareWord::UnsavedBefore,
        (false, true) => PaletteCompareWord::UnsavedNow,
        (false, false) => PaletteCompareWord::Unexplained,
    }
}

/// 違う 1 つの項目の行（`項目: 前 → 今`）。片方に無い値は「無し」。
fn change_line(language: Language, (key, before, now): &Change) -> String {
    let item = RunItem::of(key);
    let shown = |value: &Option<String>| match value {
        Some(raw) => item.shown(language, raw),
        None => String::from(wording::text(
            language,
            Word::Palette(PaletteWord::RunItem(PaletteRunItemWord::Absent)),
        )),
    };
    sentence(
        language,
        PaletteCompareWord::Change,
        &[&item.label(language, key), &shown(before), &shown(now)],
    )
}

/// 比べる段の文 `word` を `arguments` で埋めた文。
#[must_use]
pub fn sentence(language: Language, word: PaletteCompareWord, arguments: &[&str]) -> String {
    wording::fill(
        language,
        Word::Palette(PaletteWord::Compare(word)),
        arguments,
    )
}

/// 1 行 `line` を、操作の一覧の箱の幅で折り返した行。つなげると元の行に戻る（1 文字も省かない）。空白があれば空白の
/// 後で折り、無ければ（日本語や長い名前・空白が行の前半だけ）字の境で折る。2 行目からは頭を空ける。
#[must_use]
pub fn wrapped(line: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut rest = line;
    let mut room = COLUMNS;
    while !rest.is_empty() {
        let (head, tail) = rest.split_at(break_point(rest, room));
        lines.push(if lines.is_empty() {
            String::from(head)
        } else {
            alloc::format!("{CONTINUED}{head}")
        });
        rest = tail;
        room = COLUMNS.saturating_sub(display_columns(CONTINUED));
    }
    lines
}

/// `text` を幅 `room` に収めるときの 1 行目が終わるバイトの位置（1 文字以上進む）。
fn break_point(text: &str, room: u32) -> usize {
    let mut fits = 0_usize;
    let mut space = None;
    for (start, character) in text.char_indices() {
        let end = start.saturating_add(character.len_utf8());
        if fits > 0 && display_columns(text.get(..end).unwrap_or_default()) > room {
            return space.unwrap_or(fits);
        }
        fits = end;
        // 行の前半の空白で折ると、短い行が残って読みにくい。
        if character == ' ' && display_columns(text.get(..end).unwrap_or_default()) > room / 2 {
            space = Some(end);
        }
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 空白が行の前半にしか無い日本語の文は、その空白で折らずに幅いっぱいまで続ける。
    #[test]
    fn an_early_space_does_not_leave_a_short_first_line() {
        let line = "組が 10,000 を超えました。組の列を減らすか、絞り込んでから数えてください。";
        let lines = wrapped(line);
        assert!(lines.iter().all(|part| display_columns(part) <= COLUMNS));
        assert!(display_columns(&lines[0]) >= COLUMNS - 1);
        let words = wrapped(&"word ".repeat(20));
        assert!(words[0].ends_with("word "));
    }

    const CONDITIONS: &str = ":check 1 required; filter 2 text = \"a,b\"";

    /// 版 1 の記録の項目（集計が 2 つの単位・違反が 1 つ・出力のファイル）。
    fn base() -> Vec<Entry> {
        [
            ("record_version", "1"),
            ("app_version", "1.6.0"),
            ("source_name", "売上.csv"),
            ("source_bytes", "120"),
            ("source_sha256", "aa"),
            ("unsaved_edits", "no"),
            ("conditions", CONDITIONS),
            ("scope", "filtered"),
            ("totals", "sum 2 by 3"),
            ("rows_total", "3"),
            ("rows_out_of_scope", "0"),
            ("rows_ok", "2"),
            ("rows_review", "1"),
            ("faults[1:id:blank]", "1"),
            ("sum[2:金額:3=JPY:none:ok]", "100"),
            ("sum[2:金額:3=USD:none:ok]", "5"),
            ("ok_name", "売上.ok.csv"),
            ("ok_sha256", "bb"),
        ]
        .map(|(key, item)| (String::from(key), String::from(item)))
        .to_vec()
    }

    /// 項目 `entries` を書いた記録のファイルを読む（値は必ず引用符で囲む）。
    fn recorded(entries: &[Entry]) -> RecordedEntries {
        let quoted = |text: &str| alloc::format!("\"{}\"", text.replace('"', "\"\""));
        let text: String = entries
            .iter()
            .flat_map(|(key, item)| {
                [
                    quoted(key),
                    String::from(","),
                    quoted(item),
                    String::from("\r\n"),
                ]
            })
            .collect();
        RecordedEntries::parse(&alloc::format!("\u{FEFF}{text}")).unwrap()
    }

    /// 今の側：記録と同じ項目のうち出力のファイルを除き、`changes` の項目の値を替える（値が `None` なら除く）。
    fn now_with(changes: &[(&str, Option<&str>)]) -> Vec<Entry> {
        let mut now: Vec<Entry> = base()
            .into_iter()
            .filter(|(key, _)| !key.starts_with("ok_"))
            .collect();
        for (key, item) in changes {
            now.retain(|(known, _)| known != key);
            if let Some(item) = item {
                now.push((String::from(*key), String::from(*item)));
            }
        }
        now
    }

    fn compared(now: &[Entry]) -> RunComparison {
        RunComparison::new(&recorded(&base()), now, Some(CONDITIONS))
    }

    fn ja(word: PaletteCompareWord, arguments: &[&str]) -> String {
        sentence(Language::Japanese, word, arguments)
    }

    #[test]
    fn the_same_results_on_the_same_file_say_so_in_one_line() {
        let same = compared(&now_with(&[("app_version", Some("1.7.0"))]));
        assert_eq!(same.verdict(), PaletteCompareWord::Same);
        // 出力のファイルの項目とアプリの版は並べない。
        assert_eq!(
            same.lines(Language::Japanese),
            [ja(PaletteCompareWord::Same, &[])]
        );
    }

    #[test]
    fn a_changed_source_lists_the_counts_or_says_they_are_the_same() {
        let quiet = compared(&now_with(&[
            ("source_sha256", Some("cc")),
            ("source_bytes", Some("121")),
        ]));
        assert_eq!(quiet.verdict(), PaletteCompareWord::SourceChanged);
        assert_eq!(
            quiet.lines(Language::Japanese),
            [
                ja(PaletteCompareWord::SourceChanged, &[]),
                ja(PaletteCompareWord::CountsSame, &[]),
                ja(
                    PaletteCompareWord::Change,
                    &["元のファイルの大きさ（バイト）", "120", "121"]
                ),
            ]
        );
        let counted = compared(&now_with(&[
            ("source_sha256", Some("cc")),
            ("rows_ok", Some("1")),
            ("rows_review", Some("2")),
        ]));
        assert_eq!(
            counted.lines(Language::Japanese),
            [
                ja(PaletteCompareWord::SourceChanged, &[]),
                ja(PaletteCompareWord::Change, &["正常な行", "2", "1"]),
                ja(PaletteCompareWord::Change, &["要確認の行", "1", "2"]),
            ]
        );
    }

    #[test]
    fn different_results_on_the_same_source_name_the_side_with_unsaved_edits() {
        let differ = [("rows_ok", Some("1"))];
        let before = |unsaved: &str| {
            let mut previous = base();
            if let Some(entry) = previous.iter_mut().find(|(key, _)| key == "unsaved_edits") {
                entry.1 = String::from(unsaved);
            }
            recorded(&previous)
        };
        for (previous, now, verdict) in [
            ("no", "yes", PaletteCompareWord::UnsavedNow),
            ("yes", "no", PaletteCompareWord::UnsavedBefore),
            ("yes", "yes", PaletteCompareWord::UnsavedBoth),
        ] {
            let mut changes = differ.to_vec();
            changes.push(("unsaved_edits", Some(now)));
            let comparison =
                RunComparison::new(&before(previous), &now_with(&changes), Some(CONDITIONS));
            assert_eq!(comparison.verdict(), verdict, "{previous} {now}");
        }
        // 未保存の編集が両方に無ければ、同じ入力と条件で違う結果。両方の版を出す。
        let unexplained = compared(&now_with(&[
            ("rows_ok", Some("1")),
            ("app_version", Some("1.7.0")),
        ]));
        assert_eq!(
            unexplained.lines(Language::Japanese),
            [
                ja(PaletteCompareWord::Unexplained, &[]),
                ja(PaletteCompareWord::Versions, &["1.6.0", "1.7.0"]),
                ja(PaletteCompareWord::Change, &["正常な行", "2", "1"]),
            ]
        );
    }

    #[test]
    fn the_check_on_screen_and_the_file_name_are_facts_not_errors() {
        let now = now_with(&[("source_name", Some("売上_コピー.csv"))]);
        // 画面に検査が無ければ、断ることも無い。
        let bare = RunComparison::new(&recorded(&base()), &now, None);
        assert!(
            !bare
                .lines(Language::Japanese)
                .contains(&ja(PaletteCompareWord::OtherConditions, &[]))
        );
        let other = RunComparison::new(&recorded(&base()), &now, Some(":check 2 required"));
        assert_eq!(other.verdict(), PaletteCompareWord::Same);
        assert_eq!(
            other.lines(Language::Japanese),
            [
                ja(PaletteCompareWord::Same, &[]),
                ja(PaletteCompareWord::OtherConditions, &[]),
                ja(
                    PaletteCompareWord::Change,
                    &["元のファイルの名前", "売上.csv", "売上_コピー.csv"]
                ),
            ]
        );
    }

    #[test]
    fn units_that_appear_or_disappear_and_unknown_items_are_listed() {
        let now = now_with(&[
            ("sum[2:金額:3=USD:none:ok]", None),
            ("sum[2:金額:3=EUR:none:ok]", Some("7")),
            ("faults[1:id:blank]", None),
        ]);
        let mut previous = base();
        previous.push((String::from("formula_version"), String::from("3")));
        let comparison = RunComparison::new(&recorded(&previous), &now, Some(CONDITIONS));
        assert_eq!(comparison.verdict(), PaletteCompareWord::Unexplained);
        assert_eq!(
            comparison.changed_keys(),
            [
                "faults[1:id:blank]",
                "sum[2:金額:3=USD:none:ok]",
                "sum[2:金額:3=EUR:none:ok]"
            ]
        );
        let lines = comparison.lines(Language::Japanese);
        assert_eq!(
            lines.get(2..).unwrap(),
            [
                ja(
                    PaletteCompareWord::Change,
                    &["1 列目「id」の違反（必須欄が空）", "1", "（無し）"]
                ),
                ja(
                    PaletteCompareWord::Change,
                    &["2 列目「金額」 [USD] 正常の合計", "5", "（無し）"]
                ),
                ja(
                    PaletteCompareWord::Change,
                    &["2 列目「金額」 [EUR] 正常の合計", "（無し）", "7"]
                ),
                ja(PaletteCompareWord::Unknown, &["formula_version", "3"]),
            ]
        );
    }

    /// 手順と式の列の項目を足した前の記録の項目。
    fn made_base() -> Vec<Entry> {
        let mut previous = base();
        previous.extend(
            [
                ("recipe_name", "月次.nlrecipe"),
                ("recipe_version", "1"),
                ("recipe_sha256", "cc"),
                ("recipe_changed_after", "no"),
                ("formula[1:税込]", "[金額]*1.1"),
            ]
            .map(|(key, item)| (String::from(key), String::from(item))),
        );
        previous
    }

    /// [`made_base`] の記録と、`changes` の項目を替えた今の側を比べる（値が `None` なら今の側から除く）。
    fn made_compared(changes: &[(&str, Option<&str>)]) -> RunComparison {
        let previous = made_base();
        let mut now: Vec<Entry> = previous
            .iter()
            .filter(|(key, _)| !key.starts_with("ok_"))
            .cloned()
            .collect();
        for (key, item) in changes {
            now.retain(|(known, _)| known != key);
            now.extend(item.map(|item| (String::from(*key), String::from(item))));
        }
        RunComparison::new(&recorded(&previous), &now, Some(CONDITIONS))
    }

    /// 式が違って結果も違えば、「同じ入力と条件なのに」とは言わず、作り方の違いと式を `前 → 今` で並べる
    /// （ADR 0054 の追記 #1410）。
    #[test]
    fn a_different_formula_is_named_as_the_way_the_result_was_made() {
        let made = made_compared(&[
            ("formula[1:税込]", Some("[金額]*1.08")),
            ("rows_ok", Some("1")),
        ]);
        assert_eq!(made.verdict(), PaletteCompareWord::MadeDifferently);
        assert_eq!(
            made.lines(Language::Japanese),
            [
                ja(PaletteCompareWord::MadeDifferently, &[]),
                ja(PaletteCompareWord::Change, &["正常な行", "2", "1"]),
                ja(
                    PaletteCompareWord::Change,
                    &["1 番目の式の列「税込」の式", "[金額]*1.1", "[金額]*1.08"]
                ),
            ]
        );
        // 前に無かった式の列で結果が違っても、作り方の違い。
        let added = made_compared(&[
            ("formula[2:税抜]", Some("[金額]/1.1")),
            ("rows_ok", Some("1")),
        ]);
        assert_eq!(added.verdict(), PaletteCompareWord::MadeDifferently);
        // 当てた後の変更の有無の違いも作り方の違い。値は言語の語で出す。
        let edited = made_compared(&[
            ("recipe_changed_after", Some("yes")),
            ("rows_ok", Some("1")),
        ]);
        assert_eq!(edited.verdict(), PaletteCompareWord::MadeDifferently);
        let change = ja(
            PaletteCompareWord::Change,
            &["手順を当てた後の変更", "なし", "あり"],
        );
        assert!(edited.lines(Language::Japanese).contains(&change));
    }

    /// 手順の名前だけが違うなら、結果は同じと言い、名前の違いを並べる。結果が違っても、名前だけの違いは作り方の
    /// 違いに数えない（中身は SHA-256 が言う）。
    #[test]
    fn only_the_recipe_name_is_a_listed_fact_not_a_cause() {
        let same = made_compared(&[("recipe_name", Some("月次_コピー.nlrecipe"))]);
        assert_eq!(same.verdict(), PaletteCompareWord::Same);
        assert_eq!(
            same.lines(Language::Japanese),
            [
                ja(PaletteCompareWord::Same, &[]),
                ja(
                    PaletteCompareWord::Change,
                    &["当てた手順の名前", "月次.nlrecipe", "月次_コピー.nlrecipe"]
                ),
            ]
        );
        let only_name =
            made_compared(&[("recipe_name", Some("別.nlrecipe")), ("rows_ok", Some("1"))]);
        assert_eq!(only_name.verdict(), PaletteCompareWord::Unexplained);
    }

    #[test]
    fn long_lines_are_wrapped_inside_the_palette_without_losing_a_character() {
        let long = "とても長い取引先の名前が入った売上の明細_2026年12月分_最終版_確認済み.csv";
        let comparison = compared(&now_with(&[("source_name", Some(long))]));
        let lines = comparison.lines(Language::Japanese);
        for line in &lines {
            assert!(display_columns(line) <= 58, "{line}");
        }
        let joined: String = lines
            .iter()
            .skip(1)
            .map(|line| line.strip_prefix(CONTINUED).unwrap_or(line))
            .collect();
        assert!(joined.ends_with(long), "{joined}");
    }
}
