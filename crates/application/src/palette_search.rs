//! パレットの絞り込み（純関数）。

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use nene_ledger_core::dialect_candidate::DialectCandidate;
use nene_ledger_core::header_rows::HeaderRows;
use nene_ledger_core::language::Language;
use nene_ledger_core::language_choice::LanguageChoice;
use nene_ledger_core::theme_catalog::SEEDS;

use crate::command_id::CommandId;
use crate::detail_pane::DetailPane;
use crate::key_guide::KeyGuide;
use crate::palette_heading::PaletteHeading;
use crate::palette_item::PaletteItem;
use crate::reading_aspect::ReadingAspect;
use crate::reading_choice::ReadingChoice;
use crate::romaji::{fold, romanize};

/// 操作の候補。何も打たなければ固定の順で全部。打てば合う度合い（名前の読みの頭・英語の検索語の頭・どこかに含む）の順。
#[must_use]
pub fn commands(query: &str) -> Vec<PaletteItem> {
    let raw = query.trim().to_ascii_lowercase();
    let folded = fold(query);
    let mut ranked: Vec<(u8, usize, CommandId)> = CommandId::ALL
        .iter()
        .enumerate()
        .filter_map(|(order, &command)| {
            command_rank(command, &raw, &folded).map(|rank| (rank, order, command))
        })
        .collect();
    ranked.sort_by_key(|&(rank, order, _)| (rank, order));
    ranked
        .into_iter()
        .map(|(_, _, command)| PaletteItem::Command(command))
        .collect()
}

/// 操作の候補。何も打っていなければ、見出しを付けて「最近使った操作」（新しい順）→「よく使う」（固定・最近と同じ操作は
/// 除く）→ 分類ごとの全部の操作（分類の中は決まった順）と並べる。初めての人が何ができるかを一目で分かり、最初の数行に
/// 開く・保存・探す・置換が入る（GitHub Issue #309・#420）。打てば [`commands`] のまま（合う度合いの順・見出し無し）。
#[must_use]
pub fn commands_with_recent(query: &str, recent: &[CommandId]) -> Vec<PaletteItem> {
    if !query.trim().is_empty() {
        return commands(query);
    }
    let mut items = Vec::new();
    if !recent.is_empty() {
        items.push(PaletteItem::Heading(PaletteHeading::Recent));
        items.extend(recent.iter().map(|&command| PaletteItem::Command(command)));
    }
    let frequent: Vec<PaletteItem> = CommandId::FREQUENT
        .iter()
        .filter(|command| !recent.contains(command))
        .map(|&command| PaletteItem::Command(command))
        .collect();
    if !frequent.is_empty() {
        items.push(PaletteItem::Heading(PaletteHeading::Frequent));
        items.extend(frequent);
    }
    for section in PaletteHeading::SECTIONS {
        items.push(PaletteItem::Heading(section));
        items.extend(
            CommandId::ALL
                .iter()
                .filter(|command| command.section() == section)
                .map(|&command| PaletteItem::Command(command)),
        );
    }
    items
}

/// まだ無いが予定のある機能（FEATURES の SORT・FILT・XFRM-09・PRNT-01）を指す言葉と、知らせに出す名前。Excel の言葉で
/// 打って当たりが無いとき、「無い」と黙らずに「まだ無い（予定）」と言う（専門家ペルソナと文献の相談・GitHub Issue #426）。
const PLANNED: [(&str, &[&str]); 4] = [
    (
        "並べ替え",
        &[
            "並べ替え",
            "並び替え",
            "ならべかえ",
            "ならびかえ",
            "ソート",
            "sort",
            "narabekae",
        ],
    ),
    (
        "絞り込み（フィルター）",
        &["絞り込", "しぼりこ", "フィルタ", "filter", "shiborikomi"],
    ),
    (
        "重複の削除",
        &[
            "重複",
            "じゅうふく",
            "duplicate",
            "dedup",
            "chouhuku",
            "choufuku",
        ],
    ),
    ("印刷", &["印刷", "いんさつ", "print", "insatsu", "pdf"]),
];

