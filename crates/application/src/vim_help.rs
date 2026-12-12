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
    (Hint::Edit, "i   a"),
    (Hint::Escape, "Esc"),
    (Hint::Replace, "R   Ctrl+H"),
    (Hint::One, ":s/A/B/"),
    (Hint::All, ":%s/A/B/g"),
    (Hint::Undo, "u   Ctrl+R"),
    (Hint::Mark, "ma   `a"),
    (Hint::Jump, "Ctrl+O / I"),
    (Hint::Scan, "fX   tX"),
    (Hint::Blank, "{   }"),
];
const STEPS: &[(Hint, &str)] = &[
    (Hint::Down, "2j"),
    (Hint::Top, "gg"),
    (Hint::Osaka, "/Osaka"),
    (Hint::Nara, ":s/Osaka/Nara/"),
    (Hint::Restore, "u"),
];
const CITIES: [&str; 3] = ["Tokyo", "Osaka", "Kyoto"];

pub(crate) fn items(language: Language, query: &str, lesson: Option<&Lesson>) -> Vec<PaletteItem> {
    if lesson.is_some() {
        return (0..6).map(PaletteItem::Preview).collect();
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
}

impl Lesson {
    pub(crate) fn new() -> Self {
        Self {
            step: 0,
            row: 0,
            changed: None,
            retry: false,
        }
    }

    pub(crate) fn done(&self) -> bool {
        self.step >= STEPS.len()
    }

    pub(crate) fn highlighted(&self, index: usize) -> bool {
        index == self.row.saturating_add(2)
    }

    pub(crate) fn advance(&mut self, input: &str) -> bool {
        let Some(&(_, expected)) = STEPS.get(self.step) else {
            return false;
        };
        self.retry = input != expected;
        if self.retry {
            return false;
        }
        match input {
            "2j" | "gg" => {
                let at = CellPosition::new(u64::try_from(self.row).unwrap_or_default(), 0);
                let grid = VimGrid {
                    at,
                    last: CellPosition::new(2, 0),
                    page: 3,
                    top: 0,
                };
                let row = if input == "gg" {
                    grid.line('g', 0)
                } else {
                    grid.simple('j', 2).map(CellPosition::body)
                };
                self.row = row
                    .and_then(|n| usize::try_from(n).ok())
                    .unwrap_or(self.row);
            }
            "/Osaka" => {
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

    pub(crate) fn text(&self, language: Language, index: usize) -> (String, String) {
        let message = |word| String::from(label(language, word));
        let empty = String::new();
        if index == 0 {
            return STEPS.get(self.step).map_or_else(
                || (message(Hint::Done), String::from("✓")),
                |&(word, _)| {
                    (
                        message(word),
                        format!("{} / {}", self.step.saturating_add(1), STEPS.len()),
                    )
                },
            );
        }
        if index == 1 {
            let instruction = if self.retry { Hint::Retry } else { Hint::Type };
            return STEPS.get(self.step).map_or_else(
                || (message(Hint::Back), String::from("Enter")),
                |&(_, keys)| (message(instruction), format!("{keys}   Enter")),
            );
        }
        if let Some(city) = CITIES.get(index.saturating_sub(2)) {
            let value = if self.highlighted(index) {
                self.changed.as_deref().unwrap_or(city)
            } else {
                city
            };
            return (format!("{}      {value}", index.saturating_sub(1)), empty);
        }
        if self.done() {
            return (empty, String::new());
        }
        (message(Hint::Back), String::from("Esc"))
    }
}
