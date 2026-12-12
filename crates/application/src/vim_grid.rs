//! Vim の行・列は見出しを除く表示位置。画面基準の移動は実際に見える列と行で計算する。
use crate::cell_position::CellPosition as Cell;
#[derive(Clone, Copy)]
pub(crate) struct VimGrid {
    pub at: Cell,
    pub last: Cell,
    pub top: u64,
    pub page: u64,
}
pub(crate) fn percent(last: u64, n: u64) -> u64 {
    let total = u128::from(last) + 1;
    u64::try_from(
        (total * u128::from(n.min(100)))
            .div_ceil(100)
            .saturating_sub(1),
    )
    .unwrap_or(last)
}
impl VimGrid {
    pub(crate) fn line(self, key: char, count: u64) -> Option<u64> {
        let n = count.max(1);
        let row = self.at.body();
        let last = self.last.body();
        let bottom = self
            .top
            .saturating_add(self.page.saturating_sub(1))
            .min(last);
        let line = match key {
            'G' if count == 0 => last,
            'G' | 'g' => n.saturating_sub(1),
            'H' => self.top.saturating_add(n.saturating_sub(1)).min(bottom),
            'M' => self.top.midpoint(bottom),
            'L' => bottom.saturating_sub(n.saturating_sub(1)).max(self.top),
            '%' if (1..=100).contains(&count) => percent(last, n),
            '+' => row.saturating_add(n),
            '-' => row.saturating_sub(n),
            '_' | '$' => row.saturating_add(n.saturating_sub(1)),
            _ => return None,
        };
        Some(line.min(last))
    }

    pub(crate) fn simple(self, key: char, count: u64) -> Option<Cell> {
        let n = count.max(1);
        let step = usize::try_from(n).unwrap_or(usize::MAX);
        let (row, col) = (self.at.body(), self.at.column());
        let last = self.last.column();
        let to = match key {
            'j' => Cell::new(row.saturating_add(n).min(self.last.body()), col),
            'k' => Cell::new(row.saturating_sub(n), col),
            'h' => Cell::new(row, col.saturating_sub(step)),
            'l' => Cell::new(row, col.saturating_add(step).min(last)),
            '0' => Cell::new(row, 0),
            '|' => Cell::new(row, step.saturating_sub(1).min(last)),
            '$' => Cell::new(self.line('$', count)?, last),
            ' ' | '\u{8}' => self.wrap(n, key == ' '),
            _ => return None,
        };
        Some(to)
    }
    fn wrap(self, n: u64, right: bool) -> Cell {
        let width = u128::try_from(self.last.column()).unwrap_or_default() + 1;
        let offset = u128::from(self.at.body()) * width
            + u128::try_from(self.at.column()).unwrap_or_default();
        let end = u128::from(self.last.body()) * width
            + u128::try_from(self.last.column()).unwrap_or_default();
        let next = if right {
            offset.saturating_add(u128::from(n)).min(end)
        } else {
            offset.saturating_sub(u128::from(n))
        };
        Cell::new(
            u64::try_from(next / width).unwrap_or_default(),
            usize::try_from(next % width).unwrap_or_default(),
        )
    }

    pub(crate) fn scroll(self, key: char, count: u64) -> Option<(u64, u64)> {
        let row = self.at.body();
        let page = self.page;
        let distance = match key {
            'd' | 'u' => count,
            'f' | 'b' => page.saturating_sub(2).max(1).saturating_mul(count.max(1)),
            'e' | 'y' => count.max(1),
            _ => return None,
        };
        let down = matches!(key, 'd' | 'f' | 'e');
        let shift = |value: u64| {
            if down {
                value.saturating_add(distance)
            } else {
                value.saturating_sub(distance)
            }
        };
        let top = shift(self.top).min(self.last.body().saturating_sub(page.saturating_sub(1)));
        let bottom = top
            .saturating_add(page.saturating_sub(1))
            .min(self.last.body());
        let next = match key {
            'f' => top,
            'b' => bottom,
            'e' | 'y' => row.clamp(top, bottom),
            _ => shift(row).clamp(top, bottom),
        };
        Some((next, top))
    }