/// 打った `query` が、まだ無いが予定のある機能を指していれば、その名前（GitHub Issue #426）。
#[must_use]
pub fn planned_feature(query: &str) -> Option<&'static str> {
    let lower = query.trim().to_lowercase();
    if lower.is_empty() {
        return None;
    }
    PLANNED
        .iter()
        .find(|(_, words)| words.iter().any(|word| lower.contains(word)))
        .map(|&(name, _)| name)
}

/// 操作 `command` が検索 `raw`（小文字）・`folded`（寄せた形）に合う度合い（小さいほど上）。合わなければ `None`。
fn command_rank(command: CommandId, raw: &str, folded: &str) -> Option<u8> {
    if raw.is_empty() {
        return Some(0);
    }
    // 英字の無い問い（IME で打った漢字とかな）は、名前・読み・日本語の言い換えで照らす（GitHub Issue #303）。
    if !raw.is_ascii() && folded.is_empty() {
        return japanese_rank(command, raw);
    }
    let reading = fold(&romanize(command.reading()));
    let keywords = command.keywords();
    if !folded.is_empty() && reading.starts_with(folded) {
        Some(0)
    } else if keywords.iter().any(|keyword| keyword.starts_with(raw)) {
        Some(1)
    } else if (!folded.is_empty() && reading.contains(folded))
        || keywords.iter().any(|keyword| keyword.contains(raw))
    {
        Some(2)
    } else {
        None
    }
}

/// 漢字とかなの問い `raw` に操作 `command` が合う度合い（小さいほど上）。名前か読みか言い換えの頭なら 0、どこかに含めば 2。
/// カタカナはひらがなに寄せて比べる（「サガス」でも「さがす」でも当たる）。
fn japanese_rank(command: CommandId, raw: &str) -> Option<u8> {
    let query = hiragana(raw.trim());
    let names = [
        command.name(DetailPane::Open),
        command.name(DetailPane::Closed),
        command.reading(),
    ];
    let words = names
        .into_iter()
        .chain(command.japanese_aliases().iter().copied())
        .map(hiragana);
    let mut best: Option<u8> = None;
    for word in words {
        let rank = if word.starts_with(&query) {
            0
        } else if word.contains(&query) {
            2
        } else {
            continue;
        };
        best = Some(best.map_or(rank, |seen| seen.min(rank)));
    }
    best
}

/// カタカナをひらがなに寄せる（ほかの字はそのまま）。
fn hiragana(text: &str) -> String {
    text.chars()
        .map(|character| {
            if ('ァ'..='ヶ').contains(&character) {
                char::from_u32(u32::from(character).saturating_sub(0x60)).unwrap_or(character)
            } else {
                character
            }
        })
        .collect()
}

/// キーの一覧の候補（Issue #63）。キーのあるパレットの操作（固定の順）の後に、パレットに無いキーの操作。打てば、キーの
/// 表記に含むか、名前の読み（ローマ字）か操作の検索語に合うものを、一覧の順のまま。
#[must_use]
pub fn key_list(query: &str) -> Vec<PaletteItem> {
    let raw = query.trim().to_ascii_lowercase();
    let folded = fold(query);
    let in_keys = |keys: &str| keys.to_ascii_lowercase().contains(&raw);
    let commands = CommandId::ALL
        .iter()
        .filter(|command| {
            command.keys().is_some_and(|keys| {
                in_keys(keys) || command_rank(**command, &raw, &folded).is_some()
            })
        })
        .map(|&command| PaletteItem::Command(command));
    let guides = KeyGuide::ALL
        .iter()
        .filter(|guide| {
            in_keys(guide.keys())
                || (!folded.is_empty() && fold(&romanize(guide.reading())).contains(&folded))
        })
        .map(|&guide| PaletteItem::Key(guide));
    commands.chain(guides).collect()
}

/// 配色の候補。何も打たなければ表の順で全部。打てば名前に含むもの（頭から合うものが先）。
#[must_use]
pub fn themes(query: &str) -> Vec<PaletteItem> {
    let wanted = compact(query);
    let mut ranked: Vec<(bool, usize)> = SEEDS
        .iter()
        .enumerate()
        .filter_map(|(position, seed)| {
            let name = compact(seed.name());
            name.contains(&wanted)
                .then(|| (!name.starts_with(&wanted), position))
        })
        .collect();
    ranked.sort_unstable();
    ranked
        .into_iter()
        .map(|(_, position)| PaletteItem::Theme(position))
        .collect()
}

