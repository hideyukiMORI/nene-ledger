//! オフライン操作表と、表やクリップボードへの書き込み経路を持たない練習。
use crate::{
    cell_position::CellPosition, palette_item::PaletteItem, vim_grid::VimGrid,
    vim_substitute::VimSubstitute,
};
use alloc::{format, string::String, vec::Vec};
use nene_ledger_core::{
    find_options::FindOptions, find_query::FindQuery, language::Language,
    palette_word::PaletteWord, vim_help_word::VimHelpWord as Hint, word::Word, wording,
};

pub(crate) const fn label(language: Language, word: Hint) -> &'static str {
    wording::text(language, Word::Palette(PaletteWord::Vim(word)))
}

const TOPICS: &[(Hint, &str)] = &[
    (Hint::Practice, "Enter  →"),
    (Hint::Intro, ""),
    (Hint::Mode, ""),
    (Hint::Normal, "NORMAL"),
    (Hint::Edit, "i   a"),
    (Hint::Escape, "Esc"),
    (Hint::Toggle, "Ctrl+Shift+Space"),
    (Hint::Move, "h  j  k  l"),
    (Hint::Down, "2j"),
    (Hint::Top, "gg"),
    (Hint::Bottom, "G   5G"),
    (Hint::Cell, "5G5|"),
    (Hint::Original, "Ctrl+G  5,5"),
    (Hint::Address, ":5   :2,5"),
    (Hint::Relative, ":+2   :-1   :$"),
    (Hint::Ends, "0   $"),
    (Hint::Nonblank, "^   g_"),
    (Hint::Next, "w  e   /   b  ge"),
    (Hint::Lines, "+  Enter   /   -"),
    (Hint::Screen, "H  M  L"),
    (Hint::Scroll, "zt  zz  zb"),
    (Hint::Page, "Ctrl+D / U"),
    (Hint::Find, "/Tokyo   ?Tokyo"),
    (Hint::Again, "n  N  3n"),
    (Hint::Exact, "*   #"),
    (Hint::Partial, "g*   g#"),
    (Hint::Replace, "R   Ctrl+H"),
    (Hint::One, ":s/A/B/"),
    (Hint::All, ":%s/A/B/g"),
    (Hint::Undo, "u   Ctrl+R"),
    (Hint::Mark, "ma   `a"),
    (Hint::Jump, "Ctrl+O / I"),
    (Hint::Scan, "fX   tX"),
    (Hint::Blank, "{   }"),
    (Hint::Labels, "\\\\l   \\\\j  \\\\k   \\\\w  \\\\b"),
];
// 課題、押すキー、操作の意味。/ と : のみ実際の表と同様に Enter で実行。
const STEPS: &[(Hint, &str, Hint)] = &[
    (Hint::Below, "j", Hint::Arrow),
    (Hint::Above, "k", Hint::Arrow),
    (Hint::Down, "2j", Hint::Twice),
    (Hint::Top, "gg", Hint::First),
    (Hint::Osaka, "/Osaka", Hint::Slash),
    (Hint::Nara, ":s/Osaka/Nara/", Hint::Swap),
    (Hint::Restore, "u", Hint::Revert),
    (Hint::Quiz, "/Kyoto", Hint::Slash),
];
pub(crate) const ACTION: usize = 2;
pub(crate) const BACK: usize = 8;
const FIRST_CITY: usize = 4;

pub(crate) fn is_city(index: usize) -> bool {
    (FIRST_CITY..FIRST_CITY.saturating_add(CITIES.len())).contains(&index)
}
const CITIES: [&str; 3] = ["Tokyo", "Osaka", "Kyoto"];

pub(crate) fn items(language: Language, query: &str, lesson: Option<&Lesson>) -> Vec<PaletteItem> {
    if lesson.is_some() {
        return (0..=BACK).map(PaletteItem::Preview).collect();
    }
    let needle = query.trim().to_lowercase();
    TOPICS
        .iter()
        .enumerate()
        .filter(|(_, (word, keys))| {
            needle.is_empty()
                || keys.to_lowercase().contains(&needle)
                || label(language, *word).to_lowercase().contains(&needle)
        })
        .map(|(i, _)| PaletteItem::Preview(i))
        .collect()
}

