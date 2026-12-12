//! 行と列の同一性を記録する。並べ替え後も元のセルを探し、消えた位置には飛ばない。
use alloc::{collections::BTreeMap, vec::Vec};
use nene_ledger_core::{column_id::ColumnId, row_id::RowId};

pub(crate) type Place = (RowId, ColumnId);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VimTrail {
    marks: BTreeMap<char, Place>,
    jumps: Vec<Place>,
    changes: Vec<Place>,
    jump: usize,
    change: usize,
}
impl VimTrail {
    pub(crate) const fn new() -> Self {
        Self {
            marks: BTreeMap::new(),
            jumps: Vec::new(),
            changes: Vec::new(),
            jump: 0,
            change: 0,
        }
    }
    pub(crate) fn mark(&mut self, key: char, at: Place) {
        self.marks.insert(key, at);
    }
    pub(crate) fn lookup(&self, key: char) -> Option<Place> {
        self.marks
            .get(&if key == '`' { '\'' } else { key })
            .copied()
    }
    pub(crate) fn remember(&mut self, at: Place) {
        self.marks.insert('\'', at);
        self.jumps.truncate(self.jump);
        push(&mut self.jumps, at);
        self.jump = self.jumps.len();
    }
    pub(crate) fn edited(&mut self, at: Place) {
        self.marks.insert('.', at);
        push(&mut self.changes, at);
        self.change = self.changes.len();
    }
    pub(crate) fn travel(&mut self, key: char, n: usize, at: Place) -> Option<Place> {
        if matches!(key, ';' | ',') {
            return seek(&self.changes, &mut self.change, n, key == ',');
        }
        if self.jump == self.jumps.len() && key == 'o' && !self.jumps.is_empty() {
            push(&mut self.jumps, at);
            self.jump = self.jumps.len().saturating_sub(1);
        }
        seek(&self.jumps, &mut self.jump, n, key == 'i')
    }
}

fn push(list: &mut Vec<Place>, place: Place) {
    if list.last() != Some(&place) {
        list.push(place);
        if list.len() > 100 {
            list.remove(0);
        }
    }
}

fn seek(list: &[Place], index: &mut usize, n: usize, forward: bool) -> Option<Place> {
    let next = if forward {
        index.checked_add(n)?
    } else {
        index.checked_sub(n)?
    };
    let at = *list.get(next)?;
    *index = next;
    Some(at)
}