/// 表示言語の候補。何も打たなければ決まった順で全部。打てば、言語の語（`ja`・`zh-hant`）・自分の名前・`system` に含むもの。
#[must_use]
pub fn languages(query: &str) -> Vec<PaletteItem> {
    let wanted = query.trim().to_lowercase();
    LanguageChoice::ALL
        .iter()
        .enumerate()
        .filter(|(_, choice)| {
            let name = match choice {
                LanguageChoice::System => "",
                LanguageChoice::Fixed(language) => language.native_name(),
            };
            choice.keyword().contains(&wanted) || name.to_lowercase().contains(&wanted)
        })
        .map(|(position, _)| PaletteItem::Language(position))
        .collect()
}

/// 読み方の面 `aspect` の候補。何も打たなければ決まった順で全部。打てば英字の検索語か名前に含むもの。
/// 区切りの面で英数字でない半角の字を 1 つだけ打てば、その字で区切る候補 1 つ（Issue #67）。
#[must_use]
pub fn readings(aspect: ReadingAspect, query: &str) -> Vec<PaletteItem> {
    if aspect == ReadingAspect::Delimiter
        && let Some(byte) = typed_delimiter(query)
    {
        return vec![PaletteItem::Reading(ReadingChoice::Delimiter(byte))];
    }
    if aspect == ReadingAspect::Header
        && let Some(choices) = header_range(query)
    {
        return choices.into_iter().map(PaletteItem::Reading).collect();
    }
    let wanted = compact(query);
    aspect
        .options()
        .into_iter()
        .filter(|choice| {
            wanted.is_empty()
                || compact(choice.keyword()).contains(&wanted)
                || compact(&choice.name(Language::Japanese)).contains(&wanted)
        })
        .map(PaletteItem::Reading)
        .collect()
}

/// 見出しの行の段で打った行の番号（GitHub Issue #315・専門家ペルソナの 3 巡目）。`2` は 2 行目から始まる見出し（1〜3 行）、
/// `2-3`（`〜` も）は 2〜3 行目の見出しだけ。数でなければ `None`（今までどおり名前で絞る）。範囲が見出しにできない
/// （0 行目・逆・4 行以上）なら空。
fn header_range(query: &str) -> Option<Vec<ReadingChoice>> {
    let text = query.trim();
    let (from, to) = match text.split_once(['-', '〜', '~']) {
        Some((from, to)) => (from.trim(), Some(to.trim())),
        None => (text, None),
    };
    let number = |part: &str| -> Option<u64> {
        (!part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| part.parse::<u64>().ok())
            .flatten()
    };
    let first = number(from)?.checked_sub(1);
    let Some(first) = first else {
        return Some(Vec::new());
    };
    let Some(to) = to else {
        return Some(
            (1..=HeaderRows::MAX)
                .filter_map(|count| HeaderRows::new(first, count))
                .map(|rows| ReadingChoice::Header(Some(rows)))
                .collect(),
        );
    };
    let last = number(to)?;
    Some(
        last.checked_sub(first)
            .and_then(|count| HeaderRows::new(first, count))
            .map(|rows| ReadingChoice::Header(Some(rows)))
            .into_iter()
            .collect(),
    )
}

/// 判別の候補 `list`（点数の順）。何も打たなければ全部をその順で。打てば区切りの英字の検索語か名前に含むもの（Issue #3）。
#[must_use]
pub fn candidates(list: &[DialectCandidate], query: &str) -> Vec<PaletteItem> {
    let wanted = compact(query);
    list.iter()
        .copied()
        .filter(|candidate| {
            let choice = ReadingChoice::dialect(candidate.dialect());
            wanted.is_empty()
                || compact(choice.keyword()).contains(&wanted)
                || compact(&choice.name(Language::Japanese)).contains(&wanted)
        })
        .map(PaletteItem::Candidate)
        .collect()
}