    pub(crate) fn align(self, key: char, count: u64) -> Option<(u64, u64)> {
        let row = if count > 0 {
            count.saturating_sub(1).min(self.last.body())
        } else {
            self.at.body()
        };
        let top = match key {
            't' | '\n' => row,
            'z' | '.' => row.saturating_sub(self.page / 2),
            'b' | '-' => row.saturating_sub(self.page.saturating_sub(1)),
            '+' => self.top.saturating_add(self.page).min(self.last.body()),
            '^' => self.top.saturating_sub(self.page),
            _ => return None,
        };
        let target = match key {
            '+' => top,
            '^' => self.top.saturating_sub(1),
            _ => row,
        };
        Some((target, top))
    }
}

/// 現在のセル以降で最初の括弧を起点に、同じレコードの対応先を探す。
pub(crate) fn pair<'a>(
    columns: core::ops::RangeInclusive<usize>,
    text: impl Fn(usize) -> Option<&'a str>,
) -> Option<usize> {
    let end = *columns.end();
    let tokens = |col: usize| {
        text(col)
            .unwrap_or_default()
            .char_indices()
            .map(move |(i, c)| (col, i, c))
    };
    let (col, offset, key) = columns
        .flat_map(tokens)
        .find(|(_, _, c)| "()[]{}".contains(*c))?;
    let partner = match key {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        _ => return None,
    };
    let mut depth = 0_u64;
    let mut closes = |&(_, _, c): &(usize, usize, char)| {
        if c == key {
            depth = depth.saturating_add(1);
        }
        if c == partner {
            depth = depth.saturating_sub(1);
            return depth == 0;
        }
        false
    };
    let hit = if "([{".contains(key) {
        (col..=end)
            .flat_map(tokens)
            .skip_while(|&(x, i, _)| x == col && i < offset)
            .find(&mut closes)
    } else {
        (0..=col)
            .flat_map(tokens)
            .rev()
            .skip_while(|&(x, i, _)| x == col && i > offset)
            .find(&mut closes)
    };
    hit.map(|(x, _, _)| x)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vim_screen_and_percentage_match_reference() {
        let grid = VimGrid {
            at: Cell::new(0, 0),
            last: Cell::new(9, 10),
            page: 22,
            top: 0,
        };
        for (key, n, row) in [
            ('M', 0, 5),
            ('%', 11, 2),
            ('%', 90, 9),
            ('_', 2, 2),
            ('$', 3, 3),
            ('L', 0, 10),
        ] {
            assert_eq!(grid.line(key, n), Some(row - 1));
        }
        assert_eq!(grid.simple('|', 5), Some(Cell::new(0, 4)));
        assert_eq!(percent(10, 30), 3);
    }
    #[test]
    fn vim_scrolling_changes_origin_and_keeps_cursor_visible() {
        let grid = VimGrid {
            at: Cell::new(20, 3),
            last: Cell::new(100, 12),
            page: 11,
            top: 17,
        };
        assert_eq!(grid.align('z', 0), Some((20, 15)));
        assert_eq!(grid.align('t', 0), Some((20, 20)));
        assert_eq!(grid.align('b', 0), Some((20, 10)));
        assert_eq!(grid.scroll('d', 5), Some((25, 22)));
        assert_eq!(grid.scroll('e', 2), Some((20, 19)));
        assert_eq!(grid.scroll('y', 2), Some((20, 15)));
    }
    #[test]
    fn vim_pair_handles_nesting_and_reverse() {
        let cells = ["日(", "(", "a)", ")"];
        let text = |i| cells.get(i).copied();
        assert_eq!(pair(0..=3, text), Some(3));
        assert_eq!(pair(3..=3, text), Some(0));
        assert_eq!(pair(0..=2, text), None);
    }
}
