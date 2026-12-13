//! 表の上の Vim 操作。行・列は表示順、数の前置きは一度の移動にまとめる。
use crate::vim_trail::VimTrail;
use crate::{
    cursor_step::CursorStep, intent::Intent, selection_mode::SelectionMode, vim_key::VimKey,
};
use alloc::{format, string::String};

use nene_ledger_core::language::Language;

/// `\\` を 2 回打った後の待ち（イージーモーションの動作の鍵を待つ・ADR 0044）。打てない字を接頭の印に使う。
pub(crate) const EASY: char = '\u{1c}';

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VimState {
    pub enabled: bool,
    pub forward: bool,
    pub count: u64,
    pub prefix: Option<char>,
    pub scan: Option<(char, char)>,
    pub trail: VimTrail,
    pub half: u64,
    pub pending: Option<(u64, bool)>,
    /// 行番号と列見出しに印を出して跳び先を待っている間の状態（ADR 0044）。
    pub easy: Option<crate::easy_motion::EasyMotion>,
}

impl VimState {
    pub(crate) const fn new() -> Self {
        Self {
            enabled: false,
            forward: true,
            count: 0,
            prefix: None,
            scan: None,
            trail: VimTrail::new(),
            half: 0,
            pending: None,
            easy: None,
        }
    }

    pub(crate) fn toggle(&mut self) {
        self.enabled = !self.enabled;
        self.count = 0;
        self.prefix = None;
        self.pending = None;
        self.easy = None;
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
        let pending = match self.prefix {
            Some(EASY) => String::from(" \\\\"),
            Some(key) => format!(" {key}"),
            None => String::new(),
        };
        format!("{mode}{count}{pending}")
    }

    pub(crate) fn input(&mut self, intent: Intent) -> Option<Intent> {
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
        if intent == Intent::Type('\\') && self.prefix == Some('\\') {
            self.count = 0;
            self.prefix = Some(EASY);
            return None;
        }
        if let Intent::Type(c) = intent
            && self.prefix.is_none()
            && "gym'`ftFTz[]\\".contains(c)
        {
            self.prefix = Some(c);
            return None;
        }
        let count = core::mem::take(&mut self.count);
        let prefix = self.prefix.take();
        if intent == Intent::Cancel && (prefix.is_some() || count != 0) {
            return None;
        }
        let Some(key) = normalized(intent) else {
            return Some(intent);
        };
        let Intent::Vim(VimKey::Motion(group, c, _)) = key else {
            return Some(key);
        };
        self.command(prefix.unwrap_or(group), c, count)
    }

    fn command(&self, group: char, c: char, count: u64) -> Option<Intent> {
        let n = count.max(1);
        let key = match (group, c) {
            (' ', 'i' | 'I' | 'a' | 'A' | 's') => VimKey::Insert(c),
            (' ', '\n') => VimKey::Motion(' ', '+', count),
            (' ', '{' | '}') => VimKey::Paragraph(c == '}', n),
            (' ', '/' | '?') => VimKey::Search(c == '/', n),
            (' ' | 'g', '*' | '#') => VimKey::Word(c == '*', group == ' ', n),
            (' ', 'n' | 'N') => VimKey::Repeat(self.forward == (c == 'n'), n),
            (' ', ':') => VimKey::Command,
            (' ', 'R') => return Some(Intent::OpenFind { replace: true }),
            (' ', 'u') => return Some(Intent::Undo),
            (' ', 'Y') | ('y', 'y') => return Some(Intent::Copy),
            ('^', 'r') => return Some(Intent::Redo),
            (' ', ';' | ',') => {
                let (direction, target) = self.scan?;
                let backwards = if c == ',' {
                    reverse(direction)
                } else {
                    direction
                };
                VimKey::Motion(backwards, target, count)
            }
            _ => VimKey::Motion(group, c, count),
        };
        Some(Intent::Vim(key))
    }
}

fn reverse(c: char) -> char {
    if c.is_ascii_lowercase() {
        c.to_ascii_uppercase()
    } else {
        c.to_ascii_lowercase()
    }
}

fn normalized(intent: Intent) -> Option<Intent> {
    let key = if let Intent::Type(c) = intent {
        (' ', c)
    } else if let Intent::Vim(VimKey::Control(c)) = intent {
        ('^', c)
    } else if let Intent::Move {
        step,
        mode: SelectionMode::Collapse,
    } = intent
    {
        step_key(step)?
    } else {
        shortcut(intent)?
    };
    Some(Intent::Vim(VimKey::Motion(key.0, key.1, 0)))
}

fn shortcut(intent: Intent) -> Option<(char, char)> {
    [
        (Intent::Confirm, (' ', '\n')),
        (Intent::Erase, (' ', '\u{8}')),
        (Intent::OpenFind { replace: false }, ('^', 'f')),
    ]
    .into_iter()
    .find_map(|(expected, key)| (expected == intent).then_some(key))
}

fn step_key(step: CursorStep) -> Option<(char, char)> {
    Some(match step {
        CursorStep::Left => (' ', 'h'),
        CursorStep::Right => (' ', 'l'),
        CursorStep::Up => (' ', 'k'),
        CursorStep::Down => (' ', 'j'),
        CursorStep::PageUp => ('^', 'b'),
        CursorStep::PageDown => ('^', 'f'),
        CursorStep::RowStart => (' ', '0'),
        CursorStep::RowEnd => (' ', '$'),
        CursorStep::Top | CursorStep::Bottom => return None,
    })
}