/// 区切りとして打った字。英数字でない半角の字（空白を含む）がちょうど 1 つなら、そのバイト。
fn typed_delimiter(query: &str) -> Option<u8> {
    let mut characters = query.chars();
    let only = characters.next()?;
    if characters.next().is_some() || only.is_ascii_alphanumeric() {
        return None;
    }
    u8::try_from(u32::from(only))
        .ok()
        .filter(|byte| (0x20..=0x7E).contains(byte))
}

/// 名前を比べる形（小文字の英数字だけ）。
fn compact(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| character.to_ascii_lowercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use nene_ledger_core::theme_catalog::{COUNT, position_of};

    fn ids(items: &[PaletteItem]) -> Vec<CommandId> {
        items
            .iter()
            .filter_map(|item| match item {
                PaletteItem::Command(command) => Some(*command),
                PaletteItem::Theme(_)
                | PaletteItem::Language(_)
                | PaletteItem::Reading(_)
                | PaletteItem::Key(_)
                | PaletteItem::InspectEncoding
                | PaletteItem::EncodingIssue(_)
                | PaletteItem::EncodingPage(_)
                | PaletteItem::Problem(_, _)
                | PaletteItem::About(_)
                | PaletteItem::RoundtripDecision(_)
                | PaletteItem::Export(_)
                | PaletteItem::Preview(_)
                | PaletteItem::Heading(_)
                | PaletteItem::Candidate(_) => None,
            })
            .collect()
    }

    #[test]
    fn the_key_list_has_keyed_commands_then_the_other_keys_and_filters() {
        let all = key_list("");
        let keyed = CommandId::ALL
            .iter()
            .filter(|command| command.keys().is_some())
            .count();
        assert_eq!(all.len(), keyed + KeyGuide::ALL.len());
        assert!(
            all.iter()
                .take(keyed)
                .all(|item| matches!(item, PaletteItem::Command(_)))
        );
        assert_eq!(
            all.get(keyed..),
            Some(KeyGuide::ALL.map(PaletteItem::Key).as_slice())
        );
        // キーの表記で（大文字と小文字は問わない）。
        let shift = key_list("Shift+");
        assert!(shift.contains(&PaletteItem::Command(CommandId::ToggleDetail)));
        assert!(shift.contains(&PaletteItem::Key(KeyGuide::ExtendClick)));
        assert!(!shift.contains(&PaletteItem::Command(CommandId::Copy)));
        // 名前の読み（ローマ字）と、操作の検索語で。
        assert_eq!(ids(&key_list("kopi")), vec![CommandId::Copy]);
        assert_eq!(
            key_list("haisyoku"),
            vec![
                PaletteItem::Key(KeyGuide::NextTheme),
                PaletteItem::Key(KeyGuide::PreviousTheme)
            ]
        );
        assert!(key_list("xyz").is_empty());
    }

    #[test]
    fn nothing_typed_lists_every_command_in_the_fixed_order() {
        assert_eq!(ids(&commands("")), CommandId::ALL.to_vec());
        assert_eq!(ids(&commands("  ")), CommandId::ALL.to_vec());
    }

    #[test]
    fn english_and_romaji_find_the_same_commands() {
        assert_eq!(ids(&commands("theme")), vec![CommandId::ChooseTheme]);
        assert_eq!(ids(&commands("haishoku")), vec![CommandId::ChooseTheme]);
        assert_eq!(ids(&commands("haisyoku")), vec![CommandId::ChooseTheme]);
        assert_eq!(ids(&commands("Copy")), vec![CommandId::Copy]);
        assert_eq!(ids(&commands("kopi")), vec![CommandId::Copy]);
        // 「しょうさい」は shousai でも syosai でも。
        assert_eq!(ids(&commands("shousai")), vec![CommandId::ToggleDetail]);
        assert_eq!(ids(&commands("syosai")), vec![CommandId::ToggleDetail]);
        assert!(commands("xyz").is_empty());
    }

    #[test]
    fn closer_matches_come_first() {
        // 「もじ」で始まる読みが先、途中に含む元の行の編集が後。英語の font は 3 つ。
        assert_eq!(
            ids(&commands("moji")),
            vec![
                CommandId::ZoomIn,
                CommandId::ZoomOut,
                CommandId::ZoomReset,
                CommandId::ChooseEncoding,
                CommandId::EncodingIssues,
                CommandId::EditRecord
            ]
        );
        assert_eq!(ids(&commands("zoom")).len(), 3);
        // 「ookiku」は読みの途中（もじを・おおきく）に含む。
        assert_eq!(ids(&commands("okiku")), vec![CommandId::ZoomIn]);
    }

    #[test]
    fn themes_filter_by_name_with_prefix_matches_first() {
        assert_eq!(themes("").len(), COUNT);
        let solarized = themes("solar");
        assert_eq!(
            solarized,
            vec![
                PaletteItem::Theme(position_of("solarized-dark").unwrap()),
                PaletteItem::Theme(position_of("solarized-light").unwrap()),
            ]
        );
        // 頭から合う github-light が、途中に含む名前より先。
        let light = themes("github_light");
        assert_eq!(
            light.first(),
            Some(&PaletteItem::Theme(position_of("github-light").unwrap()))
        );
        assert!(themes("zzzz").is_empty());
    }

    #[test]
    fn candidates_keep_the_score_order_and_filter_by_the_delimiter_word() {
        use nene_ledger_core::delimiter::Delimiter;
        use nene_ledger_core::dialect::Dialect;
        use nene_ledger_core::quoting::Quoting;
        let comma = DialectCandidate::new(Dialect::rfc4180(), 900, 5);
        let tab = DialectCandidate::new(
            Dialect::new(Delimiter::TAB, Quoting::Plain, b'"').unwrap(),
            400,
            2,
        );
        let list = [comma, tab];
        assert_eq!(
            candidates(&list, ""),
            vec![PaletteItem::Candidate(comma), PaletteItem::Candidate(tab)]
        );
        assert_eq!(candidates(&list, "tab"), vec![PaletteItem::Candidate(tab)]);
        assert_eq!(
            candidates(&list, "RFC"),
            vec![PaletteItem::Candidate(comma)]
        );
        assert!(candidates(&list, "xyz").is_empty());
    }

    /// 何も打っていない一覧は「最近使った操作」→「よく使う」（最近と重ねない）→ 分類ごとの全部（どの操作も 1 度ずつ）。
    /// 打てば見出しの無い、合う度合いの順のまま（GitHub Issue #309・#420）。
    #[test]
    fn an_empty_list_is_a_catalogue_with_headings() {
        let recent = [CommandId::Replace, CommandId::ChooseTheme];
        let listed = commands_with_recent("", &recent);
        assert_eq!(listed[0], PaletteItem::Heading(PaletteHeading::Recent));
        assert_eq!(&ids(&listed[1..3]), &recent);
        assert_eq!(listed[3], PaletteItem::Heading(PaletteHeading::Frequent));
        assert_eq!(
            ids(&listed[4..8]),
            [
                CommandId::OpenFile,
                CommandId::Save,
                CommandId::Find,
                CommandId::Undo
            ]
        );
        let sections = &listed[8..];
        let headings: Vec<PaletteItem> = sections
            .iter()
            .copied()
            .filter(|item| matches!(item, PaletteItem::Heading(_)))
            .collect();
        assert_eq!(
            headings,
            PaletteHeading::SECTIONS.map(PaletteItem::Heading).to_vec()
        );
        let mut every = ids(sections);
        assert_eq!(every.len(), CommandId::ALL.len());
        every.sort_by_key(|command| CommandId::ALL.iter().position(|other| other == command));
        assert_eq!(every, CommandId::ALL.to_vec());
        // 最近の履歴が無くても、最初の行は「よく使う」。
        assert_eq!(
            commands_with_recent("", &[])[0],
            PaletteItem::Heading(PaletteHeading::Frequent)
        );
    }

    /// Excel の言葉でまだ無い機能を打てば、その名前が分かり、ほかの操作に取り違えて当たらない（GitHub Issue #426）。
    #[test]
    fn planned_features_are_named_and_not_matched_elsewhere() {
        for (query, name) in [
            ("並べ替え", "並べ替え"),
            ("sort", "並べ替え"),
            ("narabekae", "並べ替え"),
            ("フィルター", "絞り込み（フィルター）"),
            ("重複", "重複の削除"),
            ("印刷", "印刷"),
            ("Print", "印刷"),
        ] {
            assert_eq!(planned_feature(query), Some(name), "{query}");
            assert!(
                commands(query).is_empty(),
                "{query}: {:?}",
                ids(&commands(query))
            );
        }
        assert_eq!(planned_feature(""), None);
        assert_eq!(planned_feature("hozon"), None);
    }

    /// 打てば見出しの無い、合う度合いの順のまま（GitHub Issue #420）。
    #[test]
    fn typed_lists_have_no_headings() {
        let recent = [CommandId::Replace, CommandId::ChooseTheme];
        assert_eq!(
            commands_with_recent("kensaku", &recent),
            commands("kensaku")
        );
        assert!(
            !commands("kensaku")
                .iter()
                .any(|item| matches!(item, PaletteItem::Heading(_)))
        );
    }

    /// 見出しの行の段は、行の番号を打てばそこから始まる見出しに、`2-3` と打てばその範囲だけに絞る（GitHub Issue #315）。
    #[test]
    fn header_rows_are_picked_by_their_line_numbers() {
        let names = |query: &str| -> Vec<String> {
            readings(ReadingAspect::Header, query)
                .into_iter()
                .filter_map(|item| match item {
                    PaletteItem::Reading(choice) => Some(choice.name(Language::Japanese)),
                    PaletteItem::Command(_)
                    | PaletteItem::Theme(_)
                    | PaletteItem::Language(_)
                    | PaletteItem::Key(_)
                    | PaletteItem::InspectEncoding
                    | PaletteItem::EncodingIssue(_)
                    | PaletteItem::EncodingPage(_)
                    | PaletteItem::Problem(_, _)
                    | PaletteItem::About(_)
                    | PaletteItem::RoundtripDecision(_)
                    | PaletteItem::Export(_)
                    | PaletteItem::Preview(_)
                    | PaletteItem::Heading(_)
                    | PaletteItem::Candidate(_) => None,
                })
                .collect()
        };
        assert_eq!(
            names("2"),
            vec!["2 行目が見出し", "2〜3 行目が見出し", "2〜4 行目が見出し"]
        );
        assert_eq!(names("2-3"), vec!["2〜3 行目が見出し"]);
        assert_eq!(names(" 2〜3 "), vec!["2〜3 行目が見出し"]);
        assert!(names("3-2").is_empty() && names("1-5").is_empty() && names("0").is_empty());
        // 数でなければ今までどおり名前で絞る。
        assert_eq!(names("header").len(), ReadingAspect::Header.options().len());
    }

    /// IME で打った漢字とかなでも操作が引ける。名前・読み・言い換え（名前に無い語）で当て、カタカナはひらがなに寄せる
    /// （GitHub Issue #303・専門家ペルソナの指摘 #285）。
    #[test]
    fn japanese_queries_find_commands_by_name_reading_and_alias() {
        let first = |query: &str| ids(&commands(query)).first().copied();
        for (query, wanted) in [
            ("置換", CommandId::Replace),
            ("検索", CommandId::Find),
            ("さがす", CommandId::Find),
            ("サガス", CommandId::Find),
            ("保存", CommandId::Save),
            ("文字コード", CommandId::ChooseEncoding),
            ("テーマ", CommandId::ChooseTheme),
            // 英字の問いは今までどおり（ローマ字と英語の検索語）。
            ("kensaku", CommandId::Find),
        ] {
            assert_eq!(first(query), Some(wanted), "{query}");
        }
        assert!(ids(&commands("検索")).contains(&CommandId::Replace));
        assert!(commands("ほげ").is_empty());
    }

    /// 言い換えは名前と重ならず、ひらがなに寄せても空でない。
    #[test]
    fn aliases_are_not_already_in_the_name() {
        for command in CommandId::ALL {
            for alias in command.japanese_aliases() {
                assert!(!hiragana(alias).is_empty());
                assert!(
                    !command.name(DetailPane::Closed).contains(alias),
                    "{command:?} {alias}"
                );
            }
        }
    }
}