pub(crate) fn topic(language: Language, index: usize) -> (String, String) {
    TOPICS
        .get(index)
        .map(|&(word, keys)| (String::from(label(language, word)), String::from(keys)))
        .unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Lesson {
    step: usize,
    row: usize,
    changed: Option<String>,
    retry: bool,
    revealed: bool,
}

impl Lesson {
    pub(crate) fn new() -> Self {
        Self {
            step: 0,
            row: 0,
            changed: None,
            retry: false,
            revealed: false,
        }
    }

    pub(crate) fn done(&self) -> bool {
        self.step >= STEPS.len()
    }

    pub(crate) fn highlighted(&self, index: usize) -> bool {
        index == self.row.saturating_add(FIRST_CITY)
    }

    fn hidden(&self) -> bool {
        !self.revealed && matches!(STEPS.get(self.step), Some((Hint::Quiz, ..)))
    }

    fn reveal(&mut self) {
        self.revealed = true;
        self.retry = false;
    }

    pub(crate) fn demonstrate(&mut self) {
        if self.done() {
            *self = Self::new();
        } else if self.hidden() {
            self.reveal();
        } else if let Some(&(_, keys, _)) = STEPS.get(self.step) {
            self.advance(keys, true);
        }
    }

    pub(crate) fn advance(&mut self, input: &str, enter: bool) -> bool {
        let Some(&(_, expected, _)) = STEPS.get(self.step) else {
            return false;
        };
        if input == "?" && self.hidden() {
            self.reveal();
            return true;
        }
        self.retry =
            !expected.starts_with(input) || (enter && !input.is_empty() && input != expected);
        if input != expected || (!enter && expected.starts_with(['/', ':'])) {
            return false;
        }
        match input {
            "j" | "k" | "2j" | "gg" => {
                let at = CellPosition::new(u64::try_from(self.row).unwrap_or_default(), 0);
                let grid = VimGrid {
                    at,
                    last: CellPosition::new(2, 0),
                    page: 3,
                    top: 0,
                };
                let count = if input == "2j" { 2 } else { 1 };
                let row = if input == "gg" {
                    grid.line('g', 0)
                } else if input == "k" {
                    grid.simple('k', 1).map(CellPosition::body)
                } else {
                    grid.simple('j', count).map(CellPosition::body)
                };
                self.row = row
                    .and_then(|n| usize::try_from(n).ok())
                    .unwrap_or(self.row);
            }
            "/Osaka" | "/Kyoto" => {
                let query = FindQuery::new(input.trim_start_matches('/'), FindOptions::standard());
                self.row = CITIES
                    .iter()
                    .position(|value| query.matches(value))
                    .unwrap_or(self.row);
            }
            ":s/Osaka/Nara/" => {
                self.changed = VimSubstitute::parse(input, None).and_then(|cmd| {
                    let (query, to, _) = cmd.into_parts();
                    query.replaced(CITIES.get(self.row)?, &to)
                });
            }
            "u" => self.changed = None,
            _ => return false,
        }
        self.step = self.step.saturating_add(1);
        true
    }

    fn action(&self, language: Language, keys: &str) -> (String, String) {
        if self.hidden() {
            return (
                String::from(label(language, Hint::Reveal)),
                String::from("?"),
            );
        }
        let shown = match keys {
            "j" => String::from("[ j ]   ↓"),
            "k" => String::from("[ k ]   ↑"),
            "2j" => String::from("[ 2 ]  →  [ j ]"),
            "gg" => String::from("[ g ]  →  [ g ]"),
            "u" => String::from("[ u ]"),
            _ => format!("{keys}    →    Enter"),
        };
        (
            format!("{}    {shown}", label(language, Hint::Type)),
            String::from(label(language, Hint::Demo)),
        )
    }

    pub(crate) fn clear_error(&mut self) -> bool {
        core::mem::take(&mut self.retry)
    }

    pub(crate) fn text(&self, language: Language, index: usize) -> (String, String) {
        let message = |word| String::from(label(language, word));
        let line = |word| (message(word), String::new());
        if index == BACK {
            return (
                message(Hint::Back),
                String::from(if self.done() { "Enter  /  Esc" } else { "Esc" }),
            );
        }
        if let Some(city) = index.checked_sub(FIRST_CITY).and_then(|i| CITIES.get(i)) {
            let active = self.highlighted(index);
            let value = if active {
                self.changed.as_deref().unwrap_or(city)
            } else {
                city
            };

            return (
                format!(
                    "{}      {value}",
                    index.saturating_sub(FIRST_CITY).saturating_add(1)
                ),
                String::new(),
            );
        }
        if index == 7 {
            let last = self.step.checked_sub(1).and_then(|i| STEPS.get(i));
            let value = self
                .changed
                .as_deref()
                .or_else(|| CITIES.get(self.row).copied())
                .unwrap_or("");
            return last.map_or_else(
                || line(Hint::Intro),
                |&(_, keys, _)| (format!("✓   {keys}    →    {value}"), String::new()),
            );
        }
        let Some(&(goal, keys, tip)) = STEPS.get(self.step) else {
            return match index {
                0 => line(Hint::Mode),
                1 => (message(Hint::Normal), String::from("NORMAL")),
                ACTION => (message(Hint::AgainLesson), String::from("↻")),
                _ => (message(Hint::Toggle), String::from("Ctrl+Shift+Space")),
            };
        };
        match index {
            0 => (
                message(Hint::Safe),
                format!("{} / {}", self.step.saturating_add(1), STEPS.len()),
            ),
            1 => line(goal),
            ACTION => self.action(language, keys),
            _ if self.retry => line(Hint::Retry),
            _ if self.hidden() => (String::from("Kyoto"), String::from("Enter")),
            _ => line(tip),
        }
    }
}
