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
///
/// 問いの全体で合うものを先に今までの順で出し、その後に、空白（全角も）で区切った語がどれも合う操作と、英語の名前で
/// だけ合う操作を足す（「行 消す」「split side」・GitHub Issue #1442）。`:` で始まる問いと、表の問い合わせに変わる語は
/// 足さない。
#[must_use]
pub fn commands(language: Language, query: &str) -> Vec<PaletteItem> {
    let whole = whole_query(language, query);
    let syntax = query.trim_start().starts_with(':') || query_prefix(query).is_some();
    let extra = if query.trim().is_empty() || syntax {
        Vec::new()
    } else {
        by_words(language, query, &whole)
    };
    whole
        .into_iter()
        .chain(extra)
        .map(PaletteItem::Command)
        .collect()
}

/// 問いの全体に合う操作（合う度合いの順・同じなら決まった順）。
fn whole_query(language: Language, query: &str) -> Vec<CommandId> {
    let raw = query.trim().to_ascii_lowercase();
    let folded = fold(query);
    sorted(
        CommandId::ALL
            .iter()
            .enumerate()
            .filter_map(|(order, &command)| {
                command_rank(language, command, &raw, &folded).map(|rank| (rank, order, command))
            }),
    )
}

/// 問いの全体では合わなかった操作のうち、区切った語がどれも合うもの。順位は一番悪い語の順位で、同じなら決まった順。
fn by_words(language: Language, query: &str, found: &[CommandId]) -> Vec<CommandId> {
    let words: Vec<&str> = query.split_whitespace().collect();
    sorted(
        CommandId::ALL
            .iter()
            .enumerate()
            .filter(|(_, command)| !found.contains(command))
            .filter_map(|(order, &command)| {
                let ranks = words.iter().map(|word| word_rank(language, command, word));
                let worst = ranks.collect::<Option<Vec<u8>>>()?.into_iter().max()?;
                Some((worst, order, command))
            }),
    )
}

/// 語 `word` が操作 `command` に合う度合い。表示の言語で合わなければ英語の名前で照らし、表示の言語で合うどれよりも下に置く。
fn word_rank(language: Language, command: CommandId, word: &str) -> Option<u8> {
    let raw = word.to_ascii_lowercase();
    command_rank(language, command, &raw, &fold(word)).or_else(|| {
        shown_rank(Language::English, command, &raw).map(|rank| rank.saturating_add(ENGLISH_ONLY))
    })
}

/// 英語の名前でだけ合う操作の順位に足す数（表示の言語で合う度合いは 0〜2）。
const ENGLISH_ONLY: u8 = 3;

/// 合う度合いと決まった順で並べ、操作だけを残す。
fn sorted(ranked: impl Iterator<Item = (u8, usize, CommandId)>) -> Vec<CommandId> {
    let mut list: Vec<(u8, usize, CommandId)> = ranked.collect();
    list.sort_by_key(|&(rank, order, _)| (rank, order));
    list.into_iter().map(|(_, _, command)| command).collect()
}

/// 最初の画面に出す最近使った操作の数（覚えるのは `RECENT` 個・GitHub Issue #1448）。
pub const RECENT_SHOWN: usize = 3;

/// 操作の候補。何も打っていなければ最初の画面：見出しを付けて「最近使った操作」（新しい順に 3 つまで）→「よく使う」
/// （固定・最近と同じ操作は除く）→「分類から選ぶ」と分類の行（決まった順）。ほぼ 1 画面に収まり、分類を選ぶと、その分類の
/// 操作だけの段へ進む（GitHub Issue #309・#420・#1448）。打てば [`commands`] のまま（合う度合いの順・見出し無し）。
#[must_use]
pub fn commands_with_recent(
    language: Language,
    query: &str,
    recent: &[CommandId],
) -> Vec<PaletteItem> {
    if !query.trim().is_empty() {
        return commands(language, query);
    }
    let shown: Vec<CommandId> = recent.iter().copied().take(RECENT_SHOWN).collect();
    let mut items = Vec::new();
    if !shown.is_empty() {
        items.push(PaletteItem::Heading(PaletteHeading::Recent));
        items.extend(shown.iter().map(|&command| PaletteItem::Command(command)));
    }
    let frequent: Vec<PaletteItem> = CommandId::FREQUENT
        .iter()
        .filter(|command| !shown.contains(command))
        .map(|&command| PaletteItem::Command(command))
        .collect();
    if !frequent.is_empty() {
        items.push(PaletteItem::Heading(PaletteHeading::Frequent));
        items.extend(frequent);
    }
    items.push(PaletteItem::Heading(PaletteHeading::Categories));
    items.extend(PaletteHeading::SECTIONS.map(PaletteItem::Section));
    items
}

