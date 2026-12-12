//! 表の上の Vim 操作。行・列は表示順、数の前置きは一度の移動にまとめる。
use crate::{cell_position::CellPosition, intent::Intent, vim_key::VimKey};
use alloc::{format, string::String};
use nene_ledger_core::language::Language;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VimState {
    pub enabled: bool,
    pub forward: bool,
    pub count: u64,
    pub prefix: Option<char>,
}

impl VimState {
    pub(crate) const fn new() -> Self {
        Self {
            enabled: false,
            forward: true,
            count: 0,
            prefix: None,
        }
    }

    pub(crate) fn toggle(&mut self) {
        *self = Self {
            enabled: !self.enabled,
            ..Self::new()
        };
    }

    pub(crate) fn label(&self, editing: bool, language: Language) -> String {
        let (normal, insert) = match language {
            Language::Japanese => ("NORMAL 移動", "INSERT 入力"),
            Language::English => ("NORMAL", "INSERT"),
            Language::SimplifiedChinese => ("NORMAL 普通", "INSERT 插入"),
            Language::TraditionalChinese => ("NORMAL 一般", "INSERT 插入"),
            Language::Korean => ("NORMAL 일반", "INSERT 입력"),
            Language::Spanish => ("NORMAL", "INSERT Insertar"),
        };
        let mode = if editing { insert } else { normal };
        let count = if self.count == 0 {
            String::new()
        } else {
            format!(" {}", self.count)
        };
        let pending = self
            .prefix
            .map_or_else(String::new, |key| format!(" {key}"));
        format!("VIM {mode}{count}{pending}")
    }

    pub(crate) fn input(
        &mut self,
        intent: Intent,
        at: CellPosition,
        (last, top, page): (CellPosition, u64, u64),
    ) -> Option<Intent> {
        if let Intent::Type(c) = intent
            && c.is_ascii_digit()
            && (c != '0' || self.count > 0)
            && self.prefix.is_none()
        {
            self.count = self
                .count
                .saturating_mul(10)
                .saturating_add(u64::from(c.to_digit(10)?));
            return None;
        }
        if let Intent::Type(c @ ('g' | 'y')) = intent
            && self.prefix.is_none()
        {
            self.prefix = Some(c);
            return None;
        }
        let count = core::mem::take(&mut self.count);
        let prefix = self.prefix.take();
        if let Intent::Type(c) = intent {
            return self.typed((c, count, prefix), at, (last, top, page));
        }
        if intent == (Intent::OpenFind { replace: false }) {
            return control_motion('f', count, (at, last, page));
        }
        if let Intent::Vim(VimKey::Control(c)) = intent {
            return control_motion(c, count, (at, last, page));
        }
        if intent == Intent::Cancel && (count != 0 || prefix.is_some()) {
            return None;
        }
        if intent == Intent::Confirm {
            return Some(Intent::Vim(VimKey::Insert('a')));
        }
        Some(intent)
    }

    fn typed(
        &self,
        (c, count, prefix): (char, u64, Option<char>),
        at: CellPosition,
        (last, top, page): (CellPosition, u64, u64),
    ) -> Option<Intent> {
        let n = count.max(1);
        let row = at.body();
        let shifted = |amount: u64, down: bool| {
            if down {
                row.saturating_add(amount)
            } else {
                row.saturating_sub(amount)
            }
        };
        let to = |body: u64, column: usize| {
            Some(Intent::Vim(VimKey::Target(CellPosition::new(
                body.min(last.body()),
                column.min(last.column()),
            ))))
        };
        let vertical = |body| to(body, at.column());

        if let Some(first) = prefix {
            return match (first, c) {
                ('g', 'g') => vertical(n.saturating_sub(1)),
                ('g', 'j' | 'k') => vertical(shifted(n, c == 'j')),
                ('g', '0' | '^') => to(row, 0),
                ('g', '$' | '_') => to(row, last.column()),
                ('y', 'y') => Some(Intent::Copy),
                _ => None,
            };
        }
        match c {
            'j' | 'k' => vertical(shifted(n, c == 'j')),
            'G' => vertical(if count == 0 {
                last.body()
            } else {
                count.saturating_sub(1)
            }),
            'H' => vertical(top.saturating_add(n.saturating_sub(1))),
            'M' => vertical(top.saturating_add(page / 2)),
            'L' => vertical(top.saturating_add(page).saturating_sub(n)),
            '%' if (1..=100).contains(&count) => vertical(last.body().saturating_mul(n) / 100),
            '0' | '^' => to(row, 0),
            '$' => to(row.saturating_add(n.saturating_sub(1)), last.column()),
            '|' => to(
                row,
                usize::try_from(n.saturating_sub(1)).unwrap_or(usize::MAX),
            ),
            'h' | 'l' | 'w' | 'W' | 'e' | 'E' | 'b' | 'B' => to(row, horizontal(c, at.column(), n)),
            _ => self.operation(c),
        }
    }

    fn operation(&self, key: char) -> Option<Intent> {
        Some(match key {
            'i' | 'I' | 'a' | 'A' | 's' => Intent::Vim(VimKey::Insert(key)),
            '/' | '?' => Intent::Vim(VimKey::Search(key == '/')),
            '*' | '#' => Intent::Vim(VimKey::Word(key == '*')),
            'n' | 'N' => Intent::FindAgain {
                forward: self.forward == (key == 'n'),
            },
            ':' => Intent::Vim(VimKey::Command),
            'R' => Intent::OpenFind { replace: true },
            'u' => Intent::Undo,
            'Y' => Intent::Copy,
            _ => return None,
        })
    }
}

fn control_motion(
    c: char,
    count: u64,
    (at, last, page): (CellPosition, CellPosition, u64),
) -> Option<Intent> {
    if c == 'r' {
        return Some(Intent::Redo);
    }
    let distance = match c {
        'b' | 'f' => page.saturating_mul(count.max(1)),
        'd' | 'u' if count == 0 => (page / 2).max(1),
        'd' | 'u' => count,
        _ => return None,
    };
    let row = if c == 'd' || c == 'f' {
        at.body().saturating_add(distance)
    } else {
        at.body().saturating_sub(distance)
    };
    Some(Intent::Vim(VimKey::Target(CellPosition::new(
        row.min(last.body()),
        at.column(),
    ))))
}

fn horizontal(key: char, column: usize, count: u64) -> usize {
    let n = usize::try_from(count).unwrap_or(usize::MAX);
    if matches!(key, 'h' | 'b' | 'B') {
        column.saturating_sub(n)
    } else {
        column.saturating_add(n)
    }
}