/// 分類 `section` の段の候補：最初に「戻る」の行、分類の名前の見出し、その分類の操作（決まった順・GitHub Issue #1448）。
#[must_use]
pub fn section_items(section: PaletteHeading) -> Vec<PaletteItem> {
    let mut items = vec![PaletteItem::Back, PaletteItem::Heading(section)];
    items.extend(
        CommandId::ALL
            .iter()
            .filter(|command| command.section() == section)
            .map(|&command| PaletteItem::Command(command)),
    );
    items
}

/// 分類の段で最初に選ぶ候補の番目（「戻る」と見出しの次の、最初の操作）。
pub const SECTION_FIRST: usize = 2;

/// 分類 `section` の操作の数（分類の行の右と、分類の段の欄の右に出す）。
#[must_use]
pub fn section_size(section: PaletteHeading) -> usize {
    CommandId::ALL
        .iter()
        .filter(|command| command.section() == section)
        .count()
}

/// 表の問い合わせを見つけるための検索語。
pub(crate) fn query_prefix(query: &str) -> Option<&'static str> {
    match query.trim().to_lowercase().as_str() {
        "並べ替え" | "並び替え" | "ならべかえ" | "ならびかえ" | "ソート" | "sort" | "narabekae" => {
            Some(":sort ")
        }
        "絞り込" | "絞り込み" | "しぼりこみ" | "フィルタ" | "フィルター" | "filter"
        | "shiborikomi" => Some(":filter "),
        "重複" | "重複の削除" | "重複削除" | "じゅうふく" | "ちょうふく" | "chouhuku"
        | "choufuku" | "juufuku" | "duplicates" | "dedup" | "remove duplicates" | "删除重复项"
        | "移除重複項" | "중복 제거" | "quitar duplicados" => Some(":duplicates "),
        _ => None,
    }
}

/// 印刷を探したときだけ予定を案内する。機能名も表示言語に合わせる。
#[must_use]
pub fn planned_feature(language: Language, query: &str) -> Option<&'static str> {
    use nene_ledger_core::palette_hint_word::PaletteHintWord;
    use nene_ledger_core::palette_word::PaletteWord;
    use nene_ledger_core::word::Word;
    use nene_ledger_core::wording;
    let print = wording::text(
        language,
        Word::Palette(PaletteWord::Hint(PaletteHintWord::Print)),
    );
    matches!(
        query.trim().to_lowercase().as_str(),
        "印刷" | "いんさつ" | "print" | "insatsu" | "pdf"
    )
    .then_some(print)
    .or_else(|| query.trim().eq_ignore_ascii_case(print).then_some(print))
}

/// 操作 `command` が検索 `raw`（小文字）・`folded`（寄せた形）に合う度合い（小さいほど上）。合わなければ `None`。
///
/// 日本語の画面は、読みのローマ字・英語の検索語・日本語の名前と言い換えで照らす。ほかの言語の画面は、**出ている名前**と
/// 英語の検索語で照らす（日本語の読みのローマ字では当てない。「sa」で「さがす」が「Save」より上に来ないように・
/// GitHub Issue #787）。
fn command_rank(language: Language, command: CommandId, raw: &str, folded: &str) -> Option<u8> {
    if raw.is_empty() {
        return Some(0);
    }
    if language != Language::Japanese {
        return shown_rank(language, command, raw);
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
        // 英数字の混じった漢字とかなの問い（「検査の結果を2つ」）も、名前と言い換えで照らす（読みのかなに数字は無い）。
        (!raw.is_ascii())
            .then(|| japanese_rank(command, raw))
            .flatten()
    }
}

/// 日本語でない画面で、問い `raw` に操作 `command` が合う度合い（小さいほど上）。出ている名前の頭なら 0、名前の中の語の頭か
/// 英語の検索語の頭なら 1、どこかに含めば 2。大文字と小文字・スペイン語の揚音符は寄せて比べる。
fn shown_rank(language: Language, command: CommandId, raw: &str) -> Option<u8> {
    let query = plain(raw);
    if query.is_empty() {
        return None;
    }
    let names = [
        plain(command.name_in(DetailPane::Open, language)),
        plain(command.name_in(DetailPane::Closed, language)),
    ];
    let keywords = command.keywords();
    // 判別が不確かなときに案内する語そのものは、読み直しの名前の頭として扱う。
    let encoding_hint = command == CommandId::ChooseEncoding
        && query == plain(ReadingAspect::Encoding.noun(language));
    if encoding_hint || names.iter().any(|name| name.starts_with(&query)) {
        Some(0)
    } else if names.iter().any(|name| word_starts(name, &query))
        || keywords.iter().any(|keyword| keyword.starts_with(&*query))
    {
        Some(1)
    } else if names.iter().any(|name| name.contains(&query))
        || keywords.iter().any(|keyword| keyword.contains(&*query))
    {
        Some(2)
    } else {
        None
    }
}

/// `name` の中のどれかの語（空白で区切る）が `query` で始まるか。
fn word_starts(name: &str, query: &str) -> bool {
    name.split_whitespace().any(|word| word.starts_with(query))
}

/// 出ている名前と比べるために寄せた形。前後の空白を除き、小文字にし、スペイン語の揚音符を外す（「menu」で「Menú」に当たる）。
fn plain(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .map(|character| match character {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            other => other,
        })
        .collect()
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
pub fn key_list(language: Language, query: &str) -> Vec<PaletteItem> {
    let raw = query.trim().to_ascii_lowercase();
    let folded = fold(query);
    let in_keys = |keys: &str| keys.to_ascii_lowercase().contains(&raw);
    let commands = CommandId::ALL
        .iter()
        .filter(|command| {
            command.keys().is_some_and(|keys| {
                in_keys(keys) || command_rank(language, **command, &raw, &folded).is_some()
            })
        })
        .map(|&command| PaletteItem::Command(command));
    let guides = KeyGuide::ALL
        .iter()
        .filter(|guide| in_keys(guide.keys()) || guide_matches(language, **guide, &raw, &folded))
        .map(|&guide| PaletteItem::Key(guide));
    commands.chain(guides).collect()
}

/// パレットに無いキーの操作 `guide` が問いに合うか。日本語の画面は名前の読み（ローマ字）、ほかの言語の画面は出ている名前。
fn guide_matches(language: Language, guide: KeyGuide, raw: &str, folded: &str) -> bool {
    if language == Language::Japanese {
        return !folded.is_empty() && fold(&romanize(guide.reading())).contains(folded);
    }
    let query = plain(raw);
    !query.is_empty() && plain(guide.name(language)).contains(&query)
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
pub fn readings(language: Language, aspect: ReadingAspect, query: &str) -> Vec<PaletteItem> {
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
                || named(&choice.name(language), query)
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
pub fn candidates(language: Language, list: &[DialectCandidate], query: &str) -> Vec<PaletteItem> {
    let wanted = compact(query);
    list.iter()
        .copied()
        .filter(|candidate| {
            let choice = ReadingChoice::dialect(candidate.dialect());
            wanted.is_empty()
                || compact(choice.keyword()).contains(&wanted)
                || compact(&choice.name(Language::Japanese)).contains(&wanted)
                || named(&choice.name(language), query)
        })
        .map(PaletteItem::Candidate)
        .collect()
}

/// 選択肢の出ている名前 `name` が、打った `query` を含むか（大文字と小文字・揚音符を寄せる）。
fn named(name: &str, query: &str) -> bool {
    let query = plain(query);
    !query.is_empty() && plain(name).contains(&query)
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
                | PaletteItem::Section(_)
                | PaletteItem::Back
                | PaletteItem::Candidate(_) => None,
            })
            .collect()
    }

    #[test]
    fn the_key_list_has_keyed_commands_then_the_other_keys_and_filters() {
        let all = key_list(Language::Japanese, "");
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
        let shift = key_list(Language::Japanese, "Shift+");
        assert!(shift.contains(&PaletteItem::Command(CommandId::ToggleDetail)));
        assert!(shift.contains(&PaletteItem::Key(KeyGuide::ExtendClick)));
        assert!(!shift.contains(&PaletteItem::Command(CommandId::Copy)));
        // 名前の読み（ローマ字）と、操作の検索語で。
        assert_eq!(
            ids(&key_list(Language::Japanese, "kopi")),
            vec![CommandId::Copy]
        );
        assert_eq!(
            key_list(Language::Japanese, "haisyoku"),
            vec![
                PaletteItem::Key(KeyGuide::NextTheme),
                PaletteItem::Key(KeyGuide::PreviousTheme)
            ]
        );
        assert!(key_list(Language::Japanese, "xyz").is_empty());
    }

    #[test]
    fn nothing_typed_lists_every_command_in_the_fixed_order() {
        assert_eq!(
            ids(&commands(Language::Japanese, "")),
            CommandId::ALL.to_vec()
        );
        assert_eq!(
            ids(&commands(Language::Japanese, "  ")),
            CommandId::ALL.to_vec()
        );
    }

    #[test]
    fn english_and_romaji_find_the_same_commands() {
        assert_eq!(
            ids(&commands(Language::Japanese, "theme")),
            vec![CommandId::ChooseTheme]
        );
        assert_eq!(
            ids(&commands(Language::Japanese, "haishoku")),
            vec![CommandId::ChooseTheme]
        );
        assert_eq!(
            ids(&commands(Language::Japanese, "haisyoku")),
            vec![CommandId::ChooseTheme]
        );
        assert_eq!(
            ids(&commands(Language::Japanese, "Copy")),
            vec![CommandId::Copy]
        );
        assert_eq!(
            ids(&commands(Language::Japanese, "kopi")),
            vec![CommandId::Copy]
        );
        // 「しょうさい」は shousai でも syosai でも。
        assert_eq!(
            ids(&commands(Language::Japanese, "shousai")),
            vec![CommandId::ToggleDetail]
        );
        assert_eq!(
            ids(&commands(Language::Japanese, "syosai")),
            vec![CommandId::ToggleDetail]
        );
        assert!(commands(Language::Japanese, "xyz").is_empty());
    }

    #[test]
    fn closer_matches_come_first() {
        // 「もじ」で始まる読みが先、途中に含む元の行の編集が後。英語の font は 3 つ。
        assert_eq!(
            ids(&commands(Language::Japanese, "moji")),
            vec![
                CommandId::ZoomIn,
                CommandId::ZoomOut,
                CommandId::ZoomReset,
                CommandId::ChooseEncoding,
                CommandId::EncodingIssues,
                CommandId::EditRecord
            ]
        );
        assert_eq!(ids(&commands(Language::Japanese, "zoom")).len(), 3);
        // 「ookiku」は読みの途中（もじを・おおきく／このぺいんを・おおきく）に含む。
        assert_eq!(
            ids(&commands(Language::Japanese, "okiku")),
            vec![
                CommandId::ZoomIn,
                CommandId::Pane(nene_ledger_core::pane_command::PaneCommand::Enlarge)
            ]
        );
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
            candidates(Language::Japanese, &list, ""),
            vec![PaletteItem::Candidate(comma), PaletteItem::Candidate(tab)]
        );
        assert_eq!(
            candidates(Language::Japanese, &list, "tab"),
            vec![PaletteItem::Candidate(tab)]
        );
        assert_eq!(
            candidates(Language::Japanese, &list, "RFC"),
            vec![PaletteItem::Candidate(comma)]
        );
        assert!(candidates(Language::Japanese, &list, "xyz").is_empty());
    }

    /// 何も打っていない最初の画面は「よく使う」の 7 つ →「分類から選ぶ」と分類の 8 行（GitHub Issue #1448・
    /// #420 の分類ごとの全部の一覧から変えた）。
    #[test]
    fn the_first_screen_is_frequent_commands_and_sections() {
        use PaletteItem::{Command, Heading, Section};
        let mut wanted = vec![Heading(PaletteHeading::Frequent)];
        wanted.extend(
            [
                CommandId::OpenFile,
                CommandId::Save,
                CommandId::SaveAs,
                CommandId::Find,
                CommandId::Replace,
                CommandId::Undo,
                CommandId::ChooseEncoding,
            ]
            .map(Command),
        );
        wanted.push(Heading(PaletteHeading::Categories));
        wanted.extend(PaletteHeading::SECTIONS.map(Section));
        assert_eq!(commands_with_recent(Language::Japanese, "", &[]), wanted);
        assert_eq!(wanted.len(), 17);
        // Vim のガイドは「よく使う」を出て、「ヘルプ」の分類にある。
        assert_eq!(CommandId::VimHelp.section(), PaletteHeading::Help);
    }

    /// 最近使った操作は 3 つまで、いちばん上に。「よく使う」からは最近と同じ操作を除く。
    #[test]
    fn the_first_screen_shows_three_recent_commands_on_top() {
        use PaletteItem::{Command, Heading, Section};
        let recent = [
            CommandId::Replace,
            CommandId::ChooseTheme,
            CommandId::Save,
            CommandId::Copy,
        ];
        let mut wanted = vec![
            Heading(PaletteHeading::Recent),
            Command(CommandId::Replace),
            Command(CommandId::ChooseTheme),
            Command(CommandId::Save),
            Heading(PaletteHeading::Frequent),
        ];
        wanted.extend(
            [
                CommandId::OpenFile,
                CommandId::SaveAs,
                CommandId::Find,
                CommandId::Undo,
                CommandId::ChooseEncoding,
            ]
            .map(Command),
        );
        wanted.push(Heading(PaletteHeading::Categories));
        wanted.extend(PaletteHeading::SECTIONS.map(Section));
        assert_eq!(
            commands_with_recent(Language::Japanese, "", &recent),
            wanted
        );
    }

    /// 分類の段は「戻る」・分類の名前・その分類の操作（決まった順）。どの操作も、ちょうど 1 つの分類から行ける。
    #[test]
    fn every_command_is_in_exactly_one_section() {
        let mut every = Vec::new();
        for section in PaletteHeading::SECTIONS {
            let items = section_items(section);
            assert_eq!(items[0], PaletteItem::Back);
            assert_eq!(items[1], PaletteItem::Heading(section));
            assert!(matches!(items[SECTION_FIRST], PaletteItem::Command(_)));
            let listed = ids(&items);
            assert_eq!(listed.len(), section_size(section), "{section:?}");
            assert!(!listed.is_empty(), "{section:?}");
            every.extend(listed);
        }
        assert_eq!(every.len(), CommandId::ALL.len());
        every.sort_by_key(|command| CommandId::ALL.iter().position(|other| other == command));
        assert_eq!(every, CommandId::ALL.to_vec());
    }

    /// Excel の言葉でまだ無い機能を打てば、その名前が分かり、ほかの操作に取り違えて当たらない（GitHub Issue #426）。
    #[test]
    fn planned_features_are_named_and_not_matched_elsewhere() {
        for (query, name) in [("印刷", "印刷"), ("Print", "印刷")] {
            assert_eq!(
                planned_feature(Language::Japanese, query),
                Some(name),
                "{query}"
            );
            assert!(
                commands(Language::Japanese, query).is_empty(),
                "{query}: {:?}",
                ids(&commands(Language::Japanese, query))
            );
        }
        assert_eq!(planned_feature(Language::Japanese, ""), None);
        for language in Language::ALL {
            let name = planned_feature(language, "print").unwrap();
            assert_eq!(planned_feature(language, name), Some(name));
            for word in ["hozon", "重複", "duplicates", "fingerprint"] {
                assert_eq!(planned_feature(language, word), None);
            }
        }
    }

    /// 打てば見出しの無い、合う度合いの順のまま（GitHub Issue #420）。
    #[test]
    fn typed_lists_have_no_headings() {
        let recent = [CommandId::Replace, CommandId::ChooseTheme];
        assert_eq!(
            commands_with_recent(Language::Japanese, "kensaku", &recent),
            commands(Language::Japanese, "kensaku")
        );
        assert!(
            !commands(Language::Japanese, "kensaku")
                .iter()
                .any(|item| matches!(item, PaletteItem::Heading(_)))
        );
    }

    /// 見出しの行の段は、行の番号を打てばそこから始まる見出しに、`2-3` と打てばその範囲だけに絞る（GitHub Issue #315）。
    #[test]
    fn header_rows_are_picked_by_their_line_numbers() {
        let names = |query: &str| -> Vec<String> {
            readings(Language::Japanese, ReadingAspect::Header, query)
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
                    | PaletteItem::Section(_)
                    | PaletteItem::Back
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
        let first = |query: &str| ids(&commands(Language::Japanese, query)).first().copied();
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
        assert!(ids(&commands(Language::Japanese, "検索")).contains(&CommandId::Replace));
        assert!(commands(Language::Japanese, "ほげ").is_empty());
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

    /// 日本語でない画面で、出ている名前をそのまま打てば、その操作が必ず当たる（GitHub Issue #787）。
    #[test]
    fn every_shown_name_finds_its_command() {
        let shown = Language::ALL
            .into_iter()
            .filter(|&language| language != Language::Japanese)
            .flat_map(|language| CommandId::ALL.map(|command| (language, command)));
        for (language, command) in shown {
            let wanted = PaletteItem::Command(command);
            let open = command.name_in(DetailPane::Open, language);
            let closed = command.name_in(DetailPane::Closed, language);
            assert!(
                commands(language, open).contains(&wanted),
                "{language:?} {open}"
            );
            assert!(
                commands(language, closed).contains(&wanted),
                "{language:?} {closed}"
            );
        }
    }

    #[test]
    fn a_shown_name_ranks_above_a_japanese_reading() {
        // 英語の画面で「sa」は「Save changes」。日本語の読み「さがす」（探す）では当てない。
        let found = commands(Language::English, "sa");
        assert_eq!(
            found.first(),
            Some(&PaletteItem::Command(CommandId::Save)),
            "{found:?}"
        );
        assert!(commands(Language::English, "sagasu").is_empty());
        // 日本語の画面は今までどおり読みのローマ字で当たる。
        assert!(
            commands(Language::Japanese, "sagasu").contains(&PaletteItem::Command(CommandId::Find))
        );
    }

    #[test]
    fn shown_names_match_without_case_or_accents() {
        let spanish = commands(Language::Spanish, "GUARDAR");
        assert!(spanish.contains(&PaletteItem::Command(CommandId::Save)));
        // 名前の途中の語の頭でも当たる。英語の検索語は、どの言語の画面でも当たる。
        assert!(
            commands(Language::Spanish, "cambios").contains(&PaletteItem::Command(CommandId::Save))
        );
        assert!(
            commands(Language::Korean, "save").contains(&PaletteItem::Command(CommandId::Save))
        );
        assert_eq!(plain("  Menú "), "menu");
        assert!(commands(Language::Korean, "zzzz").is_empty());
    }

    #[test]
    fn the_key_list_matches_shown_names() {
        let found = key_list(Language::English, "one screen");
        assert_eq!(found, [PaletteItem::Key(KeyGuide::Page)]);
        assert_eq!(
            key_list(Language::English, "").len(),
            key_list(Language::Japanese, "").len()
        );
    }
    #[test]
    fn reading_hints_lead_to_reopening_before_inspection() {
        for (language, detect) in
            Language::ALL
                .into_iter()
                .zip(["判別", "detect", "检测", "偵測", "감지", "detectado"])
        {
            let encoding = ReadingAspect::Encoding.noun(language);
            let inspection = CommandId::EncodingIssues.name_in(DetailPane::Closed, language);
            for (query, expected) in [
                (encoding, CommandId::ChooseEncoding),
                (detect, CommandId::ChooseDialect),
                (inspection, CommandId::EncodingIssues),
            ] {
                let found = ids(&commands_with_recent(
                    language,
                    query,
                    &[CommandId::EncodingIssues],
                ));
                assert_eq!(found.first(), Some(&expected), "{language:?} {query}");
            }
        }
    }
    /// 空白（全角も）で区切った語がどれも合う操作を、全体で合う操作の後に出す。英語の名前は表示の言語が何でも当たり、
    /// 言い換えの「比較」「分割解除」「名前をつけて」でも引ける（GitHub Issue #1442）。
    #[test]
    fn natural_words_find_commands() {
        use nene_ledger_core::pane_command::PaneCommand;
        let first =
            |language: Language, query: &str| ids(&commands(language, query)).first().copied();
        for (language, query, wanted) in [
            (
                Language::Japanese,
                "split side",
                CommandId::Pane(PaneCommand::SideBySide),
            ),
            (
                Language::Japanese,
                "side",
                CommandId::Pane(PaneCommand::SideBySide),
            ),
            (
                Language::English,
                "split side",
                CommandId::Pane(PaneCommand::SideBySide),
            ),
            (
                Language::English,
                "side",
                CommandId::Pane(PaneCommand::SideBySide),
            ),
            (
                Language::Japanese,
                "分割解除",
                CommandId::Pane(PaneCommand::Close),
            ),
            (Language::Japanese, "名前をつけて", CommandId::SaveAs),
            (Language::Japanese, "名前を付けて", CommandId::SaveAs),
            (Language::Japanese, "行 消す", CommandId::RemoveRows),
            (Language::Japanese, "行\u{3000}消す", CommandId::RemoveRows),
            (Language::English, "rows delete", CommandId::RemoveRows),
        ] {
            assert_eq!(first(language, query), Some(wanted), "{language:?} {query}");
        }
        let compare = ids(&commands(Language::Japanese, "比較"));
        assert_eq!(
            compare,
            [
                CommandId::Pane(PaneCommand::SideBySide),
                CommandId::Pane(PaneCommand::OpenOther),
                CommandId::CompareRunRecord
            ]
        );
    }

    /// 英語の名前でだけ合う操作は、表示の言語で合う操作より下（決まった順では間に入る列の複製が最後に来る）。
    #[test]
    fn english_only_matches_rank_below_the_display_language() {
        assert_eq!(
            ids(&commands(Language::Japanese, "列 right")),
            [
                CommandId::MoveColumnsRight,
                CommandId::InsertColumnsRight,
                CommandId::DuplicateColumns
            ]
        );
    }

    /// `:` で始まる問いと表の問い合わせに変わる語は、語に区切って足さない。
    #[test]
    fn syntax_queries_are_not_split_into_words() {
        for (language, query) in [
            (Language::Japanese, ":sort 2"),
            (Language::English, "remove duplicates"),
            (Language::Korean, "중복 제거"),
            (Language::Spanish, "quitar duplicados"),
        ] {
            assert_eq!(
                commands(language, query),
                whole_query(language, query)
                    .into_iter()
                    .map(PaletteItem::Command)
                    .collect::<Vec<PaletteItem>>(),
                "{language:?} {query}"
            );
        }
    }

    /// どの言語でも、出ている名前をそのまま打てば、全体で合う操作が今までどおりの順で先に出て、その操作が見つかる。
    /// 日本語の表示言語の名前だけは、括弧の中の英字で読みのローマ字に回るので、今も見つからない（GitHub Issue #1442 の前から）。
    #[test]
    fn every_shown_name_keeps_its_place_in_every_language() {
        let shown = Language::ALL
            .into_iter()
            .flat_map(|language| CommandId::ALL.map(|command| (language, command)));
        let mut missing = Vec::new();
        for (language, command) in shown {
            let name = command.name_in(DetailPane::Closed, language);
            let found = ids(&commands(language, name));
            let whole = whole_query(language, name);
            assert_eq!(
                found.get(..whole.len()),
                Some(whole.as_slice()),
                "{language:?} {name}"
            );
            if !found.contains(&command) {
                missing.push((language, command));
            }
        }
        assert_eq!(missing, [(Language::Japanese, CommandId::ChooseLanguage)]);
    }
}
